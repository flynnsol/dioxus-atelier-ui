use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="counter""#;

pub const SNIPPET: &str = r##"for (variant, name) in [(ButtonVariant::Primary, "Primary"), (ButtonVariant::Secondary, "Secondary"), (ButtonVariant::Ghost, "Ghost")] {
    for (size, label) in [(ButtonSize::Small, "Small"), (ButtonSize::Medium, "Medium"), (ButtonSize::Large, "Large")] {
        Button { variant, size, "{name} {label}" }
    }
}
Button { submit: true, "Submit a form" }

// In use
let mut clicks = use_signal(|| 0);
Button { variant: ButtonVariant::Primary, onclick: move |_| clicks += 1, "Clicked {clicks} times" }
Button { disabled: true, "Disabled" }
Button { href: "#main", "A link that looks like a button" }
Button { href: "#main", disabled: true, "A disabled link" }   // no href is written, so it cannot be followed
Button { variant: ButtonVariant::Primary, class: "btn--arrow", "With an arrow" Arrow {} }"##;

pub fn demo() -> Element {
    rsx! { ButtonsDemo {} }
}

const VARIANTS: [(ButtonVariant, &str); 3] = [
    (ButtonVariant::Primary, "Primary"),
    (ButtonVariant::Secondary, "Secondary"),
    (ButtonVariant::Ghost, "Ghost"),
];

const SIZES: [(ButtonSize, &str); 3] = [(ButtonSize::Small, "Small"), (ButtonSize::Medium, "Medium"), (ButtonSize::Large, "Large")];

#[component]
fn ButtonsDemo() -> Element {
    let mut clicks = use_signal(|| 0u32);
    rsx! {
        div {
            p { class: "muted", "Every size keeps a 44px touch target." }
            for (variant, vname) in VARIANTS {
                div { class: "element-row", key: "{vname}",
                    for (size, sname) in SIZES {
                        Button { key: "{sname}", variant, size, "{vname} {sname}" }
                    }
                }
            }
            h2 { class: "element-subtitle", "In use" }
            div { class: "element-row",
                Button { id: "counter", variant: ButtonVariant::Primary, onclick: move |_| clicks += 1, "Clicked {clicks} times" }
                Button { id: "disabled-button", disabled: true, "Disabled" }
                Button { id: "link-button", href: "#main", "A link that looks like a button" }
                Button { id: "disabled-link", href: "#main", disabled: true, "A disabled link" }
                Button { variant: ButtonVariant::Primary, class: "btn--arrow", "With an arrow" Arrow {} }
            }
        }
    }
}
