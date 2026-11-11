use dioxus::prelude::*;

/// The outline a [`Skeleton`] stands in for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SkeletonShape {
    /// A line of text: full width, one line tall.
    #[default]
    Text,
    /// A rectangle, such as an image or a card.
    Block,
    /// A circle, such as an avatar. Give it a width; the height follows.
    Circle,
}

impl SkeletonShape {
    fn class(self) -> &'static str {
        match self {
            Self::Text => "skeleton skeleton--text",
            Self::Block => "skeleton skeleton--block",
            Self::Circle => "skeleton skeleton--circle",
        }
    }
}

/// A loading placeholder. It is hidden from assistive tech, so pair it with something that announces the
/// wait (a `Spinner`, or `aria-busy` on the region being loaded).
///
/// `width` and `height` take any CSS length (`"60%"`, `"3rem"`); unset, the shape's defaults apply. The shimmer
/// holds still for prefers-reduced-motion.
#[component]
pub fn Skeleton(
    #[props(default)] shape: SkeletonShape,
    #[props(into)] width: Option<String>,
    #[props(into)] height: Option<String>,
) -> Element {
    let style: String = [("width", width), ("height", height)]
        .into_iter()
        .filter_map(|(prop, value)| value.map(|v| format!("{prop}: {v};")))
        .collect::<Vec<_>>()
        .join(" ");
    let style = (!style.is_empty()).then_some(style);
    rsx! {
        div { class: shape.class(), aria_hidden: "true", style }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn is_a_text_line_hidden_from_assistive_tech_by_default() {
        fn app() -> Element {
            rsx! { Skeleton {} }
        }
        assert_eq!(render(app), r#"<div class="skeleton skeleton--text" aria-hidden="true"></div>"#);
    }

    #[test]
    fn shape_and_size_are_set_by_props() {
        fn app() -> Element {
            rsx! { Skeleton { shape: SkeletonShape::Circle, width: "3rem", height: "3rem" } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="skeleton skeleton--circle""#), "{html}");
        assert!(html.contains("width: 3rem;") && html.contains("height: 3rem;"), "{html}");
        assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    }

    #[test]
    fn a_block_takes_a_width_alone() {
        fn app() -> Element {
            rsx! { Skeleton { shape: SkeletonShape::Block, width: "60%" } }
        }
        let html = render(app);
        assert!(html.contains("skeleton--block") && html.contains("width: 60%;"), "{html}");
        assert!(!html.contains("height:"), "{html}");
    }

    #[test]
    fn the_block_is_drawn_from_tokens_and_shimmers() {
        let rule = declarations(".skeleton");
        assert!(rule.contains("var(--color-surface-alt)") && rule.contains("var(--color-surface)"), "{rule}");
        assert!(rule.contains("animation: skeleton-shimmer"), "{rule}");
        assert!(COMPONENTS_SRC.contains("@keyframes skeleton-shimmer"));
        assert!(declarations(".skeleton--circle").contains("var(--radius-pill)"));
    }

    #[test]
    fn the_shimmer_holds_still_for_reduced_motion() {
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .find(|b| b.contains(".skeleton"))
            .expect("a reduced-motion rule for the skeleton");
        assert!(reduced.contains("animation: none"), "{reduced}");
    }
}
