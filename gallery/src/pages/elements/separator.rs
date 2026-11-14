use atelier_ui::elements::Separator;
use atelier_ui::elements::SeparatorOrientation;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="separator-label""#;

pub const SNIPPET: &str = r#"Separator {}
Separator { label: "or" }   // the label is also its accessible name
Separator { orientation: SeparatorOrientation::Vertical, decorative: true }   // visual only"#;

pub fn demo() -> Element {
    rsx! { SeparatorDemo {} }
}

#[component]
fn SeparatorDemo() -> Element {
    rsx! {
        div {
            Separator {}
            Separator { label: "or" }
            div { class: "element-row",
                "Docs"
                Separator { orientation: SeparatorOrientation::Vertical, decorative: true }
                "Blog"
            }
        }
    }
}
