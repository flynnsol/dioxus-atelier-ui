use crate::routes::Route;
use dioxus::prelude::*;

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    rsx! {
        section { class: "hero container",
            h1 { "Page not found" }
            p { class: "hero-lede", "There is nothing at /{segments.join(\"/\")}." }
            Link { class: "btn btn--primary btn--arrow", to: Route::Home {},
                "Back to the gallery"
                span { class: "arrow", aria_hidden: "true", "→" }
            }
        }
    }
}
