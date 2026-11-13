use dioxus::core::current_scope_id;
use dioxus::prelude::*;

/// How a [`Nav`] looks from 48rem. On a phone every variant is the brand, the actions and a menu button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavVariant {
    /// A full-width frosted bar: the brand at the start, the links and actions at the end.
    #[default]
    Bar,
    /// The brand in the middle, the links before it and `end_links` after it, the actions in a column of their own
    /// at the end (the brand is centred in the space before them). Needs CSS subgrid; without it, the bar's layout.
    /// The focus order is the DOM's, not the visual one: the brand first, then the links before it, the links after
    /// it and the actions. So the brand is reached before the links shown to its left; keep it a plain home link.
    Centered,
    /// A rounded pill on a raised surface with a shadow, held clear of the page's edges.
    Floating,
    /// No glass: a bar on the page colour over a strong rule, small uppercase links and an accent bar under the
    /// current one. Pair it with a call-to-action button in `actions`.
    Minimal,
}

impl NavVariant {
    /// The header's classes.
    pub fn class(self) -> &'static str {
        match self {
            NavVariant::Bar => "nav",
            NavVariant::Centered => "nav nav--centered",
            NavVariant::Floating => "nav nav--floating",
            NavVariant::Minimal => "nav nav--minimal",
        }
    }
}

