use super::menu_icon;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<nav class="sidebar-nav sidebar-nav--collapsed" id="rail-sidebar""#;

pub const SNIPPET: &str = r#"SidebarItem { href: "/inbox", current: true,   // aria-current="page": bold, tinted, an accent bar
    icon: rsx! { svg { /* decorative, hidden from screen readers */ } },
    "Inbox"
}
SidebarItem { href: "/drafts", "Drafts" }        // text only
SidebarItem { href: "/sent", onnavigate: move |href| router.push(href), "Sent" }   // a plain click, routed

Sidebar { label: "Mail rail", collapsible: true, default_collapsed: true,   // icons only; labels stay the names
    SidebarSection { SidebarItem { href: "/inbox", icon: rsx! { svg { /* … */ } }, "Inbox" } }
    SidebarSection { SidebarItem { href: "/clients", "Clients" } }   // no icon: the rail shows "C"
}"#;

pub fn demo() -> Element {
    rsx! { SidebarItemDemo {} }
}

/// (name, icon path) of the mail demo.
const MAIL: [(&str, &str); 3] = [("Inbox", "M4 13l3-8h10l3 8v6H4zM4 13h5l1 2h4l1-2h5"), ("Drafts", "M5 19l1-4L16 5l3 3L9 18zM14 7l3 3"), ("Sent", "M4 12l16-8-6 16-2-6z")];

/// The text-only items of the mail demo.
const LABELS: [&str; 2] = ["Clients", "Receipts"];

/// Items in their states, with and without icons, and the same items in a rail where only the icons show.
#[component]
fn SidebarItemDemo() -> Element {
    let mut current = use_signal(|| "Inbox".to_string());
    rsx! {
        div { class: "sidebar-demo",
            Sidebar { id: "mail-sidebar", label: "Mail", sticky_top: "var(--sidebar-top)",
                SidebarSection { title: "Mailboxes",
                    for &(name, d) in MAIL.iter() {
                        SidebarItem { key: "{name}", href: "#main", current: current() == name, icon: menu_icon(d), onnavigate: move |_| current.set(name.to_string()), "{name}" }
                    }
                }
                SidebarSection { title: "Labels",
                    for name in LABELS {
                        SidebarItem { key: "{name}", href: "#main", current: current() == name, onnavigate: move |_| current.set(name.to_string()), "{name}" }
                    }
                }
            }
            Sidebar { id: "rail-sidebar", label: "Mail rail", toggle_label: "Mail (rail)", sticky_top: "var(--sidebar-top)", collapsible: true, default_collapsed: true,
                SidebarSection {
                    for &(name, d) in MAIL.iter() {
                        SidebarItem { key: "{name}", href: "#main", current: current() == name, icon: menu_icon(d), onnavigate: move |_| current.set(name.to_string()), "{name}" }
                    }
                }
                SidebarSection {
                    for name in LABELS {
                        SidebarItem { key: "{name}", href: "#main", current: current() == name, onnavigate: move |_| current.set(name.to_string()), "{name}" }
                    }
                }
            }
            div { class: "sidebar-demo-page",
                p { class: "sidebar-demo-title", "{current}" }
                p { class: "muted", "The current item is bold and tinted with an accent bar. Items lead with an icon or are text only; in the rail an item shows its icon, or its initial when it has none, and each label stays the link's name." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::demo_html;

    #[test]
    fn its_demo_shows_a_current_item_icons_text_only_items_and_a_rail() {
        let demo = demo_html("sidebar-item");
        assert!(demo.contains(r##"<a class="sidebar-nav-item" id="mail-sidebar-item-0" href="#main" aria-current="page"><span class="sidebar-nav-icon""##), "{demo}");
        assert!(
            demo.contains(r##"<a class="sidebar-nav-item" id="mail-sidebar-item-3" href="#main"><span class="sidebar-nav-initial" aria-hidden="true">C</span><span class="sidebar-nav-label">Clients</span></a>"##),
            "{demo}"
        );
        assert!(demo.contains(r#"<nav class="sidebar-nav sidebar-nav--collapsed" id="rail-sidebar""#), "the rail starts folded: {demo}");
        assert!(demo.contains(r#"<span class="sidebar-nav-initial" aria-hidden="true">R</span><span class="sidebar-nav-label">Receipts</span>"#), "{demo}");
        for text in ["SidebarItem {", "current: true", "icon:", "onnavigate:", "default_collapsed: true"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
