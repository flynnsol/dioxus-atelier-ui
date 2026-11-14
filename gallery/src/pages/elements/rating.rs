use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="rating-demo""#;

pub const SNIPPET: &str = r#"let mut stars = use_signal(|| 3u8);

Rating {
    label: "Your rating",                 // the radio group's name
    value: stars() as f64,
    onchange: move |v: u8| stars.set(v),  // a click, Enter or Space, the arrows, Home and End
}

let mut food = use_signal(|| 3.5);
Rating {
    label: "Rate the food",
    allow_half: true,                     // two radios a star, "0.5 stars" to "5 stars"; the arrows step 0.5
    clearable: true,                      // a Clear button that sets 0
    value: food(),
    onvalue: move |v: f64| food.set(v),   // halves included; onchange is for whole stars
}

Rating { readonly: true, value: 4.5 }     // role="img", named "Rated 4.5 out of 5"
Rating { readonly: true, value: 7.0, max: 10 }"#;

pub fn demo() -> Element {
    rsx! { RatingDemo {} }
}

/// A rating input with its value in words, and two read-only displays (one with a half star).
#[component]
fn RatingDemo() -> Element {
    let mut stars = use_signal(|| 3u8);
    let mut food = use_signal(|| 3.5);
    rsx! {
        div { style: "display: grid; gap: var(--space-6);",
            div { style: "display: grid; gap: var(--space-2);",
                p { id: "rating-demo-label", style: "margin: 0; font-weight: 600;", "Rate this page" }
                Rating { id: "rating-demo", labelledby: "rating-demo-label", value: stars() as f64, onchange: move |v: u8| stars.set(v) }
                p { id: "rating-demo-value", class: "muted", style: "margin: 0;", "You gave it {stars} of 5 stars." }
            }
            div { style: "display: grid; gap: var(--space-2);",
                p { id: "rating-half-label", style: "margin: 0; font-weight: 600;", "Rate the food (half stars)" }
                Rating {
                    id: "rating-half",
                    labelledby: "rating-half-label",
                    allow_half: true,
                    clearable: true,
                    value: food(),
                    onvalue: move |v: f64| food.set(v),
                }
                p { id: "rating-half-value", class: "muted", style: "margin: 0;",
                    if food() > 0.0 { "You gave it {food} of 5 stars." } else { "Not rated yet." }
                }
            }
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2) var(--space-4);",
                Rating { id: "rating-demo-display", readonly: true, value: 4.5 }
                span { class: "muted", "4.5 from 212 reviews" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_an_input_and_a_half_star_display_like_its_example() {
        let html = render_at("/elements/rating");
        assert!(html.contains(r#"<div class="rating" id="rating-demo" role="radiogroup" aria-labelledby="rating-demo-label">"#), "{html}");
        assert!(html.contains(r#"id="rating-demo-3" role="radio" aria-checked="true""#), "{html}");
        assert!(html.contains(r#"id="rating-demo-display" role="img" aria-label="Rated 4.5 out of 5""#), "{html}");
        assert!(html.contains(r#"<div class="rating rating--half" id="rating-half" role="radiogroup" aria-labelledby="rating-half-label">"#), "{html}");
        assert!(html.contains(r#"id="rating-half-7" role="radio" aria-checked="true" aria-label="3.5 stars""#), "{html}");
        assert!(html.contains(r#"<button class="rating-clear" type="button" aria-label="Clear rating">"#), "{html}");
        for text in ["Rating {", "label:", "value:", "onchange:", "readonly: true", "max:", "allow_half: true", "clearable: true", "onvalue:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
