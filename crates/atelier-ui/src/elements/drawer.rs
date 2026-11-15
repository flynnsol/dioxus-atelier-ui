//! Drawer and Sheet: a panel that slides in from an edge. Built like `Modal` on the native `<dialog>`
//! opened with `showModal()`, so the top layer, the focus trap, Escape and returning focus to the
//! opener come from the browser. A handle drags it closed on touch.

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::select::now_ms;
use crate::widgets::use_native_dialog;

/// The edge a drawer slides in from. Start and End follow the writing direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerSide {
    Start,
    #[default]
    End,
    Top,
    Bottom,
}

/// How far a pointer has dragged the panel towards its own edge, given the pointer's movement.
/// Movement away from the edge counts as none.
pub fn drag_distance(side: DrawerSide, dx: f64, dy: f64) -> f64 {
    let d = match side {
        DrawerSide::End => dx,
        DrawerSide::Start => -dx,
        DrawerSide::Bottom => dy,
        DrawerSide::Top => -dy,
    };
    d.max(0.0)
}

/// Whether a drag of `distance` px on a panel `size` px deep, released at `velocity` px per ms,
/// should close it: past a third of the panel, or a flick. A few pixels of jitter never close it.
pub fn should_close(distance: f64, size: f64, velocity: f64) -> bool {
    if distance <= 8.0 {
        return false;
    }
    (size > 0.0 && distance >= size / 3.0) || velocity >= 0.5
}

/// Off the web renderer (desktop), where the panel cannot be measured from Rust: given the dialog's key (its
/// `data-dialog`) and whether it slides sideways, the script answers the panel's depth in pixels (0 when it is gone).
#[cfg_attr(all(target_arch = "wasm32", feature = "web"), allow(dead_code))]
const SIZE_SCRIPT: &str = "const [key, across] = await dioxus.recv(); \
    const r = document.querySelector(`dialog[data-dialog=\"${CSS.escape(key)}\"]`)?.getBoundingClientRect(); \
    return r ? (across ? r.width : r.height) : 0;";

