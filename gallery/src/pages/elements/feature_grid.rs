use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="feature-list""#;

pub const SNIPPET: &str = r#"FeatureGrid {
    id: "feature-list",
    label: "What you get",                 // names the list
    columns: 3,                            // at most 3 side by side; one on a phone
    heading_level: 3,                      // each title is an h3 by default
    features: vec![
        Feature::new(rsx! { svg { /* icon */ } }, "Seven palettes", "Light and dark versions of each, all from tokens.")
            .href("/foundations/theme-provider"),   // the whole feature is one link, named by its title
        Feature::new(rsx! { svg { /* icon */ } }, "Keyboard first", "Every widget works with the keys alone."),
    ],
}"#;

pub fn demo() -> Element {
    rsx! { FeatureGridDemo {} }
}

/// A small line icon for a feature. The grid hides it from assistive technology.
fn feature_icon(d: &'static str) -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            path { d }
        }
    }
}

/// Six features of the library, three of them links to their pages.
#[component]
fn FeatureGridDemo() -> Element {
    rsx! {
        div { style: "display: grid; gap: var(--space-6);",
            p { class: "muted", "A list of features in up to three columns, one on a phone. A feature with a link is one focus target named by its title; the icons are decorative." }
            FeatureGrid {
                id: "feature-list",
                label: "What you get",
                columns: 3,
                features: vec![
                    Feature::new(feature_icon("M12 3a9 9 0 1 0 0 18c1 0 1.5-.8 1.5-1.5 0-1-.8-1.2-.8-2 0-.8.6-1.5 1.5-1.5H17a4 4 0 0 0 4-4c0-5-4-9-9-9zM7.5 11.5h.01M10.5 7.5h.01M15.5 7.5h.01"), "Seven palettes", "Light and dark versions of each, all drawn from the same tokens.").href("/foundations/theme-provider"),
                    Feature::new(feature_icon("M3 7h18v10H3zM7 11h.01M11 11h.01M15 11h.01M8 14h8"), "Keyboard first", "Every widget works with the keys alone, with a visible focus ring."),
                    Feature::new(feature_icon("M5 12h4l3-7 3 14 3-7h1"), "Motion that calms down", "Reveals, counters and hovers hold still when reduced motion is asked for.").href("/motion/reveal"),
                    Feature::new(feature_icon("M7 3h10v18H7zM11 18h2"), "Phone first", "Layouts start at 320px and grow; nothing scrolls sideways."),
                    Feature::new(feature_icon("M4 6h16M4 12h10M4 18h7"), "Plain CSS", "One stylesheet of tokens and one of components, with no build step of their own."),
                    Feature::new(feature_icon("M9 12l2 2 4-4M12 3l8 4v5c0 5-3.5 8-8 9-4.5-1-8-4-8-9V7z"), "Tested in two browsers", "Every component has its own browser tests in Chromium and Firefox.").href("/elements/data-table"),
                ],
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_plain_and_linked_features_that_match_their_example() {
        let html = render_at("/elements/feature-grid");
        assert!(html.contains(r#"<ul class="feature-grid feature-grid--3" role="list" id="feature-list" aria-label="What you get">"#), "{html}");
        assert_eq!(html.matches(r#"<li class="feature">"#).count(), 3, "{html}");
        assert_eq!(html.matches(r#"<li class="feature feature--link">"#).count(), 3, "{html}");
        assert!(html.contains(r#"<a class="feature-main" href="/foundations/theme-provider" aria-labelledby="feature-list-0-title""#), "{html}");
        for text in ["FeatureGrid {", "Feature::new(", ".href(", "columns: 3", "heading_level:", "label:", "Seven palettes", "Keyboard first"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
