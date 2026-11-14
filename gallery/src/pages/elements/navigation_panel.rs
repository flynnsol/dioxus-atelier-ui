use super::menu_icon;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<div class="navigation-menu-panel navigation-menu-panel--mega" id="panel-menu-panel-0""#;

pub const SNIPPET: &str = r#"NavigationMenu { label: "Site", default_open: 0usize,   // item 0's panel open from the start
    NavigationTrigger { label: "Platform",
        NavigationPanel {
            layout: NavigationPanelLayout::Mega,   // up to 64rem: rules between the groups, an accent edge
            featured: rsx! {   // the accent-filled column, last (below the groups on a phone)
                p { class: "navigation-menu-group-title", "New" }
                p { "Release 2.0" }
                a { href: "/changelog", "Read the notes" }
            },
            div { class: "navigation-menu-group",
                p { class: "navigation-menu-group-title", "Build" }
                NavigationLinkCard { href: "/editor", title: "Editor", description: "Write and preview" }
            }
            div { class: "navigation-menu-group", /* one column each */ }
        }
    }
    NavigationTrigger { label: "Company",
        NavigationPanel { layout: NavigationPanelLayout::Compact,   // one 20rem column
            div { class: "navigation-menu-group", /* NavigationLinkCards */ }
        }
    }
}   // from 48rem a panel is moved and narrowed to stay inside its region: the nearest
    // ancestor with a data-navigation-bounds attribute, else the nearest main, else the viewport"#;

pub fn demo() -> Element {
    rsx! { NavigationPanelDemo {} }
}

/// A mega panel (open from the start) and a compact one.
#[component]
fn NavigationPanelDemo() -> Element {
    rsx! {
        div { class: "nav-demo-stack nav-demo-room nav-demo-room--mega", "data-navigation-bounds": "true",
            p { class: "muted", "Platform's mega panel starts open: its groups split by rules, the featured block filled with the accent. Company opens a compact list. Press Escape or outside to close." }
            NavigationMenu { id: "panel-menu", label: "Site", default_open: 0usize,
                NavigationTrigger { label: "Platform",
                    NavigationPanel {
                        layout: NavigationPanelLayout::Mega,
                        featured: rsx! {
                            p { class: "navigation-menu-group-title", "New" }
                            p { strong { "Release 2.0" } }
                            p { "Menus in three styles, mega panels and feature cards." }
                            a { href: "/elements/navigation-menu", "Read the notes" }
                        },
                        div { class: "navigation-menu-group",
                            p { class: "navigation-menu-group-title", "Build" }
                            NavigationLinkCard { href: "/elements/code-block", title: "Editor", description: "Write and preview", icon: menu_icon("M8 7l-5 5 5 5M16 7l5 5-5 5") }
                            NavigationLinkCard { href: "/elements/table", title: "Data", description: "Tables and exports", icon: menu_icon("M4 5h16v14H4zM4 10h16M10 10v9") }
                        }
                        div { class: "navigation-menu-group",
                            p { class: "navigation-menu-group-title", "Ship" }
                            NavigationLinkCard { href: "/elements/progress", title: "Deploys", description: "Every push, tracked", icon: menu_icon("M12 3v12M7 10l5 5 5-5M5 21h14") }
                            NavigationLinkCard { href: "/elements/badge", title: "Domains", description: "Names and certificates", icon: menu_icon("M12 3a9 9 0 100 18 9 9 0 000-18zM3 12h18M12 3c3 3 3 15 0 18") }
                        }
                        div { class: "navigation-menu-group",
                            p { class: "navigation-menu-group-title", "Grow" }
                            NavigationLinkCard { href: "/elements/slider", title: "Analytics", description: "See what happens", icon: menu_icon("M5 19V11M12 19V5M19 19v-6") }
                            NavigationLinkCard { href: "/elements/toggle", title: "Experiments", description: "Test before you ship", icon: menu_icon("M9 3h6M10 3v6l-5 10h14L14 9V3") }
                        }
                    }
                }
                NavigationTrigger { label: "Company",
                    NavigationPanel { layout: NavigationPanelLayout::Compact,
                        div { class: "navigation-menu-group",
                            NavigationLinkCard { href: "#main", title: "About", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "#main", title: "Careers", description: "4 open roles", variant: NavigationLinkCardStyle::Compact }
                        }
                        div { class: "navigation-menu-group",
                            NavigationLinkCard { href: "#main", title: "Press", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "#main", title: "Contact", variant: NavigationLinkCardStyle::Compact }
                        }
                    }
                }
                NavigationItem { href: "#main", "Pricing" }
            }
        }
    }
}