/// A modal panel from one edge: `Drawer { open, onclose, side: DrawerSide::Start, label: "Menu", .. }`.
///
/// `open` is the single source of truth; Escape, a click on the backdrop, the close button and a
/// drag on the handle all call `onclose`, and the page does not scroll behind it. `label` is its
/// visible heading and its accessible name. The slide is off under reduced motion.
#[component]
pub fn Drawer(
    open: bool,
    onclose: EventHandler<()>,
    #[props(default)] side: DrawerSide,
    #[props(default)] sheet: bool,
    #[props(into)] label: String,
    children: Element,
) -> Element {
    let title_id = format!("drawer-title-{}", current_scope_id().0);
    let mut start = use_signal(|| None::<(f64, f64, f64)>);
    let mut drag = use_signal(|| 0.0f64);
    let dialog = use_native_dialog(open, onclose);
    let across = matches!(side, DrawerSide::Start | DrawerSide::End);
    // Off the web renderer: the panel's size, asked of the webview when the handle is pressed (0 until it answers).
    let measured = use_signal(|| 0.0f64);
    let size = move || -> f64 {
        #[cfg(all(target_arch = "wasm32", feature = "web"))]
        if let Some(d) = dialog.element() {
            let r = d.get_bounding_client_rect();
            return if across { r.width() } else { r.height() };
        }
        #[cfg(all(target_arch = "wasm32", feature = "web"))]
        let _ = measured;
        #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
        if *measured.peek() > 0.0 {
            return *measured.peek();
        }
        0.0
    };
    // A release before the answer arrives closes only on a flick, as an unmeasured panel always did.
    let measure = move || {
        #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
        if let Some(key) = dialog.key() {
            let mut measured = measured;
            measured.set(0.0);
            let eval = document::eval(SIZE_SCRIPT);
            let _ = eval.send((key, across));
            spawn(async move {
                if let Ok(px) = eval.join::<f64>().await {
                    measured.set(px);
                }
            });
        }
    };

    let edge = match side {
        DrawerSide::Start => "drawer--start",
        DrawerSide::End => "drawer--end",
        DrawerSide::Top => "drawer--top",
        DrawerSide::Bottom => "drawer--bottom",
    };
    let class = format!("drawer {edge}{}{}", if sheet { " drawer--sheet" } else { "" }, if start().is_some() { " drawer--dragging" } else { "" });
    let release = move |e: PointerEvent| {
        if let Some((x, y, t)) = start.take() {
            let p = e.client_coordinates();
            let distance = drag_distance(side, p.x - x, p.y - y);
            let elapsed = now_ms() - t;
            let velocity = if elapsed > 0.0 { distance / elapsed } else { 0.0 };
            drag.set(0.0);
            if should_close(distance, size(), velocity) {
                onclose.call(());
            }
        }
    };

    rsx! {
        dialog {
            class,
            "data-dialog": dialog.key(),
            aria_labelledby: "{title_id}",
            style: if drag() > 0.0 { "--drawer-drag: {drag}px;" },
            onmounted: move |e| dialog.mounted(&e),
            // Tab and Shift+Tab wrap at the ends of the panel, as in Modal.
            onkeydown: move |e: KeyboardEvent| dialog.trap_tab(&e),
            // Escape: keep `open` in charge and let the effect close the dialog.
            oncancel: move |e| {
                e.prevent_default();
                onclose.call(());
            },
            // A click on the backdrop lands on the dialog itself; clicks inside are stopped below.
            onclick: move |_| onclose.call(()),
            div { class: "drawer-panel", onclick: move |e| e.stop_propagation(),
                // Touch pointers are captured by the element they start on, so move and up land here.
                div {
                    class: "drawer-handle",
                    aria_hidden: "true",
                    onpointerdown: move |e| {
                        let p = e.client_coordinates();
                        start.set(Some((p.x, p.y, now_ms())));
                        measure();
                    },
                    onpointermove: move |e| {
                        if let Some((x, y, _)) = start() {
                            let p = e.client_coordinates();
                            drag.set(drag_distance(side, p.x - x, p.y - y));
                        }
                    },
                    onpointerup: release,
                    onpointercancel: move |_| {
                        start.set(None);
                        drag.set(0.0);
                    },
                }
                div { class: "drawer-header",
                    h2 { class: "drawer-title", id: "{title_id}", "{label}" }
                    button {
                        class: "drawer-close",
                        r#type: "button",
                        aria_label: "Close",
                        onclick: move |_| onclose.call(()),
                        span { aria_hidden: "true", "×" }
                    }
                }
                div { class: "drawer-body", {children} }
            }
        }
    }
}

