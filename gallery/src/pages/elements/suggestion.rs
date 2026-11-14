use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#">Waiting for a reply</button>"#;

pub const SNIPPET: &str = r#"let mut sent = use_signal(|| 0);
// A native button: Enter and Space press it, and onselect gets its text.
Suggestion { text: "Explain this error", onselect: move |_: String| sent += 1 }
Suggestion { text: "Waiting for a reply", disabled: true }
p { role: "status", "Sent {sent} times" }"#;

pub fn demo() -> Element {
    rsx! { SuggestionDemo {} }
}

/// One chip on its own, as a follow-up under an answer: ready, and disabled while a reply is on its way.
#[component]
fn SuggestionDemo() -> Element {
    let mut sent = use_signal(|| 0u32);
    rsx! {
        div {
            p { class: "muted", "A native button: Tab reaches it, and Enter or Space sends its text." }
            div { class: "element-row",
                Suggestion { text: "Explain this error", onselect: move |_: String| sent += 1 }
                Suggestion { text: "Waiting for a reply", disabled: true }
            }
            p { class: "field-hint", role: "status", style: "margin-top: var(--space-4);", "Sent {sent} times" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn the_suggestion_page_shows_one_chip_ready_and_one_disabled() {
        let html = demo_html("suggestion");
        assert!(html.contains(r#"<button class="suggestion" type="button">Explain this error</button>"#), "{html}");
        assert!(html.contains(r#"disabled="true">Waiting for a reply</button>"#), "{html}");
        assert!(!html.contains(r#"class="suggestions"#), "a chip on its own, not in a row: {html}");
        assert!(html.contains("Sent 0 times"), "{html}");
        for text in ["Suggestion {", "text: \"Explain this error\"", "disabled: true", "onselect", "Sent {sent} times"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
