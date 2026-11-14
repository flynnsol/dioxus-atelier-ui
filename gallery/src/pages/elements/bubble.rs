use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<div class="bubble bubble--user">In the accent, for the person"#;

pub const SNIPPET: &str = r#"Bubble { role: MessageRole::User, "Can you summarise this thread?" }   // the accent, its end corner squared
Bubble { role: MessageRole::Assistant, "Three people agreed." }   // the surface with a border, its start corner squared
// A bubble has no alignment of its own; place it in your layout (Message does this for you).
div { style: "display: grid; gap: var(--space-2);",
    div { style: "justify-self: end; max-width: 80%;", Bubble { role: MessageRole::User, "Mine" } }
    div { style: "justify-self: start; max-width: 80%;", Bubble { role: MessageRole::Assistant, "The reply" } }
}
Bubble { role: MessageRole::Assistant, p { "It holds any content:" } ul { li { "lists" } li { "and paragraphs" } } }"#;

pub fn demo() -> Element {
    rsx! { BubbleDemo {} }
}

/// Both tones on their own, placed at each side by the page, and a bubble with richer content.
#[component]
fn BubbleDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Just the box, with no author, time or actions around it. It has no alignment of its own, so the page places it." }
            div { class: "element-row", style: "align-items: flex-start;",
                Bubble { role: MessageRole::User, "In the accent, for the person" }
                Bubble { role: MessageRole::Assistant, "On the surface, for the reply" }
            }
            h2 { class: "element-subtitle", "Placed at each side" }
            div { style: "display: grid; gap: var(--space-2); max-width: 40rem;",
                div { style: "justify-self: end; max-width: 80%;", Bubble { role: MessageRole::User, "Is the release still on for Friday?" } }
                div { style: "justify-self: start; max-width: 80%;", Bubble { role: MessageRole::Assistant, "Yes. The last two fixes landed this morning." } }
                div { style: "justify-self: end; max-width: 80%;", Bubble { role: MessageRole::User, "Great, thanks." } }
            }
            h2 { class: "element-subtitle", "Richer content" }
            div { style: "max-width: 40rem;",
                Bubble { role: MessageRole::Assistant,
                    p { "Two things are left before the release:" }
                    ul {
                        li { "write the release notes" }
                        li { "tag the version" }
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
    fn its_page_demonstrates_both_bubble_tones_and_placing_them() {
        let demo = demo_html("bubble");
        assert!(demo.contains(r#"<div class="bubble bubble--user">"#) && demo.contains(r#"<div class="bubble bubble--assistant">"#), "{demo}");
        assert!(demo.contains("justify-self: end") && demo.contains("justify-self: start"), "the bubbles are placed at each side: {demo}");
        assert!(demo.contains("<ul>"), "a bubble holds richer content too: {demo}");
        assert!(!demo.contains("<article") && !demo.contains("message-actions"), "{demo}");
        for text in ["Bubble {", "MessageRole::User", "MessageRole::Assistant", "justify-self"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
