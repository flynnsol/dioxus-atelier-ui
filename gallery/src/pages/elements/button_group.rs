use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"role="group" aria-label="Text alignment""#;

pub const SNIPPET: &str = r#"ButtonGroup { label: "Text alignment", attached: true,   // role="group", named by the label
    Button { "Left" }
    Button { "Centre" }
    Button { "Right" }
}
ButtonGroup { label: "Zoom", orientation: ButtonGroupOrientation::Vertical,
    Button { size: ButtonSize::Small, "Zoom in" }
    Button { size: ButtonSize::Small, "Zoom out" }
}"#;

pub fn demo() -> Element {
    rsx! { ButtonGroupDemo {} }
}

/// An attached and a vertical button group.
#[component]
fn ButtonGroupDemo() -> Element {
    let mut attached = use_signal(|| true);
    rsx! {
        div {
            p { class: "muted", "Attached buttons share their borders; each stays a 44px target and its own tab stop." }
            div { class: "element-row",
                Toggle { id: "button-group-attach", pressed: attached(), onchange: move |on| attached.set(on), "Attached" }
            }
            div { class: "element-row",
                ButtonGroup { label: "Text alignment", attached: attached(),
                    Button { "Left" }
                    Button { "Centre" }
                    Button { "Right" }
                }
                ButtonGroup { label: "Zoom", orientation: ButtonGroupOrientation::Vertical,
                    Button { size: ButtonSize::Small, "Zoom in" }
                    Button { size: ButtonSize::Small, "Zoom out" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_button_groups_that_match_their_example() {
        let html = render_at("/elements/button-group");
        assert!(html.contains(r#"class="button-group button-group--horizontal button-group--attached" role="group" aria-label="Text alignment""#), "{html}");
        assert!(html.contains(r#"class="button-group button-group--vertical" role="group" aria-label="Zoom""#), "{html}");
        assert!(html.contains(r#"aria-pressed="true" id="button-group-attach">Attached</button>"#), "a toggle for attached: {html}");
        for text in ["label: \"Text alignment\"", "attached: true", "ButtonGroupOrientation::Vertical"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
