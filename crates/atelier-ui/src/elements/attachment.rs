use dioxus::prelude::*;

/// What kind of file an [`Attachment`] is. Shown in words beside the size, never by the icon alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentKind {
    #[default]
    File,
    Image,
    Document,
    Audio,
    Video,
    Archive,
}

impl AttachmentKind {
    /// Guesses the kind from the file name extension; unknown or missing extensions are a plain file.
    pub fn from_name(name: &str) -> Self {
        match extension(name).to_ascii_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "avif" | "svg" | "heic" | "bmp" => Self::Image,
            "pdf" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "xls" | "xlsx" | "csv" | "ppt" | "pptx" => Self::Document,
            "mp3" | "wav" | "ogg" | "flac" | "m4a" | "aac" => Self::Audio,
            "mp4" | "mov" | "webm" | "mkv" | "avi" => Self::Video,
            "zip" | "gz" | "tgz" | "tar" | "7z" | "rar" | "bz2" | "xz" => Self::Archive,
            _ => Self::File,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::File => "File",
            Self::Image => "Image",
            Self::Document => "Document",
            Self::Audio => "Audio",
            Self::Video => "Video",
            Self::Archive => "Archive",
        }
    }

    /// The short text for the icon, at most four letters so it fits its box: FILE, IMG, DOC, AUD, VID, ZIP.
    pub fn abbreviation(self) -> &'static str {
        match self {
            Self::File => "FILE",
            Self::Image => "IMG",
            Self::Document => "DOC",
            Self::Audio => "AUD",
            Self::Video => "VID",
            Self::Archive => "ZIP",
        }
    }
}

/// The icon text: the extension in capitals, cut to four characters, or the kind's abbreviation without one.
fn icon_text(name: &str, kind: AttachmentKind) -> String {
    match extension(name) {
        "" => kind.abbreviation().to_string(),
        ext => ext.chars().take(4).collect::<String>().to_uppercase(),
    }
}

/// The text after the last dot, or "" when there is none (a leading dot alone, as in ".env", does not count).
fn extension(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => ext,
        _ => "",
    }
}

/// A byte count for people: "512 B", "1.2 KB", "3 MB". Steps of 1024, one decimal, no trailing ".0".
pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 7] = ["B", "KB", "MB", "GB", "TB", "PB", "EB"];
    let (mut value, mut unit) = (bytes as f64, 0);
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let mut rounded = (value * 10.0).round() / 10.0;
    if rounded >= 1024.0 && unit < UNITS.len() - 1 {
        rounded /= 1024.0;
        unit += 1;
    }
    if rounded.fract() == 0.0 { format!("{rounded:.0} {}", UNITS[unit]) } else { format!("{rounded:.1} {}", UNITS[unit]) }
}

/// Where an [`Attachment`] is: ready, still loading, or failed.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum AttachmentStatus {
    #[default]
    Ready,
    /// Still uploading or reading: `Some(percent)` (0 to 100) fills a bar; `None` (or NaN) sweeps one.
    Loading(Option<f64>),
    /// It failed; the text says why, in place of the kind and size.
    Error(String),
}

/// The line under the name: the kind and size, "Loading, 42%" (or "Loading…"), or "Failed: why".
fn meta_text(kind: AttachmentKind, size: Option<u64>, status: &AttachmentStatus) -> String {
    match status {
        AttachmentStatus::Ready => match size {
            Some(bytes) => format!("{}, {}", kind.label(), format_size(bytes)),
            None => kind.label().to_string(),
        },
        AttachmentStatus::Loading(Some(p)) if p.is_finite() => format!("Loading, {:.0}%", p.clamp(0.0, 100.0)),
        AttachmentStatus::Loading(_) => "Loading…".to_string(),
        AttachmentStatus::Error(why) if why.is_empty() => "Failed".to_string(),
        AttachmentStatus::Error(why) => format!("Failed: {why}"),
    }
}

/// The chip's classes: an image chip keeps `attachment--image` whatever its state, and a loading or failed one
/// adds its own modifier.
fn chip_class(kind: AttachmentKind, status: &AttachmentStatus) -> String {
    let mut class = String::from("attachment");
    if kind == AttachmentKind::Image {
        class.push_str(" attachment--image");
    }
    match status {
        AttachmentStatus::Loading(_) => class.push_str(" attachment--loading"),
        AttachmentStatus::Error(_) => class.push_str(" attachment--error"),
        AttachmentStatus::Ready => {}
    }
    class
}

/// Marks the chips inside [`Attachments`] as list items.
#[derive(Clone, Copy)]
struct InAttachments;

