use crate::layout::Shell;
use crate::pages::{Elements, Foundations, Home, HoverPage, Motion, NotFound, Widgets};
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
        #[route("/:category/:slug")]
        ComponentPage { category: String, slug: String },
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

/// Primary navigation: label and destination.
pub fn nav() -> Vec<(&'static str, Route)> {
    vec![("Foundations", Route::Foundations {}), ("Motion", Route::Motion {}), ("Hover", Route::HoverPage {}), ("Widgets", Route::Widgets {}), ("Elements", Route::Elements {})]
}

/// A component's own page, from the registry. Unknown paths show the not-found page.
#[component]
fn ComponentPage(category: String, slug: String) -> Element {
    let Some(entry) = crate::registry::find(&category, &slug) else {
        return rsx! { NotFound { segments: vec![category, slug] } };
    };
    let label = entry.category.label();
    rsx! {
        section { class: "hero container",
            p { class: "muted", "{label}" }
            h1 { "{entry.name}" }
            p { class: "hero-lede", "{entry.summary}" }
            Link { class: "btn btn--ghost btn--arrow", to: entry.category.page(),
                "See it on the {label} page"
                span { class: "arrow", aria_hidden: "true", "→" }
            }
        }
    }
}
