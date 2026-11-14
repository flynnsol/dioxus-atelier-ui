//! How much of a model's context window is used, with a breakdown by kind on hover or focus.

use dioxus::prelude::*;

use super::tooltip::{dismisses, is_open, use_escape_dismiss};

/// One part of what fills the context window: the system prompt, the tools, the messages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContextSegment {
    /// What it is ("System", "Tools", "Messages").
    pub label: String,
    /// How many tokens it takes.
    pub tokens: u64,
}

impl ContextSegment {
    /// A part named `label` taking `tokens`.
    pub fn new(label: impl Into<String>, tokens: u64) -> Self {
        Self { label: label.into(), tokens }
    }
}

/// Which edge of the meter its breakdown lines up with, so it stays on screen wherever the meter sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContextMeterAlign {
    /// The breakdown starts at the meter's start edge and runs towards the end: for a meter at the start of a row.
    #[default]
    Start,
    /// The breakdown ends at the meter's end edge and runs towards the start: for a meter at the end of a row.
    End,
}

/// How full the window is, by the thresholds: below 80%, from 80% and from 95%.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContextLevel {
    /// Below 80%.
    #[default]
    Ok,
    /// From 80%: the window is filling up.
    Warn,
    /// From 95%: the window is all but full.
    Danger,
}

impl ContextLevel {
    /// The level at `percent` of the window.
    pub fn at(percent: f64) -> Self {
        if percent >= 95.0 {
            ContextLevel::Danger
        } else if percent >= 80.0 {
            ContextLevel::Warn
        } else {
            ContextLevel::Ok
        }
    }

    /// The level in words, shown beside the meter so it does not rest on colour: "", "Nearly full" or "Full".
    pub fn words(self) -> &'static str {
        match self {
            ContextLevel::Ok => "",
            ContextLevel::Warn => "Nearly full",
            ContextLevel::Danger => "Full",
        }
    }

    /// The `data-level` value: `ok`, `warn` or `danger`.
    fn key(self) -> &'static str {
        match self {
            ContextLevel::Ok => "ok",
            ContextLevel::Warn => "warn",
            ContextLevel::Danger => "danger",
        }
    }
}

/// `used` as a percentage of `max`, clamped to 0..=100 and rounded to one place; 0 when `max` is 0.
pub fn context_percent(used: u64, max: u64) -> f64 {
    if max == 0 {
        return 0.0;
    }
    ((used as f64 / max as f64 * 100.0).min(100.0) * 10.0).round() / 10.0
}

/// Each segment's share of the bar, in percent, rounded to two places. The bar is the window (`max`), or the
/// segments' sum when they add up to more, so the shares never add up to more than 100.
pub fn segment_shares(segments: &[ContextSegment], max: u64) -> Vec<f64> {
    let sum: u64 = segments.iter().map(|s| s.tokens).sum();
    let whole = max.max(sum);
    segments
        .iter()
        .map(|s| if whole == 0 { 0.0 } else { (s.tokens as f64 / whole as f64 * 10_000.0).floor() / 100.0 })
        .collect()
}

/// A token count, short: `950`, `1.2k`, `12k`, `200k`, `1.5M`. Below 10 thousand (or million) one decimal is kept,
/// unless it is `.0`.
pub fn format_tokens(n: u64) -> String {
    let short = |value: f64, unit: &str| {
        let value = if value < 10.0 { (value * 10.0).floor() / 10.0 } else { value.floor() };
        format!("{value}{unit}")
    };
    match n {
        0..=999 => n.to_string(),
        1_000..=999_999 => short(n as f64 / 1_000.0, "k"),
        _ => short(n as f64 / 1_000_000.0, "M"),
    }
}

/// The meter's `aria-valuetext`: "124k of 200k tokens used (62%)", with the level after it when there is one.
pub(crate) fn meter_text(used: u64, max: u64) -> String {
    let percent = context_percent(used, max);
    let text = format!("{} of {} tokens used ({percent}%)", format_tokens(used), format_tokens(max));
    match ContextLevel::at(percent).words() {
        "" => text,
        words => format!("{text}, {}", words.to_lowercase()),
    }
}

