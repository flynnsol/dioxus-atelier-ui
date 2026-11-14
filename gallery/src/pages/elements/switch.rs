use atelier_ui::elements::Switch;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"role="switch""#;

pub const SNIPPET: &str = r#"let mut updates = use_signal(|| false);
Switch { checked: updates(), label: "Email me updates", onchange: move |on| updates.set(on) }"#;

pub fn demo() -> Element {
    rsx! { SwitchDemo {} }
}

#[component]
fn SwitchDemo() -> Element {
    let mut updates = use_signal(|| false);
    rsx! {
        div {
            p { class: "muted", "The thumb holds still for reduced motion." }
            div { class: "element-row",
                Switch { checked: updates(), label: "Email me updates", onchange: move |on| updates.set(on) }
                Switch { checked: true, label: "Locked on", disabled: true }
            }
        }
    }
}
