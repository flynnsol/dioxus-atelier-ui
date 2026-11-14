use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="toggle-group""#;

pub const SNIPPET: &str = r#"// Tab reaches the group once; the arrow keys move between its toggles.
let mut align = use_signal(|| vec!["left".to_string()]);
ToggleGroup {   // presses one, or none
    label: "Alignment",
    options: vec![SelectOption::new("left", "Left"), SelectOption::new("center", "Center"), SelectOption::new("right", "Right")],
    value: align(),
    onchange: move |v| align.set(v),
}

let mut styles = use_signal(|| vec!["bold".to_string()]);
ToggleGroup {   // presses any number
    label: "Text style",
    multiple: true,
    options: vec![SelectOption::new("bold", "Bold"), SelectOption::new("italic", "Italic"), SelectOption::new("underline", "Underline")],
    value: styles(),
    onchange: move |v| styles.set(v),
}"#;

pub fn demo() -> Element {
    rsx! { ToggleGroupDemo {} }
}

/// What a toggle group has pressed, for the line under it.
fn pressed_list(values: &[String]) -> String {
    if values.is_empty() { "nothing".into() } else { values.join(", ") }
}

/// A group that presses one at a time and a group that presses any number.
#[component]
fn ToggleGroupDemo() -> Element {
    let mut align = use_signal(|| vec!["left".to_string()]);
    let mut styles = use_signal(|| vec!["bold".to_string()]);
    rsx! {
        div {
            p { class: "muted", "Tab reaches the group once; the arrow keys move between its toggles, and Space or Enter presses one." }
            h2 { class: "element-subtitle", "One at a time" }
            div { class: "element-row",
                ToggleGroup {
                    label: "Alignment",
                    options: vec![SelectOption::new("left", "Left"), SelectOption::new("center", "Center"), SelectOption::new("right", "Right")],
                    value: align(),
                    onchange: move |v| align.set(v),
                }
                span { class: "muted", "Pressed: {pressed_list(&align())}" }
            }
            h2 { class: "element-subtitle", "Several at once" }
            div { class: "element-row",
                ToggleGroup {
                    label: "Text style",
                    multiple: true,
                    options: vec![SelectOption::new("bold", "Bold"), SelectOption::new("italic", "Italic"), SelectOption::new("underline", "Underline")],
                    value: styles(),
                    onchange: move |v| styles.set(v),
                }
                span { class: "muted", "Pressed: {pressed_list(&styles())}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_single_and_multiple_selection_groups() {
        let demo = demo_html("toggle-group");
        assert!(demo.contains(r#"role="group" aria-label="Alignment""#), "{demo}");
        assert!(demo.contains(r#"role="group" aria-label="Text style""#), "{demo}");
        assert!(demo.contains("arrow keys"), "the demo does not mention the arrow keys: {demo}");
        assert!(!demo.contains(r#"aria-label="Pin""#), "{demo}");
        for text in ["ToggleGroup {", "multiple: true", "value: align()"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
