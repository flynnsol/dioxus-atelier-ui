use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"aria-roledescription="carousel""#;

pub const SNIPPET: &str = r#"Carousel {
    label: "Customer stories",
    items: stories.iter().map(|s| rsx! { h3 { "{s.name}" } p { "{s.quote}" } }).collect::<Vec<_>>(),
}"#;

pub fn demo() -> Element {
    rsx! { CarouselDemo {} }
}

const STORIES: [(&str, &str); 5] = [
    ("Northwind", "Cut page weight in half."),
    ("Lumen", "Shipped a redesign in a week."),
    ("Fathom", "Zero layout shift on load."),
    ("Parcel", "One theme, light and dark."),
    ("Quill", "Keyboard-first from day one."),
];

#[component]
fn CarouselDemo() -> Element {
    rsx! {
        p { class: "muted", "Use the buttons, the arrow keys, Home and End when a button has focus, or drag the cards." }
        Carousel {
            label: "Customer stories",
            items: STORIES.iter().map(|(name, line)| rsx! {
                div { class: "story",
                    h3 { "{name}" }
                    p { "{line}" }
                    a { class: "link-draw story-link", href: "#main", "Read the story" }
                }
            }).collect::<Vec<_>>(),
        }
    }
}
