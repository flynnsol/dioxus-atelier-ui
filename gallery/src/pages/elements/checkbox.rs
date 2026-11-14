use atelier_ui::elements::Checkbox;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"role="checkbox""#;

pub const SNIPPET: &str = r#"let mut updates = use_signal(|| false);
Checkbox { label: "Email me updates", checked: updates(), onchange: move |on| updates.set(on) }
Checkbox { label: "Select all", indeterminate: true }   // aria-checked="mixed""#;

pub fn demo() -> Element {
    rsx! { CheckboxDemo {} }
}

#[component]
fn CheckboxDemo() -> Element {
    let mut toppings = use_signal(|| [true, false]);
    rsx! {
        div {
            p { class: "muted", "Space toggles it. A parent shows a dash, read as mixed, when only some are ticked." }
            div { class: "element-row",
                Checkbox {
                    label: "Both toppings",
                    checked: toppings().iter().all(|t| *t),
                    indeterminate: toppings()[0] != toppings()[1],
                    onchange: move |on| toppings.set([on, on]),
                }
                for (i, name) in ["Basil", "Olives"].into_iter().enumerate() {
                    Checkbox { key: "{name}", label: name, checked: toppings()[i], onchange: move |on| toppings.write()[i] = on }
                }
            }
        }
    }
}
