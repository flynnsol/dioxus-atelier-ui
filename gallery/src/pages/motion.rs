use atelier_ui::prelude::*;
use dioxus::prelude::*;

const STATS: [(i64, &str); 3] = [(12500, "downloads"), (48, "components"), (99, "accessibility score")];
const CARDS: [(&str, &str); 3] = [
    ("Reveal", "Fades and rises once when scrolled into view."),
    ("Stagger", "Siblings enter one after another through an index."),
    ("Reduced motion", "Everything is visible at once when motion is off."),
];

/// Motion primitives, live. Reload the page and scroll to replay them.
#[component]
pub fn Motion() -> Element {
    rsx! {
        section { class: "section container",
            span { class: "pill", "Motion" }
            h1 { class: "page-title", "Motion primitives" }
            p { class: "hero-lede",
                "CSS does the motion and Rust decides when. Under reduced motion everything shows at once."
            }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Count-up" }
            p { class: "muted", "Demo numbers, counted up from zero once they scroll into view." }
            div { class: "grid-3",
                for (target, label) in STATS {
                    div { key: "{label}",
                        CountUp { target }
                        p { class: "muted", "{label}" }
                    }
                }
            }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Reveal" }
            div { class: "grid-3",
                for (i, (title, text)) in CARDS.into_iter().enumerate() {
                    Reveal { key: "{title}", index: i as u32,
                        article { class: "card",
                            h3 { "{title}" }
                            p { class: "muted", "{text}" }
                        }
                    }
                }
            }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Pointer effects" }
            p { class: "muted", "Move the cursor over each one. They need a mouse or trackpad and stay still under reduced motion." }
            div { class: "grid-3",
                PointerVars { class: "spotlight card",
                    h3 { "Spotlight" }
                    p { class: "muted", "A soft glow follows the cursor inside the card." }
                }
                div { class: "demo-zone",
                    PointerVars { class: "pointer-zone",
                        div { class: "tilt card",
                            h3 { "Tilt" }
                            p { class: "muted", "Leans toward the pointer. One per page." }
                        }
                    }
                }
                div { class: "demo-zone",
                    PointerVars { class: "pointer-zone",
                        button { class: "btn btn--primary magnet", r#type: "button", "Magnetic button" }
                    }
                }
            }
        }
    }
}
