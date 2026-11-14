//! A flow (Sankey) chart: labelled nodes in columns joined by curved bands whose width shows the amount, and the
//! pure layout behind it.

use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;

use super::calendar::focus_day_script;
use super::chart::{and_list, format_value, series_class, ChartFormat};
use super::input::non_empty;

/// A node of a [`FlowChart`]: an id that links refer to and the label shown beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowNode {
    /// Unique among the nodes; a later node with the same id is ignored.
    pub id: String,
    /// Shown beside the node and in its accessible name.
    pub label: String,
}

impl FlowNode {
    /// A node with its id and label.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into() }
    }
}

/// A flow of `value` from one node to another, by their ids.
#[derive(Clone, Debug, PartialEq)]
pub struct FlowLink {
    /// The id of the node it leaves.
    pub from: String,
    /// The id of the node it reaches.
    pub to: String,
    /// The amount, which sets the band's width.
    pub value: f64,
}

impl FlowLink {
    /// A flow of `value` from `from` to `to`.
    pub fn new(from: impl Into<String>, to: impl Into<String>, value: f64) -> Self {
        Self { from: from.into(), to: to.into(), value }
    }
}

/// Where [`flow_layout`] put a node: its column, its top and height in the drawing, and its amount (the larger of
/// what flows in and what flows out).
#[derive(Clone, Debug, PartialEq)]
pub struct FlowNodeBox {
    /// The node's index in the nodes passed in.
    pub node: usize,
    /// Its column, 0 on the left.
    pub column: usize,
    /// The top of its bar.
    pub y: f64,
    /// The height of its bar.
    pub height: f64,
    /// The larger of its inflow and outflow.
    pub value: f64,
}

/// Where [`flow_layout`] put a band: the link it draws, the node boxes it joins, its width and the middle of each
/// end.
#[derive(Clone, Debug, PartialEq)]
pub struct FlowBand {
    /// The link's index in the links passed in.
    pub link: usize,
    /// The index in [`FlowLayout::nodes`] of the box it leaves. That is the input node's index only when no id repeats;
    /// `layout.nodes[band.from].node` is always the input node.
    pub from: usize,
    /// The index in [`FlowLayout::nodes`] of the box it reaches (see `from`).
    pub to: usize,
    /// The link's amount.
    pub value: f64,
    /// The band's width: proportional to the amount, and at least [`FLOW_MIN_BAND`].
    pub width: f64,
    /// The middle of its end at the source node.
    pub y0: f64,
    /// The middle of its end at the target node.
    pub y1: f64,
}

/// What [`flow_layout`] returns: a box per node (in node order, without repeated ids), a band per link it kept, the
/// number of columns, the drawing's height and the links it ignored. [`FlowItem`]s index `nodes` and `bands`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlowLayout {
    /// One per node, in the order passed in (a node with a repeated id gets none).
    pub nodes: Vec<FlowNodeBox>,
    /// One per link kept, in link order.
    pub bands: Vec<FlowBand>,
    /// How many columns the nodes take.
    pub columns: usize,
    /// The drawing's height: [`FLOW_HEIGHT`], or more when the minimum sizes need it.
    pub height: f64,
    /// The indices of the links left out, in order.
    pub ignored: Vec<usize>,
}

/// The height the layout aims for.
pub const FLOW_HEIGHT: f64 = 320.0;
/// The space between two nodes in a column: enough for their labels not to touch.
pub const FLOW_GAP: f64 = 16.0;
/// The thinnest node bar.
pub const FLOW_MIN_NODE: f64 = 4.0;
/// The thinnest band, so a small flow is still seen.
pub const FLOW_MIN_BAND: f64 = 1.5;

/// Reachability along the links kept so far, with its buffers kept between questions: a visit stamp per node instead
/// of a fresh `seen` list, and one stack.
struct Reach {
    seen: Vec<u32>,
    stamp: u32,
    stack: Vec<usize>,
}

impl Reach {
    fn new(count: usize) -> Self {
        Self { seen: vec![0; count], stamp: 0, stack: Vec::new() }
    }

    /// Whether `to` can be reached from `from` along `out`. A node with nothing flowing out (most targets, as links
    /// usually arrive in column order) answers at once.
    fn reaches(&mut self, out: &[Vec<usize>], from: usize, to: usize) -> bool {
        if from == to {
            return true;
        }
        if out[from].is_empty() {
            return false;
        }
        self.stamp += 1;
        self.stack.clear();
        self.stack.push(from);
        while let Some(n) = self.stack.pop() {
            if n == to {
                return true;
            }
            if self.seen[n] != self.stamp {
                self.seen[n] = self.stamp;
                self.stack.extend(&out[n]);
            }
        }
        false
    }
}

