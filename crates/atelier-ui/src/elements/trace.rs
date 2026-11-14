use super::chain_of_thought::format_duration;
use super::task::chevron;
use dioxus::prelude::*;

/// How many levels the names are indented; a span nested deeper keeps that indent, so a deep trace fits a phone.
pub const TRACE_MAX_INDENT: usize = 4;

/// One timed step of a [`Trace`]: a name, when it started and how long it took (in milliseconds from the start of
/// the trace), and the steps it ran inside it.
#[derive(Clone, Debug, PartialEq)]
pub struct TraceSpan {
    pub name: String,
    pub start_ms: f64,
    pub duration_ms: f64,
    pub children: Vec<TraceSpan>,
}

impl TraceSpan {
    pub fn new(name: impl Into<String>, start_ms: f64, duration_ms: f64) -> Self {
        Self { name: name.into(), start_ms, duration_ms, children: Vec::new() }
    }

    /// Adds a step that ran inside this one.
    pub fn child(mut self, span: TraceSpan) -> Self {
        self.children.push(span);
        self
    }
}

/// A time as a finite, non-negative number: anything else counts as zero.
fn clean(ms: f64) -> f64 {
    if ms.is_finite() && ms > 0.0 { ms } else { 0.0 }
}

/// The end of the last span, nested ones included: the length the bars are scaled to. Zero for no spans; a sum too
/// large for a float stays at the largest one.
pub fn trace_total(spans: &[TraceSpan]) -> f64 {
    spans
        .iter()
        .map(|s| (clean(s.start_ms) + clean(s.duration_ms)).min(f64::MAX).max(trace_total(&s.children)))
        .fold(0.0, f64::max)
}

/// How many spans there are, nested ones included.
pub fn trace_count(spans: &[TraceSpan]) -> usize {
    spans.iter().map(|s| 1 + trace_count(&s.children)).sum()
}

/// Where a span's bar starts and how wide it is, as percentages of `total` rounded to two places. The bar never
/// starts before 0 or ends past 100; with no usable total (zero, negative or not finite) both are 0.
pub fn trace_bar(start_ms: f64, duration_ms: f64, total_ms: f64) -> (f64, f64) {
    if !(total_ms.is_finite() && total_ms > 0.0) {
        return (0.0, 0.0);
    }
    let round = |v: f64| (v * 100.0).round() / 100.0;
    let start = (clean(start_ms) / total_ms * 100.0).min(100.0);
    let width = (clean(duration_ms) / total_ms * 100.0).min(100.0 - start);
    (round(start), round(width))
}

/// The indent level of a span `depth` levels down: its depth, capped at [`TRACE_MAX_INDENT`].
pub fn trace_indent(depth: usize) -> usize {
    depth.min(TRACE_MAX_INDENT)
}

/// A timeline of the steps a run took, with how long each took and what ran inside what, such as
/// `Trace { spans: vec![TraceSpan::new("agent", 0.0, 3_400.0).child(TraceSpan::new("search", 120.0, 800.0))] }`.
///
/// A named group: a summary ("7 steps in 3.4s"), then nested lists, one item per span. Each row has the span's
/// name, its duration in words (and its start, for screen readers) and a decorative bar placed and sized against the
/// whole trace through CSS custom properties (`--trace-start`, `--trace-width`), so every bar shares one time scale.
/// A span with children has a native 44px disclosure button (`aria-expanded`, `aria-controls`; Enter and Space),
/// open by default. On a phone the bar sits under the name; from 48rem the name, bar and duration share a row. Names
/// indent up to [`TRACE_MAX_INDENT`] levels. Colours come from tokens; reduced motion drops the bar and chevron motion.
#[component]
pub fn Trace(spans: Vec<TraceSpan>, #[props(into, default = "Trace".to_string())] label: String) -> Element {
    let total = trace_total(&spans);
    let count = trace_count(&spans);
    let steps = if count == 1 { "step" } else { "steps" };
    rsx! {
        div { class: "trace", role: "group", aria_label: "{label}",
            p { class: "trace-summary", "{count} {steps} in {format_duration(total)}" }
            ul { class: "trace-list",
                for (i, span) in spans.into_iter().enumerate() {
                    TraceNode { key: "{i}", span, total, depth: 0 }
                }
            }
        }
    }
}

