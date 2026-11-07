use crate::routes::Route;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

const GROUPS: [(&str, &str); 3] = [
    ("Motion primitives", "Reveal, count-up, pointer effects and a hover set, safe in server builds and quiet under reduced motion."),
    ("Interactive widgets", "Accordion, tabs, modal and carousel with keyboard support and ARIA built in."),
    ("Core elements", "Buttons, cards, inputs, navigation and page sections, all driven by tokens."),
];

/// Centred-statement hero, a surface section with one card per component group, and a closing call to action.
#[component]
pub fn Home() -> Element {
    rsx! {
        Hero {
            tag: "Dioxus component library",
            title: "Motion, widgets and tokens for Dioxus",
            lede: "Plain-CSS design tokens, light and dark themes, and animated components, built from the Atelier recipes.",
            actions: rsx! {
                Link { class: "btn btn--primary btn--arrow", to: Route::Foundations {},
                    "Browse foundations"
                    span { class: "arrow", aria_hidden: "true", "→" }
                }
            },
        }
        Section { tone: SectionTone::Surface, tag: "In this library", title: "What's inside",
            div { class: "grid-3",
                for (title, text) in GROUPS {
                    Card { key: "{title}",
                        h3 { "{title}" }
                        p { class: "muted", "{text}" }
                    }
                }
            }
        }
        Section { tone: SectionTone::Accent, title: "See it move", lede: "Every component has a live demo: try the keyboard, the reduced-motion switch and the theme toggle.",
            div { class: "hero-actions",
                Link { class: "btn", to: Route::Motion {}, "Open the motion demos" }
            }
        }
    }
}
