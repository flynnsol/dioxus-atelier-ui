use super::menu_icon;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<span class="navigation-menu-badge">12</span>"#;

pub const SNIPPET: &str = r#"NavigationMenu { label: "Workspace", variant: NavigationMenuStyle::Pill,
    NavigationItem { href: "/overview", current: true,   // aria-current="page": filled, bold
        icon: rsx! { svg { /* decorative, hidden from screen readers */ } },
        "Overview"
    }
    NavigationItem { href: "/inbox", badge: "12", "Inbox" }   // read as "Inbox 12"
    NavigationItem { href: "/reports", icon: rsx! { svg { /* chart */ } }, "Reports" }
    NavigationItem { href: "/billing", badge: "New", "Billing" }
}   // hover tints a link with a pointer; the arrows, Home and End move between items"#;

pub fn demo() -> Element {
    rsx! { NavigationItemDemo {} }
}

/// Top-level links in their states: current, with an icon, with a badge.
#[component]
fn NavigationItemDemo() -> Element {
    rsx! {
        div { class: "nav-demo-stack",
            p { class: "muted", "The current link is filled and bold; with a pointer, the others light up under it. An icon leads a link and a badge follows it." }
            NavigationMenu { id: "item-menu", label: "Workspace", variant: NavigationMenuStyle::Pill,
                NavigationItem { href: "#main", current: true, icon: menu_icon("M4 11l8-7 8 7v9H4zM10 20v-5h4v5"), "Overview" }
                NavigationItem { href: "#main", badge: "12", "Inbox" }
                NavigationItem { href: "#main", icon: menu_icon("M5 19V11M12 19V5M19 19v-6"), "Reports" }
                NavigationItem { href: "#main", badge: "New", "Billing" }
            }
        }
    }
}
