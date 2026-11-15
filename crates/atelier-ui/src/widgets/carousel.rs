//! Carousel with an emphasised centre card. Rust holds the active index and sets `--active`; CSS
//! slides the track. Follows the WAI-ARIA carousel pattern, without auto-advance.

use dioxus::prelude::*;

/// A movement requested by a key or a swipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CarouselKey {
    Next,
    Previous,
    First,
    Last,
}

pub(crate) fn carousel_key(name: &str) -> Option<CarouselKey> {
    match name {
        "ArrowRight" => Some(CarouselKey::Next),
        "ArrowLeft" => Some(CarouselKey::Previous),
        "Home" => Some(CarouselKey::First),
        "End" => Some(CarouselKey::Last),
        _ => None,
    }
}

/// The slide to show after `key`; stops at the ends (`last` is the final index).
pub(crate) fn step_index(current: usize, last: usize, key: CarouselKey) -> usize {
    match key {
        CarouselKey::Next => (current + 1).min(last),
        CarouselKey::Previous => current.saturating_sub(1),
        CarouselKey::First => 0,
        CarouselKey::Last => last,
    }
}

/// A drag from `start_x` to `end_x`: dragging left shows the next slide. Drags shorter than
/// `threshold` pixels (and taps) do nothing.
pub(crate) fn swipe(start_x: f64, end_x: f64, threshold: f64) -> Option<CarouselKey> {
    let dx = end_x - start_x;
    if dx <= -threshold {
        Some(CarouselKey::Next)
    } else if dx >= threshold {
        Some(CarouselKey::Previous)
    } else {
        None
    }
}

/// Routes the rest of this pointer's events to the pressed element, wherever the pointer goes. Without
/// it, a swipe that ends over empty space beside the track (as on the first slide) is never seen.
#[cfg(all(target_arch = "wasm32", feature = "web"))]
fn capture_pointer(e: &PointerEvent) {
    use dioxus::web::WebEventExt;
    use wasm_bindgen::JsCast;
    if let Some(ev) = e.try_as_web_event() {
        if let Some(el) = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
            let _ = el.set_pointer_capture(ev.pointer_id());
        }
    }
}