/// A bottom sheet: a `Drawer` from the bottom edge with rounded top corners and a grab bar.
#[component]
pub fn Sheet(open: bool, onclose: EventHandler<()>, #[props(into)] label: String, children: Element) -> Element {
    rsx! { Drawer { open, onclose, side: DrawerSide::Bottom, sheet: true, label, {children} } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    fn rule<'a>(css: &'a str, selector: &str) -> &'a str {
        let at = css.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule"));
        &css[at..at + css[at..].find('}').unwrap()]
    }

    #[test]
    fn renders_a_labelled_dialog_from_the_end_with_a_close_button_and_a_hidden_handle() {
        fn app() -> Element {
            rsx! { Drawer { open: false, onclose: |_| {}, label: "Filters", p { "Body" } } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<dialog class="drawer drawer--end""#), "{html}");
        let by = html.split(r#"aria-labelledby=""#).nth(1).unwrap().split('"').next().unwrap();
        assert!(html.contains(&format!(r#"<h2 class="drawer-title" id="{by}">Filters</h2>"#)), "{html}");
        assert!(html.contains(r#"<div class="drawer-handle" aria-hidden="true"></div>"#), "{html}");
        assert!(html.contains(r#"aria-label="Close""#) && html.contains("<p>Body</p>"), "{html}");
    }

    #[test]
    fn each_side_has_its_class_and_the_server_never_renders_it_open() {
        fn app() -> Element {
            rsx! {
                Drawer { open: true, onclose: |_| {}, side: DrawerSide::Start, label: "A", "a" }
                Drawer { open: true, onclose: |_| {}, side: DrawerSide::Top, label: "B", "b" }
                Drawer { open: true, onclose: |_| {}, side: DrawerSide::Bottom, label: "C", "c" }
            }
        }
        let html = render(app);
        for class in ["drawer drawer--start", "drawer drawer--top", "drawer drawer--bottom"] {
            assert!(html.contains(&format!(r#"class="{class}""#)), "{class}: {html}");
        }
        assert!(!html.contains(" open"), "showModal() opens it after mount: {html}");
    }

    #[test]
    fn a_sheet_is_a_bottom_drawer_with_the_sheet_look() {
        fn app() -> Element {
            rsx! { Sheet { open: false, onclose: |_| {}, label: "Share", "s" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<dialog class="drawer drawer--bottom drawer--sheet""#), "{html}");
        assert!(html.contains(r#"class="drawer-handle""#), "{html}");
    }

    #[test]
    fn drag_distance_counts_only_movement_towards_the_edge() {
        assert_eq!(drag_distance(DrawerSide::End, 30.0, 5.0), 30.0);
        assert_eq!(drag_distance(DrawerSide::Start, -30.0, 5.0), 30.0);
        assert_eq!(drag_distance(DrawerSide::Bottom, 5.0, 40.0), 40.0);
        assert_eq!(drag_distance(DrawerSide::Top, 5.0, -40.0), 40.0);
        assert_eq!(drag_distance(DrawerSide::Bottom, 0.0, -40.0), 0.0, "dragging away from the edge does not move it");
    }

    #[test]
    fn a_long_or_fast_drag_closes_and_a_short_slow_one_snaps_back() {
        assert!(should_close(120.0, 300.0, 0.1), "past a third of the panel");
        assert!(!should_close(60.0, 300.0, 0.1), "a short, slow drag snaps back");
        assert!(should_close(30.0, 300.0, 0.8), "a flick closes");
        assert!(!should_close(4.0, 300.0, 2.0), "a tap with jitter is not a flick");
        assert!(!should_close(0.0, 0.0, 0.0), "an unmeasured panel stays open");
    }

    #[test]
    fn off_the_web_renderer_the_webview_measures_the_panel_along_its_slide_when_the_handle_is_pressed() {
        for part in ["await dioxus.recv()", "dialog[data-dialog=", "CSS.escape(key)", "getBoundingClientRect()", "across ? r.width : r.height", ": 0"] {
            assert!(SIZE_SCRIPT.contains(part), "{part} missing from {SIZE_SCRIPT}");
        }
        // With the measured size, a slow drag past a third closes; unmeasured, only a flick does.
        assert!(should_close(150.0, 420.0, 0.1) && !should_close(150.0, 0.0, 0.1));
        fn app() -> Element {
            rsx! { Drawer { open: false, onclose: |_| {}, label: "K", "k" } }
        }
        assert!(render(app).contains(r#"data-dialog="atelier-dialog-"#), "the script finds the panel by its key");
    }

    #[test]
    fn it_opens_closes_and_wraps_tab_with_the_modal_helpers_not_its_own_copy() {
        // DAU-139: one focus implementation for both dialogs (widgets/modal.rs).
        let src = include_str!("drawer.rs");
        let code = &src[..src.find("#[cfg(test)]").unwrap()];
        for own in [concat!("show_", "modal()"), concat!("d.", "close()"), concat!("fn ", "trap_tab")] {
            assert!(!code.contains(own), "drawer.rs has its own {own}");
        }
        assert!(code.contains("use_native_dialog(open, onclose)") && code.contains(".trap_tab("), "drawer.rs does not use the shared helpers");
    }

    #[test]
    fn styled_from_tokens_with_44px_targets_a_scroll_lock_and_no_slide_for_reduced_motion() {
        let panel = rule(COMPONENTS_SRC, ".drawer");
        assert!(panel.contains("var(--color-bg)") && panel.contains("var(--color-text)") && !panel.contains('#'), "{panel}");
        let handle = rule(COMPONENTS_SRC, ".drawer-handle");
        assert!(handle.contains("min-height: 44px") && handle.contains("touch-action: none"), "{handle}");
        assert!(rule(COMPONENTS_SRC, ".drawer-close").contains("min-width: 44px"));
        assert!(COMPONENTS_SRC.contains("html:has(dialog.drawer[open]) { overflow: hidden;"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .any(|b| b.contains(".drawer, .drawer::backdrop { transition: none; }"));
        assert!(reduced, "a reduced-motion rule that turns the slide off");
    }
}
