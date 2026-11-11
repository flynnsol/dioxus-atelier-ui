use crate::registry::{self, Category};
use crate::routes::{nav, Route};
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// Whether a route is in the components section: `/components` and every registry entry's own page.
/// An unknown `/<category>/<slug>` is a not-found page, outside it.
fn in_components(route: &Route) -> bool {
    match route {
        Route::Components {} => true,
        Route::ComponentPage { category, slug } => registry::find(category, slug).is_some(),
        _ => false,
    }
}

/// Page frame: skip link, header with navigation, palette picker and theme toggle, content, footer.
/// The components section adds the sidebar beside the content; other pages take the full width.
#[component]
pub fn Shell() -> Element {
    let route = use_route::<Route>();
    let search = use_signal(|| false);
    let sidebar = in_components(&route);
    // The router marks a link current only on its exact URL, so Components is marked by hand on the pages under it.
    let section_current = |to: &Route| (sidebar && *to == Route::Components {} && route != Route::Components {}).then_some("page");
    rsx! {
        a { class: "skip-link", href: "#main", "Skip to content" }
        Nav {
            label: "Primary",
            brand: rsx! { Link { class: "brand", to: Route::Home {}, "Atelier UI" } },
            actions: rsx! {
                crate::search::SearchButton { open: search }
                PalettePicker {}
                ThemeToggle {}
            },
            for (label, to) in nav() {
                li { key: "{label}",
                    Link { class: "link-draw", aria_current: section_current(&to), to: to, "{label}" }
                }
            }
        }
        div { class: if sidebar { "shell-body shell-body--sidebar" } else { "shell-body" },
            // Inside .shell-body so the dialog inherits --sidebar-top.
            crate::search::Palette { open: search }
            if sidebar {
                Sidebar {}
            }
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
///
/// This disclosure mirrors the library `Nav` menu (crates/atelier-ui/src/elements/nav.rs): toggle, Escape and
/// focus return must stay in sync with it until the behaviour is extracted into atelier-ui.
#[component]
fn Sidebar() -> Element {
    let mut open = use_signal(|| false);
    let mut send = move |input: SidebarInput| {
        let (next, focus_toggle) = sidebar_step(open(), input);
        open.set(next);
        if focus_toggle {
            document::eval("document.getElementById('sidebar-toggle')?.focus()");
        }
    };
    let (expanded, panel_class) = sidebar_attrs(open());
    rsx! {
        nav { class: "sidebar", aria_label: "Components",
            onkeydown: move |e: KeyboardEvent| send(if e.key() == Key::Escape { SidebarInput::Escape } else { SidebarInput::OtherKey }),
            button {
                class: "sidebar-toggle",
                id: "sidebar-toggle",
                r#type: "button",
                aria_expanded: expanded,
                aria_controls: "sidebar-panel",
                onclick: move |_| send(SidebarInput::Toggle),
                "Components"
                span { class: "select-chevron", aria_hidden: "true" }
            }
            div { class: panel_class, id: "sidebar-panel",
                onclick: move |_| send(SidebarInput::Choose),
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

/// What reaches the sidebar menu: the button, a click inside the panel (choosing a link), or a key.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SidebarInput {
    Toggle,
    Choose,
    Escape,
    OtherKey,
}

/// The menu's next open state, and whether focus goes back to the menu button.
fn sidebar_step(open: bool, input: SidebarInput) -> (bool, bool) {
    match input {
        SidebarInput::Toggle => (!open, false),
        SidebarInput::Choose => (false, false),
        SidebarInput::Escape => (false, open),
        SidebarInput::OtherKey => (open, false),
    }
}

/// The button's `aria-expanded` and the panel's class for an open state.
fn sidebar_attrs(open: bool) -> (&'static str, &'static str) {
    if open { ("true", "sidebar-panel is-open") } else { ("false", "sidebar-panel") }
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
    use super::{sidebar_attrs, sidebar_step, SidebarInput};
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
        let html = render_at("/components");
        let side = sidebar(&html);
        // Counted from the registry itself, so an entry whose category is missing from Category::ALL fails here.
        assert_eq!(side.matches("<li").count(), all().len(), "every entry is listed once: {side}");
        let mut distinct: Vec<Category> = Vec::new();
        for e in all() {
            if !distinct.contains(&e.category) {
                distinct.push(e.category);
            }
        }
        let groups: Vec<&str> = side.split(r#"class="sidebar-group""#).skip(1).collect();
        assert_eq!(groups.len(), distinct.len(), "one group per category in use: {side}");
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
        // The sidebar link, and the Components section in the primary nav.
        assert_eq!(html.matches(r#"aria-current="page""#).count(), 2, "{html}");
    }

    #[test]
    fn on_a_phone_the_sidebar_is_a_closed_menu_behind_a_button() {
        let html = render_at("/components");
        let at = html.find("sidebar-toggle").expect("a menu button");
        let button = &html[html[..at].rfind("<button").unwrap()..];
        let button = &button[..button.find('>').unwrap()];
        assert!(button.contains(r#"type="button""#) && button.contains(r#"aria-expanded="false""#), "{button}");
        assert!(button.contains(r#"aria-controls="sidebar-panel""#), "{button}");
        assert!(html.contains(r#"id="sidebar-panel""#), "the button controls the list");
        let css = include_str!("../assets/gallery.css");
        let block = css.split("Sidebar (DAU-131)").nth(1).expect("a sidebar block");
        assert!(declarations(block, ".sidebar-panel:not(.is-open)").contains("display:none"), "closed is out of the tab order");
        let wide = block.split("@media (min-width: 64rem)").nth(1).expect("a wide block");
        assert!(declarations(wide, ".sidebar-toggle").contains("display:none"), "{wide}");
        assert!(declarations(wide, ".sidebar-panel, .sidebar-panel:not(.is-open)").contains("display:block"), "{wide}");
    }

    const OTHER_PAGES: [&str; 8] = ["/", "/foundations", "/motion", "/hover", "/widgets", "/elements", "/nope", "/nope/nothing"];

    /// `/components` and every registry entry's own page.
    fn component_paths() -> Vec<String> {
        std::iter::once("/components".to_string()).chain(all().iter().map(|e| e.route().to_string())).collect()
    }

    #[test]
    fn the_sidebar_is_only_in_the_components_section() {
        for path in component_paths() {
            let html = render_at(&path);
            assert!(html.contains(r#"id="sidebar-panel""#), "{path} has no sidebar");
            assert!(html.contains(r#"class="shell-body shell-body--sidebar""#), "{path}");
        }
        for path in OTHER_PAGES {
            let html = render_at(path);
            assert!(!html.contains("sidebar"), "{path} has a sidebar");
            // The palette host stays in the shell body on every page.
            assert!(html.contains(r#"<div class="shell-body"><div class="palette-host""#), "{path}");
        }
    }

    #[test]
    fn without_a_sidebar_the_page_takes_the_full_width() {
        let css = include_str!("../assets/gallery.css");
        let block = css.split("Sidebar (DAU-131)").nth(1).expect("a sidebar block");
        let wide = block.split("@media (min-width: 64rem)").nth(1).expect("a wide block");
        assert!(declarations(wide, ".shell-body--sidebar").contains("grid-template-columns:16rem"), "{wide}");
        assert!(!wide.contains(".shell-body {"), "only the sidebar layout is a grid: {wide}");
    }

    /// The primary nav's Components link.
    fn components_link(html: &str) -> &str {
        let header = html.split("</header>").next().unwrap();
        let at = header.find(r#"href="/components""#).unwrap_or_else(|| panic!("no Components link: {header}"));
        let start = header[..at].rfind("<a").unwrap();
        &header[start..start + header[start..].find("</a>").unwrap()]
    }

    #[test]
    fn the_nav_marks_components_current_in_the_components_section_only() {
        for path in component_paths() {
            let html = render_at(&path);
            let link = components_link(&html);
            assert!(link.ends_with(">Components") && link.matches(r#"aria-current="page""#).count() == 1, "{path}: {link}");
        }
        for path in OTHER_PAGES {
            let html = render_at(path);
            assert!(!components_link(&html).contains("aria-current"), "{path}");
        }
    }

    /// The declarations of the first rule whose selector is exactly `selector`, with all whitespace removed.
    fn declarations(css: &str, selector: &str) -> String {
        let at = css.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &css[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].split_whitespace().collect()
    }

    #[test]
    fn the_rendered_closed_menu_matches_the_closed_attributes() {
        let html = render_at("/components");
        let (expanded, class) = sidebar_attrs(false);
        assert!(html.contains(&format!(r#"aria-expanded="{expanded}" aria-controls="sidebar-panel""#)), "{html}");
        assert!(html.contains(&format!(r#"<div class="{class}" id="sidebar-panel""#)), "{html}");
    }

    #[test]
    fn the_menu_button_opens_and_closes_the_panel() {
        let (open, focus) = sidebar_step(false, SidebarInput::Toggle);
        assert!(open && !focus);
        assert_eq!(sidebar_attrs(open), ("true", "sidebar-panel is-open"));
        assert_eq!(sidebar_step(true, SidebarInput::Toggle), (false, false));
    }

    #[test]
    fn choosing_a_link_closes_the_menu() {
        assert_eq!(sidebar_step(true, SidebarInput::Choose), (false, false));
        assert_eq!(sidebar_attrs(false), ("false", "sidebar-panel"));
    }

    #[test]
    fn escape_closes_an_open_menu_and_returns_focus_to_the_button() {
        assert_eq!(sidebar_step(true, SidebarInput::Escape), (false, true));
        // Closed already: nothing changes and focus stays where it is.
        assert_eq!(sidebar_step(false, SidebarInput::Escape), (false, false));
        assert_eq!(sidebar_step(true, SidebarInput::OtherKey), (true, false));
    }
}
