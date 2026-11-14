use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="pill pill--success""#;

pub const SNIPPET: &str = r#"Badge { "Draft" }                                    // outline is the default fill
Badge { tone: BadgeTone::Accent, "New" }
Badge { fill: BadgeFill::Soft, "Archived" }
Badge { tone: BadgeTone::Accent, fill: BadgeFill::Soft, "Beta" }
Badge { fill: BadgeFill::Solid, "Live" }
Badge { tone: BadgeTone::Accent, fill: BadgeFill::Solid, "Featured" }
Badge { tone: BadgeTone::Success, "Paid" }              // also Warning, Danger and Info, in every fill
Badge { tone: BadgeTone::Danger, fill: BadgeFill::Solid, "Failed" }
Badge { size: BadgeSize::Small, "Small" }               // Medium is the default; also Large"#;

pub fn demo() -> Element {
    rsx! { BadgesDemo {} }
}

#[component]
fn BadgesDemo() -> Element {
    rsx! {
        div {
            div { class: "element-row",
                Badge { "Draft" }
                Badge { tone: BadgeTone::Accent, "New" }
                Badge { fill: BadgeFill::Soft, "Archived" }
                Badge { tone: BadgeTone::Accent, fill: BadgeFill::Soft, "Beta" }
                Badge { fill: BadgeFill::Solid, "Live" }
                Badge { tone: BadgeTone::Accent, fill: BadgeFill::Solid, "Featured" }
            }
            div { class: "element-row",
                Badge { tone: BadgeTone::Success, "Paid" }
                Badge { tone: BadgeTone::Warning, fill: BadgeFill::Soft, "Pending" }
                Badge { tone: BadgeTone::Danger, fill: BadgeFill::Solid, "Failed" }
                Badge { tone: BadgeTone::Info, fill: BadgeFill::Soft, "Beta" }
            }
            div { class: "element-row",
                Badge { size: BadgeSize::Small, "Small" }
                Badge { "Medium" }
                Badge { size: BadgeSize::Large, tone: BadgeTone::Accent, "Large" }
            }
        }
    }
}
