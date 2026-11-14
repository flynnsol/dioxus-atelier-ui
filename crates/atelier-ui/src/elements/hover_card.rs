//! HoverCard: a rich preview that opens on hover (after an intent delay) or focus of its trigger. It follows
//! WCAG 1.4.13: the pointer can move onto the card (hoverable), Escape dismisses it wherever focus is
//! (dismissible), and it stays while the trigger or the card is hovered or focused (persistent). Its content
//! follows the trigger in the tab order, so a link in the card is reachable by keyboard too.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;

use super::citation::safe_href;
use super::popover::{focus_back_script, keep_clear_script, stop_listening, Listening};
use super::tooltip::escape_script;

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

/// A trigger that shows a rich preview card on hover or focus, such as
/// `HoverCard { label: "Ada Lovelace", href: "/people/ada", trigger: rsx! { "@ada" }, p { "Writes about engines." } }`.
///
/// The trigger is a link to `href` when it is safe (`http:`, `https:` or relative), else a button (which a tap
/// focuses, so the card opens on touch too); it is a 44px target and points at the card with `aria-details`. The
/// card is a `role="group"` named by `label`, after the trigger in the tab order. A mouse opens it after
/// `open_delay_ms` (500); focus opens it at once; it closes `close_delay_ms` (300) after the pointer and focus have
/// left both, and at once on Escape, wherever focus is (focus in the card goes back to the trigger). From 48rem it
/// opens on `placement`; on a phone it is a sheet at the bottom of the screen (the top when the trigger is in the
/// lower half). Colours come from tokens; for reduced motion it appears without the fade and slide.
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
    let listening = use_hook(|| Rc::new(Listening::default()));
    let (slot, escape, clear) = (listening.clone(), escape_script(&base), keep_clear_script(&base, ".hover-card-trigger", &card_id));
    let back = focus_back_script(&card_id, &trigger_id);
    use_effect(use_reactive!(|shown| {
        stop_listening(&slot);
        if !shown {
            return;
        }
        document::eval(&clear);
        let mut e = document::eval(&escape);
        let back = back.clone();
        let task = spawn(async move {
            if e.recv::<bool>().await.is_ok() {
                // Focus in the card goes back to the trigger first: that runs the focus handlers (which call `send`)
                // at once, so it must not happen inside `send`, and the dismissal must come after it.
                document::eval(&back);
                send.call(CardEvent::Escape);
            }
        });
        slot.set(Some((task, e)));
    }));
    use_drop(move || stop_listening(&listening));

    let side = match placement {
        HoverCardPlacement::Top => "hover-card hover-card--top",
        HoverCardPlacement::Bottom => "hover-card hover-card--bottom",
    };
    let mouse = |e: &PointerEvent| e.pointer_type() == "mouse";
    rsx! {
        span {
            class: side,
            id: "{base}",
            "data-state": if shown { "open" } else { "closed" },
            onpointerenter: move |e| if mouse(&e) { send.call(CardEvent::Enter) },
            onpointerleave: move |e| if mouse(&e) { send.call(CardEvent::Leave) },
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
    use crate::styles::COMPONENTS_SRC;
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

    fn section() -> &'static str {
        let start = COMPONENTS_SRC.find("/* HoverCard").expect("HoverCard section");
        let end = start + COMPONENTS_SRC[start..].find("/* end HoverCard */").expect("end of HoverCard");
        &COMPONENTS_SRC[start..end]
    }

    fn declarations(selector: &str) -> &'static str {
        let css = section();
        let at = css.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        &css[at..at + css[at..].find('}').unwrap()]
    }

    /// The lengths the card may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 4] = [
        "1px",   // the border
        "44px",  // the trigger's touch target
        "20rem", // the widest card beside its trigger: a short profile
        "48rem", // the breakpoint (a media query cannot read a custom property)
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_a_44px_trigger() {
        let css = section();
        assert!(!css.contains('#') && !css.contains("rgb(") && !css.contains("hsl("), "raw colour in {css}");
        for word in css.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
            let is_length = word.starts_with(|c: char| c.is_ascii_digit() || c == '.') && ["px", "em"].iter().any(|u| word.ends_with(u));
            assert!(!is_length || OWN_LENGTHS.contains(&word), "raw length {word} in the HoverCard CSS");
        }
        for (property, token) in [("border-radius:", "var(--radius-"), ("font-size:", "var(--text-")] {
            for (at, _) in css.match_indices(property) {
                assert!(css[at..at + css[at..].find(';').unwrap()].contains(token), "{}", &css[at..at + 40]);
            }
        }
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
        assert!(declarations(".hover-card-panel::before").contains("inset:"), "a bridge so the pointer can cross the gap");
    }

    #[test]
    fn it_appears_without_the_fade_and_slide_for_reduced_motion() {
        let reduced = section().split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion block");
        let reduced = &reduced[..reduced.find("\n}").unwrap()];
        assert!(reduced.contains(".hover-card-panel { transition: visibility 0s linear; transform: none; }"), "{reduced}");
    }
}
