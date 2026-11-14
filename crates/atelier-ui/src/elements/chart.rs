//! Bar, line and area charts drawn in SVG, and the pure helpers they are built from (tick steps, scales, bar
//! slots, path strings, stacking, value formatting). The FlowChart reuses the colours, the formatting and the
//! focus helpers.

use dioxus::prelude::*;

use super::calendar::focus_day_script;
use super::input::non_empty;
use super::tooltip::{dismisses, is_open, use_escape_dismiss};

/// One named set of values for a chart: one value per label, `None` where there is no data (a line or area
/// breaks there, a bar is left out). Values that are not finite (NaN, infinity) count as missing.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeries {
    /// Shown in the legend, the tooltip, each point's label and the data table.
    pub name: String,
    /// One value per label, in label order.
    pub values: Vec<Option<f64>>,
}

impl ChartSeries {
    /// A series from plain numbers (`[3.0, 4.5]`) or optional ones (`[Some(3.0), None]`).
    pub fn new<V: Into<Option<f64>>>(name: impl Into<String>, values: impl IntoIterator<Item = V>) -> Self {
        Self { name: name.into(), values: values.into_iter().map(Into::into).collect() }
    }

    /// The value at `i` if there is a finite one.
    pub fn value(&self, i: usize) -> Option<f64> {
        self.values.get(i).copied().flatten().filter(|v| v.is_finite())
    }
}

/// How a chart writes its values, on the axis, in the tooltip, the point labels and the data table:
/// `ChartFormat::new().prefix("$").decimals(2)` writes `$1,200.00`. With `compact`, values from a thousand
/// up are shortened to `1.2k`, `3.4M`, `5B` or `6T`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChartFormat {
    /// Written before the number, after any minus sign: `$`.
    pub prefix: String,
    /// Written after the number: `%`, ` ms`.
    pub suffix: String,
    /// Digits after the decimal point (not used for compact values, which keep at most one).
    pub decimals: usize,
    /// Shorten large values with k, M, B and T.
    pub compact: bool,
}

impl ChartFormat {
    /// Whole numbers with thousands separators.
    pub fn new() -> Self {
        Self::default()
    }

    /// Text before the number.
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// Text after the number.
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// Digits after the decimal point.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// Shorten values from a thousand up (`1.2k`).
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// `v` written in this format, or `No data` when it is not finite.
    pub fn format(&self, v: f64) -> String {
        format_value(v, self)
    }
}

/// `v` written with thousands separators, the format's decimals, prefix and suffix (see [`ChartFormat`]), or
/// `No data` when it is not finite. A value that rounds to zero has no minus sign.
pub fn format_value(v: f64, format: &ChartFormat) -> String {
    if !v.is_finite() {
        return "No data".into();
    }
    let (number, unit) = match format.compact {
        true => compact(v.abs()),
        false => (format!("{:.*}", format.decimals, v.abs()), ""),
    };
    let (int, frac) = match number.split_once('.') {
        Some((i, f)) => (i.to_string(), Some(f.to_string())),
        None => (number.clone(), None),
    };
    let mut grouped = String::new();
    for (k, c) in int.chars().enumerate() {
        if k > 0 && (int.len() - k) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    let zero = number.chars().all(|c| c == '0' || c == '.');
    let sign = if v < 0.0 && !zero { "-" } else { "" };
    let frac = frac.map(|f| format!(".{f}")).unwrap_or_default();
    format!("{sign}{}{grouped}{frac}{unit}{}", format.prefix, format.suffix)
}

/// A non-negative value as a short number and its unit letter: 1200 is `("1.2", "k")`.
fn compact(v: f64) -> (String, &'static str) {
    let units = [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "k")];
    for (size, unit) in units {
        // Round first, so 999,950 is 1M rather than 1000k.
        if (v / size * 10.0).round() / 10.0 >= 1.0 && v >= size * 0.99995 {
            let n = format!("{:.1}", v / size);
            return (n.trim_end_matches('0').trim_end_matches('.').to_string(), unit);
        }
    }
    let n = format!("{:.1}", v);
    (n.trim_end_matches('0').trim_end_matches('.').to_string(), "")
}

