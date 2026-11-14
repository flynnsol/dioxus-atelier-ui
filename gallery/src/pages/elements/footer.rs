use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<footer class="footer">"#;

pub const SNIPPET: &str = r#"Footer {
    brand: rsx! {
        p { class: "brand", "Brand" }
        p { class: "muted", "A short line about the brand." }
    },
    legal: "© 2026 Brand",
    a { class: "link-draw", href: "/privacy", "Privacy" }
    a { class: "link-draw", href: "/terms", "Terms" }
}"#;

pub fn demo() -> Element {
    rsx! { FooterDemo {} }
}

/// A Footer in a frame.
#[component]
fn FooterDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "The page footer below is a Footer: a brand, links and an optional legal line." }
            div { class: "demo-frame",
                Footer {
                    brand: rsx! {
                        p { class: "brand", "Brand" }
                        p { class: "muted", "A short line about the brand." }
                    },
                    legal: "© 2026 Brand",
                    a { class: "link-draw", href: "#main", "Privacy" }
                    a { class: "link-draw", href: "#main", "Terms" }
                }
            }
        }
    }
}
