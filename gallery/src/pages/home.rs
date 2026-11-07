use crate::routes::Route;
use dioxus::prelude::*;

const GROUPS: [(&str, &str); 3] = [
    ("Motion primitives", "Reveal, count-up, pointer effects and a hover set, safe in server builds and quiet under reduced motion."),
    ("Interactive widgets", "Accordion, tabs, modal and carousel with keyboard support and ARIA built in."),
    ("Core elements", "Buttons, cards, inputs, navigation and page sections, all driven by tokens."),
];

/// Centred-statement hero, then one card per component group.
#[component]
pub fn Home() -> Element {
    rsx! {
        section { class: "hero container",
            span { class: "pill", "Dioxus component library" }
            h1 { "Motion, widgets and tokens for Dioxus" }
            p { class: "hero-lede",
                "Plain-CSS design tokens, light and dark themes, and animated components, built from the Atelier recipes."
            }
            div { class: "hero-actions",
                Link { class: "btn btn--primary btn--arrow", to: Route::Foundations {},
                    "Browse foundations"
                    span { class: "arrow", aria_hidden: "true", "→" }
                }
            }
        }
        section { class: "section container",
            span { class: "pill", "In this library" }
            h2 { class: "section-title", "What's coming" }
            div { class: "grid-3",
                for (title, text) in GROUPS {
                    article { class: "card", key: "{title}",
                        span { class: "pill", "Planned" }
                        h3 { "{title}" }
                        p { class: "muted", "{text}" }
                    }
                }
            }
        }
    }
}
