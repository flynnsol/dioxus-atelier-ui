use super::attachment::{format_size, Attachment, Attachments};
use super::menu_core::focus_script;
use super::popover::js_str;
use dioxus::html::HasFileData;
use dioxus::prelude::*;
use std::path::PathBuf;

/// A file someone chose or dropped: what a [`Dropzone`] reports. Names, sizes and, on desktop, the path; reading the
/// bytes is up to you. More fields may come, so build one with [`DroppedFile::new`] rather than a struct literal.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DroppedFile {
    /// The file's name, such as `report.pdf`.
    pub name: String,
    /// Its size in bytes.
    pub size: u64,
    /// Its MIME type as the browser reports it, such as `application/pdf`; empty when it does not know.
    pub mime: String,
    /// Where the file is on disk, such as `/home/ada/report.pdf`: `Some` in a Dioxus desktop window, for a drop or a
    /// pick through its native file dialog. Always `None` on the web, which never tells a page a file's path.
    pub path: Option<PathBuf>,
}

impl DroppedFile {
    /// A file with this name, size and MIME type, and no path.
    pub fn new(name: impl Into<String>, size: u64, mime: impl Into<String>) -> Self {
        Self { name: name.into(), size, mime: mime.into(), path: None }
    }

    /// The same file, found at `path`.
    pub fn with_path(self, path: impl Into<PathBuf>) -> Self {
        Self { path: Some(path.into()), ..self }
    }
}

/// Why a [`Dropzone`] turned a file away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileProblem {
    /// Larger than `max_size` (the limit, in bytes).
    TooLarge(u64),
    /// Not one of the `accept` types.
    WrongType,
    /// More than one file where only one is allowed.
    OnlyOne,
    /// The same file as one already listed: the same path when both have one, else the same name and size.
    Duplicate,
}

impl FileProblem {
    /// The reason in words, such as "file too large (over 5 MB)".
    pub fn message(&self) -> String {
        match self {
            FileProblem::TooLarge(max) => format!("file too large (over {})", format_size(*max)),
            FileProblem::WrongType => "not an accepted type".to_string(),
            FileProblem::OnlyOne => "only one file allowed".to_string(),
            FileProblem::Duplicate => "already added".to_string(),
        }
    }
}

/// A file a [`Dropzone`] turned away, with the reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RejectedFile {
    /// The file.
    pub file: DroppedFile,
    /// Why.
    pub problem: FileProblem,
}

/// Files sorted into the ones a [`Dropzone`] takes and the ones it turns away.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileCheck {
    /// Taken, in the order given.
    pub accepted: Vec<DroppedFile>,
    /// Turned away, each with its reason.
    pub rejected: Vec<RejectedFile>,
}

/// Whether a file matches an `accept` list as in `<input type=file accept>`: comma-separated extensions (`.pdf`),
/// MIME types (`image/png`) and wildcards (`image/*`), case aside. An empty list takes anything.
pub fn file_accepted(accept: &str, name: &str, mime: &str) -> bool {
    let (name, mime) = (name.to_lowercase(), mime.to_lowercase());
    let mut any = false;
    for rule in accept.split(',').map(|r| r.trim().to_lowercase()).filter(|r| !r.is_empty()) {
        any = true;
        let ok = if rule.starts_with('.') {
            name.ends_with(&rule) && name.len() > rule.len()
        } else if rule == "*/*" {
            mime.contains('/')
        } else if let Some(group) = rule.strip_suffix("/*") {
            mime.split('/').next() == Some(group) && mime.contains('/')
        } else {
            mime == rule
        };
        if ok {
            return true;
        }
    }
    !any
}

/// Sorts `files` against the limits: the type (`accept`), the size (`max_size` bytes, when set) and, unless
/// `multiple`, one file only (the first good one; any more are turned away). A file with more than one problem gets
/// the first of type, then size.
pub fn check_files(files: Vec<DroppedFile>, accept: &str, max_size: Option<u64>, multiple: bool) -> FileCheck {
    let mut out = FileCheck::default();
    for file in files {
        let problem = if !file_accepted(accept, &file.name, &file.mime) {
            Some(FileProblem::WrongType)
        } else if let Some(max) = max_size.filter(|max| file.size > *max) {
            Some(FileProblem::TooLarge(max))
        } else if !multiple && !out.accepted.is_empty() {
            Some(FileProblem::OnlyOne)
        } else {
            None
        };
        match problem {
            Some(problem) => out.rejected.push(RejectedFile { file, problem }),
            None => out.accepted.push(file),
        }
    }
    out
}

