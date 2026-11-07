use atelier_ui::prelude::*;
use dioxus::prelude::*;

const VARIANTS: [(ButtonVariant, &str); 3] = [
    (ButtonVariant::Primary, "Primary"),
    (ButtonVariant::Secondary, "Secondary"),
    (ButtonVariant::Ghost, "Ghost"),
];
const SIZES: [(ButtonSize, &str); 3] = [(ButtonSize::Small, "Small"), (ButtonSize::Medium, "Medium"), (ButtonSize::Large, "Large")];

/// Buttons, badges and cards. More elements are added here as they are built.
#[component]
pub fn Elements() -> Element {
    let mut clicks = use_signal(|| 0u32);
    rsx! {
        section { class: "section container",
            span { class: "pill", "Elements" }
            h1 { class: "page-title", "Core elements" }
            p { class: "hero-lede", "Buttons, badges and cards: everyday building blocks, all driven by the design tokens." }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Buttons" }
            p { class: "muted", "Three weights and three sizes. Every size keeps a 44px touch target." }
            for (variant, vname) in VARIANTS {
                div { class: "element-row", key: "{vname}",
                    for (size, sname) in SIZES {
                        Button { key: "{sname}", variant, size, "{vname} {sname}" }
                    }
                }
            }
            h3 { class: "element-subtitle", "In use" }
            div { class: "element-row",
                Button { id: "counter", variant: ButtonVariant::Primary, onclick: move |_| clicks += 1, "Clicked {clicks} times" }
                Button { id: "disabled-button", disabled: true, "Disabled" }
                Button { id: "link-button", href: "#main", "A link that looks like a button" }
                Button { id: "disabled-link", href: "#main", disabled: true, "A disabled link" }
                Button { variant: ButtonVariant::Primary, class: "btn--arrow", "With an arrow" Arrow {} }
            }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Badges" }
            div { class: "element-row",
                Badge { "Draft" }
                Badge { tone: BadgeTone::Accent, "New" }
            }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Cards" }
            p { class: "muted", "Use one highlighted card per page." }
            div { class: "grid-3",
                Card {
                    h3 { "Plain" }
                    p { class: "muted", "A surface with a border and a soft lift on hover." }
                }
                Card { highlight: true,
                    h3 { "Highlighted" }
                    p { "The one card that should stand out." }
                }
                Card { class: "glow",
                    h3 { "With a glow" }
                    p { class: "muted", "Extra classes add a hover effect." }
                }
            }
        }
    }
}
