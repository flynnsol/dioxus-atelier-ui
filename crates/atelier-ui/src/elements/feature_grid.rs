//! A grid of features, each an icon, a title and a line of text, optionally a link.

use dioxus::prelude::*;

use super::input::non_empty;
use super::heading::heading;

/// One feature in a [`FeatureGrid`], such as `Feature::new(rsx! { MyIcon {} }, "Fast", "Builds in seconds.")`.
#[derive(Clone, PartialEq)]
pub struct Feature {
    /// A decorative icon, hidden from assistive technology.
    pub icon: Element,
    /// The feature's name: its heading, and the link's name when it links.
    pub title: String,
    /// A line or two on what it does.
    pub text: String,
    /// Where the whole feature links to, if anywhere. Written into the `href` as given, so it must be a trusted URL
    /// (never one a visitor typed).
    pub href: Option<String>,
}

impl Feature {
    /// A feature with its icon, title and text.
    pub fn new(icon: Element, title: impl Into<String>, text: impl Into<String>) -> Self {
        Self { icon, title: title.into(), text: text.into(), href: None }
    }
    /// Makes the whole feature one link; `href` must be trusted (see [`Feature::href`](Feature#structfield.href)).
    pub fn href(self, href: impl Into<String>) -> Self {
        Self { href: Some(href.into()), ..self }
    }
}

/// The most columns a [`FeatureGrid`] shows: `columns` kept to `2..=4`.
pub fn feature_columns(columns: u8) -> u8 {
    columns.clamp(2, 4)
}

/// A grid of features, such as `FeatureGrid { features: vec![Feature::new(icon, "Fast", "Builds in seconds.")] }`.
///
/// A list (`ul`, named by `label` when given) of `li` items, each a decorative icon, a heading (an `h3` unless
/// `heading_level` says otherwise) and its text. A feature with an `href` is one link: a single focus target named by
/// its title and described by its text. The grid fits as many columns as there is room for, each at least a phone's
/// width, up to `columns` (2, 3 or 4): one column on a phone, so it never scrolls sideways. Tokens only; the hover
/// border holds still for reduced motion.
#[component]
pub fn FeatureGrid(
    /// The features, in order.
    features: Vec<Feature>,
    /// The most columns on a wide screen: 2, 3 or 4.
    #[props(default = 3)]
    columns: u8,
    /// The heading level of each title, 2 to 6.
    #[props(default = 3)]
    heading_level: u8,
    /// The list's accessible name, if it needs one.
    #[props(default, into)]
    label: Option<String>,
    /// The list's id; the titles' ids are built from it. One is made up when it is empty.
    #[props(default, into)]
    id: String,
) -> Element {
    let base = if id.is_empty() { format!("feature-grid-{}", dioxus::core::current_scope_id().0) } else { id };
    rsx! {
        ul { class: "feature-grid feature-grid--{feature_columns(columns)}", role: "list", id: "{base}", aria_label: label,
            for (i, feature) in features.into_iter().enumerate() {
                {
                    let class = if feature.href.is_some() { "feature feature--link" } else { "feature" };
                    rsx! {
                        li { key: "{i}", class, {feature_body(feature, heading_level, format!("{base}-{i}"))} }
                    }
                }
            }
        }
    }
}

