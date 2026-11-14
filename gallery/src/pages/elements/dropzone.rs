use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="dropzone-demo""#;

pub const SNIPPET: &str = r#"let mut files = use_signal(Vec::<DroppedFile>::new);
Dropzone {
    label: "Drop PDFs or images here, or choose them",
    accept: ".pdf,image/*",           // as for <input type=file accept>
    max_size: 5 * 1024 * 1024u64,     // bytes: bigger files are listed as "file too large"
    multiple: true,
    onfiles: move |list: Vec<DroppedFile>| files.set(list),   // names, sizes and types: no upload
}
// The label is the drop target and opens the picker on a click, a tap, Enter or Space;
// one polite status line says "2 files added, 1 rejected"."#;

pub fn demo() -> Element {
    rsx! { DropzoneDemo {} }
}

/// A dropzone for PDFs and images up to 5 MB, with the list it reports shown under it, and a disabled one.
#[component]
fn DropzoneDemo() -> Element {
    let mut files = use_signal(Vec::<DroppedFile>::new);
    let total = atelier_ui::elements::format_size(files().iter().map(|f| f.size).sum());
    let count = files().len();
    rsx! {
        div { style: "display: grid; gap: var(--space-6); max-width: 40rem;",
            Dropzone {
                id: "dropzone-demo",
                label: "Drop PDFs or images here, or choose them",
                accept: ".pdf,image/*",
                max_size: 5 * 1024 * 1024u64,
                onfiles: move |list: Vec<DroppedFile>| files.set(list),
            }
            p { id: "dropzone-demo-total", class: "muted", style: "margin: 0;",
                if count == 0 { "Nothing chosen yet." } else { "The app holds {count} file(s), {total} in all." }
            }
            Dropzone { id: "dropzone-off", label: "Uploads are closed", disabled: true, multiple: false }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_a_dropzone_and_a_disabled_one_like_its_example() {
        let html = render_at("/elements/dropzone");
        assert!(html.contains(r#"<input id="dropzone-demo-input" class="dropzone-input" type="file" accept=".pdf,image/*" multiple=true"#), "{html}");
        assert!(html.contains(r#"<label for="dropzone-demo-input" class="dropzone-area">"#), "{html}");
        assert!(html.contains(">PDF, any image up to 5 MB<"), "{html}");
        assert!(html.contains(r#"id="dropzone-off" class="dropzone" data-dragging="false" data-disabled="true""#), "{html}");
        for text in ["Dropzone {", "accept:", "max_size:", "multiple:", "onfiles:", "DroppedFile"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
