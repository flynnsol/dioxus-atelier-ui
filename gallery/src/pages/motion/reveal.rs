use super::MotionStatus;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = "reveal--slow";

pub const SNIPPET: &str = r#"for (i, card) in cards.iter().enumerate() {
    Reveal { index: i as u32, speed: RevealSpeed::Normal,    // Slow, Normal or Fast
        Card { h3 { "{card.title}" } }
    }
}"#;

pub fn demo() -> Element {
    rsx! { RevealDemo {} }
}

const SPEEDS: [(RevealSpeed, &str); 3] = [
    (RevealSpeed::Slow, "Slow · 1100ms"),
    (RevealSpeed::Normal, "Normal · 700ms"),
    (RevealSpeed::Fast, "Fast · 300ms"),
];

const CARDS: [(&str, &str); 3] = [
    ("Once on scroll", "Fades and rises the first time it scrolls into view."),
    (
        "Stagger",
        "Siblings enter one after another through an index.",
    ),
    (
        "Reduced motion",
        "Everything is visible at once when motion is off.",
    ),
];

#[component]
fn RevealDemo() -> Element {
    let mut run = use_signal(|| 0u32);
    rsx! {
        div { class: "demo-head",
            MotionStatus {}
            button { class: "btn", r#type: "button", aria_label: "Replay the reveal", onclick: move |_| run += 1, "Replay" }
        }
        RevealRows { round: run() }
    }
}

#[component]
fn RevealRows(round: u32) -> Element {
    rsx! {
        p { class: "muted", "Three speeds. Slow and Fast change the fade and the gap between cards." }
        for round in [round] {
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
    }
}
