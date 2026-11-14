use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = "chain-of-thought-icon--write";

pub const SNIPPET: &str = r#"ChainOfThought { duration_ms: 4_200.0, open: Some(true),
    ChainOfThoughtStep { "Thought about the request" }   // a dot by default
    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Search, detail: "4 results", "Searched the changelog" }
    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Read, detail: "CHANGELOG.md", "Read the latest release" }
    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Write, "Drafted the summary" }
    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Check, "Checked the version numbers" }
}"#;

pub fn demo() -> Element {
    rsx! { ChainOfThoughtStepDemo {} }
}

/// One step with each icon, two with a detail line, in an open chain.
#[component]
fn ChainOfThoughtStepDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Each step is an item of the list, with a decorative icon and an optional detail line." }
            div { style: "max-width: 40rem; margin-top: var(--space-4);",
                ChainOfThought { duration_ms: 4_200.0, open: Some(true),
                    ChainOfThoughtStep { "Thought about the request" }
                    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Search, detail: "4 results", "Searched the changelog" }
                    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Read, detail: "CHANGELOG.md", "Read the latest release" }
                    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Write, "Drafted the summary" }
                    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Check, "Checked the version numbers" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_every_icon_and_a_detail_line_like_its_example() {
        let html = render_at("/elements/chain-of-thought-step");
        for icon in ["dot", "search", "read", "write", "check"] {
            assert!(html.contains(&format!("chain-of-thought-icon--{icon}")), "{icon}: {html}");
        }
        assert!(html.contains(r#"<span class="chain-of-thought-detail">4 results</span>"#) && html.contains(">Thought for 4.2s<"), "{html}");
        for text in ["ChainOfThoughtStep {", "ChainOfThoughtIcon::Write", "detail:", "Drafted the summary"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
