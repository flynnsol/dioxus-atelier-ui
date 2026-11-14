//! ContextMenu: the DropdownMenu's menu, opened at the pointer by a right click or a long press, or at a focused target
//! by Shift+F10 or the ContextMenu key. It shares one implementation with DropdownMenu ([`MenuRoot`], [`MenuList`] and
//! the item parts), so the keys, typeahead, submenus and focus return are the same.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::{current_scope_id, Task};
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

use super::dropdown_menu::{use_menu_list, MenuRoot, TRACK_POINTER};
use super::menu_core::MenuKey;
use super::popover::{js_str, outside_press_script, stop_listening, Listening};

/// How long a finger rests on the target before the menu opens.
pub(crate) const LONG_PRESS_MS: u32 = 500;
/// How far, in CSS pixels, a finger may move during a long press before it counts as a scroll or a drag instead.
pub(crate) const LONG_PRESS_SLOP: f64 = 10.0;
/// The space kept between the menu and the viewport's edges, in CSS pixels (`--space-2`).
const EDGE: f64 = 8.0;

/// Whether `key` (with Shift held or not) opens a context menu: the ContextMenu key, or Shift+F10.
pub(crate) fn opens_context_menu(key: &str, shift: bool) -> bool {
    key == "ContextMenu" || (shift && key == "F10")
}

/// Whether a finger that went down at `start` and is now at `now` has moved too far for a long press.
pub(crate) fn long_press_moved(start: (f64, f64), now: (f64, f64)) -> bool {
    (now.0 - start.0).hypot(now.1 - start.1) > LONG_PRESS_SLOP
}

/// Whether a `contextmenu` event is the browser's echo of Shift+F10 or the ContextMenu key on a menu those keys have
/// already opened (`by_key`): only a right click (the secondary button) moves the menu to the pointer then.
pub(crate) fn keyboard_echo(by_key: bool, button: Option<MouseButton>) -> bool {
    by_key && button != Some(MouseButton::Secondary)
}

/// Where a menu `size` big opens for a press at `point` in a `viewport` (all in CSS pixels): its top left corner.
/// It opens to the right of and below the point (to the left of it right to left, `rtl`); where it does not fit it
/// opens the other way from the point, and where it fits neither way it is clamped 8px inside the viewport.
pub fn context_menu_place(point: (f64, f64), size: (f64, f64), viewport: (f64, f64), rtl: bool) -> (f64, f64) {
    fn axis(p: f64, size: f64, room: f64, before: bool) -> f64 {
        let after = p + size <= room - EDGE;
        let ahead = p - size >= EDGE;
        let at = if (before && ahead) || (!after && ahead) { p - size } else { p };
        at.min(room - EDGE - size).max(EDGE)
    }
    (axis(point.0, size.0, viewport.0, rtl), axis(point.1, size.1, viewport.1, false))
}

/// On opening: remember the element that had focus (`menuBack` on the root, unless focus is already in the menu, as
/// when a right click moves an open menu), so Escape can put it back; then on a phone, where the menu is a sheet,
/// send `[rtl]`, and from 48rem send the target's box, the menu's size, the viewport and `rtl`; later, send `[]` on
/// the first press outside the target and the menu. When an element is missing it sends `[]` at once, so the menu is
/// never left waiting, hidden, to be placed.
fn open_script(id: &str) -> String {
    format!(
        "(() => {{ const w = document.getElementById('{w}'), t = document.getElementById('{t}'), p = document.getElementById('{p}'); \
         if (!w || !t || !p) return dioxus.send([]); if (!p.contains(document.activeElement)) w.menuBack = document.activeElement; {TRACK_POINTER} \
         const rtl = getComputedStyle(w).direction === 'rtl' ? 1 : 0; \
         if (!matchMedia('(min-width: 48rem)').matches) return dioxus.send([rtl]); const r = t.getBoundingClientRect(), d = document.documentElement; \
         dioxus.send([r.left, r.right, r.top, p.offsetWidth, p.offsetHeight, d.clientWidth, d.clientHeight, rtl]); }})(); {outside}",
        w = js_str(id),
        t = js_str(&format!("{id}-target")),
        p = js_str(&format!("{id}-menu")),
        outside = outside_press_script(id, "[]"),
    )
}

/// Where the menu was asked for: at the pointer, or at the focused target from the keyboard.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Origin {
    Pointer(f64, f64),
    Target,
}

