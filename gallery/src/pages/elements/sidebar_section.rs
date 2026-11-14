use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<p class="sidebar-nav-heading" id="team-sidebar-section-0">Workspace</p>"#;

pub const SNIPPET: &str = r#"Sidebar { label: "Team",
    SidebarSection { title: "Workspace",   // the title names its list (aria-labelledby)
        SidebarItem { href: "/projects", current: true, "Projects" }
        SidebarItem { href: "/members", "Members" }
    }
    SidebarSection { title: "Reports", /* … */ }
    SidebarSection {                       // no title: a plain list, for links that need no heading
        SidebarItem { href: "/settings", "Settings" }
        SidebarItem { href: "/help", "Help" }
    }
}"#;

pub fn demo() -> Element {
    rsx! { SidebarSectionDemo {} }
}

/// Three sections: two titled ones and an untitled one at the end.
#[component]
fn SidebarSectionDemo() -> Element {
    rsx! {
        div { class: "sidebar-demo",
            Sidebar { id: "team-sidebar", label: "Team", sticky_top: "var(--sidebar-top)",
                SidebarSection { title: "Workspace",
                    SidebarItem { href: "#main", current: true, "Projects" }
                    SidebarItem { href: "#main", "Members" }
                }
                SidebarSection { title: "Reports",
                    SidebarItem { href: "#main", "Weekly" }
                    SidebarItem { href: "#main", "Quarterly" }
                }
                SidebarSection {
                    SidebarItem { href: "#main", "Settings" }
                    SidebarItem { href: "#main", "Help" }
                }
            }
            div { class: "sidebar-demo-page",
                p { class: "sidebar-demo-title", "Projects" }
                p { class: "muted", "Each titled section is a list named by its title. The last has no title: a plain list for links that need no heading." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::demo_html;

    #[test]
    fn its_demo_names_two_lists_by_their_titles_and_leaves_the_third_untitled() {
        let demo = demo_html("sidebar-section");
        assert!(demo.contains(r#"<ul class="sidebar-nav-list" aria-labelledby="team-sidebar-section-0">"#), "{demo}");
        assert!(demo.contains(r#"<ul class="sidebar-nav-list" aria-labelledby="team-sidebar-section-1">"#), "{demo}");
        assert_eq!(demo.matches(r#"<ul class="sidebar-nav-list">"#).count(), 1, "one untitled list: {demo}");
        assert!(!demo.contains("sidebar-nav-icon") && !demo.contains("sidebar-nav-collapse"), "sections only: {demo}");
        for text in ["SidebarSection {", "title:", "Sidebar {"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
