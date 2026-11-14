use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<ul class="logo-strip-list" role="list" aria-labelledby="logos-demo-label">"#;

pub const SNIPPET: &str = r#"LogoStrip {
    label: "Trusted by",                 // shown, and names the list
    logos: vec![
        LogoItem::new("Kestrel"),                          // a wordmark
        LogoItem::new("Brightfold").src("/logos/brightfold.svg"),   // an image; the name is its alt text
        LogoItem::new("Quillon").href("/customers/quillon"),        // a 44px link: a URL you trust, never user input
    ],
}"#;

pub fn demo() -> Element {
    rsx! { LogoStripDemo {} }
}

/// LogoStrip alone: wordmarks, one of them linked.
#[component]
fn LogoStripDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Muted and monochrome until hovered or focused. Tab to the linked one to light it up." }
            LogoStrip {
                id: "logos-demo",
                logos: vec![
                    LogoItem::new("Kestrel"),
                    LogoItem::new("Brightfold"),
                    LogoItem::new("Quillon").href("#main"),
                    LogoItem::new("Aldermoor"),
                    LogoItem::new("Velloway"),
                ],
            }
        }
    }
}
