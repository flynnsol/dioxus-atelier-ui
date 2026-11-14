use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="share-popover""#;

pub const SNIPPET: &str = r#"let mut is_open = use_signal(|| false);
Popover { label: "Share this page", trigger: rsx! { "Share" },   // the label names the dialog
    p { "Anyone with the link can view this page." }
    Button { "Copy link" }   // focus moves to the first control when it opens
}   // Escape or a click outside closes it; Escape puts focus back on the trigger
Popover {
    label: "About tokens",
    placement: PopoverPlacement::Top,   // Top, Bottom (the default), Start or End; flips when there is no room
    open: Some(is_open()),              // held open or shut by the owner
    onopenchange: move |open: bool| is_open.set(open),
    trigger: rsx! { "What is a token?" },
    "A named value that every component reads from the theme."
}"#;

pub fn demo() -> Element {
    rsx! { PopoverDemo {} }
}

/// Two popovers, one placed above.
#[component]
fn PopoverDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Focus moves in when it opens, and Escape puts it back on the button. It flips to the other side when there is no room." }
            div { style: "display: flex; flex-wrap: wrap; gap: var(--space-4); padding-block: var(--space-8);",
                Popover { id: "share-popover", label: "Share this page", trigger: rsx! { "Share" },
                    div { style: "display: grid; gap: var(--space-2);",
                        p { style: "margin: 0;", "Anyone with the link can view this page." }
                        Button { variant: ButtonVariant::Secondary, "Copy link" }
                    }
                }
                Popover { id: "help-popover", label: "About tokens", placement: PopoverPlacement::Top, trigger: rsx! { "What is a token?" },
                    p { style: "margin: 0;", "A named value, such as a colour or a space, that every component reads from the theme." }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_popovers_that_match_their_example() {
        let html = render_at("/elements/popover");
        assert!(html.contains(r#"<div class="popover popover--bottom" id="share-popover" data-state="closed">"#), "{html}");
        assert!(html.contains(r#"aria-haspopup="dialog" aria-expanded="false" aria-controls="share-popover-panel""#), "{html}");
        assert!(html.contains(r#"role="dialog" aria-label="Share this page""#), "{html}");
        assert!(html.contains(r#"class="popover popover--top" id="help-popover""#), "{html}");
        for text in ["Popover {", "label:", "trigger: rsx!", "PopoverPlacement::Top", "onopenchange"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
