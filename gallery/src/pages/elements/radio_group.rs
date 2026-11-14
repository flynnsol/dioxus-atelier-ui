use atelier_ui::prelude::*;
use atelier_ui::elements::RadioGroup;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"role="radiogroup""#;

pub const SNIPPET: &str = r#"let mut size = use_signal(|| "m".to_string());
let mut turns = use_signal(|| 0usize);
let mut options = vec![SelectOption::new("s", "Small"), SelectOption::new("m", "Medium"), SelectOption::new("l", "Large")];
options.rotate_left(turns() % 3);   // reordering is fine: radios are keyed by value
RadioGroup {
    label: "Size",   // names the group
    id: "size",
    options,
    value: size(),
    onchange: move |v| size.set(v),   // the arrow keys move and check, Home/End jump
}
Button { onclick: move |_| turns += 1, "Move the first size to the end" }"#;

pub fn demo() -> Element {
    rsx! { RadioGroupDemo {} }
}

#[component]
fn RadioGroupDemo() -> Element {
    let mut size = use_signal(|| "m".to_string());
    let mut turns = use_signal(|| 0usize);
    let mut options = vec![SelectOption::new("s", "Small"), SelectOption::new("m", "Medium"), SelectOption::new("l", "Large")];
    options.rotate_left(turns() % 3);
    rsx! {
        div { style: "display: grid; gap: var(--space-4); justify-items: start;",
            p { class: "muted", "Tab reaches the checked radio; the arrow keys move and check, and Home/End jump. The arrows follow the options when they change order." }
            RadioGroup {
                label: "Size",
                id: "size",
                options,
                value: size(),
                onchange: move |v| size.set(v),
            }
            Button { id: "rotate-sizes", onclick: move |_| turns += 1, "Move the first size to the end" }
        }
    }
}