/// A menu for an area, opened where the reader asks for it, such as
/// `ContextMenu { label: "File actions", menu: rsx! { DropdownMenuItem { label: "Rename", onselect } }, FileCard {} }`.
///
/// The children are the target area, a `role="group"` named by `label`. A right click in it opens the menu at the
/// pointer instead of the browser's own (only inside the target; a second right click moves the menu); on a touch
/// screen a press held for about 500ms does, unless the finger moves first (a scroll) or lifts. From the keyboard,
/// Shift+F10 or the ContextMenu key open it at the target's top start corner, pressed on the target or on any control
/// inside it.
///
/// So that keyboard users can reach it, the target is a Tab stop (`tabindex="0"`) by default. That is one more stop
/// in the page's tab order for every ContextMenu: when the target already holds focusable controls (a row of
/// buttons, a link), set `focusable: false` and the keys work from those controls instead. Make sure that every
/// action in the menu can also be reached another way, as a context menu is hidden by nature.
///
/// The menu is the `menu` content, the same parts as a [`super::DropdownMenu`]'s ([`super::DropdownMenuItem`],
/// checkbox and radio items, separators, groups and a submenu), with the same keys: focus goes to its first item; Up,
/// Down, Home, End and typeahead move; Enter and Space choose; Tab closes it; a press outside closes it. Escape, or
/// choosing an item, closes it and puts focus back where it was before it opened (the target, or the control inside
/// it), or on the target when that has gone. Items may be rendered conditionally, reordered or keyed, as in a
/// DropdownMenu: the keys follow their order on screen.
///
/// From 48rem it opens at the point, on the other side of it near an edge, and always inside the viewport; on a
/// phone it is the dropdown's sheet at the bottom of the screen. Unlike the DropdownMenu's sheet it does not scroll the
/// page to keep its target in sight: the target may be a large area, and the press was made where the reader is
/// already looking. `onopenchange` hears every open and close. Colours come from tokens; reduced motion drops the
/// fade. `data-listening` is on the root while it listens for a press outside, and `data-pressing` on the target
/// while a long press is under way (text selection is off then, on touch screens).
#[component]
pub fn ContextMenu(
    /// Names the target area and the menu, such as "File actions".
    #[props(into)]
    label: String,
    /// The menu's items.
    menu: Element,
    /// The root's id; the target is `{id}-target` and the menu `{id}-menu`. Made up when empty.
    #[props(default)]
    id: String,
    /// Whether the target itself is a Tab stop. Turn it off when the target holds focusable controls, which then take
    /// Shift+F10 and the ContextMenu key.
    #[props(default = true)]
    focusable: bool,
    /// Hears every open (`true`) and close (`false`).
    #[props(default)]
    onopenchange: EventHandler<bool>,
    /// The target area.
    children: Element,
) -> Element {
    let base = if id.is_empty() { format!("context-menu-{}", current_scope_id().0) } else { id };
    let (target_id, panel_id) = (format!("{base}-target"), format!("{base}-menu"));
    let open = use_signal(|| false);
    let rtl = use_hook(|| Rc::new(Cell::new(false)));
    let root = MenuRoot { open, rtl, back: target_id.clone(), panel: panel_id.clone(), restore: Some(base.clone()), onopenchange };
    let list = use_menu_list(panel_id.clone(), None, root.clone());
    let mut origin = use_signal(|| Origin::Target);
    let mut by_key = use_signal(|| false);
    // None until the menu is placed: Some(None) for the phone sheet (or when it could not be measured), Some(Some(top
    // left)) from 48rem.
    let mut placed = use_signal(|| None::<Option<(f64, f64)>>);
    let mut pressed = use_signal(|| None::<(f64, f64)>);
    let listening = use_hook(|| Rc::new(Listening::default()));
    let timer = use_hook(|| Rc::new(Cell::new(None::<Task>)));
    let shown = open();
    let at = origin();

    let (effect_id, effect_root, effect_list, slot) = (base.clone(), root.clone(), list.clone(), listening.clone());
    use_effect(use_reactive!(|(shown, at)| {
        stop_listening(&slot);
        placed.set(None);
        if !shown {
            by_key.set(false);
            effect_list.reset();
            return;
        }
        let mut e = document::eval(&open_script(&effect_id));
        let (root, list) = (effect_root.clone(), effect_list.clone());
        let task = spawn(async move {
            let Ok(m) = e.recv::<Vec<f64>>().await else {
                // Never leave the menu open but hidden: show it unplaced (the sheet, or its last place).
                placed.set(Some(None));
                return;
            };
            if let Some(&rtl) = m.last() {
                root.rtl.set(rtl > 0.0);
            }
            match m[..] {
                [left, right, top, w, h, vw, vh, rtl] => {
                    let point = match at {
                        Origin::Pointer(x, y) => (x, y),
                        Origin::Target if rtl > 0.0 => (right, top),
                        Origin::Target => (left, top),
                    };
                    placed.set(Some(Some(context_menu_place(point, (w, h), (vw, vh), rtl > 0.0))));
                }
                _ => placed.set(Some(None)),
            }
            list.focus_end(MenuKey::First);
            if e.recv::<Vec<f64>>().await.is_ok() {
                root.close(false);
            }
        });
        slot.set(Some((task, e)));
    }));
    let (dropped, stopped) = (listening.clone(), timer.clone());
    use_drop(move || {
        stop_listening(&dropped);
        if let Some(t) = stopped.take() {
            t.cancel();
        }
    });

    // A long press: wait, unless the finger lifts or moves first.
    let cancel = {
        let timer = timer.clone();
        move || {
            if let Some(t) = timer.take() {
                t.cancel();
            }
            if pressed.peek().is_some() {
                pressed.set(None);
            }
        }
    };
    let (open_root, key_root, press_root, menu_keys) = (root.clone(), root.clone(), root.clone(), list.clone());
    let press_timer = timer.clone();
    let (mut lift, mut moved, mut left) = (cancel.clone(), cancel.clone(), cancel.clone());
    let mut start_over = cancel;
    let style = match placed() {
        Some(Some((x, y))) => Some(format!("--context-menu-x: {x}px; --context-menu-y: {y}px;")),
        _ => None,
    };
    rsx! {
        div {
            class: "context-menu",
            id: "{base}",
            "data-state": if shown { "open" } else { "closed" },
            "data-placed": if placed().is_some() { Some("true") } else { None },
            div {
                class: "context-menu-target",
                id: "{target_id}",
                tabindex: if focusable { Some("0") } else { None },
                role: "group",
                aria_label: "{label}",
                aria_keyshortcuts: "Shift+F10",
                "data-pressing": if pressed().is_some() { Some("true") } else { None },
                oncontextmenu: move |e: MouseEvent| {
                    e.prevent_default();
                    // The browser's own event after Shift+F10 or the ContextMenu key: already open at the target. A
                    // right click still moves the menu to the pointer.
                    if *open_root.open.peek() && keyboard_echo(*by_key.peek(), e.trigger_button()) {
                        return;
                    }
                    let p = e.client_coordinates();
                    by_key.set(false);
                    origin.set(Origin::Pointer(p.x, p.y));
                    open_root.set_open(true);
                },
                onkeydown: move |e: KeyboardEvent| {
                    if opens_context_menu(&e.key().to_string(), e.modifiers().shift()) {
                        e.prevent_default();
                        e.stop_propagation();
                        by_key.set(true);
                        origin.set(Origin::Target);
                        key_root.set_open(true);
                    }
                },
                onpointerdown: move |e: PointerEvent| {
                    if e.trigger_button() == Some(MouseButton::Secondary) {
                        return;
                    }
                    // A press in the target (not a right click, which moves it) closes an open menu.
                    press_root.set_open(false);
                    start_over();
                    if e.pointer_type() == "touch" {
                        let p = e.client_coordinates();
                        pressed.set(Some((p.x, p.y)));
                        let root = press_root.clone();
                        let wait = format!("await new Promise((r) => setTimeout(r, {LONG_PRESS_MS})); dioxus.send(true);");
                        press_timer.set(Some(spawn(async move {
                            if document::eval(&wait).recv::<bool>().await.is_ok() {
                                let at = *pressed.peek();
                                if let Some((x, y)) = at {
                                    pressed.set(None);
                                    by_key.set(false);
                                    origin.set(Origin::Pointer(x, y));
                                    root.set_open(true);
                                }
                            }
                        })));
                    }
                },
                onpointermove: move |e: PointerEvent| {
                    let start = *pressed.peek();
                    let p = e.client_coordinates();
                    if start.is_some_and(|s| long_press_moved(s, (p.x, p.y))) {
                        moved();
                    }
                },
                onpointerup: move |_| lift(),
                onpointercancel: move |_| left(),
                {children}
            }
            div {
                class: "dropdown-menu-panel context-menu-panel",
                id: "{panel_id}",
                role: "menu",
                aria_label: "{label}",
                tabindex: "-1",
                style,
                oncontextmenu: move |e: MouseEvent| e.prevent_default(),
                onkeydown: move |e: KeyboardEvent| menu_keys.keydown(&e),
                {menu}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::elements::{DropdownMenuItem, DropdownMenuSeparator, DropdownMenuSub};
    use crate::styles::css_guard;

    const VIEW: (f64, f64) = (1280.0, 800.0);
    const MENU: (f64, f64) = (200.0, 150.0);

    #[test]
    fn it_opens_at_the_point_when_the_menu_fits() {
        assert_eq!(context_menu_place((100.0, 100.0), MENU, VIEW, false), (100.0, 100.0));
        assert_eq!(context_menu_place((1072.0, 642.0), MENU, VIEW, false), (1072.0, 642.0), "it just fits, 8px from the edges");
    }

    #[test]
    fn near_an_edge_it_opens_the_other_way_from_the_point() {
        assert_eq!(context_menu_place((1200.0, 100.0), MENU, VIEW, false), (1000.0, 100.0), "to the left of the point");
        assert_eq!(context_menu_place((100.0, 700.0), MENU, VIEW, false), (100.0, 550.0), "above the point");
        assert_eq!(context_menu_place((1200.0, 700.0), MENU, VIEW, false), (1000.0, 550.0), "both");
    }

    #[test]
    fn with_no_room_either_way_it_is_clamped_inside_the_viewport() {
        assert_eq!(context_menu_place((150.0, 100.0), MENU, (300.0, 200.0), false), (92.0, 42.0));
        assert_eq!(context_menu_place((150.0, 100.0), (400.0, 300.0), (300.0, 200.0), false), (8.0, 8.0), "bigger than the viewport: from its top left");
        assert_eq!(context_menu_place((-50.0, -50.0), MENU, VIEW, false), (8.0, 8.0), "a point off screen");
    }

    #[test]
    fn right_to_left_it_opens_to_the_left_of_the_point_when_it_can() {
        assert_eq!(context_menu_place((500.0, 100.0), MENU, VIEW, true), (300.0, 100.0));
        assert_eq!(context_menu_place((100.0, 100.0), MENU, VIEW, true), (100.0, 100.0), "no room on the left: to the right");
    }

    #[test]
    fn shift_f10_and_the_context_menu_key_open_it() {
        assert!(opens_context_menu("ContextMenu", false));
        assert!(opens_context_menu("ContextMenu", true));
        assert!(opens_context_menu("F10", true));
        assert!(!opens_context_menu("F10", false), "F10 alone is the browser's");
        for key in ["Enter", " ", "ArrowDown", "Escape", "m"] {
            assert!(!opens_context_menu(key, true), "{key}");
        }
    }

    #[test]
    fn a_long_press_is_cancelled_by_moving_more_than_the_slop() {
        assert!(!long_press_moved((100.0, 100.0), (100.0, 100.0)));
        assert!(!long_press_moved((100.0, 100.0), (106.0, 108.0)), "10px exactly is still a press");
        assert!(long_press_moved((100.0, 100.0), (107.0, 108.0)));
        assert!(long_press_moved((100.0, 100.0), (100.0, 80.0)), "a scroll");
        const { assert!(LONG_PRESS_MS >= 400 && LONG_PRESS_MS <= 700) };
    }

    #[test]
    fn its_script_measures_the_target_and_listens_for_a_press_outside() {
        let open = open_script("a'b");
        assert!(open.contains(r"getElementById('a\'b-target')") && open.contains(r"getElementById('a\'b-menu')"), "{open}");
        assert!(open.contains("matchMedia('(min-width: 48rem)')") && open.contains("offsetWidth") && open.contains("clientHeight"), "{open}");
        assert!(open.contains("pointerdown"), "it listens for a press outside: {open}");
        assert!(open.contains("removeEventListener('pointerdown', off, true)"), "and stops listening: {open}");
        assert!(open.contains("if (!w || !t || !p) return dioxus.send([]);"), "a missing element still answers, so the menu is never left hidden: {open}");
        assert!(open.contains("if (!p.contains(document.activeElement)) w.menuBack = document.activeElement;"), "it remembers where focus was: {open}");
        assert!(open.contains(crate::elements::dropdown_menu::TRACK_POINTER), "a menu opened under the pointer ignores it until it moves: {open}");
    }

    #[test]
    fn only_the_keyboards_own_echo_is_swallowed_and_a_right_click_moves_the_menu() {
        use dioxus::html::input_data::MouseButton;
        assert!(keyboard_echo(true, None), "the event that follows Shift+F10");
        assert!(keyboard_echo(true, Some(MouseButton::Primary)));
        assert!(!keyboard_echo(true, Some(MouseButton::Secondary)), "a right click while open from the keyboard moves it");
        assert!(!keyboard_echo(false, None), "opened by the pointer: every event moves it");
    }

    #[test]
    fn focus_goes_back_to_the_control_that_had_it_or_to_the_target() {
        let back = crate::elements::dropdown_menu::return_focus_script("c-menu", "c-target", Some("c"));
        assert!(back.contains("getElementById('c-menu')?.contains(document.activeElement)"), "only from inside the menu: {back}");
        assert!(back.contains("getElementById('c')?.menuBack") && back.contains("b.isConnected"), "{back}");
        assert!(back.contains("getElementById('c-target')?.focus()"), "else the target: {back}");
    }

    #[test]
    fn the_target_can_leave_the_tab_order_to_controls_inside_it() {
        fn app() -> Element {
            rsx! { ContextMenu { id: "c", label: "Row", focusable: false, menu: rsx! { DropdownMenuItem { label: "One" } }, button { "Edit" } } }
        }
        let html = render(app);
        let target = tag(&html, r#"id="c-target""#);
        assert!(!target.contains("tabindex") && target.contains(r#"role="group""#), "{target}");
        assert!(!target.contains("data-pressing"), "{target}");
    }

    fn sample() -> Element {
        rsx! {
            ContextMenu { id: "c", label: "Report actions",
                menu: rsx! {
                    DropdownMenuItem { label: "Open" }
                    DropdownMenuSeparator {}
                    DropdownMenuSub { label: "Share", DropdownMenuItem { label: "Email" } }
                },
                p { "report.pdf" }
            }
        }
    }

    fn tag<'a>(html: &'a str, needle: &str) -> &'a str {
        let at = html.find(needle).unwrap_or_else(|| panic!("no {needle}: {html}"));
        let start = html[..at].rfind('<').unwrap();
        &html[start..at + html[at..].find('>').unwrap()]
    }

    #[test]
    fn it_renders_a_focusable_named_target_and_a_closed_menu_of_the_shared_items() {
        let html = render(sample);
        assert!(html.starts_with(r#"<div class="context-menu" id="c" data-state="closed">"#), "{html}");
        let target = tag(&html, r#"id="c-target""#);
        for want in [r#"class="context-menu-target""#, r#"tabindex="0""#, r#"role="group""#, r#"aria-label="Report actions""#, r#"aria-keyshortcuts="Shift+F10""#] {
            assert!(target.contains(want), "{want}: {target}");
        }
        assert!(html.contains("<p>report.pdf</p>"), "{html}");
        let menu = tag(&html, r#"id="c-menu""#);
        for want in [r#"class="dropdown-menu-panel context-menu-panel""#, r#"role="menu""#, r#"aria-label="Report actions""#, r#"tabindex="-1""#] {
            assert!(menu.contains(want), "{want}: {menu}");
        }
        assert!(!menu.contains("style"), "placed only once open: {menu}");
        assert!(tag(&html, r#"id="c-menu-item-0""#).contains(r#"role="menuitem""#), "{html}");
        assert!(tag(&html, r#"id="c-menu-item-1""#).contains(r#"aria-controls="c-menu-item-1-menu""#), "the submenu works here too: {html}");
    }

    #[test]
    fn two_context_menus_never_share_ids() {
        fn app() -> Element {
            rsx! {
                ContextMenu { label: "A", menu: rsx! { DropdownMenuItem { label: "One" } }, "a" }
                ContextMenu { label: "B", menu: rsx! { DropdownMenuItem { label: "One" } }, "b" }
            }
        }
        let html = render(app);
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "duplicate ids: {ids:?}");
    }

    #[test]
    fn it_is_drawn_from_tokens_at_the_point_from_48rem_and_hidden_until_placed() {
        css_guard::assert_tokens_only("ContextMenu", &["2px", "48rem", "12rem"]);
        let css = css_guard::section("ContextMenu");
        let wide = css.split("@media (min-width: 48rem) {").nth(1).expect("a 48rem block");
        assert!(wide.contains("position: fixed") && wide.contains("var(--context-menu-x, 0)") && wide.contains("var(--context-menu-y, 0)"), "{wide}");
        assert!(css.contains(r#".context-menu[data-state="open"]:not([data-placed]) > .dropdown-menu-panel { visibility: hidden; }"#), "{css}");
        assert!(css_guard::rule(css, ".context-menu-target:focus-visible").contains("var(--color-accent-text)"), "{css}");
        assert!(css.contains("-webkit-touch-callout: none"), "no callout on a long press: {css}");
        let coarse = css.split("@media (pointer: coarse) {").nth(1).expect("a touch block");
        assert!(coarse.contains(".context-menu-target[data-pressing] {") && coarse.contains("user-select: none"), "selection is off only during a long press: {coarse}");
    }
}