/// A site header: the brand, a list of links, and optional actions (a theme toggle, a button).
///
/// Wide screens show the links in a row. Narrow screens hide them behind a menu button that says
/// whether the menu is open (`aria-expanded`) and which element it controls. Escape closes the menu
/// and returns focus to the button; choosing a link closes it. The links are not focusable while the
/// menu is closed. Pass each link as an `li` so the router link of your choice can be used.
#[component]
pub fn Nav(
    /// Names the navigation landmark, for example "Primary".
    label: String,
    brand: Element,
    #[props(default = rsx! {})] actions: Element,
    /// The look from 48rem; see [`NavVariant`].
    #[props(default)]
    variant: NavVariant,
    /// More links, as `li`s, in a second list after the first, in the same landmark: after the brand when
    /// [`NavVariant::Centered`], so the links sit either side of it; below the first list on a phone.
    #[props(default)]
    end_links: Option<Element>,
    children: Element,
) -> Element {
    let panel_id = format!("nav-panel-{}", current_scope_id().0);
    let mut open = use_signal(|| false);
    let panel_class = if open() { "nav-panel is-open" } else { "nav-panel" };
    let expanded = if open() { "true" } else { "false" };
    let toggle_id = format!("{panel_id}-toggle");
    rsx! {
        header {
            class: variant.class(),
            onkeydown: {
                let toggle_id = toggle_id.clone();
                move |e: KeyboardEvent| {
                    if e.key() == Key::Escape && open() {
                        open.set(false);
                        // The menu button is where focus belongs once the menu has gone.
                        document::eval(&format!("document.getElementById('{toggle_id}')?.focus()"));
                    }
                }
            },
            div { class: "container nav-inner",
                div { class: "nav-brand", {brand} }
                button {
                    class: "nav-toggle",
                    id: "{toggle_id}",
                    r#type: "button",
                    aria_label: "Menu",
                    aria_expanded: "{expanded}",
                    aria_controls: "{panel_id}",
                    onclick: move |_| open.toggle(),
                    span { class: "nav-toggle-bars", aria_hidden: "true" }
                }
                nav { class: "{panel_class}", id: "{panel_id}", aria_label: "{label}",
                    // Choosing a link closes the menu.
                    ul { class: "nav-list", onclick: move |_| open.set(false), {children} }
                    if let Some(end) = end_links {
                        ul { class: "nav-list nav-list--end", onclick: move |_| open.set(false), {end} }
                    }
                }
                div { class: "nav-actions", {actions} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn it_is_a_labelled_navigation_landmark_with_a_list_of_links() {
        fn app() -> Element {
            rsx! { Nav { label: "Primary", brand: rsx! { a { href: "/", "Home" } }, li { a { href: "/a", "A" } } li { a { href: "/b", "B" } } } }
        }
        let html = render(app);
        assert!(html.contains("<header"), "{html}");
        assert!(html.contains(r#"<nav class="nav-panel" id=""#) || html.contains(r#"aria-label="Primary""#), "{html}");
        assert!(html.contains(r#"aria-label="Primary""#), "{html}");
        assert_eq!(html.matches("<li>").count(), 2, "{html}");
        assert!(html.contains("<ul") && html.contains(r#"href="/a""#), "{html}");
    }

    #[test]
    fn the_menu_button_is_closed_and_controls_the_panel() {
        fn app() -> Element {
            rsx! { Nav { label: "Primary", brand: rsx! { "Brand" }, li { "A" } } }
        }
        let html = render(app);
        assert!(html.contains(r#"aria-expanded="false""#), "{html}");
        let at = html.find(r#"aria-controls=""#).expect("aria-controls") + 15;
        let id = &html[at..at + html[at..].find('"').unwrap()];
        assert!(html.contains(&format!(r#"id="{id}""#)), "the panel id {id} must exist: {html}");
        assert!(html.contains(r#"aria-label="Menu""#) && html.contains(r#"type="button""#), "{html}");
        assert!(!html.contains("is-open"), "closed to begin with: {html}");
    }

    #[test]
    fn brand_and_actions_are_shown() {
        fn app() -> Element {
            rsx! { Nav { label: "Primary", brand: rsx! { span { id: "b", "Atelier" } }, actions: rsx! { span { id: "x", "Act" } }, li { "A" } } }
        }
        let html = render(app);
        assert!(html.contains(r#"id="b""#) && html.contains(r#"id="x""#), "{html}");
    }

    #[test]
    fn the_default_bar_is_unchanged_and_each_variant_adds_its_own_class() {
        fn bar() -> Element {
            rsx! { Nav { label: "Primary", brand: rsx! { "B" }, li { "A" } } }
        }
        let html = render(bar);
        assert!(html.starts_with(r#"<header class="nav">"#), "{html}");
        assert!(!html.contains("nav-list--end"), "no end list unless asked: {html}");
        for (variant, class) in [(NavVariant::Centered, "nav nav--centered"), (NavVariant::Floating, "nav nav--floating"), (NavVariant::Minimal, "nav nav--minimal")] {
            assert_eq!(variant.class(), class);
        }
        assert_eq!(NavVariant::default().class(), "nav");
    }

    #[test]
    fn centred_links_split_into_a_start_and_an_end_list_inside_the_one_landmark() {
        fn app() -> Element {
            rsx! {
                Nav { label: "Primary", variant: NavVariant::Centered, brand: rsx! { "B" },
                    end_links: rsx! { li { a { href: "/c", "C" } } },
                    li { a { href: "/a", "A" } }
                }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<header class="nav nav--centered">"#), "{html}");
        let nav = &html[html.find("<nav").unwrap()..html.find("</nav>").unwrap()];
        assert!(nav.contains(r#"<ul class="nav-list"><li><a href="/a">A</a></li></ul><ul class="nav-list nav-list--end"><li><a href="/c">C</a></li></ul>"#), "{nav}");
    }

    #[test]
    fn its_variants_are_styled_from_tokens_at_both_widths() {
        let floating = declarations(".nav--floating");
        assert!(floating.contains("box-shadow") && floating.contains("var(--radius-card)"), "a rounded card on a phone: {floating}");
        assert!(wide().contains(".nav--floating { border-radius: var(--radius-pill); }"), "a pill from 48rem");
        // The phone bar beside the current minimal link follows the writing direction.
        let current = declarations(".nav--minimal .nav-list a[aria-current=\"page\"]");
        assert!(current.contains("border-inline-start: var(--space-1) solid var(--color-accent)") && !current.contains("box-shadow"), "{current}");
    }

    #[test]
    fn centred_gives_the_brand_more_room_than_a_link_gap_and_the_actions_their_own_column() {
        let css = crate::styles::COMPONENTS_SRC;
        let centred = css.split("@supports (grid-template-columns: subgrid) {").nth(1).expect("centred only where subgrid works");
        let rule = |sel: &str| centred.split(&format!("{sel} {{")).nth(1).unwrap_or_else(|| panic!("{sel}")).split('}').next().unwrap().to_string();
        let columns = rule(".nav.nav--centered .nav-inner");
        assert!(columns.contains("minmax(max-content, 1fr) auto minmax(max-content, 1fr) auto"), "{columns}");
        assert!(rule(".nav--centered .nav-brand").contains("padding-inline: var(--space-8)"), "more than the links' --space-6 gap");
        assert!(declarations(".nav-list").contains("display: flex") && wide().contains("gap: var(--space-6)"));
        assert!(rule(".nav--centered .nav-actions").contains("grid-column: 4"));
        assert!(rule(".nav--centered .nav-list--end").contains("grid-column: 3"));
    }

    /// The declarations of the first rule for `selector` that starts a line.
    fn declarations(selector: &str) -> String {
        let css = crate::styles::COMPONENTS_SRC;
        let at = css.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &css[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    /// The Nav section's 48rem block.
    fn wide() -> &'static str {
        let css = crate::styles::COMPONENTS_SRC;
        let nav = &css[css.find("/* Nav variants").expect("Nav variants")..];
        let wide = &nav[nav.find("@media (min-width: 48rem) {").unwrap()..];
        &wide[..wide.find("\n}").unwrap()]
    }

    #[test]
    fn two_navs_never_share_the_panel_id() {
        fn app() -> Element {
            rsx! {
                Nav { label: "One", brand: rsx! { "a" }, li { "A" } }
                Nav { label: "Two", brand: rsx! { "b" }, li { "B" } }
            }
        }
        let html = render(app);
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let mut s = ids.clone();
        s.sort();
        s.dedup();
        assert_eq!(s.len(), ids.len(), "duplicate ids: {ids:?}");
    }
}
