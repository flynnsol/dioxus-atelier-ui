use std::rc::Rc;

use dioxus::prelude::*;

use super::popover::{js_str, stop_listening, Listening};

/// Which side of its trigger a [`Tooltip`] shows on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipPlacement {
    #[default]
    Top,
    Bottom,
}

/// Whether the tip shows: while hovered or focused, until Escape dismisses it.
pub(crate) fn is_open(hovered: bool, focused: bool, dismissed: bool) -> bool {
    (hovered || focused) && !dismissed
}

/// Escape dismisses the tip without moving the pointer or the focus.
pub(crate) fn dismisses(key: &str) -> bool {
    key == "Escape"
}

/// The script that adds the tip's id to the trigger's `aria-describedby`, keeping any ids it already has.
pub(crate) fn describe_script(wrapper: &str, tip: &str) -> String {
    let q = |s: &str| s.replace('\\', "\\\\").replace('\'', "\\'");
    format!(
        "(() => {{ const t = document.getElementById('{w}')?.querySelector('a[href], button, input, select, textarea, [tabindex]'); \
         if (!t) return; const ids = (t.getAttribute('aria-describedby') || '').split(' ').filter(Boolean); \
         if (!ids.includes('{tip}')) {{ ids.push('{tip}'); t.setAttribute('aria-describedby', ids.join(' ')); }} }})()",
        w = q(wrapper),
        tip = q(tip),
    )
}

/// Listen on the document for Escape while the element `id` has `data-state="open"`, wherever focus is, and
/// send `true` then. The listener goes on that key, or as soon as Rust sends the eval any message (see
/// [`stop_listening`]). While it is live, `data-listening` on the element counts it, as for
/// [`outside_press_script`](super::popover::outside_press_script).
pub(crate) fn escape_script(id: &str) -> String {
    format!(
        "(() => {{ const w = document.getElementById('{id}'); let live = true; \
         const stop = () => {{ if (!live) return; live = false; document.removeEventListener('keydown', esc, true); \
         if (w) {{ const n = (+w.dataset.listening || 1) - 1; if (n > 0) w.dataset.listening = n; else delete w.dataset.listening; }} }}; \
         const esc = (e) => {{ if (e.key !== 'Escape' || w?.dataset.state !== 'open') return; stop(); dioxus.send(true); }}; \
         document.addEventListener('keydown', esc, true); if (w) w.dataset.listening = (+w.dataset.listening || 0) + 1; \
         dioxus.recv().then(stop); }})()",
        id = js_str(id),
    )
}

/// While `open`, let Escape anywhere on the page set `dismissed` (WCAG 1.4.13: hover content can be dismissed
/// without moving the pointer or the focus). The document listener goes when it closes or unmounts. Shared
/// with InlineCitation.
pub(crate) fn use_escape_dismiss(id: &str, open: bool, mut dismissed: Signal<bool>) {
    let listening = use_hook(|| Rc::new(Listening::default()));
    let (slot, id) = (listening.clone(), id.to_string());
    use_effect(use_reactive!(|open| {
        stop_listening(&slot);
        if !open {
            return;
        }
        let mut e = document::eval(&escape_script(&id));
        let task = spawn(async move {
            if e.recv::<bool>().await.is_ok() {
                dismissed.set(true);
            }
        });
        slot.set(Some((task, e)));
    }));
    use_drop(move || stop_listening(&listening));
}

