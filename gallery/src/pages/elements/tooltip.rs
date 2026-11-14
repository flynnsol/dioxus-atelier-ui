use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="copy-tip-demo-tip""#;

pub const SNIPPET: &str = r#"Tooltip { content: "Copy the link to this page",   // shows after 300ms of hover or focus; Escape hides it
    Button { "Copy link" }                           // gets aria-describedby pointing at the tip
}
Tooltip { content: "Opens in a new tab", placement: TooltipPlacement::Bottom, delay_ms: 600,
    Button { href: "https://dioxuslabs.com", "Dioxus" }
}"#;

pub fn demo() -> Element {
    rsx! { TooltipDemo {} }
}

/// Two tooltips, one placed below.
#[component]
fn TooltipDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "It hides as soon as you leave. The trigger is described by it, so a screen reader reads both." }
            div { style: "display: flex; flex-wrap: wrap; gap: var(--space-4); padding-block: var(--space-8);",
                Tooltip { content: "Copy the link to this page", id: "copy-tip-demo",
                    Button { variant: ButtonVariant::Secondary, "Copy link" }
                }
                Tooltip { content: "Opens in a new tab", placement: TooltipPlacement::Bottom, delay_ms: 600,
                    Button { variant: ButtonVariant::Ghost, href: "https://dioxuslabs.com", "Dioxus" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_tooltips_that_match_their_example() {
        let html = render_at("/elements/tooltip");
        assert!(html.contains(r#"<span class="tooltip tooltip--top" id="copy-tip-demo" data-state="closed""#), "{html}");
        assert!(html.contains(r#"<span class="tooltip-bubble" role="tooltip" id="copy-tip-demo-tip">Copy the link to this page</span>"#), "{html}");
        assert!(html.contains(r#"class="tooltip tooltip--bottom""#), "{html}");
        for text in ["Tooltip {", "content: \"Copy the link to this page\"", "TooltipPlacement::Bottom", "delay_ms"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
