use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<header class="nav nav--centered">"#;

pub const SNIPPET: &str = r#"Nav {
    label: "Example navigation",
    variant: NavVariant::Centered,   // Bar (default), Centered, Floating or Minimal
    brand: rsx! { span { class: "brand", "Brand" } },   // first in the tab order, though drawn in the middle
    actions: rsx! { Button { size: ButtonSize::Small, variant: ButtonVariant::Ghost, "Sign in" } },   // their own column
    li { a { class: "link-draw", href: "/docs", "Docs" } }   // before the brand
    li { a { class: "link-draw", href: "/pricing", "Pricing" } }
    end_links: rsx! {   // after the brand; below the first list on a phone
        li { a { class: "link-draw", href: "/about", "About" } }
        li { a { class: "link-draw", href: "/blog", "Blog" } }
    },
}
Nav { label: "Floating", variant: NavVariant::Floating,   // a pill with a shadow, clear of the edges
    brand: rsx! { span { class: "brand", "Brand" } },
    li { a { href: "/docs", "Docs" } }
}
Nav { label: "Minimal", variant: NavVariant::Minimal,   // a strong rule; the current link has an accent bar
    brand: rsx! { span { class: "brand", "Brand" } },
    // Optional: stays beside the menu button on a phone.
    actions: rsx! { Button { size: ButtonSize::Small, variant: ButtonVariant::Primary, "Sign up" } },
    li { a { href: "/docs", aria_current: "page", "Docs" } }
}"#;

pub fn demo() -> Element {
    rsx! { NavDemo {} }
}

/// The three Nav variants other than the plain bar (the gallery's own header), each in a frame.
#[component]
fn NavDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "The header above is the plain bar. Narrow the window and each of these becomes its brand, its actions and a menu button." }
            p { class: "nav-demo-caption", "Centered: the brand in the middle, the links split either side, the actions in a column of their own" }
            p { class: "muted nav-demo-note", "Tab follows the page order, not the picture: the brand, the links before it, the links after it, then the actions." }
            div { class: "demo-frame",
                Nav {
                    label: "Example navigation",
                    variant: NavVariant::Centered,
                    brand: rsx! { span { class: "brand", "Brand" } },
                    actions: rsx! { Button { size: ButtonSize::Small, variant: ButtonVariant::Ghost, "Sign in" } },
                    end_links: rsx! {
                        li { a { class: "link-draw", href: "#main", "About" } }
                        li { a { class: "link-draw", href: "#main", "Blog" } }
                    },
                    li { a { class: "link-draw", href: "#main", "Docs" } }
                    li { a { class: "link-draw", href: "#main", "Pricing" } }
                }
            }
            p { class: "nav-demo-caption", "Floating: a raised pill, clear of the edges" }
            div { class: "demo-frame nav-demo-stage",
                Nav {
                    label: "Floating example",
                    variant: NavVariant::Floating,
                    brand: rsx! { span { class: "brand", "Studio" } },
                    actions: rsx! { Button { size: ButtonSize::Small, variant: ButtonVariant::Secondary, "Log in" } },
                    li { a { class: "link-draw", href: "#main", "Work" } }
                    li { a { class: "link-draw", href: "#main", "Services" } }
                    li { a { class: "link-draw", href: "#main", "Contact" } }
                }
            }
            p { class: "nav-demo-caption", "Minimal: a strong rule, an accent bar under the current link and a call to action" }
            div { class: "demo-frame",
                Nav {
                    label: "Minimal example",
                    variant: NavVariant::Minimal,
                    brand: rsx! { span { class: "brand", "Ledger" } },
                    actions: rsx! { Button { size: ButtonSize::Small, variant: ButtonVariant::Primary, "Get started" } },
                    li { a { href: "#main", aria_current: "page", "Product" } }
                    li { a { href: "#main", "Customers" } }
                    li { a { href: "#main", "Pricing" } }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn the_nav_page_shows_the_centred_floating_and_minimal_bars() {
        let demo = demo_html("nav");
        for class in ["nav nav--centered", "nav nav--floating", "nav nav--minimal"] {
            assert_eq!(demo.matches(&format!(r#"<header class="{class}">"#)).count(), 1, "{class}: {demo}");
        }
        assert!(demo.contains(r#"<ul class="nav-list nav-list--end">"#), "the centred links split either side: {demo}");
        assert!(demo.contains(r#"aria-current="page""#), "the minimal bar marks the current link");
        for text in ["NavVariant::Centered", "NavVariant::Floating", "NavVariant::Minimal", "end_links:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
