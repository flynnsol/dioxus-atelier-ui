// The template shares its name with the route, so it goes by an alias here.
use crate::component_page::ComponentPage as Template;
use crate::layout::Shell;
use crate::pages::{Home, NotFound};
use crate::registry::{self, Category};
use dioxus::prelude::*;

#[derive(Routable, Clone, PartialEq, Debug)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Shell)]
        #[route("/")]
        Home {},
        // The components section's front door is its first entry, so the sidebar and the nav mark that page.
        // On load the router replaces `/components` with the entry's URL. In-app links target
        // `Route::components()` itself: a pushed `/components` would keep that URL, and the router marks
        // links current by URL. The macro takes a closure only, and spells out `components()` so clippy sees no
        // redundant closure.
        #[redirect("/components", || Route::first_where(|_| true, "components"))]
        // The old long category pages are gone: each URL opens its category's first entry the same way.
        #[redirect("/foundations", || Route::first_of(Category::Foundations))]
        #[redirect("/motion", || Route::first_of(Category::Motion))]
        #[redirect("/hover", || Route::first_of(Category::Hover))]
        #[redirect("/widgets", || Route::first_of(Category::Widgets))]
        #[redirect("/elements", || Route::first_of(Category::Elements))]
        #[route("/:category/:slug")]
        ComponentPage { category: String, slug: String },
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

impl Route {
    /// Where `/components` and the Components links go: the first registry entry's page.
    /// With no entries, the not-found page.
    pub fn components() -> Route {
        Self::first_where(|_| true, "components")
    }

    /// Where a category's URL (`/<category>`) goes: its first registry entry's page. With none, the not-found page.
    pub fn first_of(category: Category) -> Route {
        Self::first_where(|e| e.category == category, category.slug())
    }

    /// The page of the first registry entry that `matches`, or the not-found page for `/<path>`.
    fn first_where(matches: impl Fn(&registry::Entry) -> bool, path: &str) -> Route {
        match registry::all().iter().find(|e| matches(e)) {
            Some(first) => first.route(),
            None => Route::NotFound { segments: vec![path.to_string()] },
        }
    }

    /// Whether this route is in the components section: a registry entry's own page, found the same way
    /// `ComponentPage` finds it. An unknown `/<category>/<slug>` is a not-found page, outside it.
    pub fn in_components(&self) -> bool {
        match self {
            Route::ComponentPage { category, slug } => registry::find(category, slug).is_some(),
            _ => false,
        }
    }
}

/// Primary navigation: label and destination.
pub fn nav() -> Vec<(&'static str, Route)> {
    vec![("Home", Route::Home {}), ("Components", Route::components())]
}

/// Whether a click is a plain left click, which the router takes; one with a modifier key or another button (a new
/// tab, a new window) is left to the browser, as the router's own `Link` leaves it. Lock keys (Caps Lock, Num Lock)
/// are not modifiers here.
fn plain_click(button: Option<dioxus::html::input_data::MouseButton>, modifiers: Modifiers) -> bool {
    let held = Modifiers::CONTROL | Modifiers::SHIFT | Modifiers::ALT | Modifiers::META;
    button.is_none_or(|b| b == dioxus::html::input_data::MouseButton::Primary) && !modifiers.intersects(held)
}

/// The click handler of a library `Button` link to `to` (its `href`), so it opens `to` through the router, without a
/// reload, as `Link` does. Called in the component's body, where the router's navigator is.
pub fn follow(to: Route) -> impl FnMut(MouseEvent) + 'static {
    let navigator = navigator();
    move |e: MouseEvent| {
        if plain_click(e.trigger_button(), e.modifiers()) {
            e.prevent_default();
            navigator.push(to.clone());
        }
    }
}

/// A component's own page, from the registry, with its live demo and code. Unknown paths show the not-found page.
#[component]
fn ComponentPage(category: String, slug: String) -> Element {
    let Some(entry) = registry::find(&category, &slug) else {
        return rsx! { NotFound { segments: vec![category, slug] } };
    };
    let own = crate::pages::find(entry.category, entry.slug);
    let code = own.map(|o| o.snippet);
    // The demo slot lays its children out in a wrapping row, so the demo takes the full width of it.
    let demo = own.map(|o| rsx! { div { class: "component-page-demo-fill", {(o.demo)()} } });
    let (prev, next) = registry::neighbours(entry);
    let (prev, next) = (prev.map(crate::component_page::PageLink::of), next.map(crate::component_page::PageLink::of));
    rsx! { Template { title: entry.name, summary: entry.summary, demo, code, prev, next } }
}

