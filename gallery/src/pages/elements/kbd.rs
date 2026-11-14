use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<kbd class="kbd""#;

pub const SNIPPET: &str = r#"Kbd { "Esc" }
Kbd { label: "Command", "⌘" }   // shows the symbol, reads out the name

// A combination is keys with a plus between them.
Kbd { "Ctrl" } " + " Kbd { "Shift" } " + " Kbd { "P" }

// In running text.
p { "Press " Kbd { "Ctrl" } " + " Kbd { "K" } " to search." }"#;

pub fn demo() -> Element {
    rsx! { KbdDemo {} }
}

/// Single key caps, combinations, and keys inside running text.
#[component]
fn KbdDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "A symbol can carry a label, which screen readers read in its place." }
            h2 { class: "element-subtitle", "Single keys" }
            div { class: "element-row",
                Kbd { "Esc" }
                Kbd { "Enter" }
                Kbd { "Shift" }
                Kbd { label: "Command", "⌘" }
                Kbd { label: "Up arrow", "↑" }
            }
            h2 { class: "element-subtitle", "Combinations" }
            div { class: "element-row",
                span { Kbd { "Ctrl" } " + " Kbd { "Shift" } " + " Kbd { "P" } }
                span { Kbd { label: "Command", "⌘" } " + " Kbd { "K" } }
            }
            h2 { class: "element-subtitle", "In a sentence" }
            p { "Press " Kbd { "Ctrl" } " + " Kbd { "K" } " to search, or " Kbd { label: "Command", "⌘" } " + " Kbd { "K" } " on a Mac." }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_single_keys_combinations_and_keys_in_a_sentence() {
        let demo = demo_html("kbd");
        for key in ["Esc", "Enter", "Shift"] {
            assert!(demo.contains(&format!(r#"<kbd class="kbd">{key}</kbd>"#)), "no {key} key: {demo}");
        }
        assert!(demo.contains(r#"<span class="sr-only">Command</span>"#), "{demo}");
        for heading in ["Single keys", "Combinations", "In a sentence"] {
            assert!(demo.contains(&format!(r#"<h2 class="element-subtitle">{heading}</h2>"#)), "no {heading}: {demo}");
        }
        assert!(demo.contains("to search"), "{demo}");
        for text in ["Kbd { \"Esc\" }", "Kbd { label: \"Command\", \"⌘\" }", "to search"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