/// Lays a flow chart out: nodes in columns, bands between them.
///
/// Links are taken in order. A link is ignored (and listed in `ignored`) when either id is not a node, when it
/// joins a node to itself, when its value is not a positive finite number, or when it would close a cycle (its
/// target already reaches its source through the links kept before it). A node's column is the longest path to it
/// from a node with nothing flowing in (so every band runs left to right), and nodes keep their given order within a
/// column. One scale turns amounts into heights so the fullest column fills [`FLOW_HEIGHT`]; a band is at least
/// [`FLOW_MIN_BAND`] wide and a node at least [`FLOW_MIN_NODE`] tall and as tall as the bands at either side, and
/// nodes are [`FLOW_GAP`] apart, so they never overlap (the height grows if the minimums need it). Each column is
/// centred. A band leaves its source and reaches its target in the order of the nodes at its other end, which keeps
/// crossings down. With no amounts at all every node is the minimum height.
///
/// A node whose id repeats an earlier one is left out, so `nodes` of the layout can be shorter than the nodes passed
/// in: a band's `from` and `to` index the layout's boxes, and `layout.nodes[band.from].node` is the node passed in.
///
/// The work is linear in nodes plus links, apart from the cycle check, which walks the kept links from a target only
/// when that target already has links out.
pub fn flow_layout(nodes: &[FlowNode], links: &[FlowLink]) -> FlowLayout {
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut kept_nodes = Vec::new();
    for (i, n) in nodes.iter().enumerate() {
        if !index.contains_key(n.id.as_str()) {
            index.insert(n.id.as_str(), kept_nodes.len());
            kept_nodes.push(i);
        }
    }
    let count = kept_nodes.len();
    let mut out: Vec<Vec<usize>> = vec![Vec::new(); count];
    let mut reach = Reach::new(count);
    let (mut kept, mut ignored) = (Vec::new(), Vec::new());
    for (li, l) in links.iter().enumerate() {
        match (index.get(l.from.as_str()), index.get(l.to.as_str())) {
            (Some(&a), Some(&b)) if a != b && l.value.is_finite() && l.value > 0.0 && !reach.reaches(&out, b, a) => {
                out[a].push(b);
                kept.push((li, a, b, l.value));
            }
            _ => ignored.push(li),
        }
    }

    // Columns: the longest path in, over the nodes in topological order (Kahn), once.
    let mut indegree = vec![0usize; count];
    for &(_, _, b, _) in &kept {
        indegree[b] += 1;
    }
    let mut column = vec![0usize; count];
    let mut queue: std::collections::VecDeque<usize> = (0..count).filter(|n| indegree[*n] == 0).collect();
    while let Some(a) = queue.pop_front() {
        for &b in &out[a] {
            column[b] = column[b].max(column[a] + 1);
            indegree[b] -= 1;
            if indegree[b] == 0 {
                queue.push_back(b);
            }
        }
    }
    let columns = if count == 0 { 0 } else { column.iter().max().unwrap() + 1 };

    let (mut inflow, mut outflow) = (vec![0.0; count], vec![0.0; count]);
    for &(_, a, b, v) in &kept {
        outflow[a] += v;
        inflow[b] += v;
    }
    let value: Vec<f64> = (0..count).map(|n| f64::max(inflow[n], outflow[n])).collect();
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); columns];
    for n in 0..count {
        members[column[n]].push(n);
    }
    let k = members
        .iter()
        .filter_map(|m| {
            let total: f64 = m.iter().map(|n| value[*n]).sum();
            (total > 0.0).then(|| ((FLOW_HEIGHT - FLOW_GAP * (m.len() as f64 - 1.0)).max(0.0) - FLOW_MIN_NODE * m.iter().filter(|n| value[**n] == 0.0).count() as f64).max(0.0) / total)
        })
        .fold(f64::INFINITY, f64::min);
    let k = if k.is_finite() { k } else { 0.0 };

    let width: Vec<f64> = kept.iter().map(|(_, _, _, v)| (v * k).max(FLOW_MIN_BAND)).collect();
    let (mut leaving, mut arriving): (Vec<Vec<usize>>, Vec<Vec<usize>>) = (vec![Vec::new(); count], vec![Vec::new(); count]);
    for (j, &(_, a, b, _)) in kept.iter().enumerate() {
        leaving[a].push(j);
        arriving[b].push(j);
    }
    let sum = |js: &[usize]| js.iter().map(|j| width[*j]).sum::<f64>();
    let height: Vec<f64> = (0..count).map(|n| (value[n] * k).max(sum(&arriving[n])).max(sum(&leaving[n])).max(FLOW_MIN_NODE)).collect();
    let totals: Vec<f64> = members.iter().map(|m| m.iter().map(|n| height[*n]).sum::<f64>() + FLOW_GAP * (m.len() as f64 - 1.0).max(0.0)).collect();
    let full = totals.iter().copied().fold(FLOW_HEIGHT, f64::max);
    let mut y = vec![0.0; count];
    for (m, total) in members.iter().zip(&totals) {
        let mut at = (full - total) / 2.0;
        for &n in m {
            y[n] = at;
            at += height[n] + FLOW_GAP;
        }
    }

    // Band ends: stacked down each node in the order of the other end's position.
    let (mut y0, mut y1) = (vec![0.0; kept.len()], vec![0.0; kept.len()]);
    for n in 0..count {
        leaving[n].sort_by(|a, b| y[kept[*a].2].total_cmp(&y[kept[*b].2]).then(a.cmp(b)));
        let mut at = y[n];
        for &j in &leaving[n] {
            y0[j] = at + width[j] / 2.0;
            at += width[j];
        }
        arriving[n].sort_by(|a, b| y[kept[*a].1].total_cmp(&y[kept[*b].1]).then(a.cmp(b)));
        let mut at = y[n];
        for &j in &arriving[n] {
            y1[j] = at + width[j] / 2.0;
            at += width[j];
        }
    }

    FlowLayout {
        nodes: (0..count).map(|n| FlowNodeBox { node: kept_nodes[n], column: column[n], y: y[n], height: height[n], value: value[n] }).collect(),
        bands: kept.iter().enumerate().map(|(j, &(link, from, to, value))| FlowBand { link, from, to, value, width: width[j], y0: y0[j], y1: y1[j] }).collect(),
        columns,
        height: full,
        ignored,
    }
}

/// A number for a path string: at most two decimals, no trailing zeros, never `-0`.
fn num(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" { "0".to_string() } else { s }
}

/// A band as a filled ribbon `width` wide whose middle runs from (x0, y0) to (x1, y1): a cubic Bezier along the top
/// that leaves and arrives level (its control points halfway across), straight down the target end, the same curve
/// back along the bottom, and closed. A filled shape rather than a wide stroke, so its box is its ink in every browser.
pub fn band_path(x0: f64, y0: f64, x1: f64, y1: f64, width: f64) -> String {
    let (n, xm, h) = (num, (x0 + x1) / 2.0, width / 2.0);
    format!(
        "M{} {} C{} {} {} {} {} {} L{} {} C{} {} {} {} {} {} Z",
        n(x0), n(y0 - h), n(xm), n(y0 - h), n(xm), n(y1 - h), n(x1), n(y1 - h),
        n(x1), n(y1 + h), n(xm), n(y1 + h), n(xm), n(y0 + h), n(x0), n(y0 + h)
    )
}

