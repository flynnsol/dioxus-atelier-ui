use super::{PREVIEW_SVG, focus_after_render};
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<span class="attachment-meta">Audio, 4.1 MB</span>"#;

pub const SNIPPET: &str = r#"Attachment { name: "brief.pdf", size: 1_258_291 }   // PDF icon, "Document, 1.2 MB"
Attachment { name: "photo.svg", size: 48_230, preview: "/photo.svg" }   // the src goes only in an img src
Attachment { name: "interview.mp3", size: 4_299_161 }   // the kind comes from the extension: Audio
Attachment { name: "readme", kind: AttachmentKind::Document }   // or set it: a DOC icon; with no size only the kind shows
Attachment { name: "brief.pdf", onremove: move |_| remove() }   // a 44px button named "Remove brief.pdf"
Attachment { name: "slides.pptx", status: AttachmentStatus::Loading(Some(42.0)) }   // aria-busy, "Loading, 42%" and a bar
Attachment { name: "recording.wav", status: AttachmentStatus::Loading(None) }   // a sweeping bar, still for reduced motion
Attachment { name: "dataset.csv", status: AttachmentStatus::Error("over 25 MB".into()), onretry: move |_| retry(),
    announce: true }   // "Failed: over 25 MB", also read out by a role="status" region when a loading chip fails"#;

pub fn demo() -> Element {
    rsx! { AttachmentDemo {} }
}

/// One chip of each kind, then a chip with its kind set, and one without a remove button.
#[component]
fn AttachmentDemo() -> Element {
    let mut removed = use_signal(|| false);
    // Focus follows the swap: to the button that brings the chip back, then to the chip's remove button again.
    let mut moved = use_signal(|| false);
    use_effect(move || {
        if moved() {
            focus_after_render("attachment-removable", 0, "attachment-restore");
            moved.set(false);
        }
    });
    let mut retried = use_signal(|| false);
    let mut refocus = use_signal(|| false);
    use_effect(move || {
        if refocus() {
            document::eval("requestAnimationFrame(() => document.querySelector('#attachment-states :is(.attachment-retry, .attachment-remove)')?.focus())");
            refocus.set(false);
        }
    });
    let mut swap = move |on: bool| {
        retried.set(on);
        refocus.set(true);
    };
    let kinds = [
        ("notes", 812u64),
        ("photo.svg", 48_230),
        ("brief.pdf", 1_258_291),
        ("interview.mp3", 4_299_161),
        ("clip.mp4", 73_400_320),
        ("site.zip", 3_145_728),
    ];
    rsx! {
        div {
            p { class: "muted", "The kind comes from the extension and is written in words beside the size; an image can show a preview instead of its icon." }
            div { style: "display: grid; gap: var(--space-2); justify-items: start; max-width: 100%;",
                for (name, size) in kinds {
                    Attachment { key: "{name}", name, size, preview: name.ends_with(".svg").then(|| PREVIEW_SVG.to_string()) }
                }
            }
            h2 { class: "element-subtitle", "Kind set and remove" }
            div { id: "attachment-removable", style: "display: grid; gap: var(--space-2); justify-items: start; max-width: 100%;",
                Attachment { name: "readme", kind: AttachmentKind::Document }
                if removed() {
                    Button { id: "attachment-restore", variant: ButtonVariant::Secondary, size: ButtonSize::Small,
                        onclick: move |_| { removed.set(false); moved.set(true); }, "Attach brief.pdf again"
                    }
                } else {
                    Attachment { name: "brief.pdf", size: 1_258_291, onremove: move |_| { removed.set(true); moved.set(true); } }
                }
            }
            h2 { class: "element-subtitle", "Loading and failed" }
            div { id: "attachment-states", style: "display: grid; gap: var(--space-2); justify-items: start; max-width: 100%;",
                Attachment { name: "slides.pptx", status: AttachmentStatus::Loading(Some(42.0)) }
                Attachment { name: "recording.wav", status: AttachmentStatus::Loading(None) }
                // One chip throughout, so its status region is there before it fails and the failure is read out.
                // Retry starts it loading again and its remove button cancels that; focus moves to the new button.
                Attachment { name: "dataset.csv", announce: true,
                    status: if retried() { AttachmentStatus::Loading(None) } else { AttachmentStatus::Error("over 25 MB".into()) },
                    onretry: move |_| swap(true),
                    onremove: retried().then(|| EventHandler::new(move |_| swap(false))),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_one_chip_of_each_kind_with_and_without_remove() {
        let demo = demo_html("attachment");
        for meta in ["File, 812 B", "Image, 47.1 KB", "Document, 1.2 MB", "Audio, 4.1 MB", "Video, 70 MB", "Archive, 3 MB"] {
            assert!(demo.contains(&format!(r#"<span class="attachment-meta">{meta}</span>"#)), "no {meta}: {demo}");
        }
        assert!(demo.contains(r#"<img class="attachment-preview""#), "{demo}");
        assert!(demo.contains(r#"aria-label="Remove brief.pdf""#), "{demo}");
        assert!(demo.contains(r#"<span class="attachment-meta">Document</span>"#), "a chip with its kind set and no size: {demo}");
        assert!(demo.contains(r#"aria-hidden="true">DOC</span><span class="attachment-text"><span class="attachment-name" title="readme">"#), "{demo}");
        assert!(!demo.contains(r#"class="attachments""#) && !demo.contains("listitem"), "lone chips, not a list: {demo}");
        assert!(demo.contains(r#"<div class="attachment attachment--loading">"#), "{demo}");
        assert!(demo.contains(r#"<span class="attachment-meta">Loading, 42%</span>"#), "{demo}");
        assert!(demo.contains(r#"<span class="attachment-meta" aria-hidden="true">Failed: over 25 MB</span>"#), "{demo}");
        assert!(demo.contains(r#"<span class="sr-only" role="status">Failed: over 25 MB</span>"#), "{demo}");
        assert!(demo.contains(r#"aria-label="Retry dataset.csv""#), "{demo}");
        for text in ["Attachment {", "AttachmentKind::Document", "preview:", "onremove", "size:", "AttachmentStatus::Loading(None)", "AttachmentStatus::Error", "onretry", "announce: true"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
