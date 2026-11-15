//! Panels side by side or stacked, split by handles that drag or take the arrow keys; a plain stack on a phone.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;

/// How a [`Resizable`]'s panels sit from 48rem; on a phone they always stack at their natural height.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResizableOrientation {
    /// Side by side, split by upright handles.
    #[default]
    Horizontal,
    /// One above the other in a box of a set height, split by level handles.
    Vertical,
}

/// What a key on a handle does to the panel before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResizeKey {
    /// Grow it by this many percent of the group (shrink when negative).
    By(f64),
    /// Shrink it as far as it goes.
    Min,
    /// Grow it as far as it goes.
    Max,
}

/// An arrow key's step, in percent of the group.
pub const RESIZE_STEP: f64 = 2.0;
/// The step with Shift held.
pub const RESIZE_BIG_STEP: f64 = 10.0;

/// The meaning of `key` on a handle, or `None` to leave it to the browser. Only the arrows along the split move it:
/// Right and Down grow the panel before the handle (Left, right to left), the opposite arrow shrinks it, and Shift
/// makes the step bigger; Home and End take it to its smallest and largest. With Alt, Control or Meta held the key is
/// always the browser's (a shortcut).
pub fn resizable_key(key: &str, modifiers: Modifiers, orientation: ResizableOrientation, rtl: bool) -> Option<ResizeKey> {
    if modifiers.intersects(Modifiers::ALT | Modifiers::CONTROL | Modifiers::META) {
        return None;
    }
    let step = if modifiers.contains(Modifiers::SHIFT) { RESIZE_BIG_STEP } else { RESIZE_STEP };
    let (grow, shrink) = match orientation {
        ResizableOrientation::Horizontal if rtl => ("ArrowLeft", "ArrowRight"),
        ResizableOrientation::Horizontal => ("ArrowRight", "ArrowLeft"),
        ResizableOrientation::Vertical => ("ArrowDown", "ArrowUp"),
    };
    match key {
        "Home" => Some(ResizeKey::Min),
        "End" => Some(ResizeKey::Max),
        k if k == grow => Some(ResizeKey::By(step)),
        k if k == shrink => Some(ResizeKey::By(-step)),
        _ => None,
    }
}

/// Panel `i`'s smallest and largest size in percent, made sensible (within 0 to 100, the largest never below the
/// smallest); anything from 0 to 100 when it has no limits.
fn limit(limits: &[(f64, f64)], i: usize) -> (f64, f64) {
    let (lo, hi) = limits.get(i).copied().unwrap_or((0.0, 100.0));
    let lo = if lo.is_finite() { lo.clamp(0.0, 100.0) } else { 0.0 };
    let hi = if hi.is_finite() { hi.clamp(lo, 100.0) } else { 100.0 };
    (lo, hi)
}

/// Where the panel before `handle` (handle `n` sits between panels `n - 1` and `n`) can go, in percent: within its own
/// limits and leaving the panel after it within its own. When both cannot hold, the panel before wins. `(0, 0)` when
/// there is no such handle.
pub fn resizable_bounds(sizes: &[f64], limits: &[(f64, f64)], handle: usize) -> (f64, f64) {
    if handle == 0 || handle >= sizes.len() {
        return (0.0, 0.0);
    }
    let pair = sizes[handle - 1] + sizes[handle];
    let ((min_b, max_b), (min_a, max_a)) = (limit(limits, handle - 1), limit(limits, handle));
    let lo = min_b.max(pair - max_a).max(0.0).min(pair);
    let hi = max_b.min(pair - min_a).min(pair).max(lo);
    (lo, hi)
}

/// The sizes after moving `handle` so that the panel before it is `before` percent, held within
/// [`resizable_bounds`]; only the two panels beside the handle change, so the total stays the same. Unchanged for a
/// handle that is not between two panels or a target that is not a number.
pub fn resizable_move(sizes: &[f64], limits: &[(f64, f64)], handle: usize, before: f64) -> Vec<f64> {
    let mut out = sizes.to_vec();
    if handle == 0 || handle >= sizes.len() || !before.is_finite() {
        return out;
    }
    let (lo, hi) = resizable_bounds(sizes, limits, handle);
    let pair = sizes[handle - 1] + sizes[handle];
    let to = before.clamp(lo, hi);
    out[handle - 1] = to;
    out[handle] = pair - to;
    out
}