/// A band's centre line, for the wider invisible target that makes a thin band easy to point at.
fn centre_line(x0: f64, y0: f64, x1: f64, y1: f64) -> String {
    let xm = (x0 + x1) / 2.0;
    format!("M{} {} C{} {} {} {} {} {}", num(x0), num(y0), num(xm), num(y0), num(xm), num(y1), num(x1), num(y1))
}

/// How wide to draw the chart in a container `measured` wide when its columns and labels need `needed`: the
/// container's width if that is enough, or `needed` and `true`, meaning the chart scrolls sideways inside its own
/// region (the page itself never does).
pub fn flow_width(measured: f64, needed: f64) -> (f64, bool) {
    if measured + 0.5 >= needed { (measured, false) } else { (needed, true) }
}

/// A node or a band of a [`FlowChart`], by its index in the layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlowItem {
    /// A node box.
    Node(usize),
    /// A band.
    Band(usize),
}

/// Where the arrow keys go from `at`. On a node, Up and Down go to the node above and below in its column, Right to
/// its first band out and Left to its first band in. On a band, Up and Down go to the band above and below that leaves
/// the same node, Right to the node it reaches and Left to the node it leaves. `None` for any other key or at an end.
pub fn flow_step(key: &str, at: FlowItem, layout: &FlowLayout) -> Option<FlowItem> {
    let by_y = |items: Vec<usize>, y: &dyn Fn(usize) -> f64| {
        let mut items = items;
        items.sort_by(|a, b| y(*a).total_cmp(&y(*b)).then(a.cmp(b)));
        items
    };
    let near = |items: &[usize], me: usize, down: bool| {
        let at = items.iter().position(|i| *i == me)?;
        if down { items.get(at + 1).copied() } else { at.checked_sub(1).map(|p| items[p]) }
    };
    match at {
        FlowItem::Node(n) => {
            let me = layout.nodes.get(n)?;
            match key {
                "ArrowUp" | "ArrowDown" => {
                    let column = by_y((0..layout.nodes.len()).filter(|m| layout.nodes[*m].column == me.column).collect(), &|m| layout.nodes[m].y);
                    near(&column, n, key == "ArrowDown").map(FlowItem::Node)
                }
                "ArrowRight" => by_y((0..layout.bands.len()).filter(|b| layout.bands[*b].from == n).collect(), &|b| layout.bands[b].y0).first().map(|b| FlowItem::Band(*b)),
                "ArrowLeft" => by_y((0..layout.bands.len()).filter(|b| layout.bands[*b].to == n).collect(), &|b| layout.bands[b].y1).first().map(|b| FlowItem::Band(*b)),
                _ => None,
            }
        }
        FlowItem::Band(b) => {
            let me = layout.bands.get(b)?;
            match key {
                "ArrowUp" | "ArrowDown" => {
                    let siblings = by_y((0..layout.bands.len()).filter(|o| layout.bands[*o].from == me.from).collect(), &|o| layout.bands[o].y0);
                    near(&siblings, b, key == "ArrowDown").map(FlowItem::Band)
                }
                "ArrowRight" => Some(FlowItem::Node(me.to)),
                "ArrowLeft" => Some(FlowItem::Node(me.from)),
                _ => None,
            }
        }
    }
}

/// The nodes and bands to keep bright while `active` is hovered or focused: a node with its bands and the nodes at
/// their other ends, or a band with its two nodes. Everything else dims.
pub fn flow_lit(active: FlowItem, layout: &FlowLayout) -> (Vec<usize>, Vec<usize>) {
    match active {
        FlowItem::Node(n) => {
            let bands: Vec<usize> = (0..layout.bands.len()).filter(|b| layout.bands[*b].from == n || layout.bands[*b].to == n).collect();
            let mut nodes: Vec<usize> = bands.iter().flat_map(|b| [layout.bands[*b].from, layout.bands[*b].to]).chain([n]).collect();
            nodes.sort_unstable();
            nodes.dedup();
            (nodes, bands)
        }
        FlowItem::Band(b) => match layout.bands.get(b) {
            Some(band) => {
                let mut nodes = vec![band.from, band.to];
                nodes.sort_unstable();
                (nodes, vec![b])
            }
            None => (Vec::new(), Vec::new()),
        },
    }
}

/// `item` if it is still in `layout`, or `None`: hover, focus and the tab stop are kept as indices, which the next
/// layout (new nodes or links) may no longer have.
pub fn flow_item_in(item: Option<FlowItem>, layout: &FlowLayout) -> Option<FlowItem> {
    item.filter(|i| match i {
        FlowItem::Node(n) => *n < layout.nodes.len(),
        FlowItem::Band(b) => *b < layout.bands.len(),
    })
}

/// About how wide `label` is at the label size (12px Inter), by kinds of character: wide capitals such as W and M,
/// other capitals and digits, narrow ones (i, l, t, punctuation, spaces) and the rest, times 1.15 to spare. Used to
/// leave room for the labels beside the first and last columns.
pub(crate) fn label_width(label: &str) -> f64 {
    let width: f64 = label
        .chars()
        .map(|c| match c {
            'W' | 'M' | 'm' | 'w' | '@' | '%' | '&' => 11.0,
            'i' | 'l' | 'j' | 't' | 'f' | 'r' | 'I' | '.' | ',' | ':' | ';' | '\'' | '!' | '|' | ' ' | '(' | ')' => 4.0,
            c if c.is_ascii_uppercase() || c.is_ascii_digit() => 8.0,
            c if c.is_ascii() => 6.8,
            _ => 11.0,
        })
        .sum();
    width * 1.15
}

/// The room for the widest of `labels`, plus the 6 between label and node and a little to spare.
fn label_room<'a>(labels: impl Iterator<Item = &'a str>) -> f64 {
    labels.map(label_width).fold(0.0, f64::max) + 10.0
}