/// A context window meter, such as `ContextMeter { max: 200_000, segments: vec![ContextSegment::new("System", 3_200),
/// ContextSegment::new("Messages", 120_400)] }`.
///
/// A compact bar and its percentage ("62%"), a focusable `role="meter"` named by `label` ("Context") with
/// `aria-valuenow`, `aria-valuemin`, `aria-valuemax` and `aria-valuetext` ("124k of 200k tokens used (62%)", see
/// [`format_tokens`]). `used` is the segments' sum unless given. From 80% the bar turns the warning colour and says
/// "Nearly full", from 95% the danger colour and "Full" ([`ContextLevel`]), so the level is in words too.
///
/// Hovering or focusing the meter (a tap on a phone) shows the breakdown, which describes it: a stacked bar of the
/// segments on the window's scale ([`segment_shares`]), each in a chart colour (`--chart-1` to `--chart-6`) and its
/// own pattern, and a list of the segments with their counts and the tokens left. It lines up with the meter's start
/// edge; for a meter at the end of a row set `align: ContextMeterAlign::End`, so it lines up with the end edge and
/// opens towards the start, staying on screen. Escape hides it wherever focus is
/// (the Tooltip's document listener). Colours come from tokens.
#[component]
pub fn ContextMeter(
    segments: Vec<ContextSegment>,
    max: u64,
    #[props(default)] used: Option<u64>,
    #[props(into, default = "Context".to_string())] label: String,
    #[props(default)] align: ContextMeterAlign,
    #[props(default)] id: String,
) -> Element {
    let base = if id.is_empty() { format!("context-meter-{}", dioxus::core::current_scope_id().0) } else { id };
    let tip = format!("{base}-breakdown");
    let mut hovered = use_signal(|| false);
    let mut focused = use_signal(|| false);
    let mut dismissed = use_signal(|| false);
    let open = is_open(hovered(), focused(), dismissed());
    use_escape_dismiss(&base, open, dismissed);
    let sum: u64 = segments.iter().map(|s| s.tokens).sum();
    let used = used.unwrap_or(sum);
    let percent = context_percent(used, max);
    let level = ContextLevel::at(percent);
    let text = meter_text(used, max);
    let total = format!("{} of {} tokens used ({percent}%)", format_tokens(used), format_tokens(max));
    let shares = segment_shares(&segments, max);
    let free = max.saturating_sub(used.max(sum));
    rsx! {
        span {
            class: if align == ContextMeterAlign::End { "context-meter context-meter--end" } else { "context-meter" },
            id: "{base}",
            "data-state": if open { "open" } else { "closed" },
            "data-level": level.key(),
            onmouseenter: move |_| {
                dismissed.set(false);
                hovered.set(true);
            },
            onmouseleave: move |_| hovered.set(false),
            onfocusin: move |_| {
                dismissed.set(false);
                focused.set(true);
            },
            onfocusout: move |_| focused.set(false),
            onkeydown: move |e: KeyboardEvent| {
                if open && dismisses(&e.key().to_string()) {
                    dismissed.set(true);
                }
            },
            span {
                class: "context-meter-trigger",
                role: "meter",
                tabindex: "0",
                aria_label: "{label}",
                aria_valuemin: "0",
                aria_valuemax: "{max}",
                aria_valuenow: "{used.min(max)}",
                aria_valuetext: "{text}",
                aria_describedby: "{tip}",
                span { class: "context-meter-bar", aria_hidden: "true",
                    span { class: "context-meter-fill", style: "width: {percent}%;" }
                }
                span { class: "context-meter-value", "{percent}%" }
                if level != ContextLevel::Ok {
                    span { class: "context-meter-level", "{level.words()}" }
                }
            }
            span { class: "context-meter-breakdown", role: "tooltip", id: "{tip}",
                span { class: "context-meter-total", "{total}" }
                span { class: "context-meter-stack", aria_hidden: "true",
                    for (i, share) in shares.iter().copied().enumerate() {
                        span { key: "{i}", class: "context-meter-segment context-meter-segment--{i % 6 + 1}", style: "width: {share}%;" }
                    }
                }
                span { class: "context-meter-items",
                    for (i, segment) in segments.iter().enumerate() {
                        span { key: "{i}", class: "context-meter-item",
                            span { class: "context-meter-swatch context-meter-segment--{i % 6 + 1}", aria_hidden: "true" }
                            span { class: "context-meter-name", "{segment.label}" }
                            span { class: "context-meter-count", "{format_tokens(segment.tokens)}" }
                        }
                    }
                    if free > 0 {
                        span { class: "context-meter-item",
                            span { class: "context-meter-swatch context-meter-swatch--free", aria_hidden: "true" }
                            span { class: "context-meter-name", "Free" }
                            span { class: "context-meter-count", "{format_tokens(free)}" }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    fn segs(tokens: &[u64]) -> Vec<ContextSegment> {
        tokens.iter().enumerate().map(|(i, t)| ContextSegment::new(format!("s{i}"), *t)).collect()
    }

    #[test]
    fn the_percentage_is_clamped_and_zero_for_an_empty_window() {
        assert_eq!(context_percent(124_000, 200_000), 62.0);
        assert_eq!(context_percent(1, 3), 33.3);
        assert_eq!(context_percent(0, 200_000), 0.0);
        assert_eq!(context_percent(250_000, 200_000), 100.0, "over the window reads as full");
        assert_eq!(context_percent(10, 0), 0.0, "no window");
        assert_eq!(context_percent(u64::MAX, u64::MAX), 100.0);
    }

    #[test]
    fn the_levels_change_at_80_and_95_percent_and_say_so_in_words() {
        assert_eq!(ContextLevel::at(79.9), ContextLevel::Ok);
        assert_eq!(ContextLevel::at(80.0), ContextLevel::Warn);
        assert_eq!(ContextLevel::at(94.9), ContextLevel::Warn);
        assert_eq!(ContextLevel::at(95.0), ContextLevel::Danger);
        assert_eq!(ContextLevel::at(100.0).words(), "Full");
        assert_eq!(ContextLevel::Warn.words(), "Nearly full");
    }

    #[test]
    fn shares_are_of_the_window_or_of_the_sum_when_it_is_larger() {
        assert_eq!(segment_shares(&segs(&[50, 25]), 100), [50.0, 25.0]);
        assert_eq!(segment_shares(&segs(&[150, 50]), 100), [75.0, 25.0], "above the max they fill the bar and no more");
        assert_eq!(segment_shares(&segs(&[1, 1, 1]), 3), [33.33, 33.33, 33.33], "rounded down, so they never pass 100");
        assert_eq!(segment_shares(&segs(&[0, 0]), 0), [0.0, 0.0]);
        assert!(segment_shares(&[], 100).is_empty());
    }

    #[test]
    fn tokens_read_short() {
        for (n, text) in [(0, "0"), (950, "950"), (1_000, "1k"), (1_234, "1.2k"), (9_999, "9.9k"), (12_345, "12k"), (200_000, "200k"), (999_999, "999k"), (1_000_000, "1M"), (1_500_000, "1.5M"), (u64::MAX, "18446744073709M")] {
            assert_eq!(format_tokens(n), text, "{n}");
        }
        assert_eq!(meter_text(124_000, 200_000), "124k of 200k tokens used (62%)");
        assert_eq!(meter_text(170_000, 200_000), "170k of 200k tokens used (85%), nearly full");
        assert_eq!(meter_text(199_000, 200_000), "199k of 200k tokens used (99.5%), full");
    }

    fn app() -> Element {
        rsx! {
            ContextMeter { id: "m", max: 200_000, segments: vec![ContextSegment::new("System", 4_000), ContextSegment::new("Tools", 20_000), ContextSegment::new("Messages", 100_000)] }
        }
    }

    #[test]
    fn it_is_a_focusable_meter_described_by_its_breakdown() {
        let html = render(app);
        assert!(html.contains(r#"<span class="context-meter" id="m" data-state="closed" data-level="ok">"#), "{html}");
        assert!(
            html.contains(r#"<span class="context-meter-trigger" role="meter" tabindex="0" aria-label="Context" aria-valuemin="0" aria-valuemax="200000" aria-valuenow="124000" aria-valuetext="124k of 200k tokens used (62%)" aria-describedby="m-breakdown">"#),
            "{html}"
        );
        assert!(html.contains(r#"<span class="context-meter-fill" style="width: 62%;"></span>"#), "{html}");
        assert!(html.contains(r#"<span class="context-meter-value">62%</span>"#) && !html.contains("context-meter-level"), "{html}");
        assert!(html.contains(r#"<span class="context-meter-breakdown" role="tooltip" id="m-breakdown">"#), "{html}");
        assert!(html.contains(r#"<span class="context-meter-total">124k of 200k tokens used (62%)</span>"#), "{html}");
        assert!(html.contains(r#"<span class="context-meter-segment context-meter-segment--2" style="width: 10%;"></span>"#), "{html}");
        assert!(
            html.contains(r#"<span class="context-meter-item"><span class="context-meter-swatch context-meter-segment--1" aria-hidden="true"></span><span class="context-meter-name">System</span><span class="context-meter-count">4k</span></span>"#),
            "{html}"
        );
        assert!(html.contains(r#"<span class="context-meter-name">Free</span><span class="context-meter-count">76k</span>"#), "{html}");
    }

    #[test]
    fn near_the_limit_it_says_so_beside_the_bar() {
        fn full() -> Element {
            rsx! { ContextMeter { id: "f", max: 1_000, used: 990, label: "Context window", segments: vec![ContextSegment::new("Messages", 1_200)] } }
        }
        let html = render(full);
        assert!(html.contains(r#"data-level="danger""#), "{html}");
        assert!(html.contains(r#"<span class="context-meter-level">Full</span>"#), "{html}");
        assert!(html.contains(r#"aria-label="Context window""#) && html.contains(r#"aria-valuenow="990""#), "{html}");
        assert!(html.contains(r#"<span class="context-meter-segment context-meter-segment--1" style="width: 100%;"></span>"#), "{html}");
        assert!(!html.contains(">Free<"), "nothing is free: {html}");
    }

    #[test]
    fn at_the_end_of_a_row_the_breakdown_anchors_to_the_end_edge() {
        fn end() -> Element {
            rsx! { ContextMeter { id: "e", max: 100, align: ContextMeterAlign::End, segments: vec![ContextSegment::new("Messages", 10)] } }
        }
        let html = render(end);
        assert!(html.contains(r#"<span class="context-meter context-meter--end" id="e""#), "{html}");
        let css = crate::styles::css_section("ContextMeter");
        let rule = crate::styles::css::rule(css, ".context-meter--end .context-meter-breakdown");
        assert!(rule.contains("inset-inline-start: auto") && rule.contains("inset-inline-end: 0"), "{rule}");
    }

    /// The lengths the meter may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 5] = [
        "1px",   // the borders
        "2px",   // the focus ring, as wide as the page's own
        "44px",  // the meter, a touch target that opens the breakdown
        "100vw", // the breakdown is never wider than the screen, less the page's gutters
        "100%",  // the breakdown sits just under the meter, whatever its height
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_chart_colours_patterns_and_a_reduced_motion_rule() {
        crate::styles::css_guard::assert_tokens_only("ContextMeter", &OWN_LENGTHS);
        let css = crate::styles::css_section("ContextMeter");
        assert!(css.contains("min-height: 44px"), "{css}");
        for n in 1..=6 {
            assert!(css.contains(&format!("var(--chart-{n}")), "segment {n} takes its chart colour: {css}");
        }
        assert!(css.matches("repeating-").count() >= 4, "the segments differ by pattern as well: {css}");
        assert!(css.contains(r#".context-meter[data-state="open"] .context-meter-breakdown"#), "{css}");
        assert!(crate::styles::css_guard::reduced_motion("ContextMeter").contains("transition"), "{css}");
    }
}