/// One span of a [`Trace`] and, under it, the spans it ran.
#[component]
fn TraceNode(span: TraceSpan, total: f64, depth: usize) -> Element {
    let scope = dioxus::core::current_scope_id().0;
    let mut open = use_signal(|| true);
    let shown = open();
    let list_id = format!("trace-children-{scope}");
    let (start, width) = trace_bar(span.start_ms, span.duration_ms, total);
    let style = format!("--trace-start: {start}%; --trace-width: {width}%; --trace-depth: {};", trace_indent(depth));
    let has_children = !span.children.is_empty();
    let open_class = if has_children && shown { " open" } else { "" };
    rsx! {
        li { class: "trace-node{open_class}",
            div { class: "trace-row", style: "{style}",
                if has_children {
                    button {
                        class: "trace-toggle",
                        r#type: "button",
                        aria_expanded: "{shown}",
                        aria_controls: "{list_id}",
                        onclick: move |_| open.set(!shown),
                        {chevron("trace-chevron")}
                        span { class: "trace-name", "{span.name}" }
                    }
                } else {
                    span { class: "trace-leaf",
                        span { class: "trace-chevron", aria_hidden: "true" }
                        span { class: "trace-name", "{span.name}" }
                    }
                }
                span { class: "trace-duration",
                    "{format_duration(span.duration_ms)}"
                    span { class: "sr-only", ", from {format_duration(span.start_ms)}" }
                }
                span { class: "trace-track", aria_hidden: "true", span { class: "trace-bar" } }
            }
            if has_children {
                ul { id: "{list_id}", class: "trace-list", hidden: !shown,
                    for (i, child) in span.children.into_iter().enumerate() {
                        TraceNode { key: "{i}", span: child, total, depth: depth + 1 }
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
    use crate::styles::COMPONENTS_SRC;

    fn section() -> &'static str {
        let start = COMPONENTS_SRC.find("/* Trace").expect("a Trace section");
        let end = start + COMPONENTS_SRC[start..].find("/* end Trace */").expect("its end");
        &COMPONENTS_SRC[start..end]
    }

    fn sample() -> Vec<TraceSpan> {
        vec![TraceSpan::new("agent", 0.0, 2_000.0)
            .child(TraceSpan::new("search", 100.0, 500.0).child(TraceSpan::new("fetch", 200.0, 300.0)))
            .child(TraceSpan::new("answer", 1_000.0, 1_500.0))]
    }

    #[test]
    fn bars_are_scaled_to_the_total_and_stay_inside_it() {
        assert_eq!(trace_bar(0.0, 500.0, 2_000.0), (0.0, 25.0));
        assert_eq!(trace_bar(1_000.0, 1_000.0, 2_000.0), (50.0, 50.0));
        assert_eq!(trace_bar(1.0, 1.0, 3.0), (33.33, 33.33));
        assert_eq!(trace_bar(1_500.0, 1_000.0, 2_000.0), (75.0, 25.0), "never ends past 100");
        assert_eq!(trace_bar(5_000.0, 10.0, 2_000.0), (100.0, 0.0), "a start past the end sits at the end");
    }

    #[test]
    fn a_zero_negative_non_finite_or_huge_total_or_span_gives_safe_bars() {
        assert_eq!(trace_bar(0.0, 10.0, 0.0), (0.0, 0.0));
        assert_eq!(trace_bar(0.0, 10.0, -5.0), (0.0, 0.0));
        assert_eq!(trace_bar(0.0, 10.0, f64::NAN), (0.0, 0.0));
        assert_eq!(trace_bar(0.0, 10.0, f64::INFINITY), (0.0, 0.0));
        assert_eq!(trace_bar(-50.0, -10.0, 100.0), (0.0, 0.0), "negative times count as zero");
        assert_eq!(trace_bar(f64::NAN, f64::INFINITY, 100.0), (0.0, 0.0));
        assert_eq!(trace_bar(0.0, f64::MAX, 100.0), (0.0, 100.0));
        assert_eq!(trace_bar(f64::MAX / 2.0, f64::MAX / 2.0, f64::MAX), (50.0, 50.0));
    }

    #[test]
    fn the_total_and_count_include_nested_spans() {
        assert_eq!(trace_total(&sample()), 2_500.0, "the nested answer ends after its parent");
        assert_eq!(trace_count(&sample()), 4);
        assert_eq!((trace_total(&[]), trace_count(&[])), (0.0, 0));
        let huge = [TraceSpan::new("a", f64::MAX, f64::MAX), TraceSpan::new("b", -1.0, f64::NAN)];
        assert_eq!(trace_total(&huge), f64::MAX, "overflow stays finite");
        assert_eq!((0..7).map(trace_indent).collect::<Vec<_>>(), [0, 1, 2, 3, 4, 4, 4]);
    }

    #[test]
    fn it_renders_nested_lists_with_disclosure_buttons_and_scaled_bars() {
        fn app() -> Element {
            rsx! { Trace { label: "Run trace", spans: sample() } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="trace" role="group" aria-label="Run trace""#), "{html}");
        assert!(html.contains(r#"<p class="trace-summary">4 steps in 2.5s</p>"#), "{html}");
        assert_eq!(html.matches(r#"<ul class="trace-list""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"class="trace-list""#).count(), 3, "the top list and two nested ones: {html}");
        assert_eq!(html.matches(r#"<button class="trace-toggle" type="button" aria-expanded="true""#).count(), 2, "{html}");
        assert_eq!(html.matches(r#"class="trace-leaf""#).count(), 2, "{html}");
        assert!(html.contains("--trace-start: 0%; --trace-width: 80%; --trace-depth: 0;"), "{html}");
        assert!(html.contains("--trace-start: 8%; --trace-width: 12%; --trace-depth: 2;"), "{html}");
        assert!(html.contains(r#"<span class="trace-duration">300ms<span class="sr-only">, from 200ms</span></span>"#), "{html}");
        assert!(html.contains(r#"class="trace-track" aria-hidden="true""#), "{html}");
        for (at, _) in html.match_indices("aria-controls=\"") {
            let id = &html[at + 15..at + 15 + html[at + 15..].find('"').unwrap()];
            assert!(html.contains(&format!(r#"id="{id}" class="trace-list""#)), "{id}: {html}");
        }
    }

    #[test]
    fn an_empty_trace_says_so() {
        fn app() -> Element {
            rsx! { Trace { spans: vec![] } }
        }
        let html = render(app);
        assert!(html.contains(">0 steps in 0ms<") && html.contains(r#"aria-label="Trace""#), "{html}");
    }

    /// The lengths the trace may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 4] = [
        "1px",   // the trace's border
        "44px",  // the disclosure buttons, touch targets
        "48rem", // the breakpoint where the bar joins the name's row (a media query cannot read a custom property)
        "6rem",  // the duration column from 48rem, room for "59m 59s" in the label size
    ];

    #[test]
    fn it_is_drawn_from_tokens_phone_first_with_44px_toggles() {
        let css = section();
        assert!(!css.contains('#'), "raw colour in {css}");
        for word in css.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
            let is_length = word.starts_with(|c: char| c.is_ascii_digit() || c == '.') && ["px", "em"].iter().any(|u| word.ends_with(u));
            assert!(!is_length || OWN_LENGTHS.contains(&word), "raw length {word} in the Trace CSS");
        }
        for (property, token) in [("border-radius:", "var(--radius-"), ("font-size:", "var(--text-")] {
            for (at, _) in css.match_indices(property) {
                assert!(css[at + property.len()..].trim_start().starts_with(token), "{}", &css[at..at + 40]);
            }
        }
        assert!(css.contains("min-height: 44px") && css.contains(".trace-list[hidden] { display: none; }"), "{css}");
        assert!(css.contains("var(--trace-start,") && css.contains("var(--trace-width,") && css.contains("var(--trace-depth"), "{css}");
        assert!(css.contains("@media (min-width: 48rem)") && !css.contains("@media (max-width") && !css.contains("width <"), "phone first");
    }

    #[test]
    fn it_holds_still_for_reduced_motion() {
        let reduced = section().split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion rule");
        assert!(reduced.contains(".trace-bar") && reduced.contains("transition: none"), "{reduced}");
    }
}
