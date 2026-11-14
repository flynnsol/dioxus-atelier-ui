//! A plan card for a pricing table: a name, a price, a list of what is and is not included, and a call to action.

use dioxus::prelude::*;

use super::badge::{Badge, BadgeFill, BadgeTone};

/// One line of a [`PricingCard`]'s feature list, such as `PricingFeature::included("Unlimited projects")`.
#[derive(Clone, Debug, PartialEq)]
pub struct PricingFeature {
    /// What the feature is.
    pub text: String,
    /// Whether the plan has it: a tick and `Included` if so, a cross and `Not included` if not.
    pub included: bool,
}

impl PricingFeature {
    /// A feature the plan has.
    pub fn included(text: impl Into<String>) -> Self {
        Self { text: text.into(), included: true }
    }
    /// A feature the plan does not have, listed so plans compare line by line.
    pub fn excluded(text: impl Into<String>) -> Self {
        Self { text: text.into(), included: false }
    }
}

/// The heading level a component's titles use: `level` kept to `2..=6`, since a page has one `h1` of its own.
pub fn heading_level(level: u8) -> u8 {
    level.clamp(2, 6)
}

/// A heading of `level` (see [`heading_level`]) with `class`, an optional `id` and `children`.
pub(crate) fn heading(level: u8, class: &'static str, id: Option<String>, children: Element) -> Element {
    match heading_level(level) {
        2 => rsx! { h2 { class, id, {children} } },
        3 => rsx! { h3 { class, id, {children} } },
        4 => rsx! { h4 { class, id, {children} } },
        5 => rsx! { h5 { class, id, {children} } },
        _ => rsx! { h6 { class, id, {children} } },
    }
}

/// A tick or a cross before a feature. Decorative: a hidden word says the same.
fn feature_icon(included: bool) -> Element {
    let d = if included { "M5 12.5l4.5 4.5L19 7.5" } else { "M7 7l10 10M17 7L7 17" };
    rsx! {
        svg { class: "pricing-card-icon", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2.5", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", "focusable": "false",
            path { d }
        }
    }
}

