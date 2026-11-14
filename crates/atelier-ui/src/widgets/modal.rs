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

/// Whether a native `close` the owner did not ask for must be reported: the dialog closed (a browser's own close
/// request, a `form method="dialog"`, script) while `open` still says it is shown. Reporting it lets the owner set
/// `open` back to false, so the next `true` opens it again.
#[cfg_attr(not(all(target_arch = "wasm32", feature = "web")), allow(dead_code))]
pub(crate) fn report_close(want_open: bool) -> bool {
    want_open
}

/// The dialog with the key `key` (its `data-dialog`), as a JS expression. Keys are `dialog-<scope>`; anything else
/// that could end the selector or the string is dropped.
fn find_dialog(key: &str) -> String {
    let key: String = key.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    format!(r#"document.querySelector('dialog[data-dialog="{key}"]')"#)
}

/// Off the web renderer (desktop): the script that makes the dialog `key` match `open` in the webview, waiting up to
/// 30 frames for it to be in the page (the script can arrive before the edits that add it).
#[cfg_attr(all(target_arch = "wasm32", feature = "web"), allow(dead_code))]
pub(crate) fn sync_script(key: &str, open: bool) -> String {
    let act = if open { "if (!d.open) d.showModal();" } else { "if (d.open) d.close();" };
    format!("(() => {{ let n = 30; const go = () => {{ const d = {}; if (d) {{ {act} }} else if (n-- > 0) requestAnimationFrame(go); }}; go(); }})()", find_dialog(key))
}

/// Off the web renderer (desktop): the script that reports each native `close` of the dialog `key`.
#[cfg_attr(all(target_arch = "wasm32", feature = "web"), allow(dead_code))]
pub(crate) fn close_listener_script(key: &str) -> String {
    format!(
        "(() => {{ let n = 30; const go = () => {{ const d = {}; if (d) d.addEventListener('close', () => dioxus.send(true)); else if (n-- > 0) requestAnimationFrame(go); }}; go(); }})()",
        find_dialog(key)
    )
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
/// native Tab does at the ends of a modal dialog, and the dialog pattern asks for a wrap. Returns
/// whether it moved focus (and so the key press should be cancelled). Shared with Drawer.
#[cfg(all(target_arch = "wasm32", feature = "web"))]
pub(crate) fn trap_tab(dialog: &web_sys::HtmlDialogElement, shift: bool) -> bool {
    let active = web_sys::window().and_then(|w| w.document()).and_then(|d| d.active_element());
    // Focus in a dialog nested inside this one is that dialog's to wrap.
    let own = active.as_ref().and_then(|a| a.closest("dialog").ok().flatten());
    if own.as_ref().map(|d| d.as_ref() as &wasm_bindgen::JsValue) != Some(dialog.as_ref() as &wasm_bindgen::JsValue) {
        return false;
    }
    let items = focusables(dialog);
    let current = active.and_then(|a| items.iter().position(|el| el.as_ref() as &wasm_bindgen::JsValue == a.as_ref() as &wasm_bindgen::JsValue));
    match wrap_focus(items.len(), current, shift) {
        Some(target) => {
            let _ = items[target].focus();
            true
        }
        None => false,
    }
}

/// A native `<dialog>` kept in step with an `open` flag: the one open, close and Tab-wrap implementation
/// that Modal, Drawer and AlertDialog share. Get it from [`use_native_dialog`], hand it the dialog's
/// `onmounted` event and its `onkeydown` events.
#[derive(Clone, Copy)]
pub(crate) struct NativeDialog {
    /// The scope that owns the dialog, for its `data-dialog` key.
    scope: usize,
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    element: Signal<Option<web_sys::HtmlDialogElement>>,
    /// What `open` last said, read by the native `close` listener.
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    wanted: CopyValue<bool>,
    /// The native `close` listener, kept alive as long as the dialog.
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    listener: CopyValue<Option<wasm_bindgen::closure::Closure<dyn FnMut()>>>,
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    on_closed: EventHandler<()>,
}

impl NativeDialog {
    /// The dialog's `data-dialog` key, unique on the page: put it on the `<dialog>`, so the desktop scripts find it.
    pub(crate) fn key(self) -> String {
        format!("dialog-{}", self.scope)
    }

    /// Call from the `<dialog>`'s `onmounted`. It also listens for a native `close` the owner did not ask for
    /// (see [`report_close`]) and sends it to the hook's `on_closed`.
    pub(crate) fn mounted(self, _e: &MountedEvent) {
        #[cfg(all(target_arch = "wasm32", feature = "web"))]
        {
            use dioxus::web::WebEventExt;
            use wasm_bindgen::JsCast;
            let mut element = self.element;
            let dialog = _e.as_web_event().dyn_into::<web_sys::HtmlDialogElement>().ok();
            if let Some(d) = &dialog {
                let (wanted, on_closed) = (self.wanted, self.on_closed);
                let close = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
                    if wanted.try_peek().map(|w| report_close(*w)).unwrap_or(false) {
                        on_closed.call(());
                    }
                });
                let _ = d.add_event_listener_with_callback("close", close.as_ref().unchecked_ref());
                let mut listener = self.listener;
                listener.set(Some(close));
            }
            element.set(dialog);
        }
    }

    /// Call from the `<dialog>`'s `onkeydown`: Tab and Shift+Tab wrap at the ends (see [`trap_tab`]).
    pub(crate) fn trap_tab(self, _e: &KeyboardEvent) {
        #[cfg(all(target_arch = "wasm32", feature = "web"))]
        if _e.key() == Key::Tab {
            if let Some(d) = self.element.peek().clone() {
                if trap_tab(&d, _e.modifiers().shift()) {
                    _e.prevent_default();
                }
            }
        }
    }

    /// The mounted dialog, for measuring it.
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    pub(crate) fn element(self) -> Option<web_sys::HtmlDialogElement> {
        self.element.peek().clone()
    }
}

