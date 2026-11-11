// The template shares its name with the route, so it goes by an alias here.
use crate::component_page::ComponentPage as Template;
use crate::layout::Shell;
use crate::pages::{Elements, Foundations, Home, HoverPage, Motion, NotFound, Widgets};
use crate::registry::{self, Category};
use dioxus::prelude::*;

#[derive(Routable, Clone, PartialEq, Debug)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Shell)]
        #[route("/")]
        Home {},
        #[route("/foundations")]
        Foundations {},
        #[route("/motion")]
        Motion {},
        #[route("/hover")]
        HoverPage {},
        #[route("/widgets")]
        Widgets {},
        #[route("/elements")]
        Elements {},
        // The components section's front door is its first entry, so the sidebar and the nav mark that page.
        // On load the router replaces `/components` with the entry's URL. In-app links target
        // `Route::components()` itself: a pushed `/components` would keep that URL, and the router marks
        // links current by URL. The macro takes a closure only.
        #[redirect("/components", || Route::components())]
        #[route("/:category/:slug")]
        ComponentPage { category: String, slug: String },
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

impl Route {
    /// Where `/components` and the Components links go: the first registry entry's page.
    /// With no entries, the not-found page.
    pub fn components() -> Route {
        match registry::all().first() {
            Some(first) => first.route(),
            None => Route::NotFound { segments: vec!["components".to_string()] },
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
    vec![("Components", Route::components()), ("Foundations", Route::Foundations {}), ("Motion", Route::Motion {}), ("Hover", Route::HoverPage {}), ("Widgets", Route::Widgets {}), ("Elements", Route::Elements {})]
}

/// A component's own page, from the registry, with its live demo and code. Unknown paths show the not-found page.
#[component]
fn ComponentPage(category: String, slug: String) -> Element {
    let Some(entry) = registry::find(&category, &slug) else {
        return rsx! { NotFound { segments: vec![category, slug] } };
    };
    let (demo, code) = match crate::pages::demo(entry.category, entry.slug) {
        // The demo slot lays its children out in a wrapping row, so the demo takes the full width of it.
        Some(own) => (rsx! { div { class: "component-page-demo-fill", {own.view} } }, Some(own.code)),
        // Still shown on its category's long page; its code example is shown here already.
        // Temporary: goes once every category has its own demos (DAU-147 to DAU-149).
        None => (rsx! {
            Link { class: "btn btn--ghost btn--arrow", to: entry.category.page(),
                "See it on the {entry.category.label()} page"
                span { class: "arrow", aria_hidden: "true", "→" }
            }
        }, crate::snippets::snippet(entry.slug)),
    };
    let (prev, next) = registry::neighbours(entry);
    let (prev, next) = (prev.map(crate::component_page::PageLink::of), next.map(crate::component_page::PageLink::of));
    rsx! { Template { title: entry.name, summary: entry.summary, demo, code, prev, next } }
}

/// A category's components, each linked to its own page. Served at the category's old long-page URL.
#[component]
pub fn CategoryIndex(category: Category) -> Element {
    let entries = registry::all().iter().filter(move |e| e.category == category);
    rsx! {
        section { class: "section container",
            h1 { class: "page-title", "{category.label()}" }
            div { class: "grid-3",
                for entry in entries {
                    Link { key: "{entry.slug}", class: "card", to: entry.route(),
                        h3 { "{entry.name}" }
                        p { class: "muted", "{entry.summary}" }
                    }
                }
            }
        }
    }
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
    fn only_registry_entry_pages_are_in_the_components_section() {
        assert!(all().iter().all(|e| e.route().in_components()));
        let unknown = Route::ComponentPage { category: "nope".into(), slug: "nothing".into() };
        assert!(!unknown.in_components() && !(Route::Home {}).in_components());
    }
}
