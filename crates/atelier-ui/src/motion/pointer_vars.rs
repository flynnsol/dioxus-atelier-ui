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

/// Writes the pointer position over this element to CSS variables, so CSS can follow the cursor
/// with no re-renders: `--mx` and `--my` in percent, `--px` and `--py` from -1 to 1 (centre is 0).
///
/// `.spotlight` (the glow does not move) can be this element. For `.tilt` and `.magnet`, make this
/// element a stationary `.pointer-zone` and put the moving element inside it: the variables are
/// inherited, and the zone's box does not shift while the effect plays.
///
/// The handler runs in the browser build only (the `web` feature); the server build renders the
/// plain element.
#[component]
pub fn PointerVars(#[props(default)] class: String, #[props(default)] id: String, children: Element) -> Element {
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    let mut element = use_signal(|| None::<web_sys::Element>);
    rsx! {
        div {
            class: "{class}",
            id: if id.is_empty() { None } else { Some(id.clone()) },
            onmounted: move |_evt| {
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
    fn tilt_and_magnet_only_move_when_motion_is_allowed() {
        let css = crate::styles::COMPONENTS_SRC;
        let at = css.find(".pointer-zone:hover > .tilt").expect("tilt rule");
        let guard = css[..at].rfind("@media").unwrap();
        assert!(css[guard..at].contains("prefers-reduced-motion: no-preference"));
        assert!(css[guard..at].contains("hover: hover"));
    }
}