/// `count` sizes in percent that add up to 100 and keep each panel within its `limits` (smallest, largest).
///
/// The rule: take the given sizes in order (a size that is not a number, or is below 0, counts as missing); the panels
/// with none share what is left, and all are scaled to 100 (equal shares when there is nothing to scale). Then each
/// panel outside its limits is held at the nearer one, and the difference that makes is shared by the other panels in
/// proportion to the room they have left in that direction. When the limits cannot all hold (the smallest sizes add
/// up to more than 100, or the largest to less), they are ignored and the scaled sizes are used.
pub fn resizable_fit(sizes: &[f64], limits: &[(f64, f64)], count: usize) -> Vec<f64> {
    if count == 0 {
        return Vec::new();
    }
    let given: Vec<Option<f64>> = (0..count).map(|i| sizes.get(i).copied().filter(|v| v.is_finite() && *v >= 0.0)).collect();
    let sum: f64 = given.iter().flatten().sum();
    let missing = given.iter().filter(|g| g.is_none()).count();
    let share = if missing > 0 { (100.0 - sum).max(0.0) / missing as f64 } else { 0.0 };
    let raw: Vec<f64> = given.iter().map(|g| g.unwrap_or(share)).collect();
    let total: f64 = raw.iter().sum();
    let mut out: Vec<f64> = if total <= 0.0 { vec![100.0 / count as f64; count] } else { raw.iter().map(|v| v * 100.0 / total).collect() };
    let bounds: Vec<(f64, f64)> = (0..count).map(|i| limit(limits, i)).collect();
    let (lows, highs): (f64, f64) = bounds.iter().fold((0.0, 0.0), |(a, b), (lo, hi)| (a + lo, b + hi));
    if lows > 100.0 + 1e-9 || highs < 100.0 - 1e-9 {
        return out;
    }
    for _ in 0..=count {
        for (v, (lo, hi)) in out.iter_mut().zip(&bounds) {
            *v = v.clamp(*lo, *hi);
        }
        let diff = 100.0 - out.iter().sum::<f64>();
        if diff.abs() < 1e-9 {
            break;
        }
        let room: Vec<f64> = out.iter().zip(&bounds).map(|(v, (lo, hi))| if diff > 0.0 { hi - v } else { v - lo }).collect();
        let total: f64 = room.iter().sum();
        if total <= 0.0 {
            break;
        }
        for (v, r) in out.iter_mut().zip(&room) {
            *v += diff * r / total;
        }
    }
    out
}

/// The size, in percent, of the panel before a dragged handle: `start` plus the pointer's movement `delta_px`, turned
/// into percent by the two panels' sizes in pixels (`pair_px`) and in percent (`pair_pct`). `start` when nothing has
/// been measured.
pub fn resizable_drag(start: f64, pair_px: f64, pair_pct: f64, delta_px: f64) -> f64 {
    let measured = pair_px.is_finite() && pair_px > 0.0;
    if !measured || !delta_px.is_finite() {
        return start;
    }
    start + delta_px * pair_pct / pair_px
}

/// A drag in progress: the handle, the pointer's starting coordinate along the split, the panel before's starting
/// size, the two panels' sizes in pixels and percent, and whether the group runs right to left.
#[derive(Clone, Copy)]
struct Drag {
    handle: usize,
    pos: f64,
    start: f64,
    pair_px: f64,
    pair_pct: f64,
    rtl: bool,
}

/// Shared by the panels of one group.
#[derive(Clone)]
struct Group {
    base: String,
    orientation: ResizableOrientation,
    /// The group's own sizes, when the owner does not keep them.
    local: Signal<Vec<f64>>,
    /// The owner's sizes (the `sizes` prop), mirrored on every render.
    owned: Signal<Option<Vec<f64>>>,
    /// How many panels there are, once they have all rendered; 0 before.
    counted: Signal<usize>,
    dragging: Signal<bool>,
    count: Rc<Cell<usize>>,
    /// Each panel's label and limits, from its props on its latest render.
    panels: Rc<RefCell<Vec<(String, f64, f64)>>>,
    drag: Rc<Cell<Option<Drag>>>,
    /// The latest `onchange`.
    onchange: Rc<RefCell<Option<EventHandler<Vec<f64>>>>>,
}

impl Group {
    fn panel(&self, i: usize) -> String {
        format!("{}-panel-{i}", self.base)
    }
    fn handle(&self, i: usize) -> String {
        format!("{}-handle-{i}", self.base)
    }
    fn limits(&self) -> Vec<(f64, f64)> {
        self.panels.borrow().iter().map(|(_, lo, hi)| (*lo, *hi)).collect()
    }
    /// The sizes shown: the owner's or the group's own, fitted to the panels and their limits. While the panels first
    /// render, only those so far (and the sizes given) are counted. `track` subscribes the caller to them.
    fn sizes(&self, track: bool) -> Vec<f64> {
        let (raw, counted) = if track {
            (self.owned.read().clone().unwrap_or_else(|| self.local.read().clone()), *self.counted.read())
        } else {
            (self.owned.peek().clone().unwrap_or_else(|| self.local.peek().clone()), *self.counted.peek())
        };
        let n = if counted > 0 { counted } else { self.count.get().max(raw.len()) };
        resizable_fit(&raw, &self.limits(), n)
    }
    /// A handle moved to `next`. Uncontrolled, the group shows it; controlled, it only tells the owner, and shows
    /// whatever the owner passes back. Either way `onchange` gets it, if it is a change.
    fn set(&self, next: Vec<f64>) {
        if self.sizes(false) == next {
            return;
        }
        if self.owned.peek().is_none() {
            let mut local = self.local;
            local.set(next.clone());
        }
        let onchange = *self.onchange.borrow();
        if let Some(f) = onchange {
            f.call(next);
        }
    }
    /// The pointer's coordinate along the split.
    fn along(&self, e: &PointerEvent) -> f64 {
        let p = e.client_coordinates();
        match self.orientation {
            ResizableOrientation::Horizontal => p.x,
            ResizableOrientation::Vertical => p.y,
        }
    }
    /// The two panels beside `handle`, in pixels along the split; 0 outside the web renderer.
    fn pair_px(&self, handle: usize) -> f64 {
        #[cfg(all(target_arch = "wasm32", feature = "web"))]
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            let len = |id: String| {
                doc.get_element_by_id(&id).map_or(0.0, |el| {
                    let r = el.get_bounding_client_rect();
                    if self.orientation == ResizableOrientation::Horizontal { r.width() } else { r.height() }
                })
            };
            return len(self.panel(handle - 1)) + len(self.panel(handle));
        }
        let _ = handle;
        0.0
    }
    /// Off the web renderer (desktop), where [`Group::pair_px`] is 0: the webview captures the pointer on `handle`
    /// and measures its two panels, and the answer goes into the drag in progress, if it is still that handle's. Moves
    /// before it arrives keep the start size; the next one after it catches up, as it is measured from the press.
    #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
    fn measure_in_webview(&self, handle: usize, pointer: i32) {
        let vertical = self.orientation == ResizableOrientation::Vertical;
        let eval = document::eval(PAIR_SCRIPT);
        let _ = eval.send((self.handle(handle), self.panel(handle - 1), self.panel(handle), pointer, vertical));
        let drag = self.drag.clone();
        spawn(async move {
            let Ok(px) = eval.join::<f64>().await else { return };
            if let Some(d) = drag.get().filter(|d| d.handle == handle) {
                drag.set(Some(Drag { pair_px: px, ..d }));
            }
        });
    }
    /// Whether handle `i` runs right to left now, read from its computed style when the event happens (so a `dir`
    /// set or changed later counts); off the browser, the direction read on mount (`is_rtl`).
    fn rtl(&self, i: usize) -> bool {
        super::menu_core::is_rtl(&self.handle(i))
    }
}