/// One feature's main part: a link when it has an href, a plain block otherwise.
fn feature_body(feature: Feature, level: u8, id: String) -> Element {
    let inner = rsx! {
        span { class: "feature-icon", "aria-hidden": "true", {feature.icon} }
        {heading(level, "feature-title", Some(format!("{id}-title")), rsx! { "{feature.title}" })}
        p { class: "feature-text", id: "{id}-text", "{feature.text}" }
    };
    match feature.href {
        Some(href) => rsx! {
            a { class: "feature-main", href, aria_labelledby: "{id}-title", aria_describedby: non_empty(&feature.text).map(|_| format!("{id}-text")), {inner} }
        },
        None => rsx! {
            div { class: "feature-main", {inner} }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::css;

    #[test]
    fn columns_stay_between_2_and_4() {
        assert_eq!(feature_columns(0), 2);
        assert_eq!(feature_columns(1), 2);
        assert_eq!(feature_columns(3), 3);
        assert_eq!(feature_columns(4), 4);
        assert_eq!(feature_columns(12), 4);
    }

    #[test]
    fn a_grid_is_a_list_of_features_with_hidden_icons_and_headings() {
        fn app() -> Element {
            rsx! {
                FeatureGrid { id: "fx", label: "Features",
                    features: vec![Feature::new(rsx! { svg { class: "glyph" } }, "Fast", "Builds in seconds.")],
                }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<ul class="feature-grid feature-grid--3" role="list" id="fx" aria-label="Features"><li class="feature"><div class="feature-main">"#), "{html}");
        assert!(html.contains(r#"<span class="feature-icon" aria-hidden="true"><svg class="glyph"></svg></span><h3 class="feature-title" id="fx-0-title">Fast</h3><p class="feature-text" id="fx-0-text">Builds in seconds.</p></div></li></ul>"#), "{html}");
    }

    #[test]
    fn a_feature_with_an_href_is_one_link_named_by_its_title_and_described_by_its_text() {
        fn app() -> Element {
            rsx! {
                FeatureGrid { id: "fx", columns: 9, heading_level: 2,
                    features: vec![
                        Feature::new(rsx! { span {} }, "Themes", "Seven palettes.").href("/foundations/theme-provider"),
                        Feature::new(rsx! { span {} }, "Motion", "").href("/motion/reveal"),
                    ],
                }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<ul class="feature-grid feature-grid--4" role="list" id="fx"><li class="feature feature--link">"#), "{html}");
        assert!(html.contains(r#"<a class="feature-main" href="/foundations/theme-provider" aria-labelledby="fx-0-title" aria-describedby="fx-0-text"><span class="feature-icon" aria-hidden="true">"#), "{html}");
        assert!(html.contains(r#"<h2 class="feature-title" id="fx-0-title">Themes</h2>"#), "{html}");
        assert!(html.contains(r#"<a class="feature-main" href="/motion/reveal" aria-labelledby="fx-1-title">"#), "no description without text: {html}");
        assert_eq!(html.matches("<a ").count(), 2, "one focus target each: {html}");
    }

    #[test]
    fn heading_levels_outside_2_to_6_are_kept_to_them() {
        fn app() -> Element {
            rsx! {
                FeatureGrid { id: "low", heading_level: 1, features: vec![Feature::new(rsx! { span {} }, "Low", "")] }
                FeatureGrid { id: "high", heading_level: 9, features: vec![Feature::new(rsx! { span {} }, "High", "")] }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<h2 class="feature-title" id="low-0-title">Low</h2>"#), "1 is kept to 2, under the page's h1: {html}");
        assert!(html.contains(r#"<h6 class="feature-title" id="high-0-title">High</h6>"#), "9 is kept to 6: {html}");
        assert!(!html.contains("<h1"), "{html}");
    }

    #[test]
    fn without_an_id_each_grid_makes_its_own() {
        fn app() -> Element {
            rsx! {
                FeatureGrid { features: vec![Feature::new(rsx! { span {} }, "A", "a")] }
                FeatureGrid { features: vec![Feature::new(rsx! { span {} }, "B", "b")] }
            }
        }
        let html = render(app);
        let ids: Vec<&str> = html.match_indices(r#"class="feature-title" id=""#).map(|(i, _)| html[i + 26..].split('"').next().unwrap()).collect();
        assert_eq!(ids.len(), 2);
        assert_ne!(ids[0], ids[1], "{html}");
    }

    fn rule(selector: &str) -> &'static str {
        css::rule(css::section("FeatureGrid"), selector)
    }

    #[test]
    fn it_is_drawn_from_tokens_fits_a_phone_and_holds_still_for_reduced_motion() {
        // 1px: the border; 100%: a column never outgrows the grid, and the column count is worked out from its width.
        css::assert_tokens_only("FeatureGrid", &["1px", "100%"]);
        assert!(rule(".feature-grid").contains("repeat(auto-fit, minmax(min(100%"), "one column on a phone, no sideways scroll");
        for n in 2..=4 {
            assert!(rule(&format!(".feature-grid--{n}")).contains(&format!("--feature-columns: {n}")));
        }
        assert!(rule(".feature-main").contains("height: 100%") && rule(".feature-main").contains("min-width: 0"));
        assert!(rule(".feature-title").contains("overflow-wrap: anywhere") && rule(".feature-text").contains("overflow-wrap: anywhere"));
        assert!(rule("a.feature-main .feature-title").contains("color: var(--color-accent-text)"), "a link looks like one");
    }
}
