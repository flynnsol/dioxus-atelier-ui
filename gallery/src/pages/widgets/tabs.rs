use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = ">Specifications</button>";

pub const SNIPPET: &str = r#"Tabs { labels: vec!["Overview".to_string(), "Specifications".to_string(), "Reviews".to_string()],
    initial: 1,                // starts on Specifications
    TabPanel { index: 0, p { "What it is." } }
    TabPanel { index: 1, p { "What it is made of." } }
    TabPanel { index: 2, p { "What people say." } }
}"#;

pub fn demo() -> Element {
    rsx! { TabsDemo {} }
}

/// The tab list: labels, a starting tab other than the first, and the keyboard.
#[component]
fn TabsDemo() -> Element {
    rsx! {
        p { class: "muted",
            "Starts on Specifications. Click, or focus a tab and use Left, Right, Home and End. "
            "The tabs share the row equally and each label stays on one line. On a narrow phone where they do not fit, the tab list scrolls sideways by itself, the page does not, its edges fade where there is more, and selecting a tab brings it fully into view."
        }
        div { class: "widget-demo",
            Tabs { labels: vec!["Overview".to_string(), "Specifications".to_string(), "Reviews".to_string()], initial: 1,
                TabPanel { index: 0, p { "A light rain shell that packs into its own pocket." } }
                TabPanel { index: 1, p { "Recycled nylon, taped seams, 180 grams." } }
                TabPanel { index: 2, p { "4.7 out of 5 from 312 reviews." } }
            }
        }
    }
}