/// Off the web renderer: given the handle's id, the ids of the panels before and after it, the pointer's id and
/// whether the split is vertical, capture the pointer on the handle (as [`capture`] does on the web) and answer the two
/// panels' length along the split in pixels.
#[cfg_attr(all(target_arch = "wasm32", feature = "web"), allow(dead_code))]
const PAIR_SCRIPT: &str = "const [h, a, b, pointer, vertical] = await dioxus.recv(); \
    try { document.getElementById(h)?.setPointerCapture(pointer); } catch (_) {} \
    const len = (id) => { const r = document.getElementById(id)?.getBoundingClientRect(); return r ? (vertical ? r.height : r.width) : 0; }; \
    return len(a) + len(b);";

/// Keep the pointer's moves and release on the handle it pressed, wherever it goes.
fn capture(_e: &PointerEvent) {
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    {
        use dioxus::web::WebEventExt;
        use wasm_bindgen::JsCast;
        let ev = _e.as_web_event();
        if let Some(el) = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
            let _ = el.set_pointer_capture(ev.pointer_id());
        }
    }
}

/// Two or more `ResizablePanel`s split by handles: `Resizable { ResizablePanel { label: "Files", .. } .. }`.
///
/// From 48rem the panels sit side by side (or, `Vertical`, one above the other in a box `height` tall) and a handle
/// between each pair resizes those two: drag it with a mouse, pen or finger (the pointer is captured, so it can
/// leave the handle), or focus it and press the arrows along the split (Shift for a bigger step), Home or End; keys
/// with Alt, Control or Meta are left to the browser. The direction (right to left or not) is read when each key or
/// drag happens. Each handle is a focusable `separator` that names and controls the panel before it, with that
/// panel's size and limits in percent as `aria-valuenow`, `aria-valuemin` and `aria-valuemax`. Its target is its own
/// 24px-wide box (the WCAG 2.5.8 minimum), so it never reaches over a panel's scrollbar or controls. On a phone the
/// panels stack at their natural height and the handles are not shown. Sizes are percentages of the group, add up to
/// 100 and keep every panel within its limits (see [`resizable_fit`]). `data-ready` appears once the group is live in
/// the browser and `data-dragging` while a handle is dragged. Colours, spacing and radii come from tokens; reduced
/// motion drops the transitions.
///
/// Uncontrolled (no `sizes`), the group keeps its sizes itself, starting from `default_sizes`, and reports each move
/// to `onchange`. Controlled (`sizes` given), it shows only `sizes`: a move calls `onchange` and the group follows
/// once the owner passes the new sizes back, so an owner that ignores a move keeps the handle where it is. Nothing is
/// stored between visits.
///
/// Limitations: panels are counted as they first render, so keep the set of panels fixed; the sizes are right on the
/// first render (and on the server) when every panel has one, otherwise the panels without one get their share once
/// mounted. Off the web renderer (desktop) the webview measures the panels and captures the pointer when a handle is
/// pressed, so a drag moves once that answer arrives. There is no Enter to collapse a panel.
#[component]
pub fn Resizable(
    /// The group's id, and the prefix of every other id: panel `n` (counted from 0) is `{id}-panel-{n}` and the handle
    /// before it `{id}-handle-{n}`. Made up when empty.
    #[props(default, into)]
    id: String,
    /// Side by side (the default) or one above the other, from 48rem.
    #[props(default)]
    orientation: ResizableOrientation,
    /// The starting sizes in percent, one per panel, fitted as [`resizable_fit`] says (equal shares when it is empty).
    /// Read once; uncontrolled only.
    #[props(default)]
    default_sizes: Vec<f64>,
    /// The sizes, when you keep them (controlled): the group shows these, fitted, and nothing else.
    #[props(default)]
    sizes: Option<Vec<f64>>,
    /// Gets the new sizes, in percent, every time a handle moves.
    #[props(default)]
    onchange: Option<EventHandler<Vec<f64>>>,
    /// A vertical group's height from 48rem, as a CSS length; `"20rem"` when empty.
    #[props(default, into)]
    height: String,
    /// The `ResizablePanel`s.
    children: Element,
) -> Element {
    let base = if id.is_empty() { format!("resizable-{}", dioxus::core::current_scope_id().0) } else { id };
    let local = use_signal(|| default_sizes.clone());
    let mut owned = use_signal(|| sizes.clone());
    // Mirror the owner's sizes before the panels render, so they show them in this same pass.
    if *owned.peek() != sizes {
        owned.set(sizes.clone());
    }
    let mut counted = use_signal(|| 0usize);
    let dragging = use_signal(|| false);
    let mut ready = use_signal(|| false);
    let group = use_context_provider(|| Group {
        base: base.clone(),
        orientation,
        local,
        owned,
        counted,
        dragging,
        count: Rc::default(),
        panels: Rc::default(),
        drag: Rc::default(),
        onchange: Rc::default(),
    });
    *group.onchange.borrow_mut() = onchange;
    let count = group.count.clone();
    use_effect(move || {
        counted.set(count.get());
        ready.set(true);
    });
    let (class, name) = match orientation {
        ResizableOrientation::Horizontal => ("resizable resizable--horizontal", "horizontal"),
        ResizableOrientation::Vertical => ("resizable resizable--vertical", "vertical"),
    };
    let style = (orientation == ResizableOrientation::Vertical).then(|| format!("--resizable-height: {};", if height.is_empty() { "20rem" } else { &height }));
    rsx! {
        div {
            class,
            id: "{base}",
            "data-orientation": name,
            style,
            "data-ready": if ready() { Some("true") } else { None },
            "data-dragging": if dragging() { Some("true") } else { None },
            {children}
        }
    }
}