/// Off the web renderer (desktop), where [`capture_pointer`] has no web-sys: the script that captures `pointer` on the
/// track whose `data-carousel` is `key` (see [`next_track_key`]). It is sent from the press, so a pointer released
/// before it arrives is simply not captured.
#[cfg_attr(all(target_arch = "wasm32", feature = "web"), allow(dead_code))]
pub(crate) fn capture_script(key: &str, pointer: i32) -> String {
    let key: String = key.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    format!(r#"try {{ document.querySelector('[data-carousel="{key}"]')?.setPointerCapture({pointer}); }} catch (_) {{}}"#)
}

/// Off the web renderer: a track key no other carousel has had in this process, rendered as `data-carousel` (only
/// there; the web renderer captures through the event itself) so [`capture_script`] finds the track.
#[cfg_attr(all(target_arch = "wasm32", feature = "web"), allow(dead_code))]
fn next_track_key() -> String {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    format!("atelier-carousel-{}", NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}

/// Slides in a row. `label` names the carousel for assistive technology; `items` are the slides'
/// contents. The active slide is at full size and colour; the others are dimmed, hidden from
/// assistive technology and `inert`, so their contents cannot take focus. Previous and Next stay
/// focusable at the ends (they are `aria-disabled`), and arrow keys, Home and End work while a
/// control has focus. Dragging the track sideways also moves between slides.
#[component]
pub fn Carousel(label: String, items: Vec<Element>, #[props(default)] initial: usize) -> Element {
    let count = items.len();
    let last = count.saturating_sub(1);
    let mut active = use_signal(|| initial.min(last));
    let mut drag_start = use_signal(|| None::<f64>);
    // Set when a drag was long enough to be a swipe, so the click that follows it is cancelled.
    let mut swiped = use_signal(|| false);
    let current = active();
    #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
    let track_key = Some(use_hook(next_track_key));
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    let track_key: Option<String> = None;

    rsx! {
        div {
            class: "carousel",
            role: "group",
            aria_roledescription: "carousel",
            aria_label: "{label}",
            style: "--active: {current}",
            div {
                class: "carousel-track",
                "data-carousel": track_key.clone(),
                onpointerdown: move |e: PointerEvent| {
                    swiped.set(false);
                    drag_start.set(Some(e.client_coordinates().x));
                    #[cfg(all(target_arch = "wasm32", feature = "web"))]
                    capture_pointer(&e);
                    if let Some(key) = &track_key {
                        document::eval(&capture_script(key, e.pointer_id()));
                    }
                },
                onpointerup: move |e: PointerEvent| {
                    if let Some(start) = drag_start.take() {
                        if let Some(key) = swipe(start, e.client_coordinates().x, 40.0) {
                            swiped.set(true);
                            active.set(step_index(active(), last, key));
                        }
                    }
                },
                onpointercancel: move |_| drag_start.set(None),
                // With the pointer captured, releasing after a swipe clicks the element it started on.
                // Swiping from a link must not follow it.
                onclick: move |e| {
                    if swiped() {
                        e.prevent_default();
                        e.stop_propagation();
                        swiped.set(false);
                    }
                },
                // A drag that starts on a link would begin a native link drag, which cancels the swipe.
                ondragstart: move |e| e.prevent_default(),
                for (i, item) in items.into_iter().enumerate() {
                    div {
                        key: "{i}",
                        class: if current == i { "carousel-card active" } else { "carousel-card" },
                        role: "group",
                        aria_roledescription: "slide",
                        aria_label: "{i + 1} of {count}",
                        aria_hidden: "{current != i}",
                        // Present or absent: the browser reads inert="false" as inert.
                        inert: if current != i { Some("true") } else { None },
                        {item}
                    }
                }
            }
            div {
                class: "carousel-controls",
                onkeydown: move |e: KeyboardEvent| {
                    if let Some(key) = carousel_key(&e.key().to_string()) {
                        e.prevent_default();
                        active.set(step_index(active(), last, key));
                    }
                },
                button {
                    class: "btn",
                    r#type: "button",
                    aria_label: "Previous slide",
                    aria_disabled: if current == 0 { Some("true") } else { None },
                    onclick: move |_| active.set(step_index(active(), last, CarouselKey::Previous)),
                    span { aria_hidden: "true", "←" }
                }
                button {
                    class: "btn",
                    r#type: "button",
                    aria_label: "Next slide",
                    aria_disabled: if current == last { Some("true") } else { None },
                    onclick: move |_| active.set(step_index(active(), last, CarouselKey::Next)),
                    span { aria_hidden: "true", "→" }
                }
            }
            p { class: "sr-only", aria_live: "polite", "Slide {current + 1} of {count}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::render;

    fn three() -> Element {
        rsx! {
            Carousel {
                label: "Stories",
                items: vec![rsx! { "One" }, rsx! { "Two" }, rsx! { "Three" }],
            }
        }
    }

    #[test]
    fn keys_step_clamped_with_no_wrap() {
        assert_eq!(step_index(0, 2, CarouselKey::Next), 1);
        assert_eq!(step_index(2, 2, CarouselKey::Next), 2, "stops at the end");
        assert_eq!(step_index(0, 2, CarouselKey::Previous), 0, "stops at the start");
        assert_eq!(step_index(1, 2, CarouselKey::First), 0);
        assert_eq!(step_index(1, 2, CarouselKey::Last), 2);
        assert_eq!(step_index(0, 0, CarouselKey::Next), 0, "a single slide");
    }

    #[test]
    fn key_names_map_to_movements() {
        assert_eq!(carousel_key("ArrowRight"), Some(CarouselKey::Next));
        assert_eq!(carousel_key("ArrowLeft"), Some(CarouselKey::Previous));
        assert_eq!(carousel_key("Home"), Some(CarouselKey::First));
        assert_eq!(carousel_key("End"), Some(CarouselKey::Last));
        assert_eq!(carousel_key("Enter"), None);
    }

    #[test]
    fn a_swipe_needs_to_travel_far_enough_and_goes_the_natural_way() {
        assert_eq!(swipe(200.0, 120.0, 40.0), Some(CarouselKey::Next), "drag left shows the next slide");
        assert_eq!(swipe(120.0, 200.0, 40.0), Some(CarouselKey::Previous));
        assert_eq!(swipe(100.0, 120.0, 40.0), None, "a small drag or a tap does nothing");
        assert_eq!(swipe(100.0, 100.0, 40.0), None);
    }

    #[test]
    fn is_a_labelled_carousel_of_numbered_slides() {
        let html = render(three);
        assert!(html.contains(r#"aria-roledescription="carousel""#) && html.contains(r#"aria-label="Stories""#), "{html}");
        assert_eq!(html.matches(r#"aria-roledescription="slide""#).count(), 3);
        for n in 1..=3 {
            assert!(html.contains(&format!(r#"aria-label="{n} of 3""#)), "slide {n}: {html}");
        }
    }

    #[test]
    fn only_the_active_slide_is_exposed_and_focusable() {
        let html = render(three);
        assert_eq!(html.matches(r#"aria-hidden="false""#).count(), 1, "{html}");
        // Hidden and inert go together, on the two inactive slides (the button arrows are also
        // aria-hidden, but decorative).
        assert_eq!(html.matches(r#"aria-hidden="true" inert="true""#).count(), 2, "inactive slides cannot take focus: {html}");
        // `inert` counts by being present, even as inert="false". It must be absent on the active
        // slide, whatever the renderer does with a boolean false (the browser sets inert="false").
        assert_eq!(html.matches("inert").count(), 2, "{html}");
        assert_eq!(html.matches("carousel-card active").count(), 1);
    }

    #[test]
    fn controls_are_labelled_and_disable_at_the_ends() {
        let html = render(three);
        assert!(html.contains(r#"aria-label="Previous slide""#) && html.contains(r#"aria-label="Next slide""#), "{html}");
        // The whole opening tag of the button that carries `label`.
        let tag = |label: &str| -> String {
            let at = html.find(&format!(r#"aria-label="{label}""#)).unwrap();
            let start = html[..at].rfind("<button").unwrap();
            html[start..at + html[at..].find('>').unwrap()].to_string()
        };
        assert!(tag("Previous slide").contains(r#"aria-disabled="true""#), "Previous is disabled on the first slide: {html}");
        assert!(!tag("Next slide").contains("disabled"), "Next is enabled: {}", tag("Next slide"));
        assert!(!tag("Previous slide").contains(" disabled"), "kept focusable: aria-disabled, not the disabled attribute");
    }

    #[test]
    fn the_change_is_announced_politely() {
        let html = render(three);
        assert!(html.contains(r#"aria-live="polite""#) && html.contains("Slide 1 of 3"), "{html}");
    }

    #[test]
    fn can_start_on_another_slide() {
        fn app() -> Element {
            rsx! { Carousel { label: "S", initial: 2, items: vec![rsx! { "a" }, rsx! { "b" }, rsx! { "c" }] } }
        }
        let html = render(app);
        assert!(html.contains("--active: 2") && html.contains("Slide 3 of 3"), "{html}");
    }

    #[test]
    fn off_the_web_renderer_the_webview_captures_the_pointer_on_a_track_found_by_its_own_key() {
        fn two() -> Element {
            rsx! { Carousel { label: "A", items: vec![rsx! { "a" }] } Carousel { label: "B", items: vec![rsx! { "b" }] } }
        }
        let html = render(two);
        let keys: Vec<&str> = html.split(r#"data-carousel=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        assert_eq!(keys.len(), 2, "{html}");
        assert_ne!(keys[0], keys[1], "each track has its own key");
        assert!(html.contains(&format!(r#"class="carousel-track" data-carousel="{}""#, keys[0])), "{html}");
        let script = capture_script(keys[0], 7);
        assert!(script.contains(&format!(r#"[data-carousel="{}"]')?.setPointerCapture(7)"#, keys[0])), "{script}");
        assert!(script.starts_with("try {"), "a pointer that is gone must not throw: {script}");
        assert!(capture_script(r#"x"]'); alert(1); //"#, 1).contains(r#"[data-carousel="xalert1"]"#), "anything that could end the selector is dropped");
    }

    #[test]
    fn swiping_does_not_fight_vertical_scroll_and_motion_is_cut_for_reduced_motion() {
        let css = crate::styles::COMPONENTS_SRC;
        let rule = css.split(".carousel {").nth(1).unwrap().split('}').next().unwrap();
        assert!(rule.contains("touch-action: pan-y"), "{rule}");
        let rm = css.split("prefers-reduced-motion").skip(1).find(|b| b.contains(".carousel-track")).expect("covered by reduced motion");
        assert!(rm.split(".carousel-track").nth(1).unwrap().split('}').next().unwrap().contains("transition: none"));
    }
}
