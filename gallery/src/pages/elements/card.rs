use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="card card--highlight""#;

pub const SNIPPET: &str = r#"Card { h3 { "Plain" } p { "A surface with a border." } }
Card { highlight: true, h3 { "Highlighted" } }   // one per page
Card { class: "glow", h3 { "With a hover effect" } }"#;

pub fn demo() -> Element {
    rsx! { CardsDemo {} }
}

/// Cards: plain, highlighted and with a glow.
#[component]
fn CardsDemo() -> Element {
    rsx! {
        div {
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
