use super::menu_icon;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="navigation-link-card navigation-link-card--feature""#;

pub const SNIPPET: &str = r#"NavigationLinkCard {
    href: "/analytics",
    title: "Analytics",
    description: "See what happens",   // one line, cut off with an ellipsis
    icon: rsx! { svg { /* decorative */ } },   // in a tinted tile
    current: false,   // true on the page you are on: aria-current, underlined and bolder
    onnavigate: move |href: String| { navigator().push(href); },   // plain clicks via the router
}
NavigationLinkCard { href: "/launch", title: "Launch week", description: "Five days of releases",
    icon: rsx! { svg {} },
    variant: NavigationLinkCardStyle::Feature,   // a large tile: a filled icon over two lines
}
NavigationLinkCard { href: "/status", title: "Status", description: "All systems normal",
    variant: NavigationLinkCardStyle::Compact,   // a short row with an arrow at the end
}   // works inside a NavigationPanel or on its own"#;

pub fn demo() -> Element {
    rsx! { NavigationLinkCardDemo {} }
}

/// The three card styles on their own, outside a menu: feature tiles, standard cards and compact rows.
#[component]
fn NavigationLinkCardDemo() -> Element {
    rsx! {
        div { class: "link-card-demo",
            p { class: "muted", "A card works in a panel or on its own. Feature tiles lead, standard cards list, compact rows summarise; the current card is underlined and bolder." }
            div { class: "link-card-demo-features",
                NavigationLinkCard { href: "#main", title: "Launch week", description: "Five days of releases, one a day, with notes and short videos.", icon: menu_icon("M12 3l2.5 6H21l-5 4 2 7-6-4-6 4 2-7-5-4h6.5z"), variant: NavigationLinkCardStyle::Feature }
                NavigationLinkCard { href: "#main", title: "Design tokens", description: "Colour, type and space that follow every palette.", icon: menu_icon("M12 3a9 9 0 100 18c1 0 2-1 1-2s0-3 2-3h3a3 3 0 003-3 9 9 0 00-9-10z"), variant: NavigationLinkCardStyle::Feature }
                NavigationLinkCard { href: "#main", title: "Templates", description: "Start from a landing page, a dashboard or a chat.", icon: menu_icon("M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"), variant: NavigationLinkCardStyle::Feature }
            }
            div { class: "link-card-demo-split",
                div { class: "link-card-demo-list",
                    p { class: "nav-demo-caption", "Standard" }
                    NavigationLinkCard { href: "#main", title: "Analytics", description: "See what happens", icon: menu_icon("M5 19V11M12 19V5M19 19v-6"), current: true }
                    NavigationLinkCard { href: "#main", title: "Billing", description: "Plans, invoices and tax", icon: menu_icon("M3 7h18v10H3zM3 11h18") }
                    NavigationLinkCard { href: "#main", title: "Security", description: "Keys, sessions and audit logs", icon: menu_icon("M12 3l8 3v6c0 5-4 8-8 9-4-1-8-4-8-9V6z") }
                }
                div { class: "link-card-demo-list",
                    p { class: "nav-demo-caption", "Compact" }
                    div { class: "link-card-demo-rows",
                        NavigationLinkCard { href: "#main", title: "Status", description: "All systems normal", variant: NavigationLinkCardStyle::Compact }
                        NavigationLinkCard { href: "#main", title: "Changelog", description: "Version 2.4", variant: NavigationLinkCardStyle::Compact }
                        NavigationLinkCard { href: "#main", title: "Roadmap", description: "What is next", variant: NavigationLinkCardStyle::Compact }
                        NavigationLinkCard { href: "#main", title: "Support", description: "Talk to a person", variant: NavigationLinkCardStyle::Compact }
                    }
                }
            }
        }
    }
}
