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
        #[route("/components")]
        Components {},
        #[route("/:category/:slug")]
        ComponentPage { category: String, slug: String },
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

/// Primary navigation: label and destination.
pub fn nav() -> Vec<(&'static str, Route)> {
    vec![("Components", Route::Components {}), ("Foundations", Route::Foundations {}), ("Motion", Route::Motion {}), ("Hover", Route::HoverPage {}), ("Widgets", Route::Widgets {}), ("Elements", Route::Elements {})]
}

/// The components section's front door: the first registry entry's page, beside the sidebar.
#[component]
fn Components() -> Element {
    let first = &registry::all()[0];
    rsx! { ComponentPage { category: first.category.slug().to_string(), slug: first.slug.to_string() } }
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
        // Still shown on its category's long page.
        None => (rsx! {
            Link { class: "btn btn--ghost btn--arrow", to: entry.category.page(),
                "See it on the {entry.category.label()} page"
                span { class: "arrow", aria_hidden: "true", "→" }
            }
        }, None),
    };
    rsx! { Template { title: entry.name, summary: entry.summary, demo, code } }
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