/// The width of a node bar.
const NODE_WIDTH: f64 = 12.0;
/// The narrowest run of bands between two columns before the chart scrolls instead.
const MIN_SPAN: f64 = 56.0;
/// Room above and below the nodes.
const PAD: f64 = 8.0;

/// Everything about a flow chart that does not depend on its width or on hover: worked out once per change of props.
#[derive(Clone, Debug, PartialEq)]
struct FlowModel {
    layout: FlowLayout,
    /// The label of each box.
    labels: Vec<String>,
    /// Each box's colour class: by its place in its column.
    colour: Vec<String>,
    /// (item, accessible name, readout) for every band, then every node.
    items: Vec<(FlowItem, String, String)>,
    left: f64,
    right: f64,
    middle: f64,
    first: Option<FlowItem>,
    summary: String,
}

fn flow_model(nodes: &[FlowNode], links: &[FlowLink], format: &ChartFormat) -> FlowModel {
    let layout = flow_layout(nodes, links);
    let labels: Vec<String> = layout.nodes.iter().map(|b| nodes[b.node].label.clone()).collect();
    let last = layout.columns.saturating_sub(1);
    let room = |c: usize| label_room(layout.nodes.iter().zip(&labels).filter(|(b, _)| b.column == c).map(|(_, l)| l.as_str()));
    let (mut to, mut from): (Vec<Vec<usize>>, Vec<Vec<usize>>) = (vec![Vec::new(); labels.len()], vec![Vec::new(); labels.len()]);
    for band in &layout.bands {
        to[band.from].push(band.to);
        from[band.to].push(band.from);
    }
    let names = |ends: &[usize]| and_list(&ends.iter().map(|e| labels[*e].as_str()).collect::<Vec<_>>());
    let bands = layout.bands.iter().enumerate().map(|(b, band)| {
        let (a, z, v) = (&labels[band.from], &labels[band.to], format_value(band.value, format));
        (FlowItem::Band(b), format!("{a} to {z}, {v}"), format!("{a} to {z}: {v}"))
    });
    let boxes = layout.nodes.iter().enumerate().map(|(n, b)| {
        let v = format_value(b.value, format);
        let mut name = format!("{}, {v}", labels[n]);
        if !from[n].is_empty() {
            name.push_str(&format!(", flows from {}", names(&from[n])));
        }
        if !to[n].is_empty() {
            name.push_str(&format!(", flows to {}", names(&to[n])));
        }
        (FlowItem::Node(n), name, format!("{}: {v}", labels[n]))
    });
    let items = bands.chain(boxes).collect();
    let mut seen = vec![0usize; layout.columns];
    let colour = layout.nodes.iter().map(|b| {
        seen[b.column] += 1;
        series_class(seen[b.column] - 1)
    }).collect();
    let plural = |n: usize| if n == 1 { "" } else { "s" };
    let summary = format!(
        "Flow chart of {} flow{} between {} node{} in {} column{}. Tab to it and use the arrow keys to move between nodes and flows, or read the table of flows.",
        layout.bands.len(),
        plural(layout.bands.len()),
        layout.nodes.len(),
        plural(layout.nodes.len()),
        layout.columns,
        plural(layout.columns),
    );
    let first = (0..layout.nodes.len()).filter(|n| layout.nodes[*n].column == 0).min_by(|a, b| layout.nodes[*a].y.total_cmp(&layout.nodes[*b].y)).map(FlowItem::Node);
    FlowModel {
        left: room(0),
        right: if last == 0 { 12.0 } else { room(last) },
        middle: (1..last).map(room).fold(0.0, f64::max),
        layout,
        labels,
        colour,
        items,
        first,
        summary,
    }
}