#[cfg(test)]
mod tests {
    use super::Route;
    use crate::registry::all;

    #[test]
    fn components_redirects_to_the_first_entry() {
        assert_eq!("/components".parse::<Route>().ok(), all().first().map(|e| e.route()));
        assert_eq!(Some(Route::components()), all().first().map(|e| e.route()));
    }

    #[test]
    fn every_category_url_redirects_to_its_first_entry() {
        use crate::registry::Category;
        // Built from Category::ALL, so a new category without a redirect fails here.
        for category in Category::ALL {
            let url = format!("/{}", category.slug());
            let first = all().iter().find(|e| e.category == category).expect("a non-empty category");
            assert_eq!(url.parse::<Route>().ok(), Some(first.route()), "{url}");
            assert_eq!(Route::first_of(category), first.route(), "{url}");
            let html = crate::testing::render_at(&url);
            assert_eq!(html.matches("<h1").count(), 1, "{url}");
            assert!(html.contains(&format!(">{}</h1>", first.name)), "{url} does not show {}: {html}", first.name);
            assert!(html.contains(r#"id="sidebar-panel""#), "{url} has no sidebar");
        }
    }

    #[test]
    fn with_no_matching_entry_the_first_entry_route_is_not_found() {
        assert_eq!(Route::first_where(|_| false, "gone"), Route::NotFound { segments: vec!["gone".to_string()] });
    }

    #[test]
    fn the_nav_lists_only_home_and_components() {
        assert_eq!(super::nav(), vec![("Home", Route::Home {}), ("Components", Route::components())]);
        let html = crate::testing::render_at("/");
        let header = html.split("</header>").next().unwrap();
        let link = |href: String, label: &str| header.split("<a ").any(|a| a.contains(&format!(r#"href="{href}""#)) && a.contains(&format!(">{label}</a>")));
        assert!(link("/".into(), "Home"), "no Home link: {header}");
        assert!(link(Route::components().to_string(), "Components"), "no Components link: {header}");
        for old in ["/foundations", "/motion", "/hover", "/widgets", "/elements"] {
            assert!(!header.contains(&format!(r#"href="{old}""#)), "the nav still links {old}");
        }
    }

    #[test]
    fn a_button_link_follows_only_a_plain_left_click() {
        use dioxus::html::input_data::MouseButton;
        use dioxus::prelude::Modifiers;
        assert!(super::plain_click(Some(MouseButton::Primary), Modifiers::empty()));
        assert!(super::plain_click(None, Modifiers::empty()), "a keyboard Enter has no button");
        assert!(!super::plain_click(Some(MouseButton::Auxiliary), Modifiers::empty()));
        assert!(!super::plain_click(Some(MouseButton::Primary), Modifiers::CONTROL));
        assert!(!super::plain_click(Some(MouseButton::Primary), Modifiers::META));
        assert!(!super::plain_click(Some(MouseButton::Primary), Modifiers::SHIFT), "Shift opens a new window");
        assert!(!super::plain_click(Some(MouseButton::Primary), Modifiers::ALT), "Alt downloads");
        assert!(super::plain_click(Some(MouseButton::Primary), Modifiers::CAPS_LOCK | Modifiers::NUM_LOCK), "a lock key is not held");
        assert!(!super::plain_click(Some(MouseButton::Primary), Modifiers::CAPS_LOCK | Modifiers::CONTROL));
    }

    #[test]
    fn typography_has_its_own_page() {
        let entry = crate::registry::find("elements", "typography").expect("a Typography entry");
        assert_eq!(entry.name, "Typography");
        let html = crate::testing::render_at("/elements/typography");
        assert!(html.contains(">Typography</h1>") && html.contains(r#"class="prose""#), "{html}");
    }

    #[test]
    fn only_registry_entry_pages_are_in_the_components_section() {
        assert!(all().iter().all(|e| e.route().in_components()));
        let unknown = Route::ComponentPage { category: "nope".into(), slug: "nothing".into() };
        assert!(!unknown.in_components() && !(Route::Home {}).in_components());
    }
}