/// A short hint that shows when its trigger is hovered or focused, such as
/// `Tooltip { content: "Copy link", Button { "Copy" } }`.
///
/// It waits `delay_ms` (300 by default) before showing, hides at once when the pointer or focus leaves,
/// and Escape dismisses it wherever focus is (a document listener, live only while it is open). The tip
/// is a `role="tooltip"`; once mounted, its id is added to the `aria-describedby` of the first focusable
/// element inside, so a screen reader reads it with the trigger (you can set `aria-describedby` to
/// `"{id}-tip"` yourself too). The pointer can move onto the tip without it closing. Colours come from tokens, so it follows the light and dark themes; for reduced
/// motion it appears without the fade and slide.
#[component]
pub fn Tooltip(
    #[props(into)] content: String,
    #[props(default)] placement: TooltipPlacement,
    #[props(default = 300)] delay_ms: u32,
    #[props(default)] id: String,
    children: Element,
) -> Element {
    let base = if id.is_empty() { format!("tooltip-{}", dioxus::core::current_scope_id().0) } else { id };
    let tip_id = format!("{base}-tip");
    let mut hovered = use_signal(|| false);
    let mut focused = use_signal(|| false);
    let mut dismissed = use_signal(|| false);
    let open = is_open(hovered(), focused(), dismissed());
    use_escape_dismiss(&base, open, dismissed);
    let class = match placement {
        TooltipPlacement::Top => "tooltip tooltip--top",
        TooltipPlacement::Bottom => "tooltip tooltip--bottom",
    };
    let script = describe_script(&base, &tip_id);
    rsx! {
        span {
            class,
            id: "{base}",
            "data-state": if open { "open" } else { "closed" },
            style: "--tooltip-delay: {delay_ms}ms;",
            onmounted: move |_| {
                document::eval(&script);
            },
            onmouseenter: move |_| {
                dismissed.set(false);
                hovered.set(true);
            },
            onmouseleave: move |_| hovered.set(false),
            onfocusin: move |_| {
                dismissed.set(false);
                focused.set(true);
            },
            onfocusout: move |_| focused.set(false),
            onkeydown: move |evt: KeyboardEvent| {
                if open && dismisses(&evt.key().to_string()) {
                    dismissed.set(true);
                }
            },
            {children}
            span { class: "tooltip-bubble", role: "tooltip", id: "{tip_id}", "{content}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    /// The declarations of the first rule that starts with `selector {` on its own line.
    fn rule(selector: &str) -> &'static str {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("no {selector} rule"));
        &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()]
    }

    #[test]
    fn it_renders_closed_with_a_named_tip_after_its_trigger() {
        fn app() -> Element {
            rsx! { Tooltip { content: "Copy link", id: "copy", button { "Copy" } } }
        }
        let html = render(app);
        assert!(
            html.starts_with(r#"<span class="tooltip tooltip--top" id="copy" data-state="closed" style="--tooltip-delay: 300ms;">"#),
            "{html}"
        );
        assert!(html.contains(r#"<button>Copy</button><span class="tooltip-bubble" role="tooltip" id="copy-tip">Copy link</span></span>"#), "{html}");
    }

    #[test]
    fn it_takes_a_placement_a_delay_and_makes_its_own_id() {
        fn app() -> Element {
            rsx! { Tooltip { content: "Below", placement: TooltipPlacement::Bottom, delay_ms: 600, a { href: "/", "Home" } } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="tooltip tooltip--bottom" id="tooltip-"#) && html.contains("--tooltip-delay: 600ms;"), "{html}");
        assert!(html.contains(r#"role="tooltip" id="tooltip-"#) && html.contains(r#"-tip">Below</span>"#), "{html}");
    }

    #[test]
    fn hover_or_focus_opens_it_and_escape_dismisses_it() {
        assert!(!is_open(false, false, false));
        assert!(is_open(true, false, false) && is_open(false, true, false) && is_open(true, true, false));
        assert!(!is_open(true, true, true), "Escape wins until the next hover or focus");
        assert!(dismisses("Escape"));
        for key in ["Enter", " ", "Tab", "Esc"] {
            assert!(!dismisses(key), "{key}");
        }
    }

    #[test]
    fn it_adds_the_tip_to_the_triggers_aria_describedby_without_losing_others() {
        let s = describe_script("copy", "copy-tip");
        assert!(s.contains("getElementById('copy')") && s.contains("ids.push('copy-tip')"), "{s}");
        assert!(s.contains("t.setAttribute('aria-describedby', ids.join(' '))") && s.contains("!ids.includes('copy-tip')"), "{s}");
        assert!(describe_script("a'b", "x").contains(r"a\'b"), "quotes are escaped");
    }

    #[test]
    fn while_open_escape_anywhere_on_the_page_dismisses_it_and_the_listener_is_counted() {
        let s = escape_script("copy");
        assert!(s.contains("getElementById('copy')"), "{s}");
        assert!(s.contains("document.addEventListener('keydown', esc, true)") && s.contains("document.removeEventListener('keydown', esc, true)"), "{s}");
        assert!(s.contains("e.key !== 'Escape'") && s.contains("w?.dataset.state !== 'open'") && s.contains("dioxus.send(true)"), "{s}");
        assert!(s.contains("w.dataset.listening = (+w.dataset.listening || 0) + 1") && s.contains("delete w.dataset.listening"), "{s}");
        assert!(s.contains("dioxus.recv().then(stop)"), "Rust can remove it on close or unmount: {s}");
        assert!(escape_script("a'b").contains(r"a\'b"), "quotes are escaped");
    }

    #[test]
    fn it_is_drawn_from_tokens_and_waits_before_showing() {
        let bubble = rule(".tooltip-bubble");
        assert!(bubble.contains("background: var(--color-text)") && bubble.contains("color: var(--color-bg)"), "{bubble}");
        assert!(bubble.contains("visibility: hidden") && !bubble.contains('#'), "{bubble}");
        let open = rule(r#".tooltip[data-state="open"] .tooltip-bubble"#);
        assert!(open.contains("visibility: visible") && open.contains("transition-delay: var(--tooltip-delay)"), "{open}");
    }

    #[test]
    fn it_skips_the_fade_and_slide_for_reduced_motion() {
        assert!(rule(".tooltip-bubble").contains("transition: opacity var(--dur-fast)"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .any(|b| b.contains(".tooltip-bubble { transition: visibility 0s linear; transform: none; }"));
        assert!(reduced, "a reduced-motion rule for the tooltip");
    }
}
