use super::MotionStatus;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = "data-target";

pub const SNIPPET: &str = r#"CountUp { target: 12500 }              // counts from 0 when it scrolls into view
CountUp { target: 99, ms: 1000 }"#;

pub fn demo() -> Element {
    rsx! { CountUpDemo {} }
}

const STATS: [(i64, &str); 3] = [
    (12500, "downloads"),
    (48, "components"),
    (99, "accessibility score"),
];

#[component]
fn CountUpDemo() -> Element {
    let mut run = use_signal(|| 0u32);
    rsx! {
        div { class: "demo-head",
            MotionStatus {}
            button { class: "btn", r#type: "button", aria_label: "Replay the count-up", onclick: move |_| run += 1, "Replay" }
        }
        CountUpStats { round: run() }
    }
}

/// A new `round` remounts the numbers, so Replay starts them from zero without touching the other sections.
#[component]
fn CountUpStats(round: u32) -> Element {
    rsx! {
        p { class: "muted", "Demo numbers, counted up from zero once they scroll into view." }
        for round in [round] {
            div { key: "{round}", class: "grid-3",
                for (target, label) in STATS {
                    div { key: "{label}",
                        CountUp { target }
                        p { class: "muted", "{label}" }
                    }
                }
            }
        }
    }
}
