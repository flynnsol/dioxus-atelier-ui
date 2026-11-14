use atelier_ui::elements::AspectRatio;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="aspect-ratio"#;

pub const SNIPPET: &str = r#"AspectRatio { ratio: 16.0 / 9.0, img { src: "/photo.jpg", alt: "A view" } }
AspectRatio { video { src: "/clip.mp4" } }        // a square by default"#;

pub fn demo() -> Element {
    rsx! { AspectRatioDemo {} }
}

#[component]
fn AspectRatioDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Images cover it without stretching." }
            div { class: "grid-3",
                AspectRatio { ratio: 16.0 / 9.0, p { class: "muted aspect-ratio-label", "16 : 9" } }
                AspectRatio { ratio: 4.0 / 3.0, p { class: "muted aspect-ratio-label", "4 : 3" } }
                AspectRatio { p { class: "muted aspect-ratio-label", "1 : 1" } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    /// Each ratio's label sits in the middle of its block (DAU-166); tests/browser/test_demo_pairs.py measures it.
    #[test]
    fn the_aspect_ratio_labels_are_centred_in_their_blocks() {
        let demo = demo_html("aspect-ratio");
        for ratio in ["16 : 9", "4 : 3", "1 : 1"] {
            assert!(demo.contains(&format!(r#"<p class="muted aspect-ratio-label">{ratio}</p>"#)), "{ratio}: {demo}");
        }
        let css = include_str!("../../../assets/gallery.css");
        let rule = css.split(".aspect-ratio > .aspect-ratio-label {").nth(1).expect("no label rule in gallery.css");
        let rule = rule.split('}').next().unwrap();
        assert!(rule.contains("place-items: center") && rule.contains("margin: 0"), "{rule}");
    }
}
