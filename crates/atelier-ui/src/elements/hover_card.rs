//! HoverCard: a rich preview that opens on hover (after an intent delay) or focus of its trigger. It follows
//! WCAG 1.4.13: the pointer can move onto the card (hoverable), Escape dismisses it wherever focus is
//! (dismissible), and it stays while the trigger or the card is hovered or focused (persistent). Its content
//! follows the trigger in the tab order, so a link in the card is reachable by keyboard too.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;

use super::citation::safe_href;
use super::popover::{js_str, keep_clear_script, popover_flip, stop_listening, Listening, PopoverPlacement, PopoverRect};

/// Which side of its trigger a [`HoverCard`] opens on, from 48rem. On a phone it is a sheet at the screen's edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HoverCardPlacement {
    Top,
    #[default]
    Bottom,
}

/// Where the card is: what the pointer and focus are doing, whether Escape dismissed it, and whether it shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CardState {
    pub hovered: bool,
    pub focused: bool,
    pub dismissed: bool,
    pub shown: bool,
}

/// Something that happened to the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CardEvent {
    /// A mouse pointer came onto the trigger or the card.
    Enter,
    Leave,
    /// Focus came into the trigger or the card.
    Focus,
    Blur,
    Escape,
    /// The open delay ran out.
    Show,
    /// The close delay ran out.
    Hide,
}

/// Whether the card should show: hovered or focused, and not dismissed.
pub(crate) fn wants(s: CardState) -> bool {
    (s.hovered || s.focused) && !s.dismissed
}

/// The card after `e`. Hover or focus clears a dismissal; Escape hides it at once; the delays only act if they
/// still agree with the pointer and focus when they run out.
pub(crate) fn card_step(s: CardState, e: CardEvent) -> CardState {
    use CardEvent::*;
    match e {
        Enter => CardState { hovered: true, dismissed: false, ..s },
        Leave => CardState { hovered: false, ..s },
        Focus => CardState { focused: true, dismissed: false, ..s },
        Blur => CardState { focused: false, ..s },
        Escape => CardState { dismissed: true, shown: false, ..s },
        Show => CardState { shown: s.shown || wants(s), ..s },
        Hide => CardState { shown: s.shown && wants(s), ..s },
    }
}

/// The timer to start after a change: after how many milliseconds to send which event, or `None` to cancel any
/// pending one. Focus opens at once (a keyboard user asked for it), the pointer after `open_ms`; it closes
/// `close_ms` after the pointer and focus leave, so the pointer can cross to the card.
pub(crate) fn card_timer(s: CardState, open_ms: u32, close_ms: u32) -> Option<(u32, CardEvent)> {
    match (wants(s), s.shown) {
        (true, false) => Some((if s.focused { 0 } else { open_ms }, CardEvent::Show)),
        (false, true) => Some((close_ms, CardEvent::Hide)),
        _ => None,
    }
}

/// Whether a pointer coming onto the trigger opens the card: a mouse or a pen, and only where the card opens beside
/// its trigger (`wide`, from 48rem). Narrower, the card is a fixed sheet the pointer could not cross to (WCAG
/// 1.4.13), so only focus or a tap opens it there.
pub(crate) fn hover_opens(pointer_type: &str, wide: bool) -> bool {
    hovers(pointer_type) && wide
}

/// Whether a pointer hovers at all (a mouse or a pen); touch has no hover.
pub(crate) fn hovers(pointer_type: &str) -> bool {
    matches!(pointer_type, "mouse" | "pen")
}

/// How far to move a card `width` wide along the inline axis so it stays `gutter` clear of the end of a viewport
/// `room` wide, its trigger starting `start` from the viewport's start edge (the left, or the right when right to
/// left). Never past the start edge's gutter; 0 when it fits.
pub(crate) fn card_shift(start: f64, width: f64, room: f64, gutter: f64) -> f64 {
    let over = start + width - (room - gutter);
    if over <= 0.0 {
        0.0
    } else {
        -over.min((start - gutter).max(0.0))
    }
}