/// A plan card, such as `PricingCard { name: "Pro", price: "$29", period: "per month", features: vec![..], cta: rsx! { Button { "Start" } } }`.
///
/// An `article` named by its heading (an `h3` unless `heading_level` says otherwise), then the `price` and its
/// `period`, an optional `description`, a list of `features` (each a tick or a cross with a hidden `Included` or
/// `Not included`, so it does not rest on the icon) and the `cta`, stretched to the card's width and pushed to its
/// foot so cards side by side line their buttons up. `highlighted` draws an accent border and a soft shadow; pair it
/// with a `badge` such as `Most popular`, which says it in words. Put the cards in a `.pricing-card-grid` (any element,
/// usually a `ul`): equal heights side by side on a wide screen, one column on a phone. Tokens only; nothing moves.
#[component]
pub fn PricingCard(
    /// The plan's name; the card's heading and accessible name.
    #[props(into)]
    name: String,
    /// The price as shown, such as `$29` or `Free`.
    #[props(into)]
    price: String,
    /// What the price is for, shown after it, such as `per month`.
    #[props(default, into)]
    period: String,
    /// A line on who the plan is for.
    #[props(default, into)]
    description: String,
    /// What the plan has and has not, in order.
    #[props(default)]
    features: Vec<PricingFeature>,
    /// The call to action, usually a [`Button`](super::Button); it fills the card's width.
    #[props(default)]
    cta: Option<Element>,
    /// Draws the card as the one to pick: an accent border and a shadow.
    #[props(default)]
    highlighted: bool,
    /// A short label beside the name, such as `Most popular`.
    #[props(default, into)]
    badge: Option<String>,
    /// The heading level of the name, 2 to 6.
    #[props(default = 3)]
    heading_level: u8,
    /// The card's id; the heading's id is built from it. One is made up when it is empty.
    #[props(default, into)]
    id: String,
) -> Element {
    let base = if id.is_empty() { format!("pricing-card-{}", dioxus::core::current_scope_id().0) } else { id };
    let class = if highlighted { "pricing-card pricing-card--highlighted" } else { "pricing-card" };
    rsx! {
        article { class, id: "{base}", aria_labelledby: "{base}-name",
            div { class: "pricing-card-head",
                {heading(heading_level, "pricing-card-name", Some(format!("{base}-name")), rsx! { "{name}" })}
                if let Some(badge) = badge {
                    Badge { tone: BadgeTone::Accent, fill: BadgeFill::Solid, "{badge}" }
                }
            }
            p { class: "pricing-card-price",
                span { class: "pricing-card-amount", "{price}" }
                if !period.is_empty() {
                    span { class: "pricing-card-period", "{period}" }
                }
            }
            if !description.is_empty() {
                p { class: "pricing-card-description", "{description}" }
            }
            if !features.is_empty() {
                ul { class: "pricing-card-features", role: "list",
                    for (i, feature) in features.into_iter().enumerate() {
                        li { key: "{i}", class: if feature.included { "pricing-card-feature pricing-card-feature--included" } else { "pricing-card-feature pricing-card-feature--excluded" },
                            {feature_icon(feature.included)}
                            span { class: "sr-only", if feature.included { "Included: " } else { "Not included: " } }
                            span { "{feature.text}" }
                        }
                    }
                }
            }
            if let Some(cta) = cta {
                div { class: "pricing-card-cta", {cta} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::css;

    #[test]
    fn heading_levels_stay_between_2_and_6() {
        assert_eq!(heading_level(0), 2);
        assert_eq!(heading_level(1), 2, "the page has its own h1");
        assert_eq!(heading_level(3), 3);
        assert_eq!(heading_level(6), 6);
        assert_eq!(heading_level(9), 6);
        assert!(PricingFeature::included("a").included && !PricingFeature::excluded("b").included);
    }

    #[test]
    fn a_card_is_an_article_named_by_its_h3_with_price_features_and_a_cta() {
        fn app() -> Element {
            rsx! {
                PricingCard {
                    id: "pro", name: "Pro", price: "$29", period: "per month", description: "For growing teams.",
                    features: vec![PricingFeature::included("Unlimited projects"), PricingFeature::excluded("SSO")],
                    cta: rsx! { button { "Start" } },
                }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<article class="pricing-card" id="pro" aria-labelledby="pro-name"><div class="pricing-card-head"><h3 class="pricing-card-name" id="pro-name">Pro</h3></div>"#), "{html}");
        assert!(html.contains(r#"<p class="pricing-card-price"><span class="pricing-card-amount">$29</span><span class="pricing-card-period">per month</span></p><p class="pricing-card-description">For growing teams.</p>"#), "{html}");
        assert!(html.contains(r#"<ul class="pricing-card-features" role="list"><li class="pricing-card-feature pricing-card-feature--included"><svg class="pricing-card-icon""#), "{html}");
        assert!(html.contains(r#"<span class="sr-only">Included: </span><span>Unlimited projects</span></li>"#), "{html}");
        assert!(html.contains(r#"<li class="pricing-card-feature pricing-card-feature--excluded"><svg"#) && html.contains(r#"<span class="sr-only">Not included: </span><span>SSO</span></li>"#), "{html}");
        assert_eq!(html.matches(r#"aria-hidden="true""#).count(), 2, "the icons are decorative: {html}");
        assert!(html.ends_with(r#"</ul><div class="pricing-card-cta"><button>Start</button></div></article>"#), "{html}");
        assert!(!html.contains("pill"), "no badge unless asked: {html}");
    }

    #[test]
    fn the_highlighted_card_has_its_class_a_badge_in_words_and_any_heading_level() {
        fn app() -> Element {
            rsx! { PricingCard { id: "team", name: "Team", price: "$79", highlighted: true, badge: "Most popular", heading_level: 2 } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<article class="pricing-card pricing-card--highlighted" id="team" aria-labelledby="team-name"><div class="pricing-card-head"><h2 class="pricing-card-name" id="team-name">Team</h2><span class="pill"#), "{html}");
        assert!(html.contains(">Most popular</span>"), "{html}");
        for absent in ["pricing-card-period", "pricing-card-description", "pricing-card-features", "pricing-card-cta"] {
            assert!(!html.contains(absent), "{absent} drawn when empty: {html}");
        }
    }

    #[test]
    fn every_level_renders_its_own_heading() {
        fn app() -> Element {
            rsx! {
                for level in [1u8, 4, 5, 6, 7] {
                    PricingCard { key: "{level}", id: "l{level}", name: "N", price: "1", heading_level: level }
                }
            }
        }
        let html = render(app);
        for tag in ["<h2 ", "<h4 ", "<h5 ", "<h6 "] {
            assert!(html.contains(tag), "{tag}: {html}");
        }
        assert_eq!(html.matches("<h6 ").count(), 2, "7 is kept to 6: {html}");
    }

    fn rule(selector: &str) -> &'static str {
        css::rule(css::section("PricingCard"), selector)
    }

    #[test]
    fn it_is_drawn_from_tokens_with_a_full_width_cta_at_the_foot_and_equal_heights_in_its_grid() {
        // 1px: the border and the highlighted ring; 100%: the card fills its grid cell, the CTA the card, and a
        // column never outgrows a phone; 22%: how much accent tints the highlighted card's shadow.
        css::assert_tokens_only("PricingCard", &["1px", "100%", "22%"]);
        assert!(rule(".pricing-card").contains("height: 100%") && rule(".pricing-card").contains("flex-direction: column"));
        assert!(rule(".pricing-card-cta").contains("margin-top: auto"), "buttons line up at the foot");
        assert!(rule(".pricing-card-cta > *").contains("width: 100%") && rule(".pricing-card-cta > *").contains("justify-content: center"));
        assert!(rule(".pricing-card--highlighted").contains("border-color: var(--color-accent)") && rule(".pricing-card--highlighted").contains("box-shadow"));
        assert!(rule(".pricing-card-grid").contains("minmax(min(100%"), "one column on a phone, no sideways scroll");
        assert!(rule(".pricing-card-feature").contains("overflow-wrap: anywhere"));
        assert!(!css::section("PricingCard").contains("transition"), "nothing moves");
    }
}
