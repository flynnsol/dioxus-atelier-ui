use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"aria-label="Release notes" tabindex="0""#;

pub const SNIPPET: &str = r#"ScrollArea { label: "Release notes", max_height: "12rem",   // a named region and a tab stop
    for n in (1..=12).rev() { p { "Version 1.{n}" } }               // arrow keys scroll it once focused
}
ScrollArea { label: "Tags", orientation: ScrollAreaOrientation::Horizontal,
    div { style: "display: flex; gap: var(--space-2); width: max-content;", /* badges */ }
}"#;

pub fn demo() -> Element {
    rsx! { ScrollAreaDemo {} }
}

/// A vertical and a horizontal scroll area.
#[component]
fn ScrollAreaDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Tab to it and the arrow keys scroll it." }
            div { style: "display: grid; gap: var(--space-4); max-width: 24rem;",
                ScrollArea { label: "Release notes", max_height: "12rem",
                    div { style: "padding: var(--space-4);",
                        for n in (1..=12).rev() {
                            p { key: "{n}", "Version 1.{n}" }
                        }
                    }
                }
                ScrollArea { label: "Tags", orientation: ScrollAreaOrientation::Horizontal,
                    div { style: "display: flex; gap: var(--space-2); width: max-content; padding: var(--space-3);",
                        for tag in ["Design", "Tokens", "Motion", "Access", "Dark mode", "Layout", "Forms", "Gallery"] {
                            Badge { key: "{tag}", "{tag}" }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_both_scroll_areas_that_match_their_example() {
        let html = render_at("/elements/scroll-area");
        assert!(html.contains(r#"class="scroll-area scroll-area--vertical" role="region" aria-label="Release notes" tabindex="0""#), "{html}");
        assert!(html.contains(r#"class="scroll-area scroll-area--horizontal" role="region" aria-label="Tags" tabindex="0""#), "{html}");
        for text in ["ScrollArea {", "max_height: \"12rem\"", "ScrollAreaOrientation::Horizontal"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
