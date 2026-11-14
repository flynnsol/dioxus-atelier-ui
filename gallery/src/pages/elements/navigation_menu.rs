use super::menu_icon;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<nav class="navigation-menu navigation-menu--underline" id="site-menu""#;

pub const SNIPPET: &str = r#"NavigationMenu { label: "Main",   // names the nav landmark; a row from 48rem, a disclosure list below
    variant: NavigationMenuStyle::Underline,   // Plain (default), Underline, Pill or Segmented
    NavigationTrigger { label: "Components",   // a button: click, Enter, Space or the down arrow opens its panel
        NavigationPanel {
            div { class: "navigation-menu-group",
                NavigationLinkCard { href: "/button", title: "Button", description: "Actions in three variants" }
            }
        }
    }
    NavigationItem { href: "/pricing", current: true, "Pricing" }   // the current link: an accent bar under it
}   // Escape returns focus to the trigger; Left and Right move along the row; one panel open at a time
NavigationMenu { label: "Account", variant: NavigationMenuStyle::Pill, /* the current one filled with the accent */ }
NavigationMenu { label: "Views", variant: NavigationMenuStyle::Segmented, /* the current one a raised tile */ }"#;

pub fn demo() -> Element {
    rsx! { NavigationMenuDemo {} }
}

/// One menu of the style demo: two triggers with panels and a plain, current link. All three share it, so only the
/// style differs.
fn styled_menu(id: &'static str, label: &'static str, variant: NavigationMenuStyle) -> Element {
    rsx! {
        NavigationMenu { id, label, variant,
            NavigationTrigger { label: "Components",
                NavigationPanel {
                    featured: rsx! {
                        p { class: "navigation-menu-group-title", "New" }
                        p { strong { "Popover and Drawer" } }
                        p { class: "muted", "Anchored panels and edge sheets, keyboard ready." }
                        a { href: "/elements/popover", "See what is new" }
                    },
                    div { class: "navigation-menu-group",
                        p { class: "navigation-menu-group-title", "Inputs" }
                        NavigationLinkCard { href: "/elements/button", title: "Button", description: "Actions in three variants", icon: menu_icon("M4 8h16v8H4zM8 12h8") }
                        NavigationLinkCard { href: "/elements/field", title: "Field", description: "Labels, hints and errors", icon: menu_icon("M4 6h16M4 12h10M4 18h7") }
                    }
                    div { class: "navigation-menu-group",
                        p { class: "navigation-menu-group-title", "Feedback" }
                        NavigationLinkCard { href: "/elements/alert", title: "Alert", description: "Inline status messages", icon: menu_icon("M12 4l9 16H3zM12 10v4M12 17v.5") }
                        NavigationLinkCard { href: "/elements/toast-region", title: "Toast", description: "Notes that go by themselves", icon: menu_icon("M5 5h14v10H9l-4 4z") }
                    }
                }
            }
            NavigationTrigger { label: "Guides",
                NavigationPanel {
                    div { class: "navigation-menu-group",
                        NavigationLinkCard { href: "/foundations/theme-provider", title: "Theming", description: "Light, dark and seven palettes" }
                        NavigationLinkCard { href: "/motion/reveal", title: "Motion", description: "Reveals that respect reduced motion" }
                    }
                }
            }
            NavigationItem { href: "/elements/navigation-menu", current: true, "Overview" }
        }
    }
}

/// The same menu in the underline, pill and segmented styles.
#[component]
fn NavigationMenuDemo() -> Element {
    rsx! {
        div { class: "nav-demo-stack nav-demo-room nav-demo-room--menus", "data-navigation-bounds": "true",
            p { class: "muted", "Rest the pointer on a trigger, click it, or focus it and press Enter or the down arrow. Escape returns to the trigger; the arrows move along the row. Below 48rem each becomes a list that opens in place." }
            p { class: "nav-demo-caption", "Underline: an accent bar under the current link" }
            {styled_menu("site-menu", "Example menu", NavigationMenuStyle::Underline)}
            p { class: "nav-demo-caption", "Pill: the current link filled with the accent" }
            {styled_menu("pill-menu", "Example pill menu", NavigationMenuStyle::Pill)}
            p { class: "nav-demo-caption", "Segmented: the current link a raised tile" }
            {styled_menu("boxed-menu", "Example segmented menu", NavigationMenuStyle::Segmented)}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_navigation_menu_that_matches_its_example() {
        let html = render_at("/elements/navigation-menu");
        assert!(html.contains(r#"<nav class="navigation-menu navigation-menu--underline" id="site-menu" aria-label="Example menu" data-state="closed">"#), "{html}");
        assert!(html.contains(r#"<nav class="navigation-menu navigation-menu--pill" id="pill-menu""#), "{html}");
        assert!(html.contains(r#"<nav class="navigation-menu navigation-menu--segmented" id="boxed-menu""#), "{html}");
        assert!(html.contains(r#"type="button" aria-expanded="false" aria-controls="site-menu-panel-0""#), "{html}");
        assert!(html.contains(r#"class="navigation-menu-featured""#) && html.contains(r#"class="navigation-link-card-icon""#), "{html}");
        for text in ["NavigationMenu {", "NavigationItem {", "NavigationTrigger {", "NavigationPanel {", "NavigationLinkCard {", "NavigationMenuStyle::Underline", "NavigationMenuStyle::Pill", "NavigationMenuStyle::Segmented"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
