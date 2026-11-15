use dioxus::prelude::*;

/// An element's box in viewport coordinates.
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

/// The values written to CSS: `--mx` and `--my` in percent, `--px` and `--py` from -1 to 1.
#[derive(Clone, Debug, PartialEq)]
pub struct Vars {
    pub mx: String,
    pub my: String,
    pub px: String,
    pub py: String,
}

/// Pointer position over `rect`, clamped to the box. `None` for an empty box.
pub fn pointer_vars(client_x: f64, client_y: f64, rect: Rect) -> Option<Vars> {
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return None;
    }
    let x = ((client_x - rect.left) / rect.width).clamp(0.0, 1.0);
    let y = ((client_y - rect.top) / rect.height).clamp(0.0, 1.0);
    Some(Vars {
        mx: format!("{:.1}%", x * 100.0),
        my: format!("{:.1}%", y * 100.0),
        px: format!("{:.3}", x * 2.0 - 1.0),
        py: format!("{:.3}", y * 2.0 - 1.0),
    })
}

/// Off the web renderer: a key no other PointerVars has had in this process, rendered as `data-pointer-vars` (only
/// there) so the scripts below find the element. Scope ids are reused once a scope drops, so they are not used.
#[cfg_attr(all(target_arch = "wasm32", feature = "web"), allow(dead_code))]
fn next_key() -> String {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    format!("atelier-pointer-{}", NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}

/// The element with the key `key`, as a JS expression; anything that could end the selector is dropped.
#[cfg_attr(all(target_arch = "wasm32", feature = "web"), allow(dead_code))]
fn find(key: &str) -> String {
    let key: String = key.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    format!(r#"document.querySelector('[data-pointer-vars="{key}"]')"#)
}

/// Off the web renderer (desktop): the script, sent from `onmounted`, that puts a `pointermove` listener on the
/// element `key` writing the same variables as [`pointer_vars`] (clamped, the same digits). The listener is kept on
/// the element, so a second send replaces it and [`unlisten_script`] can remove it.
#[cfg_attr(all(target_arch = "wasm32", feature = "web"), allow(dead_code))]
fn listen_script(key: &str) -> String {
    format!(
        "(() => {{ const el = {}; if (!el) return; if (el.__atelierPointer) el.removeEventListener('pointermove', el.__atelierPointer); \
         el.__atelierPointer = (e) => {{ const r = el.getBoundingClientRect(); if (r.width <= 0 || r.height <= 0) return; \
         const c = (v) => Math.min(1, Math.max(0, v)), x = c((e.clientX - r.left) / r.width), y = c((e.clientY - r.top) / r.height); \
         el.style.setProperty('--mx', (x * 100).toFixed(1) + '%'); el.style.setProperty('--my', (y * 100).toFixed(1) + '%'); \
         el.style.setProperty('--px', (x * 2 - 1).toFixed(3)); el.style.setProperty('--py', (y * 2 - 1).toFixed(3)); }}; \
         el.addEventListener('pointermove', el.__atelierPointer); }})()",
        find(key)
    )
}

/// Off the web renderer: on drop, the script that removes the listener, if the element is still there.
#[cfg_attr(all(target_arch = "wasm32", feature = "web"), allow(dead_code))]
fn unlisten_script(key: &str) -> String {
    format!(
        "(() => {{ const el = {}; if (el && el.__atelierPointer) {{ el.removeEventListener('pointermove', el.__atelierPointer); delete el.__atelierPointer; }} }})()",
        find(key)
    )
}

/// Writes the pointer position over this element to CSS variables, so CSS can follow the cursor
/// with no re-renders: `--mx` and `--my` in percent, `--px` and `--py` from -1 to 1 (centre is 0).
///
/// `.spotlight` (the glow does not move) can be this element. For `.tilt` and `.magnet`, make this
/// element a stationary `.pointer-zone` and put the moving element inside it: the variables are
/// inherited, and the zone's box does not shift while the effect plays.
///
/// The handler runs in the browser build (the `web` feature). Off the web renderer (desktop) the element carries a
/// `data-pointer-vars` key, and once it is mounted a `pointermove` listener in the webview writes the same variables;
/// it is removed when the component drops. A server never mounts it, so it renders the plain element.
#[component]
pub fn PointerVars(#[props(default)] class: String, #[props(default)] id: String, children: Element) -> Element {
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    let mut element = use_signal(|| None::<web_sys::Element>);
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    let key: Option<String> = None;
    #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
    let key = Some(use_hook(next_key));
    #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
    let mounted = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(false)));
    #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
    {
        let (key, mounted) = (key.clone(), mounted.clone());
        use_drop(move || {
            if let Some(key) = key.filter(|_| mounted.get()) {
                document::eval(&unlisten_script(&key));
            }
        });
    }
    rsx! {
        div {
            class: "{class}",
            id: if id.is_empty() { None } else { Some(id.clone()) },
            "data-pointer-vars": key.clone(),
            onmounted: move |_evt| {
                #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
                if let Some(key) = &key {
                    mounted.set(true);
                    document::eval(&listen_script(key));
                }
                #[cfg(all(target_arch = "wasm32", feature = "web"))]
                {
                    use dioxus::web::WebEventExt;
                    element.set(Some(_evt.as_web_event()));
                }
            },
            onmousemove: move |_evt| {
                #[cfg(all(target_arch = "wasm32", feature = "web"))]
                if let Some(el) = element.read().as_ref() {
                    write_vars(el, &_evt);
                }
            },
            {children}
        }
    }
}