/// The polite status after a choice or a drop: "2 files added", "1 file added, 1 rejected", "No files added, 2
/// rejected"; empty when nothing was given.
pub fn dropzone_status(added: usize, rejected: usize) -> String {
    let files = |n: usize| if n == 1 { "1 file".to_string() } else { format!("{n} files") };
    match (added, rejected) {
        (0, 0) => String::new(),
        (0, r) => format!("No files added, {r} rejected"),
        (a, 0) => format!("{} added", files(a)),
        (a, r) => format!("{} added, {r} rejected", files(a)),
    }
}

/// What a choice or a drop does to a [`Dropzone`]'s list, from [`dropzone_take`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DropzoneUpdate {
    /// The new list, or `None` when it does not change (then `onfiles` is not called).
    pub list: Option<Vec<DroppedFile>>,
    /// How many files the list gained (or, for one file, how many took the place of the old one).
    pub added: usize,
    /// The files turned away, each with its reason, duplicates included.
    pub rejected: Vec<RejectedFile>,
}

/// Takes `given` into `list`: [`check_files`] sorts them, then a file already listed (or given twice) is turned away as [`FileProblem::Duplicate`]: the same path when both have one (desktop), else the same name and size. With `multiple` the new files are appended; without,
/// the one good file takes the place of the old one. When nothing is taken the list is left alone (`list: None`), so
/// a pick that is all rejections never wipes it.
pub fn dropzone_take(list: &[DroppedFile], given: Vec<DroppedFile>, accept: &str, max_size: Option<u64>, multiple: bool) -> DropzoneUpdate {
    let check = check_files(given, accept, max_size, multiple);
    let mut rejected = check.rejected;
    let mut next = if multiple { list.to_vec() } else { Vec::new() };
    let kept = next.len();
    let same = |a: &DroppedFile, b: &DroppedFile| match (&a.path, &b.path) {
        (Some(x), Some(y)) => x == y,
        _ => a.name == b.name && a.size == b.size,
    };
    for file in check.accepted {
        let duplicate = next.iter().any(|f| same(f, &file)) || (!multiple && list.iter().any(|f| same(f, &file)));
        if duplicate {
            rejected.push(RejectedFile { file, problem: FileProblem::Duplicate });
        } else {
            next.push(file);
        }
    }
    let added = next.len() - kept;
    DropzoneUpdate { list: (added > 0).then_some(next), added, rejected }
}

/// The hint under the label, from the limits: "Any file", "PDF or PNG up to 5 MB, one file".
fn hint(accept: &str, max_size: Option<u64>, multiple: bool) -> String {
    let kinds: Vec<String> = accept
        .split(',')
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .map(|r| match r.strip_suffix("/*") {
            Some("*") => "any file".to_string(),
            Some(group) => format!("any {group}"),
            None => r.trim_start_matches('.').to_uppercase(),
        })
        .collect();
    let mut text = if kinds.is_empty() { "Any file".to_string() } else { kinds.join(", ") };
    if let Some(max) = max_size {
        text.push_str(&format!(" up to {}", format_size(max)));
    }
    if !multiple {
        text.push_str(", one file");
    }
    text
}

/// The renderer's path for a file, kept only when it is a full OS path: the web gives a name or a relative folder
/// path (`webkitRelativePath`), and a script-made file on desktop only its name.
fn os_path(path: PathBuf) -> Option<PathBuf> {
    (!cfg!(target_arch = "wasm32") && path.is_absolute()).then_some(path)
}

