//! A tile with one key figure: a label, a number that counts up, an optional trend against an earlier figure and a
//! line of helper text.

use dioxus::prelude::*;

/// Which way a figure moved since the figure it is compared with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrendDirection {
    /// It went up.
    Up,
    /// It went down.
    Down,
    /// It held steady.
    Flat,
}

/// Which direction is the good one for a [`StatTile`]: up for sales, down for an error rate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GoodWhen {
    /// A rise is good (shown in the success colour) and a fall bad.
    #[default]
    Up,
    /// A fall is good and a rise bad.
    Down,
}

/// How a trend reads: good, bad, or neither (a flat trend).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrendTone {
    /// The figure moved the good way.
    Good,
    /// The figure moved the bad way.
    Bad,
    /// The figure held steady.
    Neutral,
}

impl TrendTone {
    fn class(self) -> &'static str {
        match self {
            TrendTone::Good => "stat-tile-trend--good",
            TrendTone::Bad => "stat-tile-trend--bad",
            TrendTone::Neutral => "stat-tile-trend--neutral",
        }
    }
}

/// The change shown under a [`StatTile`]'s figure, such as `Trend::up("12% vs last week")`.
#[derive(Clone, Debug, PartialEq)]
pub struct Trend {
    /// Which way the figure moved; drawn as an arrow and read out as a word before `text`.
    pub direction: TrendDirection,
    /// The change and what it is against, such as `12% vs last week`.
    pub text: String,
}

impl Trend {
    /// A rise, such as `Trend::up("12% vs last week")`.
    pub fn up(text: impl Into<String>) -> Self {
        Self { direction: TrendDirection::Up, text: text.into() }
    }
    /// A fall, such as `Trend::down("0.4 points vs yesterday")`.
    pub fn down(text: impl Into<String>) -> Self {
        Self { direction: TrendDirection::Down, text: text.into() }
    }
    /// No change, such as `Trend::flat("same as last hour")`.
    pub fn flat(text: impl Into<String>) -> Self {
        Self { direction: TrendDirection::Flat, text: text.into() }
    }
}

/// Whether a move in `direction` is good, bad or neither when `good_when` names the good direction. Flat is always
/// neither.
pub fn trend_tone(direction: TrendDirection, good_when: GoodWhen) -> TrendTone {
    match (direction, good_when) {
        (TrendDirection::Flat, _) => TrendTone::Neutral,
        (TrendDirection::Up, GoodWhen::Up) | (TrendDirection::Down, GoodWhen::Down) => TrendTone::Good,
        _ => TrendTone::Bad,
    }
}

/// The word read before a trend's text, so its direction does not rest on the arrow: `Up`, `Down` or `No change`.
pub fn trend_word(direction: TrendDirection) -> &'static str {
    match direction {
        TrendDirection::Up => "Up",
        TrendDirection::Down => "Down",
        TrendDirection::Flat => "No change",
    }
}

/// The arrow drawn before a trend's text: up, down, or a level arrow for no change. Decorative: a word says the same.
fn arrow(direction: TrendDirection) -> Element {
    let d = match direction {
        TrendDirection::Up => "M12 19V5M6 11l6-6 6 6",
        TrendDirection::Down => "M12 5v14M6 13l6 6 6-6",
        TrendDirection::Flat => "M5 12h14M13 6l6 6-6 6",
    };
    rsx! {
        svg { class: "stat-tile-arrow", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2.5", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", "focusable": "false",
            path { d }
        }
    }
}

