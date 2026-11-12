//! A popover: a non-modal dialog anchored to a native button, with placement, flip, outside click and Escape.

use dioxus::prelude::*;

/// Which side of its trigger a [`Popover`] opens on. Start and End follow the writing direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopoverPlacement {
    Top,
    #[default]
    Bottom,
    Start,
    End,
}

impl PopoverPlacement {
    fn slug(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// A box on screen, in CSS pixels from the viewport's top left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PopoverRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The side to open on: `preferred` when the panel fits there, otherwise the opposite side when it fits
/// there, otherwise whichever of the two has more room (`preferred` on a tie).
pub fn popover_flip(preferred: PopoverPlacement, trigger: PopoverRect, panel: PopoverRect, viewport: PopoverRect, gap: f64, rtl: bool) -> PopoverPlacement {
    use PopoverPlacement::*;
    let left = trigger.x - viewport.x;
    let right = viewport.x + viewport.width - (trigger.x + trigger.width);
    let room = |side| match side {
        Top => trigger.y - viewport.y,
        Bottom => viewport.y + viewport.height - (trigger.y + trigger.height),
        Start => if rtl { right } else { left },
        End => if rtl { left } else { right },
    };
    let (opposite, needed) = match preferred {
        Top => (Bottom, panel.height),
        Bottom => (Top, panel.height),
        Start => (End, panel.width),
        End => (Start, panel.width),
    };
    let fits = |side| room(side) >= needed + gap;
    if fits(preferred) || (!fits(opposite) && room(preferred) >= room(opposite)) {
        preferred
    } else {
        opposite
    }
}

/// Escape closes an open popover.
pub(crate) fn closes(key: &str, open: bool) -> bool {
    open && key == "Escape"
}

/// Escape a string for a single-quoted JS literal: backslashes, quotes, line breaks (U+2028 and U+2029
/// too) and every other control character. Shared with the navigation menu.
pub(crate) fn js_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() || c == '\u{2028}' || c == '\u{2029}' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Listen for the first press outside the element `id` while its `data-state` is `open`, and send `payload`
/// then. The listener goes on that press, or as soon as Rust sends the eval any message (see
/// [`stop_listening`]). While listeners are live, `data-listening` on the element counts them, so a test
/// can wait for one before pressing. Shared with the navigation menu.
pub(crate) fn outside_press_script(id: &str, payload: &str) -> String {
    format!(
        "(() => {{ const w = document.getElementById('{id}'); let live = true; \
         const stop = () => {{ if (!live) return; live = false; document.removeEventListener('pointerdown', off, true); \
         if (w) {{ const n = (+w.dataset.listening || 1) - 1; if (n > 0) w.dataset.listening = n; else delete w.dataset.listening; }} }}; \
         const off = (e) => {{ const open = w?.dataset.state === 'open'; if (open && w.contains(e.target)) return; \
         stop(); if (open) dioxus.send({payload}); }}; \
         document.addEventListener('pointerdown', off, true); if (w) w.dataset.listening = (+w.dataset.listening || 0) + 1; \
         dioxus.recv().then(stop); }})()",
        id = js_str(id),
    )
}

/// The task waiting on an outside-press script, and the script's eval.
pub(crate) type Listening = std::cell::Cell<Option<(dioxus::core::Task, dioxus::document::Eval)>>;

/// Stop an outside-press listener started with [`outside_press_script`]: cancel the task waiting on it and
/// tell the script to remove the listener. Call it on close and on unmount.
pub(crate) fn stop_listening(slot: &Listening) {
    if let Some((task, eval)) = slot.take() {
        task.cancel();
        let _ = eval.send(true);
    }
}

/// On a phone (when the CSS makes `sheet` a fixed sheet) keep the trigger, the first `trigger` in the
/// element `wrap`, in sight: the sheet goes to the top edge (`data-sheet="top"`) when the trigger is in the
/// lower half of the screen, and the page scrolls when the sheet would still cover it. Shared with InlineCitation.
pub(crate) fn keep_clear_script(wrap: &str, trigger: &str, sheet: &str) -> String {
    format!(
        "(() => {{ const t = document.getElementById('{wrap}')?.querySelector('{trigger}'), s = document.getElementById('{sheet}'); \
         if (!t || !s) return; delete s.dataset.sheet; if (getComputedStyle(s).position !== 'fixed') return; \
         const r = t.getBoundingClientRect(); if (r.top + r.bottom > innerHeight) s.dataset.sheet = 'top'; \
         const q = s.getBoundingClientRect(); if (r.bottom + 8 > q.top && r.top - 8 < q.bottom) \
         scrollBy(0, s.dataset.sheet ? r.top - q.bottom - 8 : r.bottom - q.top + 8); }})()",
        wrap = js_str(wrap),
        trigger = js_str(trigger),
        sheet = js_str(sheet),
    )
}

/// Move focus to the first control in the panel (or the panel itself), then measure the trigger, the panel
/// and the viewport and send them, or an empty list when the panel is a phone sheet (it has no side to
/// flip, see [`keep_clear_script`]); later, send an empty list on the first press outside the popover.
pub(crate) fn open_script(id: &str) -> String {
    format!(
        "(() => {{ const w = document.getElementById('{id}'), t = document.getElementById('{id}-trigger'), p = document.getElementById('{id}-panel'); \
         if (!w || !t || !p) return; {clear}; const r = t.getBoundingClientRect(), q = p.getBoundingClientRect(); \
         dioxus.send(getComputedStyle(p).position === 'fixed' ? [] : [r.left, r.top, r.width, r.height, q.width, q.height, innerWidth, innerHeight, getComputedStyle(w).direction === 'rtl' ? 1 : 0]); \
         requestAnimationFrame(() => (p.querySelector('a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex=\"-1\"])') || p).focus()); }})(); {outside}",
        clear = keep_clear_script(id, ".popover-trigger", &format!("{id}-panel")),
        id = js_str(id),
        outside = outside_press_script(id, "[]"),
    )
}

/// Put focus back on `trigger` when it is inside `panel` (after an outside click it has gone elsewhere).
/// Shared with the navigation menu.
pub(crate) fn focus_back_script(panel: &str, trigger: &str) -> String {
    let (panel, trigger) = (js_str(panel), js_str(trigger));
    format!("if (document.getElementById('{panel}')?.contains(document.activeElement)) document.getElementById('{trigger}')?.focus();")
}

/// [`focus_back_script`] for the popover `id`.
pub(crate) fn focus_script(id: &str) -> String {
    focus_back_script(&format!("{id}-panel"), &format!("{id}-trigger"))
}

/// Record a new open state and tell the owner.
fn change(mut chosen: Signal<bool>, onopenchange: EventHandler<bool>, open: bool) {
    chosen.set(open);
    onopenchange.call(open);
}

/// Content anchored to a trigger, such as
/// `Popover { label: "Share", trigger: rsx! { "Share" }, p { "Copy link" } }`.
///
/// The trigger is a native button (`aria-haspopup="dialog"`, `aria-expanded`, `aria-controls`, a 44px
/// target) that toggles a non-modal `role="dialog"` panel named by `label`. Opening moves focus to the
/// first control in the panel (or the panel itself); Escape closes it and returns focus to the trigger; a
/// press outside closes it and leaves focus where it landed. The panel opens on `placement` and flips to
/// the opposite side when there is no room. `open: Some(..)` holds it open or shut; `onopenchange`
/// receives every change asked for. Colours come from tokens, so it follows the light and dark themes; for
/// reduced motion it appears without the fade and slide.
#[component]
pub fn Popover(
    #[props(into)] label: String,
    trigger: Element,
    #[props(default)] placement: PopoverPlacement,
    #[props(default)] open: Option<bool>,
    #[props(default)] onopenchange: EventHandler<bool>,
    #[props(default)] id: String,
    children: Element,
) -> Element {
    let base = if id.is_empty() { format!("popover-{}", dioxus::core::current_scope_id().0) } else { id };
    let chosen = use_signal(|| false);
    let mut side = use_signal(|| None::<PopoverPlacement>);
    let listening = use_hook(|| std::rc::Rc::new(Listening::default()));
    let shown = open.unwrap_or(chosen());
    let effect_id = base.clone();
    let slot = listening.clone();
    use_effect(use_reactive!(|(shown, placement)| {
        stop_listening(&slot);
        if !shown {
            side.set(None);
            document::eval(&focus_script(&effect_id));
            return;
        }
        let mut e = document::eval(&open_script(&effect_id));
        let task = spawn(async move {
            if let Ok(m) = e.recv::<Vec<f64>>().await {
                if let [x, y, w, h, pw, ph, vw, vh, rtl] = m[..] {
                    let r = |width, height| PopoverRect { x: 0.0, y: 0.0, width, height };
                    let trigger = PopoverRect { x, y, width: w, height: h };
                    side.set(Some(popover_flip(placement, trigger, r(pw, ph), r(vw, vh), 8.0, rtl > 0.0)));
                }
            }
            if e.recv::<Vec<f64>>().await.is_ok() {
                change(chosen, onopenchange, false);
            }
        });
        slot.set(Some((task, e)));
    }));
    use_drop(move || stop_listening(&listening));
    let slug = side().unwrap_or(placement).slug();
    let key_id = base.clone();
    rsx! {
        div {
            class: "popover popover--{slug}",
            id: "{base}",
            "data-state": if shown { "open" } else { "closed" },
            onkeydown: move |e: KeyboardEvent| {
                if closes(&e.key().to_string(), shown) {
                    e.prevent_default();
                    e.stop_propagation();
                    document::eval(&focus_script(&key_id));
                    change(chosen, onopenchange, false);
                }
            },
            button {
                class: "popover-trigger",
                id: "{base}-trigger",
                r#type: "button",
                aria_haspopup: "dialog",
                aria_expanded: "{shown}",
                aria_controls: "{base}-panel",
                onclick: move |_| change(chosen, onopenchange, !shown),
                {trigger}
            }
            div { class: "popover-panel", id: "{base}-panel", role: "dialog", aria_label: "{label}", tabindex: "-1", {children} }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;
    use PopoverPlacement::*;

    fn rect(x: f64, y: f64, width: f64, height: f64) -> PopoverRect {
        PopoverRect { x, y, width, height }
    }

    const VIEW: PopoverRect = PopoverRect { x: 0.0, y: 0.0, width: 1000.0, height: 800.0 };
    const PANEL: PopoverRect = PopoverRect { x: 0.0, y: 0.0, width: 200.0, height: 150.0 };

    #[test]
    fn it_keeps_the_preferred_side_when_the_panel_fits() {
        let mid = rect(400.0, 300.0, 100.0, 44.0);
        for side in [Top, Bottom, Start, End] {
            assert_eq!(popover_flip(side, mid, PANEL, VIEW, 8.0, false), side, "{side:?}");
        }
    }

    #[test]
    fn it_flips_to_the_opposite_side_when_there_is_no_room() {
        assert_eq!(popover_flip(Top, rect(400.0, 20.0, 100.0, 44.0), PANEL, VIEW, 8.0, false), Bottom);
        assert_eq!(popover_flip(Bottom, rect(400.0, 700.0, 100.0, 44.0), PANEL, VIEW, 8.0, false), Top);
        assert_eq!(popover_flip(Start, rect(50.0, 300.0, 100.0, 44.0), PANEL, VIEW, 8.0, false), End);
        assert_eq!(popover_flip(End, rect(850.0, 300.0, 100.0, 44.0), PANEL, VIEW, 8.0, false), Start);
        // The gap counts: 150 + 8 does not fit in 155.
        assert_eq!(popover_flip(Top, rect(400.0, 155.0, 100.0, 44.0), PANEL, VIEW, 8.0, false), Bottom);
        assert_eq!(popover_flip(Top, rect(400.0, 158.0, 100.0, 44.0), PANEL, VIEW, 8.0, false), Top);
    }

    #[test]
    fn start_and_end_follow_the_writing_direction() {
        // Right to left, start is the right side: a trigger near the right edge has no room at the start.
        assert_eq!(popover_flip(Start, rect(850.0, 300.0, 100.0, 44.0), PANEL, VIEW, 8.0, true), End);
        assert_eq!(popover_flip(End, rect(50.0, 300.0, 100.0, 44.0), PANEL, VIEW, 8.0, true), Start);
        assert_eq!(popover_flip(Start, rect(50.0, 300.0, 100.0, 44.0), PANEL, VIEW, 8.0, true), Start);
    }

    #[test]
    fn with_no_room_either_way_it_takes_the_roomier_side() {
        let tall = rect(0.0, 0.0, 200.0, 700.0);
        assert_eq!(popover_flip(Top, rect(400.0, 300.0, 100.0, 44.0), tall, VIEW, 8.0, false), Bottom);
        assert_eq!(popover_flip(Bottom, rect(400.0, 500.0, 100.0, 44.0), tall, VIEW, 8.0, false), Top);
        assert_eq!(popover_flip(Bottom, rect(400.0, 378.0, 100.0, 44.0), tall, VIEW, 8.0, false), Bottom, "a tie keeps the preferred side");
    }

    #[test]
    fn escape_closes_only_an_open_popover() {
        assert!(closes("Escape", true));
        assert!(!closes("Escape", false));
        for key in ["Enter", " ", "Tab", "Esc"] {
            assert!(!closes(key, true), "{key}");
        }
    }

    #[test]
    fn its_scripts_use_escaped_ids() {
        let open = open_script("a'b");
        assert!(open.contains(r"getElementById('a\'b')") && open.contains(r"getElementById('a\'b-panel')"), "{open}");
        assert!(open.contains("dioxus.send([])") && open.contains("pointerdown") && open.contains(".focus()"), "{open}");
        assert!(open.contains("getBoundingClientRect") && open.contains("innerWidth") && open.contains("rtl"), "{open}");
        let back = focus_script(r"x\y");
        assert!(back.contains(r"getElementById('x\\y-panel')?.contains(document.activeElement)"), "{back}");
        assert!(back.contains(r"getElementById('x\\y-trigger')?.focus()"), "{back}");
    }

    #[test]
    fn line_breaks_and_control_characters_cannot_break_out_of_a_js_literal() {
        assert_eq!(js_str("a\nb\r'\\\u{2028}\u{2029}\u{0}é"), "a\\nb\\r\\'\\\\\\u2028\\u2029\\u0000é");
        let outside = outside_press_script("w\n", "true");
        assert!(outside.contains("getElementById('w\\n')") && outside.contains("dioxus.send(true)"), "{outside}");
        assert!(outside.contains("dioxus.recv().then(stop)") && outside.contains("removeEventListener('pointerdown', off, true)"), "{outside}");
        assert!(outside.contains("w.dataset.listening = (+w.dataset.listening || 0) + 1") && outside.contains("delete w.dataset.listening"), "{outside}");
    }

    #[test]
    fn it_renders_a_closed_button_that_controls_a_named_dialog() {
        fn app() -> Element {
            rsx! { Popover { id: "share", label: "Share options", trigger: rsx! { "Share" }, p { "Copy link" } } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="popover popover--bottom" id="share" data-state="closed">"#), "{html}");
        assert!(
            html.contains(r#"<button class="popover-trigger" id="share-trigger" type="button" aria-haspopup="dialog" aria-expanded="false" aria-controls="share-panel">Share</button>"#),
            "{html}"
        );
        assert!(html.contains(r#"<div class="popover-panel" id="share-panel" role="dialog" aria-label="Share options" tabindex="-1"><p>Copy link</p></div>"#), "{html}");
    }

    #[test]
    fn it_can_be_held_open_on_a_chosen_side_and_makes_its_own_id() {
        fn app() -> Element {
            rsx! { Popover { label: "Info", placement: PopoverPlacement::End, open: Some(true), trigger: rsx! { "i" }, "Hello" } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="popover popover--end" id="popover-"#) && html.contains(r#"data-state="open""#), "{html}");
        assert!(html.contains(r#"aria-expanded="true""#), "{html}");
    }

    /// The declarations of the rule `selector` inside an `@media {query}` block, found by brace matching
    /// (whatever the indentation). Shared with InlineCitation's tests.
    pub(crate) fn media_rule(query: &str, selector: &str) -> String {
        let head = format!("@media {query} {{");
        for (at, _) in COMPONENTS_SRC.match_indices(&head) {
            let body = &COMPONENTS_SRC[at + head.len()..];
            let mut depth = 1;
            let end = body.find(|c| {
                depth += match c { '{' => 1, '}' => -1, _ => 0 };
                depth == 0
            });
            let block = &body[..end.expect("an unclosed @media block")];
            let rule = format!("{selector} {{");
            let found = block.match_indices(&rule).find(|(i, _)| block[..*i].trim_end_matches([' ', '\t']).ends_with(['\n', '{', '}']));
            if let Some((i, _)) = found {
                let decl = &block[i + rule.len()..];
                return decl[..decl.find('}').unwrap()].to_string();
            }
        }
        panic!("no {selector} rule in @media {query}")
    }

    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn it_is_a_44px_trigger_and_a_panel_drawn_from_tokens() {
        let trigger = declarations(".popover-trigger");
        assert!(trigger.contains("min-height: 44px") && trigger.contains("min-width: 44px"), "{trigger}");
        let panel = declarations(".popover-panel");
        assert!(panel.contains("var(--color-surface)") && panel.contains("var(--color-border)") && panel.contains("visibility: hidden"), "{panel}");
        assert!(declarations(r#".popover[data-state="open"] .popover-panel"#).contains("visibility: visible"));
        assert!(declarations(".popover-trigger:focus-visible").contains("var(--color-accent-text)"));
        for rule in [".popover-trigger", ".popover-panel", ".popover-trigger:focus-visible"] {
            assert!(!declarations(rule).contains('#'), "{rule} must use tokens only");
        }
        for side in ["top", "bottom", "start", "end"] {
            assert!(media_rule("(min-width: 48rem)", &format!(".popover--{side} .popover-panel")).contains("var(--space-2)"), "{side}");
        }
        assert_eq!(COMPONENTS_SRC.matches('{').count(), COMPONENTS_SRC.matches('}').count(), "unbalanced braces");
    }

    #[test]
    fn closed_it_takes_no_room_and_on_a_phone_it_opens_as_a_sheet_above_the_toasts() {
        let panel = declarations(".popover-panel");
        assert!(panel.contains("display: none") && panel.contains("pointer-events: none"), "a closed panel must not widen the page");
        assert!(panel.contains("position: fixed") && panel.contains("inset: auto var(--space-4)"), "phone first, a sheet: {panel}");
        assert!(panel.contains("display var(--dur-fast)") && panel.contains("transition-behavior: allow-discrete"), "it fades out: {panel}");
        assert!(panel.contains("z-index: 40") && declarations(".toast-region").contains("z-index: 30"), "the sheet is over the toasts");
        assert!(declarations(".toast-region").contains("pointer-events: none"), "taps pass through the toast region");
        assert!(declarations(r#".popover-panel[data-sheet="top"]"#).contains("auto;"), "the sheet can go to the top edge");
        assert!(declarations(r#".popover[data-state="open"] .popover-panel"#).contains("display: block"));
        let wide = media_rule("(min-width: 48rem)", ".popover-panel, .popover-panel[data-sheet]");
        assert!(wide.contains("position: absolute") && wide.contains("z-index: 30"), "from 48rem it opens beside the trigger: {wide}");
    }

    #[test]
    fn on_a_phone_the_sheet_keeps_the_trigger_in_sight_and_the_flip_is_skipped() {
        let clear = keep_clear_script("a'b", ".popover-trigger", "a'b-panel");
        assert!(clear.contains(r"getElementById('a\'b')?.querySelector('.popover-trigger')") && clear.contains(r"getElementById('a\'b-panel')"), "{clear}");
        assert!(clear.contains("position !== 'fixed') return") && clear.contains("s.dataset.sheet = 'top'") && clear.contains("scrollBy("), "{clear}");
        let open = open_script("p");
        assert!(open.contains("dioxus.send(getComputedStyle(p).position === 'fixed' ? [] :") && open.contains(".querySelector('.popover-trigger')"), "{open}");
    }

    #[test]
    fn it_opens_without_the_fade_and_slide_for_reduced_motion() {
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|s| &s[..s.find('}').unwrap()])
            .find(|s| s.contains(".popover-panel"))
            .expect("a reduced-motion rule for the popover");
        assert!(reduced.contains("transition: visibility 0s linear") && reduced.contains("transform: none"), "{reduced}");
    }
}