/// The step between ticks: 1, 2, 2.5 or 5 times a power of ten, at least `raw`.
fn nice_step(raw: f64) -> f64 {
    let magnitude = 10f64.powf(raw.log10().floor());
    let f = raw / magnitude;
    let nice = [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().find(|n| f <= *n + 1e-9).unwrap_or(10.0);
    nice * magnitude
}

/// `v` rounded to the digits its tick step needs, so 0.1 + 0.2 reads 0.3, and never -0.
fn clean(v: f64, step: f64) -> f64 {
    let digits = (-step.log10()).ceil().max(0.0) as i32 + 1;
    let p = 10f64.powi(digits.min(300));
    let r = if p.is_finite() && (v * p).is_finite() { (v * p).round() / p } else { v };
    if r == 0.0 { 0.0 } else { r }
}

/// About `count` round-numbered ticks that cover `min` to `max`, from at or below `min` to at or above `max`.
///
/// Values that are not finite are left out (if neither end is finite, the axis is 0 to 1). A zero range is widened
/// to include zero (or to 0 to 1 when the value is zero), so a flat series still has an axis. If the range is too
/// big to step through (it overflows), the two ends are returned as they are.
pub fn nice_ticks(min: f64, max: f64, count: usize) -> Vec<f64> {
    let (mut lo, mut hi) = match (min.is_finite(), max.is_finite()) {
        (true, true) => (min.min(max), min.max(max)),
        (true, false) => (min, min),
        (false, true) => (max, max),
        (false, false) => (0.0, 1.0),
    };
    if lo == hi {
        match lo {
            v if v > 0.0 => lo = 0.0,
            v if v < 0.0 => hi = 0.0,
            _ => hi = 1.0,
        }
    }
    let range = hi - lo;
    if !range.is_finite() {
        return vec![lo, hi];
    }
    let step = nice_step(range / (count.max(2) - 1) as f64);
    let (first, last) = ((lo / step).floor(), (hi / step).ceil());
    let n = last - first;
    if !step.is_finite() || step <= 0.0 || !(0.0..=1000.0).contains(&n) {
        return vec![lo, hi];
    }
    (0..=n as usize).map(|k| clean((first + k as f64) * step, step)).collect()
}

/// `v` mapped from `domain` onto `range`, linearly (a flipped range, such as an SVG y axis, works). An empty
/// domain maps everything to the start of the range.
pub fn scale(v: f64, domain: (f64, f64), range: (f64, f64)) -> f64 {
    let (d0, d1) = domain;
    if d1 == d0 || !(d1 - d0).is_finite() {
        return range.0;
    }
    range.0 + (v - d0) / (d1 - d0) * (range.1 - range.0)
}

/// Where the bars of one label go inside its band (`x`, `width`), as `(x, width)` per series.
///
/// The band keeps 15% clear on each side so neighbouring labels' bars stand apart. Grouped bars share the rest
/// with a small gap between them; stacked bars all take the whole of it. A bar is at least 1 wide.
pub fn bar_slots(x: f64, width: f64, series: usize, stacked: bool) -> Vec<(f64, f64)> {
    let n = series.max(1);
    let pad = width * 0.15;
    let inner = (width - 2.0 * pad).max(1.0);
    if stacked || n == 1 {
        return vec![(x + pad, inner); n];
    }
    let gap = (inner / (n as f64 * 6.0)).min(4.0);
    let w = ((inner - gap * (n - 1) as f64) / n as f64).max(1.0);
    (0..n).map(|k| (x + pad + k as f64 * (w + gap), w)).collect()
}

/// A number for a path string: at most two decimals, no trailing zeros, never `-0`.
fn num(v: f64) -> String {
    let s = format!("{:.2}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.to_string() }
}

/// An SVG path through `points` (x, y): `M` starts a run, `L` continues it, and a `None` (or a point that is not
/// finite) breaks the line, so the next point starts a new run with `M`. Empty when there are no points.
pub fn line_path(points: &[Option<(f64, f64)>]) -> String {
    let mut out = Vec::new();
    let mut pen = false;
    for p in points {
        match p {
            Some((x, y)) if x.is_finite() && y.is_finite() => {
                out.push(format!("{}{} {}", if pen { "L" } else { "M" }, num(*x), num(*y)));
                pen = true;
            }
            _ => pen = false,
        }
    }
    out.join(" ")
}

/// An SVG path that fills between a top line and a baseline: each point is (x, top, base). Each unbroken run of
/// two or more points is closed back along its baseline (`Z`); a lone point between gaps has no area.
pub fn area_path(points: &[Option<(f64, f64, f64)>]) -> String {
    let mut runs: Vec<Vec<(f64, f64, f64)>> = vec![Vec::new()];
    for p in points {
        match p {
            Some(p @ (x, t, b)) if x.is_finite() && t.is_finite() && b.is_finite() => runs.last_mut().unwrap().push(*p),
            _ => runs.push(Vec::new()),
        }
    }
    runs.iter()
        .filter(|r| r.len() >= 2)
        .map(|r| {
            let top = r.iter().enumerate().map(|(k, (x, t, _))| format!("{}{} {}", if k == 0 { "M" } else { "L" }, num(*x), num(*t)));
            let base = r.iter().rev().map(|(x, _, b)| format!("L{} {}", num(*x), num(*b)));
            top.chain(base).chain(["Z".to_string()]).collect::<Vec<_>>().join(" ")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Each series' value at each label as `(base, end)`: where its bar or area starts and where its point is.
///
/// Unstacked, every value starts at zero. Stacked, positive values pile up from zero and negative ones down from
/// it, each series on the ones before it at that label. A missing value is `None` and adds nothing.
pub fn stack_values(series: &[ChartSeries], labels: usize, stacked: bool) -> Vec<Vec<Option<(f64, f64)>>> {
    let mut up = vec![0.0; labels];
    let mut down = vec![0.0; labels];
    series
        .iter()
        .map(|s| {
            (0..labels)
                .map(|i| {
                    let v = s.value(i)?;
                    if !stacked {
                        return Some((0.0, v));
                    }
                    let pile = if v >= 0.0 { &mut up[i] } else { &mut down[i] };
                    let base = *pile;
                    *pile += v;
                    Some((base, *pile))
                })
                .collect()
        })
        .collect()
}

/// Show every `n`th label along the bottom axis so labels about `chars` characters long do not run into each
/// other in bands `band` wide (about 7 per character at the label size, plus a gap).
pub fn label_every(band: f64, chars: usize) -> usize {
    let need = chars as f64 * 7.0 + 8.0;
    if band <= 0.0 { 1 } else { (need / band).ceil().max(1.0) as usize }
}

/// The chart's height for its width: a little over half as tall as wide, kept between 220 and 360 so a phone's
/// chart is still tall enough to read and a wide one does not fill the screen.
pub fn chart_height(width: f64) -> f64 {
    (width * 0.55).clamp(220.0, 360.0)
}

/// The data point the arrow keys move to from `at` (series, label) among the points `present[series][label]`:
/// Left and Right go to the series' previous and next point, Up and Down to the previous and next series that has a
/// point at this label, Home and End to the series' first and last point. `None` for any other key or at an end.
pub fn chart_step(key: &str, at: (usize, usize), present: &[Vec<bool>]) -> Option<(usize, usize)> {
    let (s, i) = at;
    let row = present.get(s)?;
    let has = |s: usize, i: usize| present.get(s).and_then(|r| r.get(i)).copied().unwrap_or(false);
    match key {
        "ArrowRight" => (i + 1..row.len()).find(|j| row[*j]).map(|j| (s, j)),
        "ArrowLeft" => (0..i).rev().find(|j| row[*j]).map(|j| (s, j)),
        "ArrowDown" => (s + 1..present.len()).find(|t| has(*t, i)).map(|t| (t, i)),
        "ArrowUp" => (0..s).rev().find(|t| has(*t, i)).map(|t| (t, i)),
        "Home" => (0..row.len()).find(|j| row[*j]).filter(|j| *j != i).map(|j| (s, j)),
        "End" => (0..row.len()).rev().find(|j| row[*j]).filter(|j| *j != i).map(|j| (s, j)),
        _ => None,
    }
}

/// A point's accessible name: `Series, label, value`.
pub fn point_label(series: &str, label: &str, value: &str) -> String {
    format!("{series}, {label}, {value}")
}

/// `a`, `a and b`, `a, b and c`.
pub(crate) fn and_list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The sentence that describes a chart to a screen reader, before its points and its data table.
pub(crate) fn chart_summary(kind: &str, series: &[ChartSeries], labels: &[String]) -> String {
    let names: Vec<&str> = series.iter().map(|s| s.name.as_str()).collect();
    let span = match (labels.first(), labels.last()) {
        (Some(a), Some(b)) if labels.len() > 1 => format!(" from {a} to {b}"),
        (Some(a), _) => format!(" for {a}"),
        _ => String::new(),
    };
    let n = labels.len();
    format!("{kind} of {} across {n} label{}{span}. Tab to a point and use the arrow keys to move between points, or read the data table.", and_list(&names), if n == 1 { "" } else { "s" })
}

/// A marker shape for series `k` (circle, square, triangle, diamond, down triangle, plus, then again) centred on
/// (x, y) with radius `r`, so series differ by shape and not by colour alone.
pub fn marker_path(k: usize, x: f64, y: f64, r: f64) -> String {
    let (n, d) = (num, num);
    match k % 6 {
        0 => format!("M{} {} a{} {} 0 1 0 {} 0 a{} {} 0 1 0 {} 0 Z", n(x - r), n(y), d(r), d(r), d(2.0 * r), d(r), d(r), d(-2.0 * r)),
        1 => {
            let h = r * 0.85;
            format!("M{} {} H{} V{} H{} Z", n(x - h), n(y - h), n(x + h), n(y + h), n(x - h))
        }
        2 => format!("M{} {} L{} {} L{} {} Z", n(x), n(y - r * 1.1), n(x + r), n(y + r * 0.75), n(x - r), n(y + r * 0.75)),
        3 => format!("M{} {} L{} {} L{} {} L{} {} Z", n(x), n(y - r * 1.15), n(x + r * 1.15), n(y), n(x), n(y + r * 1.15), n(x - r * 1.15), n(y)),
        4 => format!("M{} {} L{} {} L{} {} Z", n(x), n(y + r * 1.1), n(x + r), n(y - r * 0.75), n(x - r), n(y - r * 0.75)),
        _ => {
            let (a, b) = (r * 0.35, r);
            format!(
                "M{} {} H{} V{} H{} V{} H{} V{} H{} V{} H{} V{} H{} Z",
                n(x - a), n(y - b), n(x + a), n(y - a), n(x + b), n(y + a), n(x + a), n(y + b), n(x - a), n(y + a), n(x - b), n(y - a), n(x - a)
            )
        }
    }
}

/// The colour class of series `k`: `chart-series-1` to `chart-series-6`, then round again.
pub(crate) fn series_class(k: usize) -> String {
    format!("chart-series-{}", k % 6 + 1)
}

/// Which kind of chart [`ChartView`] draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChartKind {
    Bar,
    Line,
    Area,
}

impl ChartKind {
    fn word(self) -> &'static str {
        match self {
            ChartKind::Bar => "Bar chart",
            ChartKind::Line => "Line chart",
            ChartKind::Area => "Area chart",
        }
    }

    fn class(self) -> &'static str {
        match self {
            ChartKind::Bar => "chart chart--bar",
            ChartKind::Line => "chart chart--line",
            ChartKind::Area => "chart chart--area",
        }
    }
}

/// The fill of bar series `k`: solid for the first, then a pattern (stripes, dots, lines, cross-hatch) so the
/// bars differ without colour.
fn bar_fill(base: &str, k: usize) -> String {
    if k.is_multiple_of(6) { "var(--series)".into() } else { format!("url(#{base}-fill-{})", k % 6) }
}

/// The pattern drawn over bar series `k`'s colour (none for the first).
fn hatch(k: usize) -> Element {
    match k % 6 {
        1 => rsx! { path { class: "chart-hatch", d: "M0 8 L8 0 M-2 2 L2 -2 M6 10 L10 6" } },
        2 => rsx! { circle { class: "chart-dot", cx: "4", cy: "4", r: "1.6" } },
        3 => rsx! { path { class: "chart-hatch", d: "M0 4 H8" } },
        4 => rsx! { path { class: "chart-hatch", d: "M0 8 L8 0 M0 0 L8 8" } },
        _ => rsx! { path { class: "chart-hatch", d: "M4 0 V8" } },
    }
}

/// A bar chart: one bar per series at each label, side by side or (with `stacked`) piled up, with a value axis,
/// gridlines, a legend and a tooltip.
///
/// Each bar is a focusable point named `Series, label, value`. Tab reaches the chart (one tab stop), the arrow keys
/// move between bars (Left and Right along a series, Up and Down between series), Home and End go to a series' ends,
/// and the tooltip shows the focused or hovered bar until Escape dismisses it. The SVG is a `role="group"` named by
/// the title and described by a summary, and a visually hidden `<table>` holds the same data for assistive
/// technology. It fills its container's width (the SVG's viewBox follows the measured width, so the axis text stays
/// at the label size on a phone) and is 220 to 360 tall. Colours come from `--chart-1` to `--chart-6`; series after
/// the first are also patterned, so they differ without colour. Nothing animates.
#[component]
pub fn BarChart(
    #[props(into)] title: String,
    labels: Vec<String>,
    series: Vec<ChartSeries>,
    #[props(default)] stacked: bool,
    #[props(default)] format: ChartFormat,
    #[props(default)] id: String,
) -> Element {
    rsx! { ChartView { kind: ChartKind::Bar, title, labels, series, stacked, format, id } }
}

/// A line chart: one line per series through its values at each label, broken where a value is missing, with a
/// marker of its own shape (and a dash pattern) per series so they differ without colour. The axis need not start
/// at zero. Keyboard, tooltip, table fallback and sizing as for [`BarChart`].
#[component]
pub fn LineChart(
    #[props(into)] title: String,
    labels: Vec<String>,
    series: Vec<ChartSeries>,
    #[props(default)] format: ChartFormat,
    #[props(default)] id: String,
) -> Element {
    rsx! { ChartView { kind: ChartKind::Line, title, labels, series, stacked: false, format, id } }
}

/// An area chart: each series is a line with the area down to zero filled, or (with `stacked`) piled on the
/// series before it. Markers and dashes differ per series as in [`LineChart`]. Keyboard, tooltip, table fallback
/// and sizing as for [`BarChart`].
#[component]
pub fn AreaChart(
    #[props(into)] title: String,
    labels: Vec<String>,
    series: Vec<ChartSeries>,
    #[props(default)] stacked: bool,
    #[props(default)] format: ChartFormat,
    #[props(default)] id: String,
) -> Element {
    rsx! { ChartView { kind: ChartKind::Area, title, labels, series, stacked, format, id } }
}

/// What every chart draws: the figure, the measured SVG, the points, the tooltip, the legend and the table.
#[component]
fn ChartView(kind: ChartKind, title: String, labels: Vec<String>, series: Vec<ChartSeries>, stacked: bool, format: ChartFormat, id: String) -> Element {
    let base = non_empty(&id).unwrap_or_else(|| format!("chart-{}", dioxus::core::current_scope_id().0));
    let mut width = use_signal(|| 640.0_f64);
    let mut hovered = use_signal(|| None::<(usize, usize)>);
    let mut focused = use_signal(|| None::<(usize, usize)>);
    let mut dismissed = use_signal(|| false);
    let mut stop = use_signal(|| None::<(usize, usize)>);
    let active = hovered().or(focused());
    let open = is_open(hovered().is_some(), focused().is_some(), dismissed());
    use_escape_dismiss(&base, open, dismissed);

    let n = labels.len();
    let spans = stack_values(&series, n, stacked);
    let present: Vec<Vec<bool>> = spans.iter().map(|r| r.iter().map(Option::is_some).collect()).collect();
    let first = present.iter().enumerate().find_map(|(s, r)| r.iter().position(|p| *p).map(|i| (s, i)));
    let tab_stop = stop().filter(|(s, i)| present.get(*s).and_then(|r| r.get(*i)).copied().unwrap_or(false)).or(first);

    // The value axis.
    let zero = kind != ChartKind::Line;
    let ends = spans.iter().flatten().flatten().flat_map(|(b, e)| if kind == ChartKind::Line { vec![*e] } else { vec![*b, *e] });
    let (lo, hi) = ends.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
    let (lo, hi) = if zero && lo.is_finite() { (lo.min(0.0), hi.max(0.0)) } else { (lo, hi) };
    let w = width();
    let h = chart_height(w);
    let (top, bottom_pad) = (12.0, 28.0);
    let ticks = nice_ticks(lo, hi, ((h - top - bottom_pad) / 48.0).max(3.0) as usize);
    let domain = (ticks[0], ticks[ticks.len() - 1]);
    let tick_text: Vec<String> = ticks.iter().map(|t| format_value(*t, &format)).collect();
    let left = (tick_text.iter().map(|t| t.chars().count()).max().unwrap_or(1) as f64 * 7.0 + 14.0).max(32.0);
    let longest = labels.iter().map(|l| l.chars().count()).max().unwrap_or(1);
    let rough_band = (w - left - 12.0) / n.max(1) as f64;
    let right = (longest as f64 * 3.5 - rough_band / 2.0 + 4.0).max(12.0);
    let bottom = h - bottom_pad;
    let band = (w - left - right).max(1.0) / n.max(1) as f64;
    let every = label_every(band, longest);
    let y = |v: f64| scale(v, domain, (bottom, top));
    let cx = |i: usize| left + (i as f64 + 0.5) * band;
    let slots: Vec<Vec<(f64, f64)>> = (0..n).map(|i| bar_slots(left + i as f64 * band, band, series.len(), stacked)).collect();
    let hit_r = (band / 2.0).clamp(6.0, 22.0);

    // Where the active point is, for the tooltip, as a share of the drawing.
    let tip = active.filter(|_| open).and_then(|(s, i)| {
        let (b, e) = spans.get(s)?.get(i).copied()??;
        let x = if kind == ChartKind::Bar { slots[i][s].0 + slots[i][s].1 / 2.0 } else { cx(i) };
        let ty = if kind == ChartKind::Bar { y(b.max(e)) } else { y(e) };
        let align = match x / w {
            r if r < 0.25 => "chart-tip chart-tip--start",
            r if r > 0.75 => "chart-tip chart-tip--end",
            _ => "chart-tip",
        };
        let value = series[s].value(i).map(|v| format_value(v, &format)).unwrap_or_default();
        Some((align, x / w * 100.0, ty / h * 100.0, labels[i].clone(), series[s].name.clone(), value))
    });

    let summary = chart_summary(kind.word(), &series, &labels);
    let present_keys = present.clone();
    rsx! {
        figure { class: kind.class(), id: "{base}", "data-state": if open { "open" } else { "closed" },
            figcaption { class: "chart-title", id: "{base}-title", "{title}" }
            p { class: "sr-only", id: "{base}-summary", "{summary}" }
            div {
                class: "chart-plot",
                onresize: move |e: Event<ResizeData>| {
                    if let Ok(size) = e.get_content_box_size() {
                        if size.width > 0.0 && (size.width - *width.peek()).abs() > 0.5 {
                            width.set(size.width);
                        }
                    }
                },
                svg {
                    class: "chart-svg",
                    view_box: "0 0 {num(w)} {num(h)}",
                    "role": "group",
                    "aria-labelledby": "{base}-title",
                    "aria-describedby": "{base}-summary",
                    if kind == ChartKind::Bar {
                        defs {
                            for k in 1..series.len().min(6) {
                                pattern {
                                    key: "{k}",
                                    id: "{base}-fill-{k}",
                                    class: series_class(k),
                                    width: "8",
                                    height: "8",
                                    pattern_units: "userSpaceOnUse",
                                    rect { class: "chart-fill", width: "8", height: "8" }
                                    {hatch(k)}
                                }
                            }
                        }
                    }
                    g { class: "chart-axes", "aria-hidden": "true",
                        for (t, text) in ticks.iter().zip(&tick_text) {
                            g { key: "{text}",
                                line { class: if *t == 0.0 { "chart-grid chart-grid--zero" } else { "chart-grid" }, x1: num(left), x2: num(w - right), y1: num(y(*t)), y2: num(y(*t)) }
                                text { class: "chart-tick", x: num(left - 8.0), y: num(y(*t)), text_anchor: "end", dominant_baseline: "middle", "{text}" }
                            }
                        }
                        for (i, label) in labels.iter().enumerate().filter(|(i, _)| i % every == 0) {
                            text { key: "{i}", class: "chart-tick", x: num(cx(i)), y: num(bottom + 18.0), text_anchor: "middle", "{label}" }
                        }
                    }
                    if kind != ChartKind::Bar {
                        g { class: "chart-lines", "aria-hidden": "true",
                            for (s, row) in spans.iter().enumerate() {
                                g { key: "{s}", class: series_class(s),
                                    if kind == ChartKind::Area {
                                        path { class: "chart-area", d: area_path(&row.iter().enumerate().map(|(i, p)| p.map(|(b, e)| (cx(i), y(e), y(b)))).collect::<Vec<_>>()) }
                                    }
                                    path { class: "chart-line chart-line--{s % 6 + 1}", d: line_path(&row.iter().enumerate().map(|(i, p)| p.map(|(_, e)| (cx(i), y(e)))).collect::<Vec<_>>()) }
                                }
                            }
                        }
                    }
                    for (s, row) in spans.iter().enumerate() {
                        g { key: "{s}", class: "chart-series {series_class(s)}",
                            for (i, span) in row.iter().enumerate() {
                                if let Some((b, e)) = span {
                                    {
                                        let at = (s, i);
                                        let value = series[s].value(i).map(|v| format_value(v, &format)).unwrap_or_default();
                                        let name = point_label(&series[s].name, &labels[i], &value);
                                        let keys = present_keys.clone();
                                        let point_id = format!("{base}-s{s}-p{i}");
                                        let focus_base = base.clone();
                                        let shape = if kind == ChartKind::Bar {
                                            let (x, bw) = slots[i][s];
                                            let (y0, y1) = (y(b.max(*e)), y(b.min(*e)));
                                            rsx! {
                                                rect { class: "chart-hit", x: num(x), y: num(top), width: num(bw), height: num(bottom - top) }
                                                rect { class: "chart-mark chart-bar", x: num(x), y: num(y0), width: num(bw), height: num((y1 - y0).max(1.0)), style: "fill: {bar_fill(&base, s)}" }
                                            }
                                        } else {
                                            rsx! {
                                                circle { class: "chart-hit", cx: num(cx(i)), cy: num(y(*e)), r: num(hit_r) }
                                                path { class: "chart-mark", d: marker_path(s, cx(i), y(*e), 5.0) }
                                            }
                                        };
                                        rsx! {
                                            g {
                                                key: "{i}",
                                                class: "chart-point",
                                                id: "{point_id}",
                                                "role": "img",
                                                "aria-label": "{name}",
                                                "tabindex": if tab_stop == Some(at) { "0" } else { "-1" },
                                                "data-active": (active == Some(at)).then_some("true"),
                                                onmouseenter: move |_| {
                                                    dismissed.set(false);
                                                    hovered.set(Some(at));
                                                },
                                                onmouseleave: move |_| hovered.set(None),
                                                onfocus: move |_| {
                                                    dismissed.set(false);
                                                    stop.set(Some(at));
                                                    focused.set(Some(at));
                                                },
                                                onblur: move |_| focused.set(None),
                                                onkeydown: move |e: KeyboardEvent| {
                                                    let key = e.key().to_string();
                                                    if dismisses(&key) {
                                                        dismissed.set(true);
                                                    } else if let Some((ns, ni)) = chart_step(&key, at, &keys) {
                                                        e.prevent_default();
                                                        stop.set(Some((ns, ni)));
                                                        document::eval(&focus_day_script(&format!("{focus_base}-s{ns}-p{ni}")));
                                                    }
                                                },
                                                {shape}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some((align, left_pc, top_pc, label, name, value)) = tip {
                    div { class: align, role: "tooltip", id: "{base}-tip", style: "left: {left_pc:.2}%; top: {top_pc:.2}%;",
                        strong { "{label}" }
                        span { "{name}: {value}" }
                    }
                }
            }
            ul { class: "chart-legend",
                for (s, one) in series.iter().enumerate() {
                    li { key: "{s}", class: series_class(s),
                        svg { class: "chart-swatch", view_box: "0 0 24 16", "aria-hidden": "true",
                            if kind == ChartKind::Bar {
                                rect { class: "chart-bar", x: "2", y: "2", width: "20", height: "12", style: "fill: {bar_fill(&base, s)}" }
                            } else {
                                path { class: "chart-line chart-line--{s % 6 + 1}", d: "M1 8 H23" }
                                path { class: "chart-mark", d: marker_path(s, 12.0, 8.0, 4.0) }
                            }
                        }
                        "{one.name}"
                    }
                }
            }
            table { class: "sr-only chart-table",
                caption { "{title}" }
                thead {
                    tr {
                        th { scope: "col", "Label" }
                        for (s, one) in series.iter().enumerate() {
                            th { key: "{s}", scope: "col", "{one.name}" }
                        }
                    }
                }
                tbody {
                    for (i, label) in labels.iter().enumerate() {
                        tr { key: "{i}",
                            th { scope: "row", "{label}" }
                            for (s, one) in series.iter().enumerate() {
                                td { key: "{s}", {one.value(i).map(|v| format_value(v, &format)).unwrap_or_else(|| "No data".into())} }
                            }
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
    use crate::styles::css;

    fn months() -> Vec<String> {
        ["Jan", "Feb", "Mar", "Apr"].map(String::from).to_vec()
    }

    // ---- Ticks ----

    #[test]
    fn ticks_are_round_numbers_that_cover_the_data() {
        assert_eq!(nice_ticks(0.0, 100.0, 6), vec![0.0, 20.0, 40.0, 60.0, 80.0, 100.0]);
        assert_eq!(nice_ticks(3.0, 97.0, 5), vec![0.0, 25.0, 50.0, 75.0, 100.0]);
        assert_eq!(nice_ticks(0.0, 0.3, 4), vec![0.0, 0.1, 0.2, 0.3], "no 0.30000000000000004");
        let t = nice_ticks(12.0, 13.0, 5);
        assert!(t[0] <= 12.0 && *t.last().unwrap() >= 13.0, "{t:?}");
    }

    #[test]
    fn a_zero_range_is_widened_to_include_zero() {
        assert_eq!(nice_ticks(0.0, 0.0, 5), vec![0.0, 0.25, 0.5, 0.75, 1.0]);
        let t = nice_ticks(50.0, 50.0, 3);
        assert_eq!((t[0], *t.last().unwrap()), (0.0, 50.0), "{t:?}");
        let t = nice_ticks(-8.0, -8.0, 3);
        assert!(t[0] <= -8.0 && *t.last().unwrap() == 0.0, "{t:?}");
    }

    #[test]
    fn negative_values_get_ticks_through_zero_with_no_minus_zero() {
        let t = nice_ticks(-35.0, 42.0, 5);
        assert!(t[0] <= -35.0 && *t.last().unwrap() >= 42.0 && t.contains(&0.0), "{t:?}");
        assert!(t.iter().all(|v| !(v.is_sign_negative() && *v == 0.0)), "{t:?}");
        assert_eq!(nice_ticks(10.0, -10.0, 3), nice_ticks(-10.0, 10.0, 3), "the ends in either order");
    }

    #[test]
    fn huge_and_tiny_ranges_still_step_in_round_numbers() {
        assert_eq!(nice_ticks(0.0, 4.2e12, 5), vec![0.0, 2e12, 4e12, 6e12]);
        let t = nice_ticks(0.0, 3e-9, 4);
        assert_eq!(t, vec![0.0, 1e-9, 2e-9, 3e-9]);
        assert_eq!(nice_ticks(-f64::MAX, f64::MAX, 5), vec![-f64::MAX, f64::MAX], "an overflowing range keeps its ends");
    }

    #[test]
    fn ends_that_are_not_finite_are_left_out() {
        assert_eq!(nice_ticks(f64::NAN, f64::NAN, 5), vec![0.0, 0.25, 0.5, 0.75, 1.0]);
        assert_eq!(nice_ticks(f64::NEG_INFINITY, 40.0, 3), nice_ticks(40.0, 40.0, 3));
        assert_eq!(nice_ticks(10.0, f64::INFINITY, 3), nice_ticks(10.0, 10.0, 3));
        assert!(nice_ticks(0.0, 100.0, 0).len() >= 2, "a count under two still gives an axis");
    }

    // ---- Scale, bars, paths, stacking ----

    #[test]
    fn the_scale_maps_the_domain_onto_the_range_including_a_flipped_one() {
        assert_eq!(scale(5.0, (0.0, 10.0), (0.0, 100.0)), 50.0);
        assert_eq!(scale(0.0, (0.0, 10.0), (200.0, 0.0)), 200.0);
        assert_eq!(scale(10.0, (0.0, 10.0), (200.0, 0.0)), 0.0);
        assert_eq!(scale(-5.0, (-10.0, 10.0), (100.0, 0.0)), 75.0);
        assert_eq!(scale(3.0, (2.0, 2.0), (40.0, 0.0)), 40.0, "an empty domain");
    }

    #[test]
    fn grouped_bars_share_the_band_in_equal_slots_that_do_not_touch() {
        let slots = bar_slots(100.0, 60.0, 3, false);
        assert_eq!(slots.len(), 3);
        let (first, last) = (slots[0], slots[2]);
        assert!((first.0 - 109.0).abs() < 1e-9, "15% clear on the left: {slots:?}");
        assert!((last.0 + last.1 - 151.0).abs() < 1e-9, "15% clear on the right: {slots:?}");
        assert!(slots.iter().all(|s| (s.1 - first.1).abs() < 1e-9), "equal widths");
        assert!(slots.windows(2).all(|w| w[1].0 > w[0].0 + w[0].1), "a gap between bars: {slots:?}");
        assert_eq!(bar_slots(0.0, 50.0, 3, true), vec![(7.5, 35.0); 3], "stacked bars take the whole inner band");
        assert!(bar_slots(0.0, 2.0, 8, false).iter().all(|s| s.1 >= 1.0), "a bar is at least 1 wide");
        assert_eq!(bar_slots(0.0, 10.0, 0, false).len(), 1);
    }

    #[test]
    fn a_line_path_moves_then_draws_and_breaks_at_gaps() {
        assert_eq!(line_path(&[Some((0.0, 10.0)), Some((20.0, 5.5)), Some((40.0, 0.0))]), "M0 10 L20 5.5 L40 0");
        assert_eq!(
            line_path(&[Some((0.0, 1.0)), None, Some((20.0, 2.0)), Some((30.0, 3.0)), Some((f64::NAN, 1.0)), Some((50.0, 4.0))]),
            "M0 1 M20 2 L30 3 M50 4"
        );
        assert_eq!(line_path(&[]), "");
        assert_eq!(line_path(&[None, None]), "");
        assert_eq!(line_path(&[Some((1.234, -0.001))]), "M1.23 0", "two decimals, no minus zero");
    }

    #[test]
    fn an_area_closes_each_run_along_its_baseline() {
        assert_eq!(area_path(&[Some((0.0, 10.0, 50.0)), Some((20.0, 5.0, 50.0))]), "M0 10 L20 5 L20 50 L0 50 Z");
        assert_eq!(
            area_path(&[Some((0.0, 1.0, 9.0)), Some((10.0, 2.0, 8.0)), None, Some((20.0, 3.0, 9.0)), None, Some((30.0, 4.0, 9.0)), Some((40.0, 5.0, 7.0))]),
            "M0 1 L10 2 L10 8 L0 9 Z M30 4 L40 5 L40 7 L30 9 Z",
            "a lone point has no area; a stacked base follows the series below"
        );
        assert_eq!(area_path(&[None]), "");
    }

    #[test]
    fn stacking_piles_positive_values_up_and_negative_values_down_and_skips_gaps() {
        let s = [ChartSeries::new("a", [Some(2.0), Some(-1.0), None]), ChartSeries::new("b", [Some(3.0), Some(-4.0), Some(f64::NAN)]), ChartSeries::new("c", [Some(1.0), Some(5.0), Some(6.0)])];
        let stacked = stack_values(&s, 3, true);
        assert_eq!(stacked[0], vec![Some((0.0, 2.0)), Some((0.0, -1.0)), None]);
        assert_eq!(stacked[1], vec![Some((2.0, 5.0)), Some((-1.0, -5.0)), None], "NaN is missing");
        assert_eq!(stacked[2], vec![Some((5.0, 6.0)), Some((0.0, 5.0)), Some((0.0, 6.0))]);
        let flat = stack_values(&s, 3, false);
        assert_eq!(flat[1], vec![Some((0.0, 3.0)), Some((0.0, -4.0)), None]);
        assert_eq!(stack_values(&s, 4, false)[2][3], None, "a value past the end of a series is missing");
    }

    // ---- Formatting, labels, keys ----

    #[test]
    fn values_are_written_with_separators_decimals_prefix_suffix_and_compact_units() {
        assert_eq!(format_value(1234567.0, &ChartFormat::new()), "1,234,567");
        assert_eq!(format_value(-1200.5, &ChartFormat::new().prefix("$").decimals(2)), "-$1,200.50");
        assert_eq!(format_value(12.0, &ChartFormat::new().suffix("%")), "12%");
        assert_eq!(format_value(-0.004, &ChartFormat::new().decimals(2)), "0.00", "no minus zero");
        assert_eq!(format_value(999.0, &ChartFormat::new()), "999");
        assert_eq!(format_value(f64::NAN, &ChartFormat::new()), "No data");
        let c = ChartFormat::new().compact();
        assert_eq!(format_value(1200.0, &c), "1.2k");
        assert_eq!(format_value(3_400_000.0, &c), "3.4M");
        assert_eq!(format_value(999_960.0, &c), "1M", "rounds up into the next unit");
        assert_eq!(format_value(5e9, &c), "5B");
        assert_eq!(format_value(-6e12, &c.clone().prefix("$")), "-$6T");
        assert_eq!(format_value(42.26, &c), "42.3");
    }

    #[test]
    fn labels_are_thinned_to_fit_their_bands() {
        assert_eq!(label_every(80.0, 3), 1);
        assert_eq!(label_every(20.0, 3), 2);
        assert_eq!(label_every(10.0, 8), 7);
        assert_eq!(label_every(0.0, 8), 1);
    }

    #[test]
    fn a_chart_is_a_little_over_half_as_tall_as_wide_within_limits() {
        assert_eq!(chart_height(500.0), 275.0);
        assert_eq!(chart_height(288.0), 220.0, "a phone");
        assert_eq!(chart_height(1200.0), 360.0);
    }

    #[test]
    fn the_arrow_keys_move_along_a_series_and_between_series_skipping_gaps() {
        let present = vec![vec![true, false, true, true], vec![true, true, false, true], vec![false, false, true, false]];
        assert_eq!(chart_step("ArrowRight", (0, 0), &present), Some((0, 2)), "skips the gap");
        assert_eq!(chart_step("ArrowRight", (0, 3), &present), None, "the end");
        assert_eq!(chart_step("ArrowLeft", (0, 2), &present), Some((0, 0)));
        assert_eq!(chart_step("ArrowDown", (0, 2), &present), Some((2, 2)), "the next series with a point here");
        assert_eq!(chart_step("ArrowUp", (2, 2), &present), Some((0, 2)));
        assert_eq!(chart_step("ArrowUp", (0, 0), &present), None);
        assert_eq!(chart_step("End", (1, 0), &present), Some((1, 3)));
        assert_eq!(chart_step("Home", (1, 3), &present), Some((1, 0)));
        assert_eq!(chart_step("Home", (1, 0), &present), None, "already there");
        assert_eq!(chart_step("Enter", (1, 0), &present), None);
        assert_eq!(chart_step("ArrowRight", (9, 0), &present), None, "a series that is not there");
    }

    #[test]
    fn a_point_is_named_series_label_value_and_the_chart_is_summarised() {
        assert_eq!(point_label("Visits", "Mar", "1,200"), "Visits, Mar, 1,200");
        assert_eq!(and_list(&["a", "b", "c"]), "a, b and c");
        let s = [ChartSeries::new("Visits", [1.0]), ChartSeries::new("Signups", [2.0])];
        let text = chart_summary("Bar chart", &s, &months());
        assert!(text.starts_with("Bar chart of Visits and Signups across 4 labels from Jan to Apr."), "{text}");
    }

    #[test]
    fn each_series_has_its_own_marker_shape_and_colour_class() {
        let shapes: Vec<String> = (0..6).map(|k| marker_path(k, 10.0, 10.0, 4.0)).collect();
        for (a, s) in shapes.iter().enumerate() {
            assert!(s.starts_with('M') && s.ends_with('Z'), "{s}");
            assert!(shapes.iter().skip(a + 1).all(|t| t != s), "shape {a} repeats");
        }
        assert_eq!(marker_path(6, 1.0, 1.0, 1.0), marker_path(0, 1.0, 1.0, 1.0));
        assert_eq!(series_class(0), "chart-series-1");
        assert_eq!(series_class(7), "chart-series-2");
    }

    // ---- Rendering ----

    fn bar_app() -> Element {
        rsx! {
            BarChart {
                title: "Visits",
                id: "v",
                labels: months(),
                series: vec![ChartSeries::new("Web", [10.0, 20.0, 30.0, 40.0]), ChartSeries::new("App", [Some(5.0), None, Some(15.0), Some(25.0)])],
                format: ChartFormat::new().suffix("k"),
            }
        }
    }

    #[test]
    fn a_bar_chart_is_a_named_figure_with_a_described_svg_group() {
        let html = render(bar_app);
        assert!(html.starts_with(r#"<figure class="chart chart--bar" id="v" data-state="closed">"#), "{html}");
        assert!(html.contains(r#"<figcaption class="chart-title" id="v-title">Visits</figcaption>"#), "{html}");
        assert!(html.contains(r#"<p class="sr-only" id="v-summary">Bar chart of Web and App across 4 labels from Jan to Apr."#), "{html}");
        assert!(html.contains(r#"viewBox="0 0 640 352""#), "{html}");
        assert!(html.contains(r#"role="group" aria-labelledby="v-title" aria-describedby="v-summary""#), "{html}");
        assert!(!html.contains("role=\"tooltip\""), "no tooltip until a point is hovered or focused");
    }

    #[test]
    fn every_bar_is_a_named_point_and_only_the_first_is_a_tab_stop() {
        let html = render(bar_app);
        assert_eq!(html.matches(r#"class="chart-point""#).count(), 7, "one per value, none for the gap: {html}");
        assert!(html.contains(r#"id="v-s0-p0" role="img" aria-label="Web, Jan, 10k" tabindex="0""#), "{html}");
        assert!(html.contains(r#"id="v-s1-p2" role="img" aria-label="App, Mar, 15k" tabindex="-1""#), "{html}");
        assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "{html}");
        assert!(!html.contains("v-s1-p1"), "{html}");
    }

    #[test]
    fn bar_series_after_the_first_are_patterned_and_the_legend_matches() {
        let html = render(bar_app);
        assert!(html.contains(r#"<pattern id="v-fill-1" class="chart-series-2""#), "{html}");
        assert!(html.contains(r#"style="fill: url(#v-fill-1)""#) && html.contains(r#"style="fill: var(--series)""#), "an inline fill, which the marks' CSS fill cannot override: {html}");
        assert!(html.contains(r#"<ul class="chart-legend"><li class="chart-series-1">"#), "{html}");
        assert!(html.contains(r#"<svg class="chart-swatch" viewBox="0 0 24 16" aria-hidden="true">"#), "{html}");
    }

    #[test]
    fn the_axes_are_hidden_from_assistive_technology_and_show_formatted_ticks() {
        let html = render(bar_app);
        assert!(html.contains(r#"<g class="chart-axes" aria-hidden="true">"#), "{html}");
        assert!(html.contains(">40k</text>") && html.contains(">0k</text>"), "{html}");
        assert!(html.contains(r#"class="chart-grid chart-grid--zero""#), "{html}");
        assert!(html.contains(r#"text-anchor="middle">Jan</text>"#), "{html}");
    }

    #[test]
    fn a_hidden_table_holds_the_same_data() {
        let html = render(bar_app);
        assert!(html.contains(r#"<table class="sr-only chart-table"><caption>Visits</caption>"#), "{html}");
        assert!(html.contains(r#"<th scope="col">Label</th><th scope="col">Web</th><th scope="col">App</th>"#), "{html}");
        assert!(html.contains(r#"<th scope="row">Feb</th><td>20k</td><td>No data</td>"#), "{html}");
    }

    #[test]
    fn a_line_chart_breaks_at_gaps_and_marks_each_series_in_its_own_shape() {
        fn app() -> Element {
            rsx! { LineChart { title: "Latency", id: "l", labels: months(), series: vec![ChartSeries::new("p50", [Some(5.0), None, Some(7.0), Some(8.0)]), ChartSeries::new("p95", [9.0, 12.0, 11.0, 15.0])] } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<figure class="chart chart--line" id="l""#), "{html}");
        assert!(html.contains(r#"<g class="chart-lines" aria-hidden="true">"#), "{html}");
        let line = html.split(r#"class="chart-line chart-line--1" d=""#).nth(1).unwrap();
        assert_eq!(line.split('"').next().unwrap().matches('M').count(), 2, "the gap breaks the line: {line}");
        assert!(html.contains(r#"aria-label="p95, Feb, 12""#), "{html}");
        assert!(!html.contains("<pattern"), "lines are told apart by marker and dash, not patterns");
    }

    #[test]
    fn an_area_chart_fills_down_to_zero_or_onto_the_series_below_when_stacked() {
        fn app() -> Element {
            rsx! { AreaChart { title: "Load", id: "a", stacked: true, labels: months(), series: vec![ChartSeries::new("CPU", [1.0, 2.0, 3.0, 4.0]), ChartSeries::new("IO", [1.0, 1.0, 1.0, 1.0])] } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<figure class="chart chart--area" id="a""#), "{html}");
        assert_eq!(html.matches(r#"class="chart-area""#).count(), 2, "{html}");
        assert!(html.contains(r#"aria-label="IO, Apr, 1""#), "the point names the series' own value, not the stack: {html}");
    }

    #[test]
    fn an_empty_chart_still_renders_an_axis_and_no_points() {
        fn app() -> Element {
            rsx! { BarChart { title: "Nothing yet", labels: Vec::<String>::new(), series: vec![] } }
        }
        let html = render(app);
        assert!(html.contains("Nothing yet") && !html.contains("chart-point"), "{html}");
    }

    // ---- Styles ----

    #[test]
    fn charts_are_styled_from_tokens_scale_with_their_container_and_never_animate() {
        // 100%: the SVG fills its container and the tip sits a whole tip-height above its point; 50%: it is centred on it.
        css::assert_tokens_only("Chart", &["100%", "50%"]);
        let section = css::section("Chart");
        assert!(css::rule(section, ".chart-svg").contains("width: 100%") && css::rule(section, ".chart-svg").contains("height: auto"));
        for k in 1..=6 {
            assert!(css::rule(section, &format!(".chart-series-{k}")).contains(&format!("--series: var(--chart-{k})")), "series {k}");
        }
        assert!(css::rule(section, ".chart-tick").contains("fill: currentColor") && css::rule(section, ".chart-tick").contains("var(--color-text-muted)"));
        assert!(css::rule(section, ".chart-point:focus-visible .chart-mark").contains("var(--color-text)"), "a focus mark that does not rely on colour hue");
        assert!(css::rule(section, ".chart-table").contains("table-layout: fixed"), "a hidden table does not grow to its content");
        assert!(!section.contains("animation") && !section.contains("transition"), "nothing draws in, so there is nothing to cut for reduced motion");
    }

    // ---- Colour tokens ----

    /// `--name: value;` lines of the block whose header is exactly `header`.
    fn block(src: &'static str, header: &str) -> Vec<(&'static str, &'static str)> {
        let at = src.find(&format!("{header} {{")).unwrap_or_else(|| panic!("{header}"));
        let body = &src[at..at + src[at..].find('}').unwrap()];
        body.lines()
            .filter_map(|l| l.trim().strip_prefix("--").and_then(|l| l.split_once(':')))
            .map(|(k, v)| (k, v.split(';').next().unwrap().trim()))
            .collect()
    }

    fn rgb(hex: &str) -> (f64, f64, f64) {
        let h = hex.trim_start_matches('#');
        let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap() as f64 / 255.0;
        (c(0), c(2), c(4))
    }

    fn contrast(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
        let lin = |v: f64| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        let lum = |(r, g, b): (f64, f64, f64)| 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    /// Every theme of every palette: (name, its variables), the palette's own over the tokens' defaults.
    pub(crate) fn themes() -> Vec<(String, Vec<(&'static str, &'static str)>)> {
        use crate::styles::{PALETTES_SRC, TOKENS_SRC};
        let light = block(TOKENS_SRC, ":root");
        let dark = block(TOKENS_SRC, r#":root[data-theme="dark"]"#);
        let mut out = vec![("emerald light".to_string(), light.clone()), ("emerald dark".to_string(), dark.clone())];
        for header in PALETTES_SRC.lines().filter(|l| l.starts_with(":root[data-palette=")) {
            let header = header.trim_end_matches(" {");
            let is_dark = header.ends_with(r#"[data-theme="dark"]"#);
            let mut vars = if is_dark { dark.clone() } else { light.clone() };
            vars.extend(block(PALETTES_SRC, header));
            out.push((header.to_string(), vars));
        }
        out
    }

    /// The `--chart-*` lines of the tokens.
    fn chart_vars() -> Vec<(&'static str, &'static str)> {
        crate::styles::TOKENS_SRC
            .lines()
            .filter_map(|l| l.trim().strip_prefix("--").filter(|l| l.starts_with("chart-")).and_then(|l| l.split_once(':')))
            .map(|(k, v)| (k, v.split(';').next().unwrap().trim()))
            .collect()
    }

    /// The colour a variable ends at, following `var(--x)` references.
    pub(crate) fn resolve(vars: &[(&str, &'static str)], name: &str) -> (f64, f64, f64) {
        let all: Vec<(&str, &str)> = chart_vars().into_iter().chain(vars.iter().copied()).collect();
        let mut v = all.iter().rev().find(|(k, _)| *k == name).unwrap_or_else(|| panic!("--{name}")).1;
        while let Some(inner) = v.strip_prefix("var(--").and_then(|r| r.strip_suffix(')')) {
            v = all.iter().rev().find(|(k, _)| *k == inner).unwrap_or_else(|| panic!("--{inner}")).1;
        }
        rgb(v)
    }

    #[test]
    fn the_six_chart_colours_come_from_tokens_stand_out_from_the_surface_and_differ_in_every_palette_and_theme() {
        let chart = chart_vars();
        assert_eq!(chart.iter().filter(|(k, _)| k.starts_with("chart-")).count(), 6, "{chart:?}");
        assert!(chart.iter().all(|(_, v)| v.starts_with("var(--color-")), "derived from the colour tokens: {chart:?}");
        for (theme, vars) in themes() {
            let colours: Vec<_> = (1..=6).map(|k| resolve(&vars, &format!("chart-{k}"))).collect();
            for (k, c) in colours.iter().enumerate() {
                for ground in ["color-surface", "color-bg"] {
                    let r = contrast(*c, resolve(&vars, ground));
                    assert!(r >= 3.0, "{theme}: --chart-{} is {r:.2}:1 on --{ground}", k + 1);
                }
                assert!(colours.iter().skip(k + 1).all(|d| d != c), "{theme}: --chart-{} repeats", k + 1);
            }
        }
    }
}
