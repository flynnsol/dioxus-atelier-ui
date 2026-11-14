use atelier_ui::prelude::*;
use atelier_ui::elements::Switch;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="suggestions" role="group" aria-label="Try asking""#;

pub const SNIPPET: &str = r#"let mut sent = use_signal(|| None);   // the last prompt sent
let mut busy = use_signal(|| false);
Switch { checked: busy(), label: "A reply is on its way", onchange: move |on| busy.set(on) }
Suggestions {
    label: "Try asking",   // names the group for a screen reader
    items: vec!["Summarise this thread".into(), "Draft a reply".into(), "List the open questions".into()],
    disabled: busy(),   // every chip at once
    onselect: move |prompt: String| sent.set(Some(prompt)),   // one click sends it
}   // the row wraps onto more lines on a phone
Suggestions {
    label: "More prompts",
    scroll: true,   // one line that scrolls sideways instead
    items: vec!["Plan a trip to Lisbon".into(), "Write a haiku about rain".into(), "Compare two laptops".into()],
    disabled: busy(),
    onselect: move |prompt: String| sent.set(Some(prompt)),
}
p { role: "status", if let Some(s) = sent() { "Sent: {s}" } else { "Pick a prompt." } }"#;

pub fn demo() -> Element {
    rsx! { SuggestionsDemo {} }
}

/// A wrapping and a scrolling row of prompts, the last one picked, and a switch that disables both rows.
#[component]
fn SuggestionsDemo() -> Element {
    let mut sent = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    rsx! {
        div {
            p { class: "muted", "Use them for ideas under an empty chat. The first row wraps onto more lines on a phone; the second keeps to one line and scrolls sideways." }
            Switch { checked: busy(), label: "A reply is on its way", onchange: move |on| busy.set(on) }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem; margin-top: var(--space-4);",
                Suggestions {
                    label: "Try asking",
                    items: vec!["Summarise this thread".into(), "Draft a reply".into(), "List the open questions".into()],
                    disabled: busy(),
                    onselect: move |s| sent.set(Some(s)),
                }
                Suggestions {
                    label: "More prompts",
                    scroll: true,
                    items: vec!["Plan a trip to Lisbon".into(), "Write a haiku about rain".into(), "Compare two laptops".into()],
                    disabled: busy(),
                    onselect: move |s| sent.set(Some(s)),
                }
                p { class: "field-hint", role: "status",
                    if let Some(s) = sent() { "Sent: {s}" } else { "Pick a prompt." }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_suggestions_that_match_their_example() {
        let html = demo_html("suggestions");
        assert!(html.contains(r#"<div class="suggestions" role="group" aria-label="Try asking">"#), "{html}");
        assert!(html.contains(r#"<div class="suggestions suggestions--scroll" role="group" aria-label="More prompts">"#), "{html}");
        assert!(html.contains(r#"<button class="suggestion" type="button">Draft a reply</button>"#), "{html}");
        assert!(html.contains(r#"role="switch""#) && html.contains("A reply is on its way"), "the switch that disables the rows: {html}");
        assert!(html.contains("Pick a prompt."), "{html}");
        for text in ["Suggestions {", "items:", "onselect", "scroll: true", "disabled: busy()", "Switch {", "Summarise this thread", "Plan a trip to Lisbon", "Pick a prompt."] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
