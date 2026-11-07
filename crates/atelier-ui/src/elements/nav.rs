use dioxus::core::current_scope_id;
use dioxus::prelude::*;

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
    children: Element,
) -> Element {
    let panel_id = format!("nav-panel-{}", current_scope_id().0);
    let mut open = use_signal(|| false);
    let panel_class = if open() { "nav-panel is-open" } else { "nav-panel" };
    let expanded = if open() { "true" } else { "false" };
    let toggle_id = format!("{panel_id}-toggle");
    rsx! {
        header {
            class: "nav",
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
