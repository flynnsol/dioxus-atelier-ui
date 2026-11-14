use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = "Pro plan";

pub const SNIPPET: &str = r#"Tabs { labels: vec!["Plan".to_string(), "Usage".to_string()],
    TabPanel { index: 0,       // shown while labels[0], "Plan", is selected
        p { strong { "Pro plan" } " · billed monthly" }
        div { class: "element-row",
            Badge { tone: BadgeTone::Accent, "Current" }
            Badge { fill: BadgeFill::Soft, "Renews 1 December" }
        }
        div { class: "element-row", Button { variant: ButtonVariant::Secondary, "Change plan" } }
    }
    TabPanel { index: 1,       // the panel you leave is inert at once, so its Button cannot take focus mid-fade
        p { "12,400 of 50,000 requests used." }
        Button { variant: ButtonVariant::Primary, "Raise the limit" }
    }
}"#;

pub fn demo() -> Element {
    rsx! { TabPanelDemo {} }
}

/// One panel: its `index` pairs it with a label, and it can hold anything.
#[component]
fn TabPanelDemo() -> Element {
    rsx! {
        p { class: "muted", "Each TabPanel's index matches a label of its Tabs: index 0 shows while the first tab is selected. Tab from the selected tab moves into its panel." }
        div { class: "widget-demo",
            Tabs { labels: vec!["Plan".to_string(), "Usage".to_string()],
                TabPanel { index: 0,
                    p { strong { "Pro plan" } " · billed monthly" }
                    div { class: "element-row",
                        Badge { tone: BadgeTone::Accent, "Current" }
                        Badge { fill: BadgeFill::Soft, "Renews 1 December" }
                    }
                    div { class: "element-row", Button { variant: ButtonVariant::Secondary, "Change plan" } }
                }
                TabPanel { index: 1,
                    p { "12,400 of 50,000 requests used." }
                    Button { variant: ButtonVariant::Primary, "Raise the limit" }
                }
            }
        }
    }
}
