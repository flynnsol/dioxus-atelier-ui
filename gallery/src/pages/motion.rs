use crate::code::Code;
use crate::snippets;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

const STATS: [(i64, &str); 3] = [
    (12500, "downloads"),
    (48, "components"),
    (99, "accessibility score"),
];
const SPEEDS: [(RevealSpeed, &str); 3] = [
    (RevealSpeed::Slow, "Slow · 1100ms"),
    (RevealSpeed::Normal, "Normal · 700ms"),
    (RevealSpeed::Fast, "Fast · 300ms"),
];
const CARDS: [(&str, &str); 3] = [
    ("Reveal", "Fades and rises once when scrolled into view."),
    (
        "Stagger",
        "Siblings enter one after another through an index.",
    ),
    (
        "Reduced motion",
        "Everything is visible at once when motion is off.",
    ),
];

/// Motion primitives, live. Each animated section has its own "Replay" button that restarts only that section.
#[component]
pub fn Motion() -> Element {
    let mut count_run = use_signal(|| 0u32);
    let mut reveal_run = use_signal(|| 0u32);
    let mut reduced = use_signal(|| false);
    // Asked after mount, in the browser only.
    use_effect(move || reduced.set(prefers_reduced_motion()));
    rsx! {
        section { class: "section container",
            span { class: "pill", "Motion" }
            h1 { class: "page-title", "Motion primitives" }
            p { class: "hero-lede",
                "CSS does the motion and Rust decides when. Under reduced motion everything shows at once."
            }
            div { class: "motion-controls",
                span { class: "pill", "data-testid": "motion-status",
                    if reduced() { "Reduced motion: on (nothing will animate)" } else { "Reduced motion: off" }
                }
            }
        }
        section { class: "container section-tight",
            div { class: "demo-head",
                h2 { class: "section-title", "Count-up" }
                button { class: "btn", r#type: "button", aria_label: "Replay the count-up", onclick: move |_| count_run += 1, "Replay" }
            }
            p { class: "muted", "Demo numbers, counted up from zero once they scroll into view." }
            // A new key remounts the numbers, so Replay starts them from zero without touching the other sections.
            for round in [count_run()] {
                div { key: "{round}", class: "grid-3",
                    for (target, label) in STATS {
                        div { key: "{label}",
                            CountUp { target }
                            p { class: "muted", "{label}" }
                        }
                    }
                }
            }
            Code { snippet: snippets::COUNT_UP }
        }
        section { class: "container section-tight",
            div { class: "demo-head",
                h2 { class: "section-title", "Reveal" }
                button { class: "btn", r#type: "button", aria_label: "Replay the reveal", onclick: move |_| reveal_run += 1, "Replay" }
            }
            p { class: "muted", "Three speeds. Slow and Fast change the fade and the gap between cards." }
            for round in [reveal_run()] {
                div { key: "{round}",
                    for (speed, label) in SPEEDS {
                        div { key: "{label}", class: "reveal-row",
                            h3 { class: "reveal-row-label", "{label}" }
                            div { class: "grid-3",
                                for (i, (title, text)) in CARDS.into_iter().enumerate() {
                                    Reveal { key: "{title}", index: i as u32, speed,
                                        article { class: "card",
                                            h3 { "{title}" }
                                            p { class: "muted", "{text}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Code { snippet: snippets::REVEAL }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Pointer effects" }
            p { class: "muted", "Move the cursor over each one. They need a mouse or trackpad and stay still under reduced motion." }
            div { class: "grid-3",
                div { class: "pointer-demo",
                    PointerVars { class: "spotlight card",
                        h3 { "Spotlight" }
                        p { class: "muted", "A soft glow follows the cursor inside the card." }
                    }
                    Code { snippet: snippets::SPOTLIGHT }
                }
                div { class: "pointer-demo",
                    div { class: "demo-zone",
                        PointerVars { class: "pointer-zone",
                            div { class: "tilt card",
                                h3 { "Tilt" }
                                p { class: "muted", "Leans toward the pointer." }
                            }
                        }
                    }
                    Code { snippet: snippets::TILT }
                }
                div { class: "pointer-demo",
                    div { class: "demo-zone",
                        PointerVars { class: "pointer-zone",
                            button { class: "btn btn--primary magnet", r#type: "button", "Magnetic button" }
                        }
                    }
                    Code { snippet: snippets::MAGNET }
                }
            }
        }
    }
}