/// One panel of a [`Resizable`]. Every panel after the first gets a handle before it.
#[component]
pub fn ResizablePanel(
    /// What the panel holds, such as "Files": the handle after it is named "Resize {label}".
    #[props(into)]
    label: String,
    /// Its smallest size, in percent of the group.
    #[props(default)]
    min_size: f64,
    /// Its largest size, in percent of the group.
    #[props(default = 100.0)]
    max_size: f64,
    /// What it shows; it scrolls when it does not fit.
    children: Element,
) -> Element {
    let group = use_context::<Group>();
    let i = use_hook(|| {
        group.panels.borrow_mut().push((String::new(), 0.0, 100.0));
        group.count.replace(group.count.get() + 1)
    });
    // Only a panel after the first has a handle; the first passes no id, so the hooks stay in the same order.
    super::menu_core::use_direction(&if i > 0 { group.handle(i) } else { String::new() });
    // From the props on every render, so a changed label or limit counts.
    group.panels.borrow_mut()[i] = (label, min_size, max_size);
    let sizes = group.sizes(true);
    let style = sizes.get(i).map(|s| format!("--resizable-size: {s};"));
    let handle = (i > 0).then(|| {
        let before = group.panels.borrow()[i - 1].0.clone();
        let value = (sizes.len() > i).then(|| {
            let (lo, hi) = resizable_bounds(&sizes, &group.limits(), i);
            (sizes[i - 1].clamp(lo, hi), (lo, hi))
        });
        let across = if group.orientation == ResizableOrientation::Horizontal { "vertical" } else { "horizontal" };
        (before, value, across)
    });
    let (keys, down, moves, up, cancel, lost) = (group.clone(), group.clone(), group.clone(), group.clone(), group.clone(), group.clone());
    let end = move |g: &Group| {
        let mut dragging = g.dragging;
        g.drag.set(None);
        if *dragging.peek() {
            dragging.set(false);
        }
    };
    rsx! {
        if let Some((before, value, across)) = handle {
            div {
                class: "resizable-handle",
                id: group.handle(i),
                role: "separator",
                tabindex: "0",
                aria_orientation: across,
                aria_controls: group.panel(i - 1),
                aria_label: "Resize {before}",
                aria_valuenow: value.map(|(v, _)| format!("{}", v.round())),
                aria_valuemin: value.map(|(_, (lo, _))| format!("{}", lo.round())),
                aria_valuemax: value.map(|(_, (_, hi))| format!("{}", hi.round())),
                onkeydown: move |e: KeyboardEvent| {
                    let Some(k) = resizable_key(&e.key().to_string(), e.modifiers(), keys.orientation, keys.rtl(i)) else { return };
                    e.prevent_default();
                    let now = keys.sizes(false);
                    if now.len() <= i {
                        return;
                    }
                    let limits = keys.limits();
                    let (lo, hi) = resizable_bounds(&now, &limits, i);
                    let to = match k {
                        ResizeKey::By(d) => now[i - 1] + d,
                        ResizeKey::Min => lo,
                        ResizeKey::Max => hi,
                    };
                    keys.set(resizable_move(&now, &limits, i, to));
                },
                onpointerdown: move |e: PointerEvent| {
                    let primary = matches!(e.trigger_button(), None | Some(dioxus::html::input_data::MouseButton::Primary));
                    let now = down.sizes(false);
                    if !primary || now.len() <= i {
                        return;
                    }
                    // No text selection or scrolling while dragging.
                    e.prevent_default();
                    capture(&e);
                    let rtl = down.rtl(i) && down.orientation == ResizableOrientation::Horizontal;
                    down.drag.set(Some(Drag { handle: i, pos: down.along(&e), start: now[i - 1], pair_px: down.pair_px(i), pair_pct: now[i - 1] + now[i], rtl }));
                    #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
                    down.measure_in_webview(i, e.pointer_id());
                    let mut dragging = down.dragging;
                    dragging.set(true);
                },
                onpointermove: move |e: PointerEvent| {
                    let Some(d) = moves.drag.get().filter(|d| d.handle == i) else { return };
                    let delta = moves.along(&e) - d.pos;
                    let delta = if d.rtl { -delta } else { delta };
                    let now = moves.sizes(false);
                    moves.set(resizable_move(&now, &moves.limits(), i, resizable_drag(d.start, d.pair_px, d.pair_pct, delta)));
                },
                onpointerup: move |_| end(&up),
                onpointercancel: move |_| end(&cancel),
                onlostpointercapture: move |_| end(&lost),
            }
        }
        div { class: "resizable-panel", id: group.panel(i), style, {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;
    use ResizableOrientation::*;

    const OPEN: (f64, f64) = (0.0, 100.0);
    const NONE: Modifiers = Modifiers::empty();

    #[test]
    fn the_arrows_along_the_split_step_and_shift_steps_further() {
        assert_eq!(resizable_key("ArrowRight", NONE, Horizontal, false), Some(ResizeKey::By(RESIZE_STEP)));
        assert_eq!(resizable_key("ArrowLeft", NONE, Horizontal, false), Some(ResizeKey::By(-RESIZE_STEP)));
        assert_eq!(resizable_key("ArrowRight", Modifiers::SHIFT, Horizontal, false), Some(ResizeKey::By(RESIZE_BIG_STEP)));
        assert_eq!(resizable_key("ArrowDown", NONE, Vertical, false), Some(ResizeKey::By(RESIZE_STEP)));
        assert_eq!(resizable_key("ArrowUp", Modifiers::SHIFT, Vertical, false), Some(ResizeKey::By(-RESIZE_BIG_STEP)));
        assert_eq!(resizable_key("Home", NONE, Horizontal, false), Some(ResizeKey::Min));
        assert_eq!(resizable_key("End", Modifiers::SHIFT, Vertical, false), Some(ResizeKey::Max));
        const { assert!(RESIZE_STEP > 0.0 && RESIZE_BIG_STEP > RESIZE_STEP) };
    }

    #[test]
    fn arrows_across_the_split_and_other_keys_are_left_alone() {
        for key in ["ArrowUp", "ArrowDown", "Tab", "Enter", " ", "a", "PageUp"] {
            assert_eq!(resizable_key(key, NONE, Horizontal, false), None, "{key} on an upright handle");
        }
        for key in ["ArrowLeft", "ArrowRight"] {
            assert_eq!(resizable_key(key, NONE, Vertical, false), None, "{key} on a level handle");
        }
    }

    #[test]
    fn with_alt_control_or_meta_held_every_key_is_the_browsers() {
        for m in [Modifiers::ALT, Modifiers::CONTROL, Modifiers::META, Modifiers::CONTROL | Modifiers::SHIFT] {
            for key in ["ArrowRight", "ArrowLeft", "Home", "End"] {
                assert_eq!(resizable_key(key, m, Horizontal, false), None, "{m:?}+{key}");
            }
        }
    }

    #[test]
    fn right_to_left_the_left_arrow_grows_the_panel_before_the_handle() {
        assert_eq!(resizable_key("ArrowLeft", NONE, Horizontal, true), Some(ResizeKey::By(RESIZE_STEP)));
        assert_eq!(resizable_key("ArrowRight", Modifiers::SHIFT, Horizontal, true), Some(ResizeKey::By(-RESIZE_BIG_STEP)));
        assert_eq!(resizable_key("ArrowDown", NONE, Vertical, true), Some(ResizeKey::By(RESIZE_STEP)), "only the inline axis flips");
        assert_eq!(resizable_key("Home", NONE, Horizontal, true), Some(ResizeKey::Min));
    }

    #[test]
    fn a_handle_moves_only_its_two_panels_within_their_limits_and_keeps_the_total() {
        let limits = [(20.0, 100.0), (10.0, 60.0), OPEN];
        let sizes = [30.0, 30.0, 40.0];
        assert_eq!(resizable_move(&sizes, &limits, 1, 35.0), vec![35.0, 25.0, 40.0]);
        assert_eq!(resizable_move(&sizes, &limits, 1, 5.0), vec![20.0, 40.0, 40.0], "the first panel's 20% minimum");
        assert_eq!(resizable_move(&sizes, &limits, 1, 99.0), vec![50.0, 10.0, 40.0], "the second panel's 10% minimum");
        assert_eq!(resizable_move(&sizes, &limits, 2, 0.0), vec![30.0, 10.0, 60.0], "the second panel's minimum, the third grows");
        assert_eq!(resizable_move(&sizes, &limits, 2, 70.0), vec![30.0, 60.0, 10.0], "the second panel's 60% maximum");
        assert_eq!(resizable_move(&[30.0, 30.0, 40.0], &[OPEN, OPEN, (0.0, 45.0)], 2, 10.0), vec![30.0, 25.0, 45.0], "the third panel's maximum");
        let moved = resizable_move(&sizes, &limits, 1, 41.3);
        assert!((moved.iter().sum::<f64>() - 100.0).abs() < 1e-9, "{moved:?}");
    }

    #[test]
    fn a_handle_that_is_not_between_two_panels_or_a_target_that_is_not_a_number_moves_nothing() {
        let sizes = [50.0, 50.0];
        for handle in [0, 2, 9] {
            assert_eq!(resizable_move(&sizes, &[OPEN, OPEN], handle, 30.0), sizes.to_vec(), "handle {handle}");
        }
        for target in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(resizable_move(&sizes, &[OPEN, OPEN], 1, target), sizes.to_vec(), "{target}");
        }
        assert_eq!(resizable_move(&sizes, &[], 1, 30.0), vec![30.0, 70.0], "no limits: anything from 0 to 100");
    }

    #[test]
    fn the_bounds_are_where_the_panel_before_a_handle_can_go() {
        let limits = [(20.0, 100.0), (10.0, 60.0), OPEN];
        assert_eq!(resizable_bounds(&[30.0, 30.0, 40.0], &limits, 1), (20.0, 50.0));
        assert_eq!(resizable_bounds(&[30.0, 30.0, 40.0], &limits, 2), (10.0, 60.0));
        assert_eq!(resizable_bounds(&[50.0, 50.0], &[(70.0, 100.0), (70.0, 100.0)], 1), (70.0, 70.0), "limits that cannot both hold: the first wins");
        assert_eq!(resizable_bounds(&[50.0, 50.0], &[OPEN, OPEN], 5), (0.0, 0.0), "no such handle");
        // Not a number: no limit; a largest below the smallest: the smallest.
        assert_eq!(resizable_bounds(&[50.0, 50.0], &[(f64::NAN, f64::INFINITY), (30.0, 10.0)], 1), (70.0, 70.0), "nonsense limits made sensible");
    }

    #[test]
    fn sizes_are_fitted_to_the_panels_and_add_up_to_100() {
        assert_eq!(resizable_fit(&[], &[], 4), vec![25.0; 4], "equal shares");
        assert_eq!(resizable_fit(&[30.0], &[], 3), vec![30.0, 35.0, 35.0], "the rest shared by the panels with no size");
        assert_eq!(resizable_fit(&[1.0, 3.0], &[], 2), vec![25.0, 75.0], "scaled to 100");
        assert_eq!(resizable_fit(&[60.0, 60.0, 10.0], &[], 2), vec![50.0, 50.0], "extra sizes dropped, then scaled");
        assert_eq!(resizable_fit(&[f64::NAN, -5.0, 50.0], &[], 3), vec![25.0, 25.0, 50.0], "a bad size counts as missing");
        assert_eq!(resizable_fit(&[0.0, 0.0], &[], 2), vec![50.0, 50.0], "nothing to scale: equal shares");
        assert_eq!(resizable_fit(&[100.0], &[], 2), vec![100.0, 0.0], "nothing left for the second");
        assert!(resizable_fit(&[1.0], &[], 0).is_empty());
    }

    #[test]
    fn fitted_sizes_keep_every_panel_within_its_limits() {
        assert_eq!(resizable_fit(&[5.0, 95.0], &[(20.0, 100.0), OPEN], 2), vec![20.0, 80.0], "raised to its smallest");
        assert_eq!(resizable_fit(&[50.0, 50.0], &[(0.0, 30.0), OPEN], 2), vec![30.0, 70.0], "held at its largest");
        assert_eq!(resizable_fit(&[10.0, 10.0, 80.0], &[(20.0, 100.0), (20.0, 100.0), (0.0, 50.0)], 3), vec![25.0, 25.0, 50.0], "the others share by the room they have");
        assert_eq!(resizable_fit(&[], &[(0.0, 100.0), (60.0, 100.0)], 2), vec![40.0, 60.0], "equal shares, then the limits");
        let fitted = resizable_fit(&[70.0, 20.0, 10.0], &[(0.0, 40.0), (30.0, 100.0), (25.0, 35.0)], 3);
        assert!((fitted.iter().sum::<f64>() - 100.0).abs() < 1e-9, "{fitted:?}");
        for (v, (lo, hi)) in fitted.iter().zip([(0.0, 40.0), (30.0, 100.0), (25.0, 35.0)]) {
            assert!(*v >= lo - 1e-9 && *v <= hi + 1e-9, "{fitted:?}");
        }
        assert_eq!(resizable_fit(&[30.0, 70.0], &[(60.0, 100.0), (60.0, 100.0)], 2), vec![30.0, 70.0], "limits that cannot all hold are ignored");
        assert_eq!(resizable_fit(&[30.0, 70.0], &[(0.0, 40.0), (0.0, 40.0)], 2), vec![30.0, 70.0], "nor largest sizes under 100");
    }

    #[test]
    fn a_drag_turns_pixels_into_percent_of_the_two_panels() {
        // Two panels of 300px and 500px are 30% and 50%: 10px is 1%.
        assert_eq!(resizable_drag(30.0, 800.0, 80.0, 50.0), 35.0);
        assert_eq!(resizable_drag(30.0, 800.0, 80.0, -100.0), 20.0);
        assert_eq!(resizable_drag(30.0, 0.0, 80.0, 50.0), 30.0, "nothing measured: no move");
        assert_eq!(resizable_drag(30.0, f64::NAN, 80.0, 50.0), 30.0);
    }

    #[test]
    fn off_the_web_the_webview_captures_the_pointer_and_measures_the_two_panels_along_the_split() {
        for part in ["await dioxus.recv()", "setPointerCapture(pointer)", "getBoundingClientRect()", "vertical ? r.height : r.width", "return len(a) + len(b)"] {
            assert!(PAIR_SCRIPT.contains(part), "{part} missing from {PAIR_SCRIPT}");
        }
        assert!(PAIR_SCRIPT.contains("try {"), "a pointer that is gone must not stop the measuring");
    }

    fn sample() -> Element {
        rsx! {
            Resizable { id: "r", default_sizes: vec![30.0, 70.0],
                ResizablePanel { label: "Files", min_size: 20.0, "files" }
                ResizablePanel { label: "Editor", min_size: 40.0, "editor" }
            }
        }
    }

    /// The tag of the first element whose markup contains `needle`, from `<` to `>`.
    fn tag<'a>(html: &'a str, needle: &str) -> &'a str {
        let at = html.find(needle).unwrap_or_else(|| panic!("{needle} missing from {html}"));
        let start = html[..at].rfind('<').unwrap();
        &html[start..at + html[at..].find('>').unwrap() + 1]
    }

    fn has(tag: &str, attrs: &[&str]) {
        for attr in attrs {
            assert!(tag.contains(attr), "{attr} missing from {tag}");
        }
    }

    #[test]
    fn it_renders_panels_split_by_a_focusable_separator_that_says_where_it_is() {
        let html = render(sample);
        has(tag(&html, r#"id="r""#), &[r#"class="resizable resizable--horizontal""#, r#"data-orientation="horizontal""#]);
        assert!(!tag(&html, r#"id="r""#).contains("style"), "only a vertical group has a height");
        assert!(html.contains(r#"<div class="resizable-panel" id="r-panel-0" style="--resizable-size: 30;">files</div>"#), "{html}");
        has(
            tag(&html, r#"id="r-handle-1""#),
            &[r#"role="separator""#, r#"tabindex="0""#, r#"aria-orientation="vertical""#, r#"aria-controls="r-panel-0""#, r#"aria-label="Resize Files""#, r#"aria-valuenow="30""#, r#"aria-valuemin="20""#, r#"aria-valuemax="60""#],
        );
        assert!(html.contains(r#"<div class="resizable-panel" id="r-panel-1" style="--resizable-size: 70;">editor</div>"#), "{html}");
        assert_eq!(html.matches(r#"role="separator""#).count(), 1, "one handle between two panels: {html}");
    }

    #[test]
    fn the_first_render_already_keeps_the_panels_within_their_limits() {
        fn app() -> Element {
            rsx! {
                Resizable { id: "f", default_sizes: vec![5.0, 95.0],
                    ResizablePanel { label: "Narrow", min_size: 20.0, "a" }
                    ResizablePanel { label: "Wide", "b" }
                }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"id="f-panel-0" style="--resizable-size: 20;""#), "{html}");
        assert!(html.contains(r#"id="f-panel-1" style="--resizable-size: 80;""#), "{html}");
        assert!(tag(&html, r#"id="f-handle-1""#).contains(r#"aria-valuenow="20""#), "{html}");
    }

    #[test]
    fn aria_valuenow_stays_within_the_bounds_even_when_the_limits_cannot_all_hold() {
        fn app() -> Element {
            rsx! {
                Resizable { id: "c", default_sizes: vec![50.0, 50.0],
                    ResizablePanel { label: "A", min_size: 70.0, "a" }
                    ResizablePanel { label: "B", min_size: 70.0, "b" }
                }
            }
        }
        let html = render(app);
        has(tag(&html, r#"id="c-handle-1""#), &[r#"aria-valuenow="70""#, r#"aria-valuemin="70""#, r#"aria-valuemax="70""#]);
    }

    #[test]
    fn a_vertical_group_has_level_handles_and_a_height_and_controlled_sizes_win() {
        fn app() -> Element {
            rsx! {
                Resizable { id: "v", orientation: ResizableOrientation::Vertical, height: "24rem", default_sizes: vec![10.0, 90.0], sizes: vec![40.0, 35.0, 25.0],
                    ResizablePanel { label: "Top", "a" }
                    ResizablePanel { label: "Middle", "b" }
                    ResizablePanel { label: "Bottom", "c" }
                }
            }
        }
        let html = render(app);
        has(tag(&html, r#"id="v""#), &[r#"class="resizable resizable--vertical""#, r#"data-orientation="vertical""#, r#"style="--resizable-height: 24rem;""#]);
        has(tag(&html, r#"id="v-handle-1""#), &[r#"aria-orientation="horizontal""#, r#"aria-controls="v-panel-0""#, r#"aria-label="Resize Top""#, r#"aria-valuenow="40""#, r#"aria-valuemin="0""#, r#"aria-valuemax="75""#]);
        has(tag(&html, r#"id="v-handle-2""#), &[r#"aria-label="Resize Middle""#, r#"aria-valuenow="35""#]);
        assert!(html.contains(r#"style="--resizable-size: 25;">c</div>"#), "{html}");
    }

    #[test]
    fn two_groups_never_share_ids() {
        fn app() -> Element {
            rsx! {
                Resizable { ResizablePanel { label: "A", "a" } ResizablePanel { label: "B", "b" } }
                Resizable { ResizablePanel { label: "C", "c" } ResizablePanel { label: "D", "d" } }
            }
        }
        let html = render(app);
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        assert_eq!(ids.len(), 8, "{html}");
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "duplicate ids: {ids:?}");
    }

    fn section() -> &'static str {
        let start = COMPONENTS_SRC.find("/* Resizable").expect("Resizable section");
        let end = start + COMPONENTS_SRC[start..].find("/* end Resizable */").expect("end of Resizable");
        &COMPONENTS_SRC[start..end]
    }

    /// The block of the `@media` rule whose condition is `query`, in the Resizable section.
    fn media(query: &str) -> &'static str {
        let css = section();
        let at = css.find(&format!("@media {query} {{")).unwrap_or_else(|| panic!("no {query} block"));
        let body = &css[at..];
        &body[..body.find("\n}").unwrap()]
    }

    /// The declarations of the rule whose selector is exactly `selector`, at the start of a line in `css`, whitespace
    /// squashed to single spaces.
    fn declarations_in(css: &str, selector: &str) -> String {
        let pattern = format!("{selector} {{");
        let at = css
            .match_indices(&pattern)
            .map(|(i, _)| i)
            .find(|i| css[..*i].trim_end_matches(' ').ends_with('\n'))
            .unwrap_or_else(|| panic!("{selector} rule missing from {css}"));
        let body = &css[at + pattern.len()..];
        body[..body.find('}').unwrap()].split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn on_a_phone_the_panels_stack_without_handles_and_from_48rem_they_split_with_24px_handles_of_their_own() {
        assert!(declarations_in(section(), ".resizable").contains("flex-direction: column"));
        assert!(declarations_in(section(), ".resizable-handle").contains("display: none"), "no handles on a phone, so none in the tab order");
        let wide = media("(min-width: 48rem)");
        assert!(declarations_in(wide, ".resizable--horizontal").contains("flex-direction: row"));
        assert!(declarations_in(wide, ".resizable--vertical").contains("height: var(--resizable-height)"));
        assert!(declarations_in(wide, ".resizable-panel").contains("flex: var(--resizable-size, 1) 1 0%"));
        assert!(declarations_in(wide, ".resizable-handle").contains("touch-action: none"));
        // The target is the handle's own box, 24px across (WCAG 2.5.8), with nothing reaching over the panels.
        let across = declarations_in(wide, ".resizable--horizontal > .resizable-handle");
        assert!(across.contains("width: var(--space-6)") && across.contains("cursor: col-resize"), "{across}");
        let level = declarations_in(wide, ".resizable--vertical > .resizable-handle");
        assert!(level.contains("height: var(--space-6)") && level.contains("cursor: row-resize"), "{level}");
        assert!(!section().contains("44px"), "no target wider than the handle");
    }

    /// The lengths Resizable may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 2] = [
        "1px",   // borders and the handle's rule
        "48rem", // the breakpoint (a media query cannot read a custom property)
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_no_raw_colours_lengths_radii_or_type_sizes() {
        let css = section();
        assert!(!css.contains('#'), "raw colour in {css}");
        for word in css.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
            let is_length = word.starts_with(|c: char| c.is_ascii_digit() || c == '.') && ["px", "em"].iter().any(|u| word.ends_with(u));
            assert!(!is_length || OWN_LENGTHS.contains(&word), "raw length {word} in the Resizable CSS");
        }
        for (property, token) in [("border-radius:", "var(--radius-"), ("font-size:", "var(--text-")] {
            for (at, _) in css.match_indices(property) {
                assert!(css[at + property.len()..].trim_start().starts_with(token), "{}", &css[at..at + 60]);
            }
        }
        assert!(!css.contains("max-width") && !css.contains("width <"), "phone first");
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "unbalanced braces");
    }

    #[test]
    fn reduced_motion_drops_the_handle_tint() {
        let reduced = media("(prefers-reduced-motion: reduce)");
        let rule = declarations_in(reduced, ".resizable-handle, .resizable-handle::after, .resizable-panel");
        // Not even the tokens' near-zero transition on the panels: a new size is laid out at once.
        assert!(rule.contains("transition: none !important"), "{reduced}");
    }
}
