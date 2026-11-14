use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<span class="navigation-menu-count">3</span>"#;

pub const SNIPPET: &str = r#"NavigationMenu { label: "Docs", variant: NavigationMenuStyle::Segmented,
    NavigationTrigger { label: "Products",   // a text trigger: the label and a chevron that turns over
        NavigationPanel { layout: NavigationPanelLayout::Compact, /* link cards */ }
    }
    NavigationItem { href: "/docs", "Docs" }
    NavigationTrigger { label: "More docs", icon_only: true,   // just the chevron, named "More docs"
        NavigationPanel { layout: NavigationPanelLayout::Compact, /* link cards */ }
    }
    NavigationTrigger { label: "Updates", count: 3,   // a count chip before the chevron: "Updates 3"
        NavigationPanel { layout: NavigationPanelLayout::Compact, /* link cards */ }
    }
}   // click, Enter, Space or the down arrow opens; Escape returns here"#;

pub fn demo() -> Element {
    rsx! { NavigationTriggerDemo {} }
}

/// A text trigger, an icon-only trigger beside its link and a trigger with a count, each opening a compact list.
#[component]
fn NavigationTriggerDemo() -> Element {
    rsx! {
        div { class: "nav-demo-stack nav-demo-room", "data-navigation-bounds": "true",
            p { class: "muted", "Products is a text trigger; the chevron after Docs is an icon-only trigger named \"More docs\"; Updates carries a count. Each opens a compact list." }
            NavigationMenu { id: "trigger-menu", label: "Docs", variant: NavigationMenuStyle::Segmented,
                NavigationTrigger { label: "Products",
                    NavigationPanel { layout: NavigationPanelLayout::Compact,
                        div { class: "navigation-menu-group",
                            NavigationLinkCard { href: "/elements/button", title: "Buttons", description: "Three variants", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "/elements/field", title: "Forms", description: "Fields and inputs", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "/elements/alert", title: "Feedback", description: "Alerts and toasts", variant: NavigationLinkCardStyle::Compact }
                        }
                    }
                }
                NavigationItem { href: "#main", "Docs" }
                NavigationTrigger { label: "More docs", icon_only: true,
                    NavigationPanel { layout: NavigationPanelLayout::Compact,
                        div { class: "navigation-menu-group",
                            NavigationLinkCard { href: "/foundations/theme-provider", title: "Theming", description: "Palettes", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "/motion/reveal", title: "Motion", description: "Reveals", variant: NavigationLinkCardStyle::Compact }
                        }
                    }
                }
                NavigationTrigger { label: "Updates", count: 3u32,
                    NavigationPanel { layout: NavigationPanelLayout::Compact,
                        div { class: "navigation-menu-group",
                            NavigationLinkCard { href: "/elements/popover", title: "Popover", description: "New", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "/elements/drawer", title: "Drawer", description: "New", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "/elements/navigation-menu", title: "Menu styles", description: "Changed", variant: NavigationLinkCardStyle::Compact }
                        }
                    }
                }
            }
        }
    }
}