/// Listen on the document, in the capture phase, for Escape while the element `id` is open. Escape is then the
/// card's alone: it is cancelled and stopped, so it does not also close a dialog around the card. Focus in the card
/// `card` goes back to `trigger` before `true` is sent, so the focus events of that move reach Rust before the
/// dismissal does. Counted in `data-listening` like Tooltip's listener; it goes when Rust sends it any message.
pub(crate) fn card_escape_script(id: &str, card: &str, trigger: &str) -> String {
    format!(
        "(() => {{ const w = document.getElementById('{id}'); let live = true; \
         const stop = () => {{ if (!live) return; live = false; document.removeEventListener('keydown', esc, true); \
         if (w) {{ const n = (+w.dataset.listening || 1) - 1; if (n > 0) w.dataset.listening = n; else delete w.dataset.listening; }} }}; \
         const esc = (e) => {{ if (e.key !== 'Escape' || w?.dataset.state !== 'open') return; e.preventDefault(); e.stopPropagation(); \
         if (document.getElementById('{card}')?.contains(document.activeElement)) document.getElementById('{trigger}')?.focus(); \
         stop(); dioxus.send(true); }}; \
         document.addEventListener('keydown', esc, true); if (w) w.dataset.listening = (+w.dataset.listening || 0) + 1; \
         dioxus.recv().then(stop); }})()",
        id = js_str(id),
        card = js_str(card),
        trigger = js_str(trigger),
    )
}

/// Measure the trigger and the open card for the wide layout, or send an empty list when the card is a phone sheet:
/// the trigger's top and height, its start edge's distance from the viewport's start, the card's size, the
/// viewport's width (without the scrollbar) and height, and whether it is right to left.
pub(crate) fn measure_script(trigger: &str, card: &str) -> String {
    format!(
        "(() => {{ const t = document.getElementById('{trigger}'), c = document.getElementById('{card}'); \
         if (!t || !c || getComputedStyle(c).position === 'fixed') {{ dioxus.send([]); return; }} \
         const r = t.getBoundingClientRect(), q = c.getBoundingClientRect(), vw = document.documentElement.clientWidth, rtl = getComputedStyle(c).direction === 'rtl'; \
         dioxus.send([r.top, r.height, rtl ? vw - r.right : r.left, q.width, q.height, vw, innerHeight, rtl ? 1 : 0]); }})()",
        trigger = js_str(trigger),
        card = js_str(card),
    )
}

