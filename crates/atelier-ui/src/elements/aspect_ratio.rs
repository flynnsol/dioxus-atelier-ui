use dioxus::prelude::*;

/// Keeps its children at a fixed shape: `ratio` is width over height (`16.0 / 9.0`, the default `1.0` is a
/// square). The box takes the width it is given and the height follows; its children fill it, and images or
/// video cover it without stretching. A ratio that is not a positive number falls back to a square.
#[component]
pub fn AspectRatio(#[props(default = 1.0)] ratio: f64, children: Element) -> Element {
    let ratio = if ratio.is_finite() && ratio > 0.0 { ratio } else { 1.0 };
    rsx! { div { class: "aspect-ratio", style: "aspect-ratio: {ratio};", {children} } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn wraps_its_children_at_the_given_ratio() {
        fn app() -> Element {
            rsx! { AspectRatio { ratio: 16.0 / 9.0, img { src: "a.jpg", alt: "A view" } } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="aspect-ratio""#), "{html}");
        assert!(html.contains(&format!("aspect-ratio: {}", 16.0_f64 / 9.0)), "{html}");
        assert!(html.contains(r#"<img src="a.jpg" alt="A view"/>"#), "{html}");
    }

    #[test]
    fn defaults_to_a_square_and_falls_back_to_one_for_a_bad_ratio() {
        fn square() -> Element {
            rsx! { AspectRatio { "x" } }
        }
        fn bad() -> Element {
            rsx! { AspectRatio { ratio: -2.0, "x" } AspectRatio { ratio: f64::NAN, "y" } }
        }
        assert!(render(square).contains("aspect-ratio: 1;"), "{}", render(square));
        let html = render(bad);
        assert_eq!(html.matches("aspect-ratio: 1;").count(), 2, "{html}");
    }

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn the_box_is_drawn_from_tokens_and_its_children_fill_it() {
        let frame = declarations(".aspect-ratio");
        assert!(frame.contains("overflow: hidden"), "{frame}");
        assert!(frame.contains("var(--radius-card)") && frame.contains("var(--color-surface-alt)"), "{frame}");
        let child = declarations(".aspect-ratio > *");
        assert!(child.contains("width: 100%") && child.contains("height: 100%"), "{child}");
        assert!(child.contains("object-fit: cover"), "{child}");
    }

    #[test]
    fn the_rule_is_not_trapped_inside_an_unclosed_media_query() {
        let before = &COMPONENTS_SRC[..COMPONENTS_SRC.find(".aspect-ratio {").expect("rule missing")];
        // Only the sheet's own `@layer atelier.components {` is open around it.
        assert_eq!(before.matches('{').count(), before.matches('}').count() + 1, "unbalanced braces before .aspect-ratio");
    }
}