/// The renderer's files as [`DroppedFile`]s.
fn dropped(files: Vec<dioxus::html::FileData>) -> Vec<DroppedFile> {
    files
        .into_iter()
        .map(|f| DroppedFile { path: os_path(f.path()), ..DroppedFile::new(f.name(), f.size(), f.content_type().unwrap_or_default()) })
        .collect()
}

/// A drop target for files that is also a file picker, with the chosen files listed under it, such as
/// `Dropzone { accept: ".pdf,image/*", max_size: 5 * 1024 * 1024, onfiles: move |files| list.set(files) }`.
///
/// The visible `<label>` is the drop target and the picker at once: a click or a tap on it opens the system picker
/// through a visually hidden but focusable `<input type="file">`, so Tab, Enter and Space and screen readers work
/// as with any file input. Dragging files over it turns the dashed border solid and the text to "Drop to add files",
/// not colour alone. Every choice or drop is checked against `accept`, `max_size` (bytes) and `multiple` by
/// [`dropzone_take`]: the files it takes are listed as [`Attachment`] chips with their sizes and a 44px remove button,
/// the ones it turns away (duplicates included) are listed with the reason, and one polite status line says "2 files
/// added, 1 rejected". `onfiles` receives the whole list after every change; a pick that takes nothing changes
/// nothing and calls nothing. The input is emptied after each pick, so the same file can be chosen again. Names,
/// sizes, types and, in a desktop window, paths ([`DroppedFile::path`]; `None` on the web): no upload. `disabled` mutes it and turns the picker and the drop off.
#[component]
pub fn Dropzone(
    #[props(into, default = "Drop files here or choose them".to_string())] label: String,
    #[props(into, default)] accept: String,
    #[props(default = true)] multiple: bool,
    #[props(default)] max_size: Option<u64>,
    #[props(default)] onfiles: EventHandler<Vec<DroppedFile>>,
    #[props(default)] disabled: bool,
    #[props(into, default)] id: Option<String>,
) -> Element {
    let id = id.unwrap_or_else(|| format!("dropzone-{}", dioxus::core::current_scope_id().0));
    let mut files = use_signal(Vec::<DroppedFile>::new);
    let mut rejected = use_signal(Vec::<RejectedFile>::new);
    let mut status = use_signal(String::new);
    // Enter and leave fire for every child the pointer crosses; the count says whether it is still over the zone.
    let mut over = use_signal(|| 0i32);
    let dragging = over() > 0 && !disabled;
    let take = {
        let accept = accept.clone();
        move |given: Vec<DroppedFile>| {
            if disabled || given.is_empty() {
                return;
            }
            let update = dropzone_take(&files.peek(), given, &accept, max_size, multiple);
            status.set(dropzone_status(update.added, update.rejected.len()));
            rejected.set(update.rejected);
            if let Some(next) = update.list {
                files.set(next.clone());
                onfiles.call(next);
            }
        }
    };
    let mut on_drop = take.clone();
    let mut on_pick = take;
    let input_id = format!("{id}-input");
    let hint_id = format!("{id}-hint");
    let refocus = focus_script(&input_id);
    let clear = format!("{{ const e = document.getElementById('{}'); if (e) e.value = ''; }}", js_str(&input_id));
    let remove = use_callback(move |i: usize| {
        let mut next = files.peek().clone();
        if i < next.len() {
            let gone = next.remove(i);
            status.set(format!("Removed {}", gone.name));
        }
        // The last pick's rejections no longer describe the list.
        rejected.set(Vec::new());
        files.set(next.clone());
        onfiles.call(next);
        // The button is gone: focus goes back to the picker rather than the page.
        document::eval(&refocus);
    });
    rsx! {
        div { id: "{id}", class: "dropzone", "data-dragging": "{dragging}", "data-disabled": if disabled { Some("true") } else { None },
            input {
                id: "{input_id}",
                class: "dropzone-input",
                r#type: "file",
                accept: if accept.is_empty() { None } else { Some(accept.clone()) },
                multiple,
                disabled,
                aria_describedby: "{hint_id}",
                onchange: move |e: FormEvent| {
                    on_pick(dropped(e.files()));
                    // Emptied, so choosing the same file again fires change again (and is reported as a duplicate).
                    document::eval(&clear);
                },
            }
            label {
                r#for: "{input_id}",
                class: "dropzone-area",
                ondragenter: move |e: DragEvent| {
                    e.prevent_default();
                    over += 1;
                },
                ondragover: move |e: DragEvent| e.prevent_default(),
                ondragleave: move |_| over -= 1,
                ondrop: move |e: DragEvent| {
                    e.prevent_default();
                    over.set(0);
                    on_drop(dropped(e.files()));
                },
                span { class: "dropzone-icon", aria_hidden: "true", "↑" }
                span { class: "dropzone-label", if dragging { "Drop to add files" } else { "{label}" } }
                span { id: "{hint_id}", class: "dropzone-hint", "{hint(&accept, max_size, multiple)}" }
            }
            p { class: "dropzone-status", role: "status", aria_live: "polite", "{status}" }
            if !rejected().is_empty() {
                ul { class: "dropzone-rejected", aria_label: "Files not added",
                    for (i, r) in rejected().into_iter().enumerate() {
                        li { key: "{i}-{r.file.name}-{r.file.size}",
                            span { class: "dropzone-rejected-name", "{r.file.name}" }
                            ": {r.problem.message()}"
                        }
                    }
                }
            }
            if !files().is_empty() {
                Attachments { label: "Chosen files",
                    for (i, f) in files().into_iter().enumerate() {
                        Attachment {
                            key: "{f.name}-{f.size}",
                            name: f.name.clone(),
                            size: f.size,
                            onremove: move |_| remove.call(i),
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::css;

    fn f(name: &str, size: u64, mime: &str) -> DroppedFile {
        DroppedFile::new(name, size, mime)
    }

    #[test]
    fn accept_takes_extensions_mime_types_and_wildcards_in_any_case() {
        assert!(file_accepted("", "anything.bin", ""), "no list takes anything");
        assert!(file_accepted(" , ", "anything.bin", ""), "a list of blanks too");
        assert!(file_accepted(".pdf", "Report.PDF", "application/pdf"));
        assert!(!file_accepted(".pdf", "pdf", ""), "the bare name is not the extension");
        assert!(!file_accepted(".pdf", "report.pdf.exe", ""));
        assert!(file_accepted("image/*", "a.png", "image/png"));
        assert!(!file_accepted("image/*", "a.png", ""), "a wildcard needs the type");
        assert!(!file_accepted("image/*", "a.txt", "imagex"));
        assert!(file_accepted("application/json", "x", "Application/JSON"));
        assert!(file_accepted(".pdf, image/*", "cat.jpg", "image/jpeg"));
        assert!(!file_accepted(".pdf, image/*", "notes.txt", "text/plain"));
    }

    #[test]
    fn files_are_sorted_into_accepted_and_rejected_with_reasons() {
        let mb = 1024 * 1024;
        let files = vec![f("a.pdf", mb, "application/pdf"), f("big.pdf", 6 * mb, "application/pdf"), f("notes.txt", 10, "text/plain"), f("b.pdf", 5 * mb, "application/pdf")];
        let check = check_files(files, ".pdf", Some(5 * mb), true);
        assert_eq!(check.accepted, [f("a.pdf", mb, "application/pdf"), f("b.pdf", 5 * mb, "application/pdf")], "exactly the limit is fine");
        assert_eq!(check.rejected.iter().map(|r| (r.file.name.as_str(), r.problem.clone())).collect::<Vec<_>>(), [("big.pdf", FileProblem::TooLarge(5 * mb)), ("notes.txt", FileProblem::WrongType)]);
        assert_eq!(FileProblem::TooLarge(5 * mb).message(), "file too large (over 5 MB)");
        assert_eq!(FileProblem::WrongType.message(), "not an accepted type");
        assert_eq!(FileProblem::OnlyOne.message(), "only one file allowed");
        // The wrong type is reported before the size.
        assert_eq!(check_files(vec![f("huge.txt", 9 * mb, "text/plain")], ".pdf", Some(mb), true).rejected[0].problem, FileProblem::WrongType);
        assert_eq!(check_files(vec![], "", None, true), FileCheck::default());
    }

    #[test]
    fn without_multiple_only_the_first_good_file_is_taken() {
        let check = check_files(vec![f("x.txt", 1, "text/plain"), f("a.pdf", 1, ""), f("b.pdf", 1, "")], ".pdf", None, false);
        assert_eq!(check.accepted, [f("a.pdf", 1, "")]);
        assert_eq!(check.rejected.iter().map(|r| r.problem.clone()).collect::<Vec<_>>(), [FileProblem::WrongType, FileProblem::OnlyOne]);
    }

    #[test]
    fn only_a_full_os_path_is_kept_so_the_web_and_script_made_files_give_none() {
        let full = std::env::current_dir().unwrap().join("report.pdf");
        assert_eq!(os_path(full.clone()), Some(full.clone()), "the desktop window's drops and picks");
        assert_eq!(os_path(PathBuf::from("report.pdf")), None, "a name, as the web and script-made files give");
        assert_eq!(os_path(PathBuf::new()), None);
        assert_eq!(f("report.pdf", 1, "").path, None, "built by hand: no path");
        assert_eq!(f("report.pdf", 1, "").with_path(full.clone()).path, Some(full));
    }

    #[test]
    fn the_status_counts_what_was_added_and_rejected() {
        assert_eq!(dropzone_status(0, 0), "");
        assert_eq!(dropzone_status(1, 0), "1 file added");
        assert_eq!(dropzone_status(2, 0), "2 files added");
        assert_eq!(dropzone_status(1, 1), "1 file added, 1 rejected");
        assert_eq!(dropzone_status(0, 2), "No files added, 2 rejected");
    }

    fn problems(u: &DropzoneUpdate) -> Vec<(&str, FileProblem)> {
        u.rejected.iter().map(|r| (r.file.name.as_str(), r.problem.clone())).collect()
    }

    #[test]
    fn taking_appends_and_turns_duplicates_away_so_the_count_is_the_real_growth() {
        let list = vec![f("a.pdf", 1, "")];
        let u = dropzone_take(&list, vec![f("b.pdf", 2, ""), f("a.pdf", 1, ""), f("b.pdf", 2, "")], "", None, true);
        assert_eq!(u.list, Some(vec![f("a.pdf", 1, ""), f("b.pdf", 2, "")]));
        assert_eq!(u.added, 1, "b once: a was listed and b came twice");
        assert_eq!(problems(&u), [("a.pdf", FileProblem::Duplicate), ("b.pdf", FileProblem::Duplicate)]);
        assert_eq!(FileProblem::Duplicate.message(), "already added");
        assert_eq!(dropzone_status(u.added, u.rejected.len()), "1 file added, 2 rejected");
        assert_eq!(dropzone_take(&list, vec![f("a.pdf", 1, "")], "", None, true), DropzoneUpdate { list: None, added: 0, rejected: vec![RejectedFile { file: f("a.pdf", 1, ""), problem: FileProblem::Duplicate }] });
        assert_eq!(dropzone_take(&list, vec![], "", None, true), DropzoneUpdate::default());
    }

    #[test]
    fn with_paths_the_path_decides_otherwise_name_and_size() {
        let at = |p: &str| f("a.pdf", 1, "").with_path(p);
        let u = dropzone_take(&[at("/x/a.pdf")], vec![at("/y/a.pdf"), at("/y/a.pdf"), at("/x/a.pdf")], "", None, true);
        assert_eq!(u.added, 1, "another folder is another file; the same path is a duplicate");
        assert_eq!(u.list, Some(vec![at("/x/a.pdf"), at("/y/a.pdf")]));
        assert_eq!(problems(&u), [("a.pdf", FileProblem::Duplicate), ("a.pdf", FileProblem::Duplicate)]);
        let u = dropzone_take(&[at("/x/a.pdf")], vec![f("a.pdf", 1, "")], "", None, true);
        assert_eq!(problems(&u), [("a.pdf", FileProblem::Duplicate)], "no path on one side: name and size decide");
    }

    #[test]
    fn for_one_file_a_good_pick_replaces_the_list_and_a_rejected_only_pick_leaves_it() {
        let list = vec![f("a.pdf", 1, "")];
        let u = dropzone_take(&list, vec![f("b.pdf", 2, "")], ".pdf", None, false);
        assert_eq!((u.list, u.added), (Some(vec![f("b.pdf", 2, "")]), 1));
        let u = dropzone_take(&list, vec![f("notes.txt", 2, "text/plain")], ".pdf", None, false);
        assert_eq!(u.list, None, "the list stays and onfiles is not called");
        assert_eq!((u.added, problems(&u)), (0, vec![("notes.txt", FileProblem::WrongType)]));
        let u = dropzone_take(&list, vec![f("a.pdf", 1, "")], ".pdf", None, false);
        assert_eq!((u.list.clone(), problems(&u)), (None, vec![("a.pdf", FileProblem::Duplicate)]), "the same file again");
    }

    #[test]
    fn any_type_accepts_every_mime_type() {
        assert!(file_accepted("*/*", "a.bin", "application/octet-stream"));
        assert!(file_accepted("*/*", "a.png", "IMAGE/PNG"));
        assert!(!file_accepted("*/*", "a", ""), "a wildcard still needs a type");
        assert_eq!(hint("*/*", None, true), "any file");
    }

    #[test]
    fn the_hint_names_the_limits() {
        assert_eq!(hint("", None, true), "Any file");
        assert_eq!(hint(".pdf,image/*", Some(5 * 1024 * 1024), true), "PDF, any image up to 5 MB");
        assert_eq!(hint(".csv", None, false), "CSV, one file");
    }

    #[test]
    fn it_renders_a_labelled_focusable_file_input_behind_the_drop_target() {
        fn app() -> Element {
            rsx! { Dropzone { id: "up", accept: ".pdf", max_size: 1024u64 } }
        }
        let html = render(app);
        assert!(html.contains(r#"<div id="up" class="dropzone" data-dragging="false">"#), "{html}");
        assert!(html.contains(r#"<input id="up-input" class="dropzone-input" type="file" accept=".pdf" multiple=true aria-describedby="up-hint""#), "{html}");
        assert!(html.contains(r#"<label for="up-input" class="dropzone-area">"#), "{html}");
        assert!(html.contains(r#"<span class="dropzone-label">Drop files here or choose them</span>"#), "{html}");
        assert!(html.contains(r#"<span id="up-hint" class="dropzone-hint">PDF up to 1 KB</span>"#), "{html}");
        assert!(html.contains(r#"<p class="dropzone-status" role="status" aria-live="polite"></p>"#), "{html}");
        assert!(!html.contains("attachments"), "no list until files are chosen: {html}");
    }

    #[test]
    fn disabled_turns_the_input_off_and_marks_the_zone() {
        fn app() -> Element {
            rsx! { Dropzone { id: "off", disabled: true, multiple: false, label: "Upload a logo" } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="dropzone" data-dragging="false" data-disabled="true""#), "{html}");
        assert!(html.contains("disabled=true") && !html.contains("multiple=true"), "{html}");
        assert!(html.contains(">Upload a logo<") && html.contains(">Any file, one file<"), "{html}");
    }

    #[test]
    fn it_is_drawn_from_tokens_with_a_dashed_border_that_goes_solid_and_a_focus_ring_on_the_label() {
        css::assert_tokens_only("Dropzone", &OWN_LENGTHS);
        let s = css::section("Dropzone");
        assert!(s.contains("border: 2px dashed"), "{s}");
        assert!(s.contains(r#".dropzone[data-dragging="true"] .dropzone-area"#) && s.contains("border-style: solid"), "{s}");
        assert!(s.contains(".dropzone-input:focus-visible + .dropzone-area"), "{s}");
        assert!(s.contains("min-height: 44px"), "{s}");
    }

    /// The lengths the dropzone writes itself, each with its reason.
    const OWN_LENGTHS: [&str; 3] = [
        "2px",  // the dashed border, the focus ring and a rejected file's edge
        "1px",  // the visually hidden input's and empty status's box
        "44px", // the drop target is a touch target too
    ];
}