/// Whether the page is at least 48rem wide, where the card opens beside its trigger. On the web it is read when the
/// pointer comes; off it, `known` is the webview's answer, kept by [`use_wide`] ahead of the pointer, so a pointer
/// that leaves before an answer could come is never followed by a late open.
fn wide(known: Signal<bool>) -> bool {
    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    {
        let _ = known;
        if let Some(m) = web_sys::window().and_then(|w| w.match_media("(min-width: 48rem)").ok().flatten()) {
            return m.matches();
        }
        false
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
    *known.peek()
}

/// Sends whether the page is at least 48rem wide, then again on every change, until Rust sends it any message.
#[cfg_attr(all(target_arch = "wasm32", feature = "web"), allow(dead_code))]
const WIDE_SCRIPT: &str = "const m = matchMedia('(min-width: 48rem)'), f = () => dioxus.send(m.matches); \
    f(); m.addEventListener('change', f); await dioxus.recv(); m.removeEventListener('change', f);";

/// Off the web renderer, follow [`WIDE_SCRIPT`]'s answers from mount to unmount (see [`wide`]); on it, nothing.
fn use_wide() -> Signal<bool> {
    let known = use_signal(|| false);
    #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
    {
        let watch = use_hook(|| {
            let (mut e, mut known) = (document::eval(WIDE_SCRIPT), known);
            let task = spawn(async move {
                while let Ok(m) = e.recv::<bool>().await {
                    known.set(m);
                }
            });
            Rc::new(Listening::new(Some((task, e))))
        });
        use_drop(move || stop_listening(&watch));
    }
    known
}

/// A trigger that shows a rich preview card on hover or focus, such as
/// `HoverCard { label: "Ada Lovelace", href: "/people/ada", trigger: rsx! { "@ada" }, p { "Writes about engines." } }`.
///
/// The trigger is a link to `href` when it is safe (`http:`, `https:` or relative), else a button; it is a 44px
/// target and points at the card with `aria-details`. On touch a tap follows a link trigger (touch has no hover), and
/// focuses a button trigger, which opens the card: use a button where touch readers need the preview. The card is a
/// `role="group"` named by `label`, after the trigger in the tab order, and stays open while focus is inside it.
/// From 48rem a mouse or pen opens it after `open_delay_ms` (500); focus opens it at once; it closes
/// `close_delay_ms` (300) after the pointer and focus have left both, and at once on Escape, wherever focus is (focus
/// in the card goes back to the trigger; that Escape does not also close a dialog around the card). From 48rem it
/// opens on `placement`, flipped and shifted to stay on screen; narrower it is a sheet at the bottom of the screen
/// (the top when the trigger is in the lower half) that only focus or a tap opens. Colours come from tokens; for
/// reduced motion it appears without the fade and slide.
#[component]
pub fn HoverCard(
    trigger: Element,
    #[props(into)] label: String,
    #[props(default, into)] href: Option<String>,
    #[props(default)] placement: HoverCardPlacement,
    #[props(default = 500)] open_delay_ms: u32,
    #[props(default = 300)] close_delay_ms: u32,
    #[props(default)] id: String,
    children: Element,
) -> Element {
    let base = if id.is_empty() { format!("hover-card-{}", dioxus::core::current_scope_id().0) } else { id };
    let (trigger_id, card_id) = (format!("{base}-trigger"), format!("{base}-card"));
    let mut state = use_signal(CardState::default);
    let known_wide = use_wide();
    let timer = use_hook(|| Rc::new(Cell::new(None::<Task>)));
    let pending = timer.clone();
    let send = use_callback(move |e: CardEvent| {
        let now = *state.peek();
        let mut next = card_step(now, e);
        if let Some(t) = pending.take() {
            t.cancel();
        }
        match card_timer(next, open_delay_ms, close_delay_ms) {
            Some((0, later)) => next = card_step(next, later),
            Some((ms, later)) => {
                pending.set(Some(spawn(async move {
                    let mut wait = document::eval(&format!("await new Promise((r) => setTimeout(r, {ms})); dioxus.send(true);"));
                    if wait.recv::<bool>().await.is_ok() {
                        let now = *state.peek();
                        state.set(card_step(now, later));
                    }
                })));
            }
            None => {}
        }
        if next != now {
            state.set(next);
        }
    });
    use_drop(move || {
        if let Some(t) = timer.take() {
            t.cancel();
        }
    });

    let shown = state().shown;
    // The side and shift measured on opening (wide layout only).
    let mut side = use_signal(|| None::<HoverCardPlacement>);
    let mut shift = use_signal(|| 0.0f64);
    let listening = use_hook(|| Rc::new(Listening::default()));
    let slot = listening.clone();
    let escape = card_escape_script(&base, &card_id, &trigger_id);
    let clear = keep_clear_script(&base, ".hover-card-trigger", &card_id);
    let measure = measure_script(&trigger_id, &card_id);
    use_effect(use_reactive!(|shown, placement| {
        stop_listening(&slot);
        if !shown {
            side.set(None);
            shift.set(0.0);
            return;
        }
        // Only a phone sheet (opened by focus or a tap, never by a hovering pointer) moves the page: keep_clear_script
        // does nothing beside the trigger.
        document::eval(&clear);
        let mut m = document::eval(&measure);
        spawn(async move {
            if let Ok(v) = m.recv::<Vec<f64>>().await {
                if let [top, height, start, w, h, vw, vh, rtl] = v[..] {
                    let preferred = if placement == HoverCardPlacement::Top { PopoverPlacement::Top } else { PopoverPlacement::Bottom };
                    let rect = |y, width, height| PopoverRect { x: 0.0, y, width, height };
                    let flipped = popover_flip(preferred, rect(top, 0.0, height), rect(0.0, w, h), rect(0.0, vw, vh), 8.0, rtl > 0.0);
                    side.set(Some(if flipped == PopoverPlacement::Top { HoverCardPlacement::Top } else { HoverCardPlacement::Bottom }));
                    shift.set(card_shift(start, w, vw, 16.0));
                }
            }
        });
        let mut e = document::eval(&escape);
        let task = spawn(async move {
            // The script has already put focus back on the trigger, so the dismissal comes after those focus events.
            if e.recv::<bool>().await.is_ok() {
                send.call(CardEvent::Escape);
            }
        });
        slot.set(Some((task, e)));
    }));
    use_drop(move || stop_listening(&listening));

    let class = match side().unwrap_or(placement) {
        HoverCardPlacement::Top => "hover-card hover-card--top",
        HoverCardPlacement::Bottom => "hover-card hover-card--bottom",
    };
    rsx! {
        span {
            class,
            id: "{base}",
            "data-state": if shown { "open" } else { "closed" },
            style: if shift() != 0.0 { Some(format!("--hover-card-shift: {}px;", shift())) } else { None },
            onpointerenter: move |e| if hover_opens(&e.pointer_type(), wide(known_wide)) { send.call(CardEvent::Enter) },
            onpointerleave: move |e| if hovers(&e.pointer_type()) { send.call(CardEvent::Leave) },
            onfocusin: move |_| send.call(CardEvent::Focus),
            onfocusout: move |_| send.call(CardEvent::Blur),
            if let Some(url) = href.as_deref().and_then(safe_href) {
                a { class: "hover-card-trigger", id: "{trigger_id}", href: "{url}", aria_details: "{card_id}", {trigger} }
            } else {
                button { class: "hover-card-trigger", id: "{trigger_id}", r#type: "button", aria_details: "{card_id}", {trigger} }
            }
            span { class: "hover-card-panel", id: "{card_id}", role: "group", aria_label: "{label}", {children} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use CardEvent::*;

    fn run(events: &[CardEvent]) -> CardState {
        events.iter().fold(CardState::default(), |s, e| card_step(s, *e))
    }

    #[test]
    fn the_pointer_opens_it_after_the_intent_delay_and_focus_at_once() {
        let hovered = run(&[Enter]);
        assert!(!hovered.shown && wants(hovered));
        assert_eq!(card_timer(hovered, 500, 300), Some((500, Show)), "the pointer waits for intent");
        assert!(card_step(hovered, Show).shown);
        let focused = run(&[Focus]);
        assert_eq!(card_timer(focused, 500, 300), Some((0, Show)), "focus opens at once");
        assert_eq!(card_timer(run(&[Enter, Leave]), 500, 300), None, "a pointer passing by cancels the open");
        assert!(!card_step(run(&[Enter, Leave]), Show).shown, "a late timer does not open it");
    }

    #[test]
    fn it_stays_while_the_trigger_or_card_is_hovered_or_focused_and_closes_after_a_grace() {
        let open = run(&[Enter, Show]);
        let left = card_step(open, Leave);
        assert!(left.shown, "it does not vanish under a pointer crossing to the card");
        assert_eq!(card_timer(left, 500, 300), Some((300, Hide)));
        let back = card_step(left, Enter);
        assert_eq!(card_timer(back, 500, 300), None, "coming back onto the card cancels the close");
        assert!(card_step(back, Hide).shown, "a late close timer leaves it open");
        assert!(!card_step(left, Hide).shown);
        // Focus moving from the trigger into the card: a blur then a focus, so it stays.
        let focused = run(&[Focus, Show, Blur, Focus]);
        assert!(focused.shown && card_timer(focused, 500, 300).is_none());
    }

    #[test]
    fn escape_hides_it_at_once_until_the_next_hover_or_focus() {
        let open = run(&[Enter, Focus, Show]);
        let gone = card_step(open, Escape);
        assert!(!gone.shown && !wants(gone) && card_timer(gone, 500, 300).is_none(), "{gone:?}");
        assert!(!card_step(gone, Show).shown);
        assert!(wants(card_step(gone, Enter)) && wants(card_step(gone, Focus)), "hover or focus brings it back");
    }

    #[test]
    fn it_renders_a_closed_card_after_a_link_that_points_at_it() {
        fn app() -> Element {
            rsx! { HoverCard { id: "ada", label: "Ada Lovelace", href: "/people/ada", trigger: rsx! { "@ada" }, span { "Writes about engines." } } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<span class="hover-card hover-card--bottom" id="ada" data-state="closed">"#), "{html}");
        assert!(html.contains(r#"<a class="hover-card-trigger" id="ada-trigger" href="/people/ada" aria-details="ada-card">@ada</a>"#), "{html}");
        assert!(html.contains(r#"<span class="hover-card-panel" id="ada-card" role="group" aria-label="Ada Lovelace"><span>Writes about engines.</span></span></span>"#), "{html}");
    }

    #[test]
    fn without_a_safe_href_the_trigger_is_a_button_and_ids_are_made_when_missing() {
        fn app() -> Element {
            rsx! {
                HoverCard { label: "A", placement: HoverCardPlacement::Top, trigger: rsx! { "a" }, "x" }
                HoverCard { label: "B", href: "javascript:alert(1)", trigger: rsx! { "b" }, "y" }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"class="hover-card hover-card--top" id="hover-card-"#), "{html}");
        assert_eq!(html.matches(r#"<button class="hover-card-trigger" id="hover-card-"#).count(), 2, "{html}");
        assert!(!html.contains("javascript") && !html.contains("href"), "{html}");
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "duplicate ids: {ids:?}");
    }

    #[test]
    fn escape_wins_over_the_focus_events_of_focus_going_back_to_the_trigger() {
        // Focus in the card's link: the script moves it to the trigger (a blur, then a focus, both inside the card's
        // root) before it reports Escape, so the dismissal comes last and sticks.
        let in_card = run(&[Focus, Show, Blur, Focus]);
        let gone = card_step(card_step(card_step(in_card, Blur), Focus), Escape);
        assert!(!gone.shown && gone.dismissed && card_timer(gone, 500, 300).is_none(), "{gone:?}");
        assert!(!card_step(gone, Show).shown && !card_step(gone, Hide).shown, "late timers do not bring it back");
        let s = card_escape_script("a'b", "a'b-card", "a'b-trigger");
        let (send, back) = (s.find("dioxus.send(true)").unwrap(), s.find(r"getElementById('a\'b-trigger')?.focus()").unwrap());
        assert!(back < send, "focus goes back before the dismissal is sent: {s}");
        assert!(s.contains(r"getElementById('a\'b-card')?.contains(document.activeElement)"), "{s}");
    }

    #[test]
    fn its_escape_is_its_own_and_its_listener_is_counted() {
        let s = card_escape_script("c", "c-card", "c-trigger");
        assert!(s.contains("document.addEventListener('keydown', esc, true)") && s.contains("document.removeEventListener('keydown', esc, true)"), "{s}");
        assert!(s.contains("e.preventDefault(); e.stopPropagation();"), "a dialog around the card keeps its Escape: {s}");
        assert!(s.contains("w?.dataset.state !== 'open') return"), "only while open: {s}");
        assert!(s.contains("w.dataset.listening = (+w.dataset.listening || 0) + 1") && s.contains("dioxus.recv().then(stop)"), "{s}");
    }

    #[test]
    fn only_a_mouse_or_pen_hovers_and_only_where_the_card_opens_beside_its_trigger() {
        assert!(hover_opens("mouse", true) && hover_opens("pen", true));
        assert!(!hover_opens("touch", true), "touch has no hover");
        assert!(!hover_opens("mouse", false), "narrower than 48rem the card is a sheet the pointer cannot reach");
        assert!(hovers("mouse") && hovers("pen") && !hovers("touch"));
    }

    #[test]
    fn off_the_web_the_width_is_watched_ahead_of_the_pointer_until_unmount() {
        let s = WIDE_SCRIPT;
        assert!(s.contains("matchMedia('(min-width: 48rem)')") && s.contains("f();") && s.contains("addEventListener('change', f)"), "{s}");
        assert!(s.ends_with("await dioxus.recv(); m.removeEventListener('change', f);"), "it stops when Rust says so: {s}");
    }

    #[test]
    fn a_card_that_would_overflow_the_end_moves_back_but_never_past_the_start() {
        assert_eq!(card_shift(100.0, 320.0, 1280.0, 16.0), 0.0, "it fits");
        assert_eq!(card_shift(1000.0, 320.0, 1280.0, 16.0), -56.0, "1000 + 320 ends 56 past 1264");
        assert_eq!(card_shift(40.0, 320.0, 300.0, 16.0), -24.0, "too wide for the room: stops at the start gutter");
        assert_eq!(card_shift(8.0, 400.0, 300.0, 16.0), 0.0, "already inside the start gutter: no further");
        let m = measure_script("t'", "c");
        assert!(m.contains(r"getElementById('t\'')") && m.contains("position === 'fixed') { dioxus.send([]); return; }"), "{m}");
        assert!(m.contains("rtl ? vw - r.right : r.left") && m.contains("document.documentElement.clientWidth"), "{m}");
    }

    fn section() -> &'static str {
        crate::styles::css_guard::section("HoverCard")
    }

    fn declarations(selector: &str) -> &'static str {
        crate::styles::css_guard::rule(section(), selector)
    }

    /// The lengths the card may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 7] = [
        "1px",   // the border
        "44px",  // the trigger's touch target
        "20rem", // the widest card beside its trigger: a short profile
        "100vw", // and never wider than the screen, less its gutters
        "100%",  // the card's distance from its trigger: the trigger's own height
        "14%",   // the shadow's tint of the text colour, as the navigation panel's
        "48rem", // the breakpoint (a media query cannot read a custom property)
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_a_44px_trigger() {
        crate::styles::css_guard::assert_tokens_only("HoverCard", &OWN_LENGTHS);
        let trigger = declarations(".hover-card-trigger");
        assert!(trigger.contains("min-height: 44px") && trigger.contains("color: var(--color-accent-text)"), "{trigger}");
        let card = declarations(".hover-card-panel");
        assert!(card.contains("background: var(--color-surface)") && card.contains("1px solid var(--color-border)"), "{card}");
    }

    #[test]
    fn closed_it_takes_no_room_and_on_a_phone_it_opens_as_a_sheet_above_the_toasts() {
        let card = declarations(".hover-card-panel");
        assert!(card.contains("display: none") && card.contains("visibility: hidden") && card.contains("pointer-events: none"), "{card}");
        assert!(card.contains("position: fixed") && card.contains("inset: auto var(--space-4)") && card.contains("z-index: 40"), "phone first: {card}");
        assert!(declarations(r#".hover-card-panel[data-sheet="top"]"#).contains("auto;"), "the sheet can go to the top edge");
        assert!(declarations(r#".hover-card[data-state="open"] .hover-card-panel"#).contains("display: grid"));
        let wide = section().split("@media (min-width: 48rem) {").nth(1).expect("a 48rem block");
        assert!(wide.contains(".hover-card-panel, .hover-card-panel[data-sheet] {") && wide.contains("position: absolute"), "{wide}");
        assert!(wide.contains(".hover-card--top .hover-card-panel") && wide.contains(".hover-card--bottom .hover-card-panel"), "{wide}");
        assert!(wide.contains("inset-inline-start: var(--hover-card-shift, 0)"), "Rust's shift keeps it on screen: {wide}");
        assert!(wide.contains(".hover-card-panel::before {") && wide.contains("inset: calc(-1 * var(--space-3)) 0"), "a bridge over the gap, only beside the trigger");
        assert!(!section().split("@media (min-width: 48rem) {").next().unwrap().contains("::before"), "the phone sheet has no bridge");
    }

    #[test]
    fn it_appears_without_the_fade_and_slide_for_reduced_motion() {
        let reduced = crate::styles::css_guard::reduced_motion("HoverCard");
        assert!(reduced.contains(".hover-card-panel { transition: visibility 0s linear; transform: none; }"), "{reduced}");
    }
}
