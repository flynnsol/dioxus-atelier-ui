use super::{PREVIEW_SVG, focus_after_render};
use atelier_ui::prelude::*;
use atelier_ui::elements::format_size;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="attachments" role="list" aria-label="Files to send""#;

pub const SNIPPET: &str = r#"let mut files = use_signal(|| vec![("report.pdf", 1_258_291), ("photo.svg", 48_230)]);
let total: u64 = files().iter().map(|(_, size)| size).sum();
p { role: "status", "{files().len()} files, {format_size(total)}" }   // the count is yours to show
Attachments { label: "Files to send",   // a list named for a screen reader; each chip is a list item
    for (i, (name, size)) in files().into_iter().enumerate() {
        Attachment { key: "{name}", name, size, onremove: move |_| { files.write().remove(i); } }
    }
}   // the chips wrap onto new lines, and a long name is cut short with an ellipsis"#;

pub fn demo() -> Element {
    rsx! { AttachmentsDemo {} }
}

/// The files the attachments demo starts with: one long name, so the list shows a chip cut short.
const ATTACHMENTS_FILES: [(&str, u64); 6] = [
    ("report.pdf", 1_258_291),
    ("photo.svg", 48_230),
    ("site.zip", 73_400_320),
    ("notes.txt", 2_048),
    ("budget.xlsx", 5_242_880),
    ("draft-for-the-quarterly-review-meeting.docx", 102_400),
];

/// A list of removable file chips that wraps, with a count above it and a way to put the files back.
#[component]
fn AttachmentsDemo() -> Element {
    let mut files = use_signal(|| ATTACHMENTS_FILES.to_vec());
    // The chip to focus once the list has re-rendered: the one after a removed chip, or the first after a restore.
    let mut refocus = use_signal(|| None::<usize>);
    use_effect(move || {
        if let Some(i) = refocus() {
            focus_after_render("attachments-files", i, "attachments-restore");
            refocus.set(None);
        }
    });
    let total: u64 = files().iter().map(|(_, size)| size).sum();
    let count = match files().len() {
        0 => "Nothing attached".to_string(),
        1 => format!("1 file, {}", format_size(total)),
        n => format!("{n} files, {}", format_size(total)),
    };
    rsx! {
        div {
            p { class: "muted", "The chips wrap onto new lines and a long name is cut short. Remove one to see the list close up; the count is the page's own." }
            div { class: "element-row", style: "justify-content: space-between;",
                p { class: "field-hint", id: "attachments-count", role: "status", style: "margin: 0;", "{count}" }
                // Disabling it takes focus with it, so the first chip takes focus after a restore.
                Button { id: "attachments-restore", variant: ButtonVariant::Secondary, size: ButtonSize::Small, disabled: files().len() == ATTACHMENTS_FILES.len(),
                    onclick: move |_| { files.set(ATTACHMENTS_FILES.to_vec()); refocus.set(Some(0)); }, "Put them back"
                }
            }
            div { id: "attachments-files", style: "max-width: 40rem;",
                Attachments { label: "Files to send",
                    for (i, (name, size)) in files().into_iter().enumerate() {
                        Attachment {
                            key: "{name}",
                            name,
                            size,
                            preview: name.ends_with(".svg").then(|| PREVIEW_SVG.to_string()),
                            onremove: move |_| { files.write().remove(i); refocus.set(Some(i)); },
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_a_list_with_a_count_remove_buttons_and_wrapping() {
        let demo = demo_html("attachments");
        assert!(demo.contains(r#"<div class="attachments" role="list" aria-label="Files to send">"#), "{demo}");
        assert_eq!(demo.matches(r#"role="listitem""#).count(), 6, "{demo}");
        assert_eq!(demo.matches(r#"class="attachment-remove""#).count(), 6, "every chip can be removed: {demo}");
        assert!(demo.contains(r#"id="attachments-count" role="status""#) && demo.contains("6 files, 76.3 MB"), "{demo}");
        assert!(demo.contains("quarterly-review"), "a long name to show the chips wrap and truncate: {demo}");
        assert!(!demo.contains("Audio,"), "{demo}");
        for text in ["Attachments {", "Attachment {", "onremove", "files().len()"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