/// Uses the element captured on mount: the browser's `currentTarget` is already null by the time
/// Dioxus delivers the event, so it cannot be used.
#[cfg(all(target_arch = "wasm32", feature = "web"))]
fn write_vars(el: &web_sys::Element, evt: &MouseEvent) {
    use dioxus::web::WebEventExt;
    use wasm_bindgen::JsCast;
    let Some(web) = evt.try_as_web_event() else { return };
    let Some(html) = el.dyn_ref::<web_sys::HtmlElement>() else { return };
    let r = el.get_bounding_client_rect();
    let rect = Rect { left: r.left(), top: r.top(), width: r.width(), height: r.height() };
    let Some(v) = pointer_vars(web.client_x() as f64, web.client_y() as f64, rect) else { return };
    let style = html.style();
    let _ = style.set_property("--mx", &v.mx);
    let _ = style.set_property("--my", &v.my);
    let _ = style.set_property("--px", &v.px);
    let _ = style.set_property("--py", &v.py);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::render;

    const RECT: Rect = Rect { left: 100.0, top: 50.0, width: 200.0, height: 100.0 };

    #[test]
    fn centre_of_the_element_is_zero_and_fifty_percent() {
        let v = pointer_vars(200.0, 100.0, RECT).unwrap();
        assert_eq!((v.mx.as_str(), v.my.as_str()), ("50.0%", "50.0%"));
        assert_eq!((v.px.as_str(), v.py.as_str()), ("0.000", "0.000"));
    }

    #[test]
    fn corners_map_to_the_extremes() {
        let tl = pointer_vars(100.0, 50.0, RECT).unwrap();
        assert_eq!((tl.mx.as_str(), tl.px.as_str(), tl.py.as_str()), ("0.0%", "-1.000", "-1.000"));
        let br = pointer_vars(300.0, 150.0, RECT).unwrap();
        assert_eq!((br.my.as_str(), br.px.as_str(), br.py.as_str()), ("100.0%", "1.000", "1.000"));
    }

    #[test]
    fn pointer_outside_is_clamped() {
        let v = pointer_vars(-500.0, 9000.0, RECT).unwrap();
        assert_eq!((v.px.as_str(), v.py.as_str()), ("-1.000", "1.000"));
    }

    #[test]
    fn empty_boxes_are_ignored() {
        let flat = Rect { width: 0.0, ..RECT };
        assert!(pointer_vars(1.0, 1.0, flat).is_none());
    }

    #[test]
    fn renders_class_and_children_and_omits_an_empty_id() {
        fn app() -> dioxus::prelude::Element {
            use dioxus::prelude::*;
            rsx! { PointerVars { class: "spotlight card", p { "inside" } } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="spotlight card""#) && html.contains("<p>inside</p>"), "{html}");
        assert!(!html.contains("id="), "{html}");
    }

    #[test]
    fn off_the_web_renderer_a_listener_in_the_webview_writes_the_same_variables_and_goes_on_drop() {
        fn app() -> dioxus::prelude::Element {
            use dioxus::prelude::*;
            rsx! { PointerVars { class: "a" } PointerVars { class: "b" } }
        }
        let html = render(app);
        let keys: Vec<&str> = html.split(r#"data-pointer-vars=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        assert!(keys.len() == 2 && keys[0] != keys[1], "each element has its own key: {html}");
        let listen = listen_script(keys[0]);
        assert!(listen.contains(&format!(r#"[data-pointer-vars="{}"]"#, keys[0])), "{listen}");
        for part in ["addEventListener('pointermove'", "'--mx', (x * 100).toFixed(1) + '%'", "'--my', (y * 100).toFixed(1) + '%'", "'--px', (x * 2 - 1).toFixed(3)", "'--py', (y * 2 - 1).toFixed(3)", "Math.min(1, Math.max(0, v))", "r.width <= 0 || r.height <= 0"] {
            assert!(listen.contains(part), "{part} missing from {listen}");
        }
        assert!(listen.find("removeEventListener").unwrap() < listen.find("addEventListener").unwrap(), "a second send replaces the listener");
        let unlisten = unlisten_script(keys[0]);
        assert!(unlisten.contains("removeEventListener('pointermove', el.__atelierPointer)") && unlisten.contains("delete el.__atelierPointer"), "{unlisten}");
        assert!(find(r#"x"]'); alert(1); //"#).contains(r#"[data-pointer-vars="xalert1"]"#), "anything that could end the selector is dropped");
    }

    #[test]
    fn tilt_and_magnet_only_move_when_motion_is_allowed() {
        let css = crate::styles::COMPONENTS_SRC;
        let at = css.find(".pointer-zone:hover > .tilt").expect("tilt rule");
        let guard = css[..at].rfind("@media").unwrap();
        assert!(css[guard..at].contains("prefers-reduced-motion: no-preference"));
        assert!(css[guard..at].contains("hover: hover"));
    }
}
