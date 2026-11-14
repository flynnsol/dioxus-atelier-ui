use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"aria-label="Pin""#;

pub const SNIPPET: &str = r#"let mut bold = use_signal(|| false);
Toggle { pressed: bold(), onchange: move |on| bold.set(on), "Bold" }   // aria-pressed follows `pressed`
Toggle { pressed: false, disabled: true, "Disabled" }

// Controlled: the page owns the state, so anything else can read or set it.
let mut pinned = use_signal(|| true);
Toggle { pressed: pinned(), label: "Pin", onchange: move |on| pinned.set(on), "📌" }   // label names an icon-only toggle
span { aria_live: "polite", if pinned() { "Pinned" } else { "Not pinned" } }
Button { onclick: move |_| pinned.set(false), "Unpin" }"#;

pub fn demo() -> Element {
    rsx! { ToggleDemo {} }
}

/// Single toggles: one up, one pressed, one disabled, then one whose state the page owns.
#[component]
fn ToggleDemo() -> Element {
    let mut bold = use_signal(|| false);
    let mut italic = use_signal(|| true);
    let mut pinned = use_signal(|| true);
    rsx! {
        div {
            p { class: "muted", "A native button with aria-pressed. Space or Enter presses it, and again lets it up." }
            div { class: "element-row",
                Toggle { pressed: bold(), onchange: move |on| bold.set(on), "Bold" }
                Toggle { pressed: italic(), onchange: move |on| italic.set(on), "Italic" }
                Toggle { pressed: false, disabled: true, "Disabled" }
            }
            h2 { class: "element-subtitle", "Controlled" }
            p { class: "muted", "The page owns the state, so other controls can read and set it." }
            div { class: "element-row",
                Toggle { pressed: pinned(), label: "Pin", onchange: move |on| pinned.set(on), "📌" }
                span { id: "pin-state", class: "muted", aria_live: "polite", if pinned() { "Pinned" } else { "Not pinned" } }
                Button { size: ButtonSize::Small, variant: ButtonVariant::Secondary, onclick: move |_| pinned.set(false), "Unpin" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_a_pressed_and_an_unpressed_toggle_and_a_controlled_one() {
        let demo = demo_html("toggle");
        assert!(demo.contains(r#"class="toggle" type="button" aria-pressed="false""#), "{demo}");
        assert!(demo.contains(r#"class="toggle" type="button" aria-pressed="true""#), "{demo}");
        assert!(demo.contains(r#"aria-pressed="true" aria-label="Pin""#), "{demo}");
        assert!(demo.contains(r#"id="pin-state""#) && demo.contains(">Unpin</button>"), "the controlled toggle has no outside reader or setter: {demo}");
        assert!(!demo.contains("toggle-group"), "{demo}");
        for text in ["Toggle {", "pressed: pinned()", "onchange: move |on| pinned.set(on)", "pinned.set(false)", "aria_live: \"polite\""] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