/// A tile with one key figure, such as `StatTile { label: "Revenue", value: 48200, prefix: "$", trend: Trend::up("12% vs last week") }`.
///
/// A group named by its `label`. The `value` counts up from zero with [`CountUp`](crate::motion::CountUp) as the tile
/// scrolls into view (straight to the number for reduced motion, and the final number is what assistive technology
/// reads), grouped in thousands, between an optional `prefix` (`$`) and `suffix` (`%`, `ms`). The `trend` shows an
/// arrow and its text, and reads as a word then the text (`Up 12% vs last week`), so it never rests on colour; the
/// colour says whether the move is good, with `good_when` naming the good direction (`GoodWhen::Down` for an error
/// rate). The `helper` line and the decorative `icon` are optional. Tokens only.
#[component]
pub fn StatTile(
    /// What the figure counts, shown above it; it names the tile.
    #[props(into)]
    label: String,
    /// The figure, a whole number.
    value: i64,
    /// Text before the figure, such as `$`.
    #[props(default, into)]
    prefix: String,
    /// Text after the figure, such as `%` or ` ms`.
    #[props(default, into)]
    suffix: String,
    /// The change against an earlier figure, if any.
    #[props(default, into)]
    trend: Option<Trend>,
    /// Which direction of the trend is good.
    #[props(default)]
    good_when: GoodWhen,
    /// A line of small print under the figure, such as `Last 7 days`.
    #[props(default, into)]
    helper: String,
    /// A decorative icon in the top corner; hidden from assistive technology.
    #[props(default)]
    icon: Option<Element>,
    /// The tile's id; the label's id is built from it. One is made up when it is empty.
    #[props(default, into)]
    id: String,
) -> Element {
    let base = if id.is_empty() { format!("stat-tile-{}", dioxus::core::current_scope_id().0) } else { id };
    rsx! {
        div { class: "stat-tile", id: "{base}", role: "group", aria_labelledby: "{base}-label",
            div { class: "stat-tile-head",
                p { class: "stat-tile-label", id: "{base}-label", "{label}" }
                if let Some(icon) = icon {
                    span { class: "stat-tile-icon", "aria-hidden": "true", {icon} }
                }
            }
            p { class: "stat-tile-value",
                if !prefix.is_empty() {
                    span { class: "stat-tile-affix", "{prefix}" }
                }
                crate::motion::CountUp { target: value }
                if !suffix.is_empty() {
                    span { class: "stat-tile-affix", "{suffix}" }
                }
            }
            if let Some(trend) = trend {
                p { class: "stat-tile-trend {trend_tone(trend.direction, good_when).class()}",
                    {arrow(trend.direction)}
                    span { class: "sr-only", "{trend_word(trend.direction)} " }
                    span { "{trend.text}" }
                }
            }
            if !helper.is_empty() {
                p { class: "stat-tile-helper", "{helper}" }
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
    fn the_tone_follows_the_good_direction_and_flat_is_always_neutral() {
        use TrendDirection::*;
        assert_eq!(trend_tone(Up, GoodWhen::Up), TrendTone::Good);
        assert_eq!(trend_tone(Down, GoodWhen::Up), TrendTone::Bad);
        assert_eq!(trend_tone(Down, GoodWhen::Down), TrendTone::Good, "a falling error rate is good");
        assert_eq!(trend_tone(Up, GoodWhen::Down), TrendTone::Bad);
        assert_eq!(trend_tone(Flat, GoodWhen::Up), TrendTone::Neutral);
        assert_eq!(trend_tone(Flat, GoodWhen::Down), TrendTone::Neutral);
        assert_eq!(GoodWhen::default(), GoodWhen::Up);
    }

    #[test]
    fn each_direction_has_a_word_for_assistive_technology() {
        assert_eq!(trend_word(TrendDirection::Up), "Up");
        assert_eq!(trend_word(TrendDirection::Down), "Down");
        assert_eq!(trend_word(TrendDirection::Flat), "No change");
        assert_eq!(Trend::up("x").direction, TrendDirection::Up);
        assert_eq!(Trend::down("x").direction, TrendDirection::Down);
        assert_eq!(Trend::flat("same").text, "same");
    }

    #[test]
    fn a_tile_is_a_group_named_by_its_label_with_a_counting_value_between_its_affixes() {
        fn app() -> Element {
            rsx! {
                StatTile { id: "rev", label: "Revenue", value: 48200, prefix: "$", trend: Trend::up("12% vs last week"), helper: "Last 7 days",
                    icon: rsx! { svg { class: "glyph" } } }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="stat-tile" id="rev" role="group" aria-labelledby="rev-label"><div class="stat-tile-head"><p class="stat-tile-label" id="rev-label">Revenue</p><span class="stat-tile-icon" aria-hidden="true"><svg class="glyph">"#), "{html}");
        assert!(html.contains(r#"<p class="stat-tile-value"><span class="stat-tile-affix">$</span><span class="stat-number" data-target="48200""#), "{html}");
        assert!(html.contains(r#"<span class="sr-only">48,200</span>"#), "the final number is read: {html}");
        assert!(html.contains(r#"<p class="stat-tile-trend stat-tile-trend--good"><svg class="stat-tile-arrow""#), "{html}");
        assert!(html.contains(r#"<span class="sr-only">Up </span><span>12% vs last week</span></p>"#), "the direction is a word too: {html}");
        assert!(html.ends_with(r#"<p class="stat-tile-helper">Last 7 days</p></div>"#), "{html}");
    }

    #[test]
    fn a_falling_figure_can_be_good_and_nothing_empty_is_drawn() {
        fn app() -> Element {
            rsx! {
                StatTile { id: "err", label: "Error rate", value: 3, suffix: "%", trend: Trend::down("0.4 points"), good_when: GoodWhen::Down }
                StatTile { id: "plain", label: "Seats", value: 12 }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<p class="stat-tile-trend stat-tile-trend--good">"#) && html.contains(r#"<span class="sr-only">Down </span>"#), "{html}");
        assert!(html.contains(r#"</span><span class="stat-tile-affix">%</span></p>"#), "{html}");
        let plain = &html[html.find(r#"id="plain""#).unwrap()..];
        for absent in ["stat-tile-icon", "stat-tile-affix", "stat-tile-trend", "stat-tile-helper"] {
            assert!(!plain.contains(absent), "{absent} drawn when empty: {plain}");
        }
    }

    #[test]
    fn without_an_id_each_tile_makes_its_own() {
        fn app() -> Element {
            rsx! { StatTile { label: "A", value: 1 } StatTile { label: "B", value: 2 } }
        }
        let html = render(app);
        let ids: Vec<&str> = html.match_indices(r#"aria-labelledby=""#).map(|(i, _)| html[i + 17..].split('"').next().unwrap()).collect();
        assert_eq!(ids.len(), 2);
        assert_ne!(ids[0], ids[1], "{html}");
        assert!(ids.iter().all(|id| html.contains(&format!(r#"id="{id}""#))), "{html}");
    }

    fn rule(selector: &str) -> &'static str {
        css::rule(css::section("StatTile"), selector)
    }

    #[test]
    fn it_is_drawn_from_tokens_wraps_and_colours_the_trend_by_tone() {
        // 1px: the border.
        css::assert_tokens_only("StatTile", &["1px"]);
        assert!(rule(".stat-tile").contains("min-width: 0") && rule(".stat-tile").contains("background: var(--color-surface)"));
        assert!(rule(".stat-tile-value").contains("overflow-wrap: anywhere"), "a long figure wraps");
        assert!(rule(".stat-tile-value .stat-number").contains("font-size: var(--text-stat)"), "the tile sets the size, not CountUp");
        assert!(rule(".stat-tile-trend--good").contains("var(--color-success)"));
        assert!(rule(".stat-tile-trend--bad").contains("var(--color-danger)"));
        assert!(rule(".stat-tile-trend--neutral").contains("var(--color-text-muted)"));
        assert!(!css::section("StatTile").contains("transition"), "nothing moves but the CountUp, which jumps for reduced motion");
    }
}
