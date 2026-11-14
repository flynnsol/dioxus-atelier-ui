use super::menu_icon;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<nav class="sidebar-nav" id="docs-sidebar" aria-label="Documentation""#;

pub const SNIPPET: &str = r#"Sidebar { label: "Documentation",          // names the nav landmark
    sticky_top: "4rem",                         // sticks below a 4rem header from 48rem, scrolls inside itself
    collapsible: true,                          // a button folds it to a rail of icons and back
    SidebarSection { title: "Get started",
        SidebarItem { href: "/install", current: true, icon: rsx! { svg { /* … */ } }, "Install" }
        SidebarItem { href: "/theming", icon: rsx! { svg { /* … */ } }, "Theming" }
    }
    SidebarSection { title: "Guides", /* … */ }
}   // a phone gets a menu button: Escape closes it and returns focus; Up, Down, Home and End move between links"#;

pub fn demo() -> Element {
    rsx! { SidebarDemo {} }
}

/// The pages of the demo: (section, name, icon path).
const DOCS: [(&str, &str, &str); 6] = [
    ("Get started", "Install", "M12 4v11M7 10l5 5 5-5M5 20h14"),
    ("Get started", "Theming", "M12 4a8 8 0 1 0 0 16c1 0 1.5-.8 1.5-1.6 0-1.4 1.1-2.4 2.5-2.4H18a2 2 0 0 0 2-2 8 8 0 0 0-8-8z"),
    ("Get started", "Layout", "M4 5h16v14H4zM9 5v14"),
    ("Guides", "Forms", "M4 6h16M4 12h10M4 18h7"),
    ("Guides", "Motion", "M4 12c3-6 5-6 8 0s5 6 8 0"),
    ("Guides", "Accessibility", "M12 5.5v.5M6 9l6 1 6-1M12 10v4l-3 6M12 14l3 6"),
];

/// A documentation sidebar with two sections beside the page it opens; choosing an item moves the current mark.
#[component]
fn SidebarDemo() -> Element {
    let mut current = use_signal(|| "Install".to_string());
    rsx! {
        div { class: "sidebar-demo",
            Sidebar { id: "docs-sidebar", label: "Documentation", sticky_top: "var(--sidebar-top)", collapsible: true,
                for title in ["Get started", "Guides"] {
                    SidebarSection { key: "{title}", title,
                        for &(_, name, d) in DOCS.iter().filter(|(s, ..)| *s == title) {
                            SidebarItem { key: "{name}", href: "#main", current: current() == name, icon: menu_icon(d), onnavigate: move |_| current.set(name.to_string()), "{name}" }
                        }
                    }
                }
            }
            div { class: "sidebar-demo-page",
                p { class: "sidebar-demo-title", "{current}" }
                p { class: "muted", "Choose a page in the sidebar. On a phone it is a menu button; from 48rem a column, and the Sidebar labels button folds it to a rail of icons." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::demo_html;

    #[test]
    fn its_demo_is_a_collapsible_sticky_sidebar_with_one_current_page_beside_it() {
        let demo = demo_html("sidebar");
        assert!(demo.contains(r#"style="--sidebar-nav-top: var(--sidebar-top);""#), "below the gallery header: {demo}");
        assert!(demo.contains(r#"class="sidebar-nav-collapse""#), "{demo}");
        assert_eq!(demo.matches(r#"class="sidebar-nav-section""#).count(), 2, "{demo}");
        assert_eq!(demo.matches(r#"aria-current="page""#).count(), 1, "{demo}");
        assert_eq!(demo.matches(r#"<span class="sidebar-nav-icon""#).count(), super::DOCS.len(), "every item has an icon for the rail");
        for text in ["Sidebar {", "label:", "sticky_top:", "collapsible: true", "SidebarSection {", "SidebarItem {"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
