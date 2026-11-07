//! Modal on the native `<dialog>`: the top layer, the focus trap, Escape, and returning focus to the
//! opener come from the browser. `open` is the single source of truth, and the page does not scroll
//! behind it (`atelier-ui.css`).

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

/// What to do to the `<dialog>` so it matches the `open` signal.
#[cfg_attr(not(all(target_arch = "wasm32", feature = "web")), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DialogAction {
    Show,
    Close,
    Nothing,
}

#[cfg_attr(not(all(target_arch = "wasm32", feature = "web")), allow(dead_code))]
pub(crate) fn dialog_action(want_open: bool, dialog_open: bool) -> DialogAction {
    match (want_open, dialog_open) {
        (true, false) => DialogAction::Show,
        (false, true) => DialogAction::Close,
        _ => DialogAction::Nothing,
    }
}

/// Where focus should go when Tab is pressed, if the browser's own move is not enough: `current` is
/// the index of the focused control among the dialog's `count` focusable controls. Returns the index
/// to focus (and the key press should be cancelled), or `None` to leave it to the browser.
#[cfg_attr(not(all(target_arch = "wasm32", feature = "web")), allow(dead_code))]
pub(crate) fn wrap_focus(count: usize, current: Option<usize>, shift: bool) -> Option<usize> {
    let current = current?;
    if count == 0 {
        return None;
    }
    if !shift && current + 1 == count {
        Some(0)
    } else if shift && current == 0 {
        Some(count - 1)
    } else {
        None
    }
}

/// Focusable controls inside a dialog, in document order.
#[cfg(all(target_arch = "wasm32", feature = "web"))]
fn focusables(dialog: &web_sys::HtmlDialogElement) -> Vec<web_sys::HtmlElement> {
    use wasm_bindgen::JsCast;
    const SELECTOR: &str = "a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex=\"-1\"])";
    let mut out = Vec::new();
    if let Ok(list) = dialog.query_selector_all(SELECTOR) {
        for i in 0..list.length() {
            if let Some(el) = list.item(i).and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok()) {
                if el.offset_width() > 0 || el.offset_height() > 0 {
                    out.push(el);
                }
            }
        }
    }
    out
}

/// Tab at the last control goes to the first (and Shift+Tab the other way): browsers differ in what
/// native Tab does at the ends of a modal dialog, and the dialog pattern asks for a wrap.
#[cfg(all(target_arch = "wasm32", feature = "web"))]
fn trap_tab(dialog: &web_sys::HtmlDialogElement, shift: bool) -> bool {
    let items = focusables(dialog);
    let active = web_sys::window().and_then(|w| w.document()).and_then(|d| d.active_element());
    let current = active.and_then(|a| items.iter().position(|el| el.as_ref() as &wasm_bindgen::JsValue == a.as_ref() as &wasm_bindgen::JsValue));
    match wrap_focus(items.len(), current, shift) {
        Some(target) => {
            let _ = items[target].focus();
            true
        }
        None => false,
    }
}