/// One attached file as a chip: a type icon (or an image `preview`), the name, the kind and the
/// formatted `size`. Pass `onremove` for a remove button: a native `<button>`, so Enter and Space press
/// it, named "Remove {name}" and at least 44px square. Inside [`Attachments`] it is a list item.
///
/// `status` shows the file still loading ("Loading, 42%" and a [`Progress`] bar, indeterminate without a
/// percent; the bar is hidden from screen readers, since the words say it) or failed ("Failed: why" in the
/// danger colour); a failed chip with `onretry` gets a 44px button named "Retry {name}" before the remove
/// button. With `announce`, the chip carries a polite `role="status"` region that says "Failed: why" when the
/// chip fails, so a change from loading to failed is read out; keep the same chip mounted across the change.
///
/// [`Progress`]: crate::elements::Progress
#[component]
pub fn Attachment(
    #[props(into)] name: String,
    size: Option<u64>,
    kind: Option<AttachmentKind>,
    #[props(into)] preview: Option<String>,
    #[props(default)] status: AttachmentStatus,
    #[props(default)] announce: bool,
    onretry: Option<EventHandler<()>>,
    onremove: Option<EventHandler<()>>,
) -> Element {
    let kind = kind.unwrap_or_else(|| AttachmentKind::from_name(&name));
    let class = chip_class(kind, &status);
    let role = try_use_context::<InAttachments>().map(|_| "listitem");
    let icon = icon_text(&name, kind);
    let meta = meta_text(kind, size, &status);
    let (loading, failed) = match &status {
        AttachmentStatus::Loading(p) => (Some(p.filter(|p| p.is_finite())), false),
        AttachmentStatus::Error(_) => (None, true),
        AttachmentStatus::Ready => (None, false),
    };
    // When the status region says it, the visible line is not read a second time.
    let said = (announce && failed).then_some("true");
    rsx! {
        div { class, role,
            if let Some(src) = preview {
                img { class: "attachment-preview", src, alt: "", loading: "lazy" }
            } else {
                span { class: "attachment-icon", aria_hidden: "true", "{icon}" }
            }
            span { class: "attachment-text",
                span { class: "attachment-name", title: "{name}", "{name}" }
                span { class: "attachment-meta", aria_hidden: said, "{meta}" }
                if let Some(value) = loading {
                    span { class: "attachment-progress", aria_hidden: "true",
                        crate::elements::Progress { value, label: "Loading {name}" }
                    }
                }
                if announce {
                    span { class: "sr-only", role: "status", if failed { "{meta}" } }
                }
            }
            if let (true, Some(onretry)) = (failed, onretry) {
                button { class: "attachment-retry", r#type: "button", aria_label: "Retry {name}", onclick: move |_| onretry.call(()),
                    span { aria_hidden: "true", "↻" }
                }
            }
            if let Some(onremove) = onremove {
                button {
                    class: "attachment-remove",
                    r#type: "button",
                    aria_label: "Remove {name}",
                    onclick: move |_| onremove.call(()),
                    span { aria_hidden: "true", "×" }
                }
            }
        }
    }
}

