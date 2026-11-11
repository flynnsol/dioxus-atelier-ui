use crate::registry::{self, Category};
use crate::routes::{nav, Route};
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// Page frame: skip link, header with navigation, palette picker and theme toggle, sidebar and content, footer.
#[component]
pub fn Shell() -> Element {
    let route = use_route::<Route>();
    rsx! {
        a { class: "skip-link", href: "#main", "Skip to content" }
        Nav {
            label: "Primary",
            brand: rsx! { Link { class: "brand", to: Route::Home {}, "Atelier UI" } },
            actions: rsx! {
                PalettePicker {}
                ThemeToggle {}
            },
            for (label, to) in nav() {
                li { key: "{label}",
                    Link { class: "link-draw", to: to, "{label}" }
                }
            }
        }
        div { class: "shell-body",
            Sidebar {}
            main { id: "main", tabindex: "-1",
                // Keyed by route so the page-in animation replays on navigation.
                div { class: "page", key: "{route}", Outlet::<Route> {} }
            }
        }
        Footer {
            brand: rsx! {
                p { class: "brand", "Atelier UI" }
                p { class: "muted", "Components for Dioxus, designed with the Atelier skills." }
            },
        }
    }
}

/// Every registry entry, grouped by category. The router link marks the current page with `aria-current`.
/// Below 64rem the list hides behind a button; Escape closes it and returns focus to the button, and choosing
/// a link closes it. While closed the list is `display: none`, so its links are out of the tab order.
#[component]
fn Sidebar() -> Element {
    let mut open = use_signal(|| false);
    let close_on_escape = move |e: KeyboardEvent| {
        if e.key() == Key::Escape && open() {
            open.set(false);
            document::eval("document.getElementById('sidebar-toggle')?.focus()");
        }
    };
    rsx! {
        nav { class: "sidebar", aria_label: "Components", onkeydown: close_on_escape,
            button {
                class: "sidebar-toggle",
                id: "sidebar-toggle",
                r#type: "button",
                aria_expanded: if open() { "true" } else { "false" },
                aria_controls: "sidebar-panel",
                onclick: move |_| open.toggle(),
                "Components"
                span { class: "select-chevron", aria_hidden: "true" }
            }
            div { class: if open() { "sidebar-panel is-open" } else { "sidebar-panel" }, id: "sidebar-panel",
                onclick: move |_| open.set(false),
                for category in Category::ALL {
                    div { class: "sidebar-group", key: "{category.slug()}",
                        p { class: "sidebar-heading", id: "sidebar-{category.slug()}", "{category.label()}" }
                        ul { class: "sidebar-list", aria_labelledby: "sidebar-{category.slug()}",
                            for entry in registry::all().iter().filter(|e| e.category == category) {
                                li { key: "{entry.slug}",
                                    Link { class: "sidebar-link", to: entry.route(), "{entry.name}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Chooses one of the seven Atelier palettes. The current accent is drawn as a swatch; the name shows from 64rem.
#[component]
fn PalettePicker() -> Element {
    let theme = use_theme();
    let options: Vec<SelectOption> = Palette::ALL.iter().map(|p| SelectOption::new(p.as_str(), p.label())).collect();
    rsx! {
        Select {
            id: "palette-picker",
            class: "palette-picker",
            aria_label: "Palette",
            options,
            value: theme.palette().as_str(),
            leading: rsx! { span { class: "palette-swatch" } },
            oninput: move |v: String| theme.set_palette(Palette::parse(&v)),
        }
    }
}

#[component]
fn ThemeToggle() -> Element {
    let theme = use_theme();
    let dark = theme.resolved() == Resolved::Dark;
    let label = if dark { "Switch to light theme" } else { "Switch to dark theme" };
    rsx! {
        button {
            class: "btn theme-toggle",
            r#type: "button",
            aria_label: label,
            onclick: move |_| theme.toggle(),
            span { class: "icon-pop", aria_hidden: "true", if dark { "☀" } else { "☾" } }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::{all, Category};
    use crate::testing::render_at;

    /// The sidebar's HTML, from its landmark to its end.
    fn sidebar(html: &str) -> &str {
        let at = html.find(r#"aria-label="Components""#).unwrap_or_else(|| panic!("no sidebar: {html}"));
        let rest = &html[at..];
        &rest[..rest.find("</nav>").unwrap()]
    }

    #[test]
    fn the_sidebar_lists_every_registry_entry_under_its_category() {
        let html = render_at("/");
        let side = sidebar(&html);
        let groups: Vec<&str> = side.split(r#"class="sidebar-group""#).skip(1).collect();
        assert_eq!(groups.len(), Category::ALL.len(), "{side}");
        for (category, group) in Category::ALL.iter().zip(groups) {
            assert!(group.contains(&format!(">{}<", category.label())), "{group}");
            let entries: Vec<_> = all().iter().filter(|e| e.category == *category).collect();
            assert_eq!(group.matches("<li").count(), entries.len(), "{group}");
            for entry in entries {
                assert!(group.contains(&format!(r#"href="{}""#, entry.route())), "{} missing from {}", entry.name, category.label());
            }
        }
    }

    #[test]
    fn the_current_component_page_is_marked_in_the_sidebar() {
        let html = render_at("/elements/button");
        let side = sidebar(&html);
        assert_eq!(side.matches(r#"aria-current="page""#).count(), 1, "{side}");
        let link = side.split("<a").find(|a| a.contains(r#"href="/elements/button""#)).unwrap();
        assert!(link.contains(r#"aria-current="page""#), "{link}");
        assert_eq!(html.matches(r#"aria-current="page""#).count(), 1, "only one current page in all");
    }

    #[test]
    fn on_a_phone_the_sidebar_is_a_closed_menu_behind_a_button() {
        let html = render_at("/");
        let at = html.find("sidebar-toggle").expect("a menu button");
        let button = &html[html[..at].rfind("<button").unwrap()..];
        let button = &button[..button.find('>').unwrap()];
        assert!(button.contains(r#"type="button""#) && button.contains(r#"aria-expanded="false""#), "{button}");
        assert!(button.contains(r#"aria-controls="sidebar-panel""#), "{button}");
        assert!(html.contains(r#"id="sidebar-panel""#), "the button controls the list");
        let css = include_str!("../assets/gallery.css");
        let block = css.split("/* ---------- Sidebar (DAU-131) ---------- */").nth(1).expect("a sidebar block");
        assert!(block.contains(".sidebar-panel:not(.is-open) { display: none; }"), "closed is out of the tab order");
        let wide = block.split("@media (min-width: 64rem) {").nth(1).expect("a wide block");
        assert!(wide.contains(".sidebar-toggle { display: none; }") && wide.contains(".sidebar-panel"), "{wide}");
    }
}
