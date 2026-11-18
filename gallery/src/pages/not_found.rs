use crate::routes::Route;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// The library Hero with the page's h1 and a way back, its text to the start as before it was a Hero (DAU-189).
#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    rsx! {
        Hero {
            title: "Page not found",
            lede: format!("There is nothing at /{}.", segments.join("/")),
            align: HeroAlign::Start,
            actions: rsx! {
                Button { variant: ButtonVariant::Primary, class: "btn--arrow", href: Route::Home {}.to_string(), onnavigate: move |_| { navigator().push(Route::Home {}); },
                    "Back to the gallery"
                    Arrow {}
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn not_found_is_a_library_hero_with_one_h1_and_a_primary_link_home() {
        let html = render_at("/nope/nothing");
        let main = html.split("<main").nth(1).expect("main");
        assert!(main.contains(r#"<section class="hero hero--centered hero--align-start container">"#), "{main}");
        assert_eq!(html.matches("<h1").count(), 1, "{html}");
        assert!(main.contains("<h1>Page not found</h1>") && main.contains(r#"<p class="hero-lede">There is nothing at /nope/nothing.</p>"#), "{main}");
        assert!(main.contains(r#"<a class="btn btn--primary btn--arrow" href="/">Back to the gallery<span class="arrow" aria-hidden="true">→</span></a>"#), "{main}");
    }
}