/// A flow (Sankey) chart: labelled nodes in columns joined by curved bands whose width shows the amount.
///
/// The layout is [`flow_layout`]'s (see it for how columns are found and which links are ignored). Bands take the
/// colour of the node they leave (`--chart-1` to `--chart-6` down each column) with an outline in it, and nodes are
/// labelled directly, so colour is not the only way to tell them apart. Hovering or focusing a node brightens its
/// bands and dims the other shapes (never the labels); a band brightens itself and its two nodes. One Tab reaches the
/// chart; the arrow keys walk it (see [`flow_step`]), and each node and band is named (`Salary, 4,200, flows to Rent
/// and Savings`; `Salary to Rent, 1,500`). The SVG is a `role="group"` named by the title, and a visually hidden
/// table lists every flow as From, To and Amount.
///
/// Phone first: the chart fills its container, whose measured width becomes the viewBox, so labels stay at the label
/// size. When the columns and labels need more room than that (about 56 between columns, and room for the first and
/// last columns' labels), the drawing keeps its needed width and scrolls sideways inside its own region, which is
/// then a named tab stop; the page never scrolls sideways. The layout, names and label room are a memo of the props;
/// hover only changes which items are lit. The dimming fades, and holds still for reduced motion.
#[component]
pub fn FlowChart(
    #[props(into)] title: String,
    nodes: Vec<FlowNode>,
    links: Vec<FlowLink>,
    #[props(default)] format: ChartFormat,
    #[props(default)] id: String,
) -> Element {
    let base = non_empty(&id).unwrap_or_else(|| format!("flow-chart-{}", dioxus::core::current_scope_id().0));
    let mut measured = use_signal(|| 640.0_f64);
    let mut hovered = use_signal(|| None::<FlowItem>);
    let mut focused = use_signal(|| None::<FlowItem>);
    let mut stop = use_signal(|| None::<FlowItem>);
    let mut ready = use_signal(|| false);
    use_effect(move || ready.set(true));
    let model = use_memo(use_reactive((&nodes, &links, &format), |(nodes, links, format)| Rc::new(flow_model(&nodes, &links, &format))));
    let model = model();
    let layout = &model.layout;
    let active = flow_item_in(hovered(), layout).or(flow_item_in(focused(), layout));
    let (lit_nodes, lit_bands) = active.map(|a| flow_lit(a, layout)).unwrap_or_default();

    let last = layout.columns.saturating_sub(1);
    let (left, right) = (model.left, model.right);
    let needed = left + right + NODE_WIDTH * layout.columns as f64 + MIN_SPAN.max(model.middle) * last as f64;
    let (w, scrolls) = flow_width(measured(), needed);
    let h = layout.height + 2.0 * PAD;
    let x = |c: usize| if last == 0 { (w - NODE_WIDTH) / 2.0 } else { left + c as f64 * (w - left - right - NODE_WIDTH) / last as f64 };
    let tab_stop = flow_item_in(stop(), layout).or(model.first);
    let readout = match active {
        Some(item) => model.items.iter().find(|(i, _, _)| *i == item).map(|(_, _, r)| r.clone()).unwrap_or_default(),
        None => "Hover over or focus a node or a band to read its amount.".to_string(),
    };
    let move_to = {
        let base = base.clone();
        let model = model.clone();
        move |key: &str, at: FlowItem| -> bool {
            let Some(next) = flow_step(key, at, &model.layout) else { return false };
            stop.set(Some(next));
            let id = match next {
                FlowItem::Node(n) => format!("{base}-n{n}"),
                FlowItem::Band(b) => format!("{base}-b{b}"),
            };
            document::eval(&focus_day_script(&id));
            true
        }
    };

    rsx! {
        figure { class: if active.is_some() { "flow-chart flow-chart--focus" } else { "flow-chart" }, id: "{base}", "data-ready": ready().then_some("true"),
            figcaption { class: "chart-title", id: "{base}-title", "{title}" }
            p { class: "sr-only", id: "{base}-summary", "{model.summary}" }
            div {
                class: "flow-chart-scroll",
                role: "region",
                aria_labelledby: "{base}-title",
                tabindex: scrolls.then_some("0"),
                "data-scrolls": scrolls.then_some("true"),
                onresize: move |e: Event<ResizeData>| {
                    if let Ok(size) = e.get_content_box_size() {
                        if size.width > 0.0 && (size.width - *measured.peek()).abs() > 0.5 {
                            measured.set(size.width);
                        }
                    }
                },
                svg {
                    class: "flow-chart-svg",
                    view_box: "0 0 {w:.0} {h:.0}",
                    style: "width: max(100%, {needed:.0}px);",
                    "role": "group",
                    "aria-labelledby": "{base}-title",
                    "aria-describedby": "{base}-summary",
                    for (item, name, _) in model.items.iter() {
                        {
                            let item = *item;
                            let (lit, key, id, shape) = match item {
                                FlowItem::Band(b) => {
                                    let band = &layout.bands[b];
                                    let (x0, x1) = (x(layout.nodes[band.from].column) + NODE_WIDTH, x(layout.nodes[band.to].column));
                                    let class = format!("flow-band {}", model.colour[band.from]);
                                    // A thin band gets an invisible 12-wide target along its middle.
                                    let hit = (band.width < 12.0).then(|| centre_line(x0, PAD + band.y0, x1, PAD + band.y1));
                                    let shape = rsx! {
                                        if let Some(d) = hit {
                                            path { class: "flow-band-hit", d: "{d}" }
                                        }
                                        path { class: "{class}", d: band_path(x0, PAD + band.y0, x1, PAD + band.y1, band.width) }
                                    };
                                    (lit_bands.contains(&b), format!("b{b}"), format!("{base}-b{b}"), shape)
                                }
                                FlowItem::Node(n) => {
                                    let node = &layout.nodes[n];
                                    let nx = x(node.column);
                                    let (tx, anchor) = match node.column {
                                        0 if last > 0 => (nx - 6.0, "end"),
                                        _ => (nx + NODE_WIDTH + 6.0, "start"),
                                    };
                                    let middle_column = node.column > 0 && node.column < last;
                                    let shape = rsx! {
                                        rect { class: "flow-node {model.colour[n]}", x: "{nx:.2}", y: "{PAD + node.y:.2}", width: "{NODE_WIDTH}", height: "{node.height:.2}" }
                                        text {
                                            class: if middle_column { "flow-label flow-label--over" } else { "flow-label" },
                                            x: "{tx:.2}",
                                            y: "{PAD + node.y + node.height / 2.0:.2}",
                                            text_anchor: anchor,
                                            dominant_baseline: "middle",
                                            "{model.labels[n]}"
                                        }
                                    };
                                    (lit_nodes.contains(&n), format!("n{n}"), format!("{base}-n{n}"), shape)
                                }
                            };
                            let mut keys = move_to.clone();
                            let kind = if matches!(item, FlowItem::Node(_)) { "flow-item flow-item--node" } else { "flow-item flow-item--band" };
                            rsx! {
                                g {
                                    key: "{key}",
                                    class: kind,
                                    id: "{id}",
                                    "role": "img",
                                    "aria-label": "{name}",
                                    "tabindex": if tab_stop == Some(item) { "0" } else { "-1" },
                                    "data-lit": lit.then_some("true"),
                                    onmouseenter: move |_| hovered.set(Some(item)),
                                    onmouseleave: move |_| hovered.set(None),
                                    onfocus: move |_| {
                                        stop.set(Some(item));
                                        focused.set(Some(item));
                                    },
                                    onblur: move |_| focused.set(None),
                                    onkeydown: move |e: KeyboardEvent| {
                                        if keys(&e.key().to_string(), item) {
                                            e.prevent_default();
                                        }
                                    },
                                    {shape}
                                }
                            }
                        }
                    }
                }
            }
            p { class: "flow-chart-readout", aria_hidden: "true", "{readout}" }
            table { class: "sr-only chart-table",
                caption { "{title}" }
                thead {
                    tr {
                        th { scope: "col", "From" }
                        th { scope: "col", "To" }
                        th { scope: "col", "Amount" }
                    }
                }
                tbody {
                    for (b, band) in layout.bands.iter().enumerate() {
                        tr { key: "{b}",
                            td { "{model.labels[band.from]}" }
                            td { "{model.labels[band.to]}" }
                            td { {format_value(band.value, &format)} }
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

    fn n(id: &str) -> FlowNode {
        FlowNode::new(id, id.to_uppercase())
    }

    fn l(a: &str, b: &str, v: f64) -> FlowLink {
        FlowLink::new(a, b, v)
    }

    /// No two node bars in one column overlap, and each is at least FLOW_GAP from the next.
    fn assert_no_overlaps(layout: &FlowLayout) {
        for a in &layout.nodes {
            for b in layout.nodes.iter().filter(|b| b.column == a.column && b.node != a.node) {
                let (top, bottom) = if a.y < b.y { (a, b) } else { (b, a) };
                assert!(top.y + top.height + FLOW_GAP <= bottom.y + 1e-9, "{top:?} runs into {bottom:?}");
            }
            assert!(a.y >= -1e-9 && a.y + a.height <= layout.height + 1e-9, "{a:?} is outside 0..{}", layout.height);
        }
    }

    #[test]
    fn columns_follow_the_longest_path_and_nodes_keep_their_order_within_a_column() {
        let nodes = [n("a"), n("b"), n("x"), n("c"), n("d")];
        let links = [l("a", "c", 5.0), l("b", "c", 3.0), l("c", "d", 6.0), l("a", "d", 2.0), l("x", "d", 1.0)];
        let layout = flow_layout(&nodes, &links);
        let cols: Vec<usize> = layout.nodes.iter().map(|b| b.column).collect();
        assert_eq!(cols, vec![0, 0, 0, 1, 2], "d is two steps from a, though a also reaches it directly");
        assert_eq!(layout.columns, 3);
        let first: Vec<f64> = layout.nodes.iter().filter(|b| b.column == 0).map(|b| b.y).collect();
        assert!(first.windows(2).all(|w| w[0] < w[1]), "a, b, x top to bottom: {first:?}");
        assert!(layout.ignored.is_empty());
        assert_no_overlaps(&layout);
    }

    #[test]
    fn band_widths_are_proportional_with_a_minimum_and_nodes_hold_their_bands() {
        let nodes = [n("a"), n("b"), n("c"), n("d")];
        let links = [l("a", "c", 100.0), l("a", "d", 50.0), l("b", "c", 0.001)];
        let layout = flow_layout(&nodes, &links);
        let w: Vec<f64> = layout.bands.iter().map(|b| b.width).collect();
        assert!((w[0] / w[1] - 2.0).abs() < 1e-9, "twice the amount, twice the width: {w:?}");
        assert_eq!(w[2], FLOW_MIN_BAND, "a tiny flow is still seen");
        for (i, node) in layout.nodes.iter().enumerate() {
            let out: f64 = layout.bands.iter().filter(|b| b.from == i).map(|b| b.width).sum();
            let inn: f64 = layout.bands.iter().filter(|b| b.to == i).map(|b| b.width).sum();
            assert!(node.height + 1e-9 >= out.max(inn).max(FLOW_MIN_NODE), "{node:?} is shorter than its bands");
        }
        assert_eq!(layout.nodes[0].value, 150.0);
        assert_no_overlaps(&layout);
    }

    #[test]
    fn the_fullest_column_fills_the_height_and_the_others_are_centred() {
        let nodes = [n("a"), n("b"), n("c")];
        let layout = flow_layout(&nodes, &[l("a", "c", 10.0), l("b", "c", 30.0)]);
        assert_eq!(layout.height, FLOW_HEIGHT);
        let a = &layout.nodes[0];
        let b = &layout.nodes[1];
        assert!((a.y - 0.0).abs() < 1e-9 && (b.y + b.height - FLOW_HEIGHT).abs() < 1e-9, "{a:?} {b:?}");
        let c = &layout.nodes[2];
        assert!(((c.y + c.height / 2.0) - FLOW_HEIGHT / 2.0).abs() < 1e-9, "c is centred: {c:?}");
    }

    #[test]
    fn band_ends_stack_down_each_node_in_the_order_of_their_other_ends() {
        let nodes = [n("a"), n("x"), n("y")];
        // Listed bottom target first: the layout still puts the band to x (higher) on top.
        let layout = flow_layout(&nodes, &[l("a", "y", 10.0), l("a", "x", 10.0)]);
        let (to_y, to_x) = (&layout.bands[0], &layout.bands[1]);
        assert!(to_x.y0 < to_y.y0, "{to_x:?} {to_y:?}");
        let a = &layout.nodes[0];
        assert!((to_x.y0 - (a.y + to_x.width / 2.0)).abs() < 1e-9);
        assert!((to_y.y0 - (a.y + to_x.width + to_y.width / 2.0)).abs() < 1e-9);
        assert!((to_x.y1 - (layout.nodes[1].y + to_x.width / 2.0)).abs() < 1e-9);
    }

    #[test]
    fn a_repeated_id_is_left_out_and_bands_index_the_layout_boxes_which_map_back_to_the_input() {
        let nodes = [FlowNode::new("a", "first a"), FlowNode::new("a", "second a"), n("b"), n("c")];
        let layout = flow_layout(&nodes, &[l("a", "c", 2.0), l("b", "c", 1.0)]);
        assert_eq!(layout.nodes.iter().map(|b| b.node).collect::<Vec<_>>(), vec![0, 2, 3], "the second a has no box");
        let band = &layout.bands[1];
        assert_eq!((band.from, band.to), (1, 2), "box indices, not input indices");
        assert_eq!((nodes[layout.nodes[band.from].node].id.as_str(), nodes[layout.nodes[band.to].node].id.as_str()), ("b", "c"));
        assert_eq!(nodes[layout.nodes[layout.bands[0].from].node].label, "first a");
    }

    #[test]
    fn stale_items_from_an_older_layout_are_dropped_not_indexed() {
        let layout = two_columns();
        assert_eq!(flow_item_in(Some(FlowItem::Node(3)), &layout), Some(FlowItem::Node(3)));
        assert_eq!(flow_item_in(Some(FlowItem::Node(4)), &layout), None);
        assert_eq!(flow_item_in(Some(FlowItem::Band(2)), &layout), Some(FlowItem::Band(2)));
        assert_eq!(flow_item_in(Some(FlowItem::Band(3)), &layout), None);
        assert_eq!(flow_item_in(None, &layout), None);
        assert_eq!(flow_lit(FlowItem::Node(40), &layout), (vec![40], vec![]), "lit only names it; nothing indexes it");
        assert_eq!(flow_step("ArrowDown", FlowItem::Node(40), &layout), None);
    }

    #[test]
    fn wide_labels_get_more_room_than_narrow_ones_of_the_same_length() {
        assert!(label_width("WWWWWWWW") > 1.5 * label_width("iiiiiiii"));
        assert!(label_width("WWWWWWWW") >= 8.0 * 11.0, "a W is about 11 wide at the label size: {}", label_width("WWWWWWWW"));
        assert!(label_width("Groceries") > 9.0 * 6.0);
        assert_eq!(label_width(""), 0.0);
        assert!(label_room(["Rent", "Wages (main job)"].into_iter()) > label_width("Wages (main job)"));
    }

    #[test]
    fn a_large_flow_is_laid_out_quickly() {
        // 3,000 nodes in a long chain with links to each next node and a skip link: linear work, so well under a second.
        let nodes: Vec<FlowNode> = (0..3000).map(|i| FlowNode::new(format!("n{i}"), format!("N{i}"))).collect();
        let mut links: Vec<FlowLink> = (1..3000).map(|i| FlowLink::new(format!("n{}", i - 1), format!("n{i}"), 1.0)).collect();
        links.extend((2..3000).step_by(2).map(|i| FlowLink::new(format!("n{}", i - 2), format!("n{i}"), 1.0)));
        links.push(FlowLink::new("n2999", "n0", 1.0));
        let started = std::time::Instant::now();
        let layout = flow_layout(&nodes, &links);
        assert!(started.elapsed().as_millis() < 1500, "{:?}", started.elapsed());
        assert_eq!(layout.columns, 3000);
        assert_eq!(layout.ignored, vec![links.len() - 1], "the link back closes a cycle");
    }

    #[test]
    fn cycles_self_links_unknown_ids_and_bad_amounts_are_ignored_in_order() {
        let nodes = [n("a"), n("b"), n("c"), n("a")];
        let links = [l("a", "b", 2.0), l("b", "c", 2.0), l("c", "a", 1.0), l("a", "a", 1.0), l("a", "z", 1.0), l("a", "c", 0.0), l("a", "c", -3.0), l("a", "c", f64::NAN), l("b", "a", 1.0), l("a", "c", f64::INFINITY)];
        let layout = flow_layout(&nodes, &links);
        assert_eq!(layout.ignored, vec![2, 3, 4, 5, 6, 7, 8, 9], "c->a and b->a close cycles");
        assert_eq!(layout.bands.iter().map(|b| b.link).collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!(layout.nodes.len(), 3, "the repeated id a is left out");
        assert_eq!(layout.nodes.iter().map(|b| b.column).collect::<Vec<_>>(), vec![0, 1, 2]);
    }

    #[test]
    fn zero_totals_and_no_links_still_place_every_node_at_the_minimum_height() {
        let nodes = [n("a"), n("b"), n("c")];
        let layout = flow_layout(&nodes, &[l("a", "b", 0.0)]);
        assert_eq!(layout.columns, 1);
        assert!(layout.bands.is_empty() && layout.ignored == vec![0]);
        assert!(layout.nodes.iter().all(|b| b.height == FLOW_MIN_NODE && b.value == 0.0), "{layout:?}");
        assert_no_overlaps(&layout);
        let empty = flow_layout(&[], &[l("a", "b", 1.0)]);
        assert_eq!((empty.columns, empty.nodes.len(), empty.ignored.clone()), (0, 0, vec![0]));
    }

    #[test]
    fn many_tiny_nodes_grow_the_height_rather_than_overlap() {
        let mut nodes = vec![n("root")];
        let mut links = Vec::new();
        for i in 0..40 {
            let id = format!("leaf{i}");
            nodes.push(FlowNode::new(id.clone(), id.clone()));
            links.push(FlowLink::new("root", id, if i == 0 { 1e6 } else { 1.0 }));
        }
        let layout = flow_layout(&nodes, &links);
        assert!(layout.height > FLOW_HEIGHT, "{}", layout.height);
        assert_no_overlaps(&layout);
    }

    #[test]
    fn a_band_is_a_ribbon_between_two_level_cubic_curves() {
        assert_eq!(band_path(0.0, 10.0, 100.0, 50.5, 4.0), "M0 8 C50 8 50 48.5 100 48.5 L100 52.5 C50 52.5 50 12 0 12 Z");
        assert_eq!(centre_line(0.0, 10.0, 100.0, 50.5), "M0 10 C50 10 50 50.5 100 50.5");
    }

    #[test]
    fn the_chart_scrolls_inside_its_region_only_when_the_container_is_too_narrow() {
        assert_eq!(flow_width(640.0, 300.0), (640.0, false));
        assert_eq!(flow_width(299.8, 300.0), (299.8, false), "a sub-pixel short is not worth a scrollbar");
        assert_eq!(flow_width(250.0, 300.0), (300.0, true));
    }

    fn two_columns() -> FlowLayout {
        flow_layout(&[n("a"), n("b"), n("x"), n("y")], &[l("a", "x", 3.0), l("a", "y", 2.0), l("b", "x", 1.0)])
    }

    #[test]
    fn the_arrow_keys_walk_nodes_and_bands() {
        let layout = two_columns();
        use FlowItem::*;
        assert_eq!(flow_step("ArrowDown", Node(0), &layout), Some(Node(1)));
        assert_eq!(flow_step("ArrowUp", Node(0), &layout), None);
        assert_eq!(flow_step("ArrowRight", Node(0), &layout), Some(Band(0)), "the top band out");
        assert_eq!(flow_step("ArrowDown", Band(0), &layout), Some(Band(1)), "the next band from a");
        assert_eq!(flow_step("ArrowDown", Band(1), &layout), None);
        assert_eq!(flow_step("ArrowRight", Band(1), &layout), Some(Node(3)));
        assert_eq!(flow_step("ArrowLeft", Node(2), &layout), Some(Band(0)), "the top band into x");
        assert_eq!(flow_step("ArrowLeft", Band(2), &layout), Some(Node(1)));
        assert_eq!(flow_step("ArrowLeft", Node(0), &layout), None, "nothing flows into a");
        assert_eq!(flow_step("Enter", Node(0), &layout), None);
        assert_eq!(flow_step("ArrowDown", Node(9), &layout), None);
    }

    #[test]
    fn a_node_lights_its_bands_and_their_ends_and_a_band_its_two_nodes() {
        let layout = two_columns();
        assert_eq!(flow_lit(FlowItem::Node(0), &layout), (vec![0, 2, 3], vec![0, 1]));
        assert_eq!(flow_lit(FlowItem::Node(2), &layout), (vec![0, 1, 2], vec![0, 2]));
        assert_eq!(flow_lit(FlowItem::Band(2), &layout), (vec![1, 2], vec![2]));
        assert_eq!(flow_lit(FlowItem::Band(7), &layout), (vec![], vec![]));
    }

    fn app() -> Element {
        rsx! {
            FlowChart {
                title: "Budget",
                id: "f",
                nodes: vec![FlowNode::new("pay", "Pay"), FlowNode::new("gift", "Gift"), FlowNode::new("rent", "Rent"), FlowNode::new("save", "Save")],
                links: vec![FlowLink::new("pay", "rent", 1500.0), FlowLink::new("pay", "save", 500.0), FlowLink::new("gift", "save", 20.0), FlowLink::new("save", "pay", 1.0)],
                format: ChartFormat::new().prefix("$"),
            }
        }
    }

    #[test]
    fn it_renders_a_named_group_of_named_nodes_and_bands_with_one_tab_stop() {
        let html = render(app);
        assert!(html.starts_with(r#"<figure class="flow-chart" id="f"><figcaption class="chart-title" id="f-title">Budget</figcaption>"#), "{html}");
        assert!(html.contains(r#"Flow chart of 3 flows between 4 nodes in 2 columns."#), "the cycle is ignored: {html}");
        assert!(html.contains(r#"role="group" aria-labelledby="f-title" aria-describedby="f-summary""#), "{html}");
        assert!(html.contains(r#"aria-label="Pay to Rent, $1,500""#), "{html}");
        assert!(html.contains(r#"aria-label="Save, $520, flows from Pay and Gift""#), "{html}");
        assert!(html.contains(r#"id="f-n0" role="img" aria-label="Pay, $2,000, flows to Rent and Save" tabindex="0""#), "{html}");
        assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"<path class="flow-band "#).count(), 3, "{html}");
        assert_eq!(html.matches(r#"<path class="flow-band-hit""#).count(), 1, "only the thin band (Gift to Save) gets a wider target: {html}");
    }

    #[test]
    fn its_region_is_named_and_only_a_tab_stop_when_it_scrolls() {
        let html = render(app);
        assert!(html.contains(r#"<div class="flow-chart-scroll" role="region" aria-labelledby="f-title">"#), "640 wide is room enough: {html}");
        assert!(html.contains(r#"style="width: max(100%, "#), "{html}");
    }

    #[test]
    fn bands_are_coloured_from_the_node_they_leave_and_labels_sit_outside_the_end_columns() {
        let html = render(app);
        assert!(html.contains(r#"<rect class="flow-node chart-series-1""#) && html.contains(r#"<rect class="flow-node chart-series-2""#), "{html}");
        assert_eq!(html.matches(r#"class="flow-band chart-series-1""#).count(), 2, "{html}");
        assert!(html.contains(r#"text-anchor="end" dominant-baseline="middle">Pay</text>"#), "{html}");
        assert!(html.contains(r#"text-anchor="start" dominant-baseline="middle">Rent</text>"#), "{html}");
    }

    #[test]
    fn a_hidden_table_lists_every_flow() {
        let html = render(app);
        assert!(html.contains(r#"<table class="sr-only chart-table"><caption>Budget</caption>"#), "{html}");
        assert!(html.contains(r#"<th scope="col">From</th><th scope="col">To</th><th scope="col">Amount</th>"#), "{html}");
        assert!(html.contains("<td>Gift</td><td>Save</td><td>$20</td>"), "{html}");
        assert!(html.contains(r#"<p class="flow-chart-readout" aria-hidden="true">"#), "{html}");
    }

    #[test]
    fn flow_charts_are_styled_from_tokens_scroll_in_their_own_box_and_hold_still_for_reduced_motion() {
        // 100%: the drawing fills its scroll box.
        css::assert_tokens_only("FlowChart", &["100%"]);
        let section = css::section("FlowChart");
        assert!(css::rule(section, ".flow-chart-scroll").contains("overflow-x: auto"));
        assert!(css::rule(section, ".flow-band").contains("fill: var(--series)"));
        assert!(css::rule(section, ".flow-chart-svg").contains("max-width: none"), "the base svg max-width would squash it instead of scrolling");
        assert!(css::rule(section, ".flow-chart--focus .flow-item:not([data-lit]) .flow-band").contains("opacity"), "the other bands dim");
        assert!(css::rule(section, ".flow-chart--focus .flow-item:not([data-lit]) .flow-node").contains("opacity"), "and nodes");
        assert!(!section.contains(".flow-label { opacity") && !section.contains("not([data-lit]) .flow-label"), "labels never dim");
        assert!(css::rule(section, ".flow-band").contains("stroke: var(--series)"), "an outline at 3:1");
        assert!(section.contains("@media (forced-colors: active)"));
        assert!(css::rule(section, ".flow-label").contains("fill: currentColor"));
        assert!(section.contains("@media (prefers-reduced-motion: reduce)"));
    }
}