/// A modal dialog. Set `open` to show it; it sets `open` to false when it closes, whether by the
/// close button, Escape or a click on the backdrop. Keep one primary action inside.
///
/// The server renders it closed; the browser opens it after mount with `showModal()`. Needs a
/// recent browser for the open and close fade (`@starting-style`); older ones show and hide it
/// without the fade.
#[component]
pub fn Modal(mut open: Signal<bool>, title: String, children: Element) -> Element {
    let scope = current_scope_id().0;
    let title_id = format!("modal-title-{scope}");

    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    let mut dialog = use_signal(|| None::<web_sys::HtmlDialogElement>);
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    use_effect(move || {
        let want = open();
        if let Some(d) = dialog() {
            match dialog_action(want, d.open()) {
                DialogAction::Show => {
                    let _ = d.show_modal();
                }
                DialogAction::Close => d.close(),
                DialogAction::Nothing => {}
            }
        }
    });

    rsx! {
        dialog {
            class: "modal",
            aria_labelledby: "{title_id}",
            onmounted: move |_e| {
                #[cfg(all(target_arch = "wasm32", feature = "web"))]
                {
                    use dioxus::web::WebEventExt;
                    use wasm_bindgen::JsCast;
                    dialog.set(_e.as_web_event().dyn_into::<web_sys::HtmlDialogElement>().ok());
                }
            },
            onkeydown: move |_e: KeyboardEvent| {
                #[cfg(all(target_arch = "wasm32", feature = "web"))]
                if _e.key() == Key::Tab {
                    if let Some(d) = dialog.peek().clone() {
                        if trap_tab(&d, _e.modifiers().shift()) {
                            _e.prevent_default();
                        }
                    }
                }
            },
            // Escape: keep `open` in charge and let the effect close the dialog.
            oncancel: move |e| {
                e.prevent_default();
                open.set(false);
            },
            // A click on the backdrop lands on the dialog itself; clicks inside are stopped below.
            onclick: move |_| open.set(false),
            div { class: "modal-body", onclick: move |e| e.stop_propagation(),
                button {
                    class: "modal-close",
                    r#type: "button",
                    aria_label: "Close",
                    onclick: move |_| open.set(false),
                    span { aria_hidden: "true", "×" }
                }
                h2 { id: "{title_id}", "{title}" }
                {children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::render;

    #[test]
    fn the_dialog_follows_the_open_signal() {
        assert_eq!(dialog_action(true, false), DialogAction::Show);
        assert_eq!(dialog_action(false, true), DialogAction::Close);
        assert_eq!(dialog_action(true, true), DialogAction::Nothing);
        assert_eq!(dialog_action(false, false), DialogAction::Nothing);
    }

    #[test]
    fn renders_a_labelled_dialog_with_a_close_button() {
        fn app() -> Element {
            let open = use_signal(|| false);
            rsx! { Modal { open, title: "Unlock limits", p { "One action." } } }
        }
        let html = render(app);
        assert!(html.contains("<dialog") && html.contains(r#"class="modal""#), "{html}");
        let by = html.split(r#"aria-labelledby=""#).nth(1).unwrap().split('"').next().unwrap();
        assert!(html.contains(&format!(r#"id="{by}""#)) && html.contains("Unlock limits"), "{html}");
        assert!(html.contains(r#"aria-label="Close""#), "{html}");
        assert!(html.contains("<p>One action.</p>"));
    }

    #[test]
    fn the_server_never_renders_it_open() {
        // The browser opens it with showModal() after mount (top layer, focus trap).
        fn app() -> Element {
            let open = use_signal(|| true);
            rsx! { Modal { open, title: "T", "x" } }
        }
        let html = render(app);
        assert!(!html.contains(" open"), "{html}");
    }

    #[test]
    fn two_modals_do_not_share_title_ids() {
        fn app() -> Element {
            let a = use_signal(|| false);
            let b = use_signal(|| false);
            rsx! {
                Modal { open: a, title: "A", "a" }
                Modal { open: b, title: "B", "b" }
            }
        }
        let html = render(app);
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len(), "duplicate ids: {ids:?}");
    }

    #[test]
    fn padding_is_inside_so_only_the_backdrop_closes_it() {
        let css = crate::styles::COMPONENTS_SRC;
        let modal = css.split(".modal {").nth(1).unwrap().split('}').next().unwrap();
        assert!(modal.contains("padding: 0"), "{modal}");
        let body = css.split(".modal-body {").nth(1).expect(".modal-body").split('}').next().unwrap();
        assert!(body.contains("padding: var(--space-8)"), "{body}");
    }

    #[test]
    fn the_page_does_not_scroll_while_a_modal_is_open() {
        let css = crate::styles::COMPONENTS_SRC;
        let rule = css.split("html:has(dialog.modal[open]) {").nth(1).expect("scroll lock rule").split('}').next().unwrap();
        assert!(rule.contains("overflow: hidden") && rule.contains("scrollbar-gutter: stable"), "{rule}");
    }

    #[test]
    fn tab_wraps_at_the_ends_and_is_left_alone_elsewhere() {
        // 3 controls: indexes 0, 1, 2.
        assert_eq!(wrap_focus(3, Some(2), false), Some(0), "Tab on the last goes to the first");
        assert_eq!(wrap_focus(3, Some(0), true), Some(2), "Shift+Tab on the first goes to the last");
        assert_eq!(wrap_focus(3, Some(1), false), None, "the browser handles the middle");
        assert_eq!(wrap_focus(3, Some(1), true), None);
        assert_eq!(wrap_focus(3, Some(0), false), None);
        assert_eq!(wrap_focus(3, Some(2), true), None);
    }

    #[test]
    fn a_single_control_keeps_focus_and_nothing_to_focus_is_ignored() {
        assert_eq!(wrap_focus(1, Some(0), false), Some(0));
        assert_eq!(wrap_focus(1, Some(0), true), Some(0));
        assert_eq!(wrap_focus(0, None, false), None);
        assert_eq!(wrap_focus(3, None, false), None, "focus on the dialog itself: the browser moves to the first");
    }
}