/// Keep a native `<dialog>` showing (with `showModal()`, so the top layer, the focus trap and returning focus to
/// the opener come from the browser) exactly while `open` is true. The server renders it closed. When the browser
/// closes it on its own while `open` is still true, `on_closed` is called: the owner must set `open` to false
/// there (as for Escape), or the dialog stays shut until `open` goes false and true again. A dialog still open when
/// it unmounts is closed first, so focus goes back to the opener.
///
/// Off the web renderer (desktop) there is no web-sys: scripts in the webview open and close the dialog and report
/// its native `close` (the Tab wrap is the webview's own, and a dialog still open when it unmounts is just removed).
pub(crate) fn use_native_dialog(open: bool, on_closed: EventHandler<()>) -> NativeDialog {
    let scope = current_scope_id().0;
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    {
        let element = use_signal(|| None::<web_sys::HtmlDialogElement>);
        let wanted = use_hook(|| CopyValue::new(open));
        let listener = use_hook(|| CopyValue::new(None::<wasm_bindgen::closure::Closure<dyn FnMut()>>));
        use_drop(move || {
            use wasm_bindgen::JsCast;
            let Ok(el) = element.try_peek() else { return };
            let Some(d) = el.as_ref() else { return };
            // The listener goes first: it would outlive its closure, and this close is not news to the owner.
            if let Ok(l) = listener.try_peek() {
                if let Some(close) = l.as_ref() {
                    let _ = d.remove_event_listener_with_callback("close", close.as_ref().unchecked_ref());
                }
            }
            if d.open() {
                d.close();
            }
        });
        use_effect(use_reactive!(|open| {
            let mut wanted = wanted;
            wanted.set(open);
            if let Some(d) = element() {
                match dialog_action(open, d.open()) {
                    DialogAction::Show => {
                        let _ = d.show_modal();
                    }
                    DialogAction::Close => d.close(),
                    DialogAction::Nothing => {}
                }
            }
        }));
        NativeDialog { scope, element, wanted, listener, on_closed }
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
    {
        let key = NativeDialog { scope }.key();
        let wanted = use_hook(|| CopyValue::new(open));
        // Effects never run on a server, so only a webview gets these scripts. This one runs once.
        use_effect({
            let key = key.clone();
            move || {
                let mut closes = document::eval(&close_listener_script(&key));
                spawn(async move {
                    while closes.recv::<bool>().await.is_ok() {
                        if report_close(*wanted.peek()) {
                            on_closed.call(());
                        }
                    }
                });
            }
        });
        use_effect(use_reactive!(|open| {
            let mut wanted = wanted;
            wanted.set(open);
            document::eval(&sync_script(&key, open));
        }));
        NativeDialog { scope }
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
    let closed = use_callback(move |_| open.set(false));
    let dialog = use_native_dialog(open(), closed);

    rsx! {
        dialog {
            class: "modal",
            "data-dialog": dialog.key(),
            aria_labelledby: "{title_id}",
            onmounted: move |e| dialog.mounted(&e),
            onkeydown: move |e: KeyboardEvent| dialog.trap_tab(&e),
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
    fn a_close_the_owner_did_not_ask_for_is_reported_only_while_it_wants_the_dialog_open() {
        assert!(report_close(true), "open still says shown: tell the owner");
        assert!(!report_close(false), "the owner closed it: nothing to report");
    }

    #[test]
    fn off_the_web_renderer_the_webview_opens_and_closes_the_dialog() {
        // Desktop has no web-sys: the scripts find the dialog by its key, waiting for it to be in the page.
        let open = sync_script("dialog-7", true);
        assert!(open.contains(r#"dialog[data-dialog="dialog-7"]"#) && open.contains("requestAnimationFrame"), "{open}");
        assert!(open.contains("if (!d.open) d.showModal()") && !open.contains("d.close()"), "{open}");
        let close = sync_script("dialog-7", false);
        assert!(close.contains("if (d.open) d.close()") && !close.contains("showModal"), "{close}");
        let listen = close_listener_script("dialog-7");
        assert!(listen.contains(r#"dialog[data-dialog="dialog-7"]"#) && listen.contains("addEventListener('close', () => dioxus.send(true))"), "{listen}");
        assert!(sync_script("a\"b']", true).contains(r#"data-dialog="ab""#), "nothing can end the selector");
    }

    #[test]
    fn every_native_dialog_carries_the_key_the_scripts_find_it_by() {
        fn app() -> Element {
            let open = use_signal(|| false);
            rsx! { Modal { open, title: "T", "x" } }
        }
        assert!(render(app).contains(r#"data-dialog="dialog-"#), "{}", render(app));
        for (name, code) in [("drawer", include_str!("../elements/drawer.rs")), ("alert_dialog", include_str!("../elements/alert_dialog.rs"))] {
            assert!(code.contains(r#""data-dialog": dialog.key()"#), "{name}.rs: the dialog has no key");
        }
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