/// A named list of [`Attachment`] chips that wraps onto new lines.
#[component]
pub fn Attachments(#[props(default = "Attachments".to_string(), into)] label: String, children: Element) -> Element {
    use_context_provider(|| InAttachments);
    rsx! {
        div { class: "attachments", role: "list", aria_label: "{label}", {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn sizes_read_in_bytes_kilobytes_megabytes_and_gigabytes() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(1023), "1023 B");
        assert_eq!(format_size(1024), "1 KB");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(1_258_291), "1.2 MB");
        assert_eq!(format_size(1024 * 1024 - 1), "1 MB");
        assert_eq!(format_size(3 * 1024 * 1024 * 1024), "3 GB");
        assert_eq!(format_size(u64::MAX), "16 EB");
    }

    #[test]
    fn the_kind_comes_from_the_extension_in_any_case() {
        assert_eq!(AttachmentKind::from_name("photo.JPG"), AttachmentKind::Image);
        assert_eq!(AttachmentKind::from_name("brief.pdf"), AttachmentKind::Document);
        assert_eq!(AttachmentKind::from_name("song.mp3"), AttachmentKind::Audio);
        assert_eq!(AttachmentKind::from_name("clip.mp4"), AttachmentKind::Video);
        assert_eq!(AttachmentKind::from_name("site.tar.gz"), AttachmentKind::Archive);
        assert_eq!(AttachmentKind::from_name("Makefile"), AttachmentKind::File);
        assert_eq!(AttachmentKind::from_name(".env"), AttachmentKind::File);
        assert_eq!(AttachmentKind::Document.label(), "Document");
    }

    #[test]
    fn a_file_chip_shows_an_icon_its_name_kind_and_size_and_a_named_remove_button() {
        fn app() -> Element {
            rsx! { Attachment { name: "brief.pdf", size: 1_258_291, onremove: |_| {} } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="attachment">"#), "{html}");
        assert!(html.contains(r#"<span class="attachment-icon" aria-hidden="true">PDF</span>"#), "{html}");
        assert!(html.contains(r#"<span class="attachment-name" title="brief.pdf">brief.pdf</span>"#), "{html}");
        assert!(html.contains(r#"<span class="attachment-meta">Document, 1.2 MB</span>"#), "{html}");
        assert!(html.contains(r#"<button class="attachment-remove" type="button" aria-label="Remove brief.pdf">"#), "{html}");
        assert!(!html.contains("role="), "a lone chip is not a list item: {html}");
    }

    #[test]
    fn an_image_chip_puts_its_preview_only_in_an_img_src_and_no_button_without_onremove() {
        fn app() -> Element {
            rsx! { Attachment { name: "cat.png", kind: AttachmentKind::Image, preview: "/cat.png?a=1&b=\"x\"" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="attachment attachment--image">"#), "{html}");
        assert!(html.contains(r#"<img class="attachment-preview" src="/cat.png?a=1&#38;b=&#34;x&#34;" alt="""#), "{html}");
        assert_eq!(html.matches("cat.png?").count(), 1, "{html}");
        assert!(!html.contains("style=") && !html.contains("<button"), "{html}");
        assert!(html.contains(r#"<span class="attachment-meta">Image</span>"#), "{html}");
    }

    #[test]
    fn the_icon_text_is_at_most_four_characters_for_every_kind_and_any_name() {
        use AttachmentKind::*;
        for kind in [File, Image, Document, Audio, Video, Archive] {
            for name in ["readme", ".env", "a.b", "brief.pdf", "budget.xlsx", "app.webmanifest", "ü.ñññññ"] {
                let icon = icon_text(name, kind);
                assert!(!icon.is_empty() && icon.chars().count() <= 4, "{name:?} as {kind:?} shows {icon:?}");
            }
            assert!(kind.abbreviation().chars().count() <= 4, "{kind:?}");
        }
        assert_eq!(icon_text("readme", Document), "DOC");
        assert_eq!(icon_text("Makefile", File), "FILE");
        assert_eq!(icon_text("brief.pdf", Document), "PDF");
        assert_eq!(icon_text("budget.xlsx", Document), "XLSX");
        assert_eq!(icon_text("app.webmanifest", File), "WEBM");
    }

    #[test]
    fn a_chip_without_an_extension_shows_a_short_aria_hidden_icon_and_names_its_kind_in_words() {
        fn app() -> Element {
            rsx! { Attachment { name: "readme", kind: AttachmentKind::Document } }
        }
        let html = render(app);
        assert!(html.contains(r#"<span class="attachment-icon" aria-hidden="true">DOC</span>"#), "{html}");
        assert!(!html.contains("DOCUMENT"), "{html}");
        // What a screen reader reads: everything but the aria-hidden icon, the name then the kind.
        let read = html.replace(r#"<span class="attachment-icon" aria-hidden="true">DOC</span>"#, "");
        let (name, kind) = (read.find(">readme</span>").expect("the name"), read.find(">Document</span>").expect("the kind"));
        assert!(name < kind, "{html}");
    }

    #[test]
    fn attachments_are_a_named_list_of_list_items() {
        fn app() -> Element {
            rsx! {
                Attachments { label: "Files to send",
                    Attachment { name: "a.txt" }
                    Attachment { name: "b.zip", size: 10 }
                }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="attachments" role="list" aria-label="Files to send">"#), "{html}");
        assert_eq!(html.matches(r#"<div class="attachment" role="listitem">"#).count(), 2, "{html}");
    }

    #[test]
    fn the_meta_line_says_loading_with_a_percent_or_why_it_failed() {
        use AttachmentStatus::*;
        let doc = AttachmentKind::Document;
        assert_eq!(meta_text(doc, Some(1024), &Ready), "Document, 1 KB");
        assert_eq!(meta_text(doc, Some(1024), &Loading(Some(41.6))), "Loading, 42%");
        assert_eq!(meta_text(doc, None, &Loading(Some(250.0))), "Loading, 100%");
        assert_eq!(meta_text(doc, None, &Loading(Some(f64::NAN))), "Loading…");
        assert_eq!(meta_text(doc, None, &Loading(None)), "Loading…");
        assert_eq!(meta_text(doc, Some(1024), &Error("Too large".into())), "Failed: Too large");
        assert_eq!(meta_text(doc, None, &Error(String::new())), "Failed");
    }

    #[test]
    fn a_loading_chip_says_so_once_in_words_with_its_bar_hidden_from_screen_readers() {
        fn app() -> Element {
            rsx! {
                Attachment { name: "brief.pdf", status: AttachmentStatus::Loading(Some(40.0)) }
                Attachment { name: "notes.md", status: AttachmentStatus::Loading(None) }
            }
        }
        let html = render(app);
        // Not aria-busy: outside a live region it only hides the chip's content from some screen readers.
        assert!(html.starts_with(r#"<div class="attachment attachment--loading">"#) && !html.contains("aria-busy"), "{html}");
        assert!(html.contains(r#"<span class="attachment-meta">Loading, 40%</span>"#), "{html}");
        assert!(html.contains(r#"<span class="attachment-progress" aria-hidden="true"><div class="progress" role="progressbar" aria-label="Loading brief.pdf" aria-valuemin="0" aria-valuemax="100" aria-valuenow="40""#), "{html}");
        assert!(html.contains(r#"<span class="attachment-progress" aria-hidden="true"><div class="progress progress--indeterminate""#), "{html}");
        assert!(!html.contains(r#"role="status""#), "nothing is announced unless asked: {html}");
    }

    #[test]
    fn an_image_chip_keeps_its_class_while_loading_or_failed() {
        use AttachmentStatus::*;
        let image = AttachmentKind::Image;
        assert_eq!(chip_class(image, &Ready), "attachment attachment--image");
        assert_eq!(chip_class(image, &Loading(None)), "attachment attachment--image attachment--loading");
        assert_eq!(chip_class(image, &Error("x".into())), "attachment attachment--image attachment--error");
        assert_eq!(chip_class(AttachmentKind::File, &Error("x".into())), "attachment attachment--error");
        assert_eq!(chip_class(AttachmentKind::File, &Ready), "attachment");
    }

    #[test]
    fn with_announce_a_status_region_says_the_failure_once() {
        fn app() -> Element {
            rsx! {
                Attachment { name: "a.csv", status: AttachmentStatus::Loading(None), announce: true }
                Attachment { name: "b.csv", status: AttachmentStatus::Error("over 25 MB".into()), announce: true }
            }
        }
        let html = render(app);
        // Loading, the region is there but empty, so the failure that fills it later is read out.
        assert!(html.contains(r#"<span class="attachment-meta">Loading…</span>"#), "{html}");
        assert!(html.contains(r#"<span class="sr-only" role="status"></span>"#), "{html}");
        // Failed, the region says it and the visible line is not read a second time.
        assert!(html.contains(r#"<span class="attachment-meta" aria-hidden="true">Failed: over 25 MB</span>"#), "{html}");
        assert!(html.contains(r#"<span class="sr-only" role="status">Failed: over 25 MB</span>"#), "{html}");
    }

    #[test]
    fn a_failed_chip_says_why_and_offers_a_named_retry_button() {
        fn app() -> Element {
            rsx! { Attachment { name: "brief.pdf", status: AttachmentStatus::Error("Too large".into()), onretry: |_| {}, onremove: |_| {} } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="attachment attachment--error">"#), "{html}");
        assert!(html.contains(r#"<span class="attachment-meta">Failed: Too large</span>"#), "{html}");
        let retry = html.find(r#"<button class="attachment-retry" type="button" aria-label="Retry brief.pdf">"#).expect(&html);
        assert!(retry < html.find("attachment-remove").unwrap(), "retry comes before remove: {html}");
        fn ready() -> Element {
            rsx! { Attachment { name: "a.txt", onretry: |_| {} } }
        }
        assert!(!render(ready).contains("attachment-retry"), "only a failed chip can be retried");
    }

    #[test]
    fn a_failed_chip_is_marked_in_the_danger_colour_and_retry_is_a_44px_target() {
        let at = COMPONENTS_SRC.find("\n.attachment--error {").expect(".attachment--error rule");
        let error = &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()];
        assert!(error.contains("border-color: var(--color-danger)") && !error.contains('#'), "{error}");
        assert!(COMPONENTS_SRC.contains(".attachment--error .attachment-meta { color: var(--color-danger); }"));
        assert!(COMPONENTS_SRC.contains(".attachment-remove, .attachment-retry {"), "retry shares the 44px button rule");
    }

    #[test]
    fn chips_are_drawn_from_tokens_with_a_44px_remove_button_that_holds_still_for_reduced_motion() {
        let at = COMPONENTS_SRC.find("\n.attachment {").expect(".attachment rule");
        let chip = &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()];
        assert!(chip.contains("var(--color-border)") && chip.contains("var(--color-surface)") && !chip.contains('#'), "{chip}");
        let at = COMPONENTS_SRC.find("\n.attachment-remove, .attachment-retry {").expect(".attachment-remove rule");
        let remove = &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()];
        assert!(remove.contains("min-width: 44px") && remove.contains("min-height: 44px"), "{remove}");
        assert!(COMPONENTS_SRC.contains(".attachments {") && COMPONENTS_SRC.contains(".attachment-preview {"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .any(|b| b.contains(".attachment-remove, .attachment-retry { transition: none; }"));
        assert!(reduced, "a reduced-motion rule for the remove button");
    }
}
