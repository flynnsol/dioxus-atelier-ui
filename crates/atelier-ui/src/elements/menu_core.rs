//! What the menus share: the keys of a vertical menu ([`MenuKey`], [`menu_key`]), the move between its enabled items
//! ([`menu_step`]), typeahead over item labels and moving DOM focus to an item. DropdownMenu and ContextMenu use them
//! all, the Menubar the moves, typeahead and [`focus_now`]; TreeView, Rating and Dropzone reuse the typeahead and
//! [`focus_script`]. NavigationMenu's top-level row moves one item at a time and has no typeahead, so it keeps its own
//! `MenuKey`, `menu_key` and `focus`. The right-to-left check for arrow keys, [`is_rtl`], is here too, for the
//! Menubar, TreeView, Rating and Resizable.

#[cfg(not(target_arch = "wasm32"))]
use dioxus::prelude::*;

use super::popover::js_str;
use super::select::type_ahead;

/// What a key means in a menu.
///
/// Not NavigationMenu's `MenuKey` (navigation_menu.rs), which moves between the top-level links and triggers of a
/// header row, nor the Menubar's `MenubarKey` (menubar.rs), which also moves between the bar's menus: this one is for
/// a vertical `role="menu"` with submenus and typeahead. The Menubar maps its Down, Up, Home and End onto it to move
/// within a menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuKey {
    Next,
    Previous,
    First,
    Last,
    /// Enter or Space: choose the focused item.
    Activate,
    /// Escape: close the menu that has focus.
    Close,
    /// Tab: close every menu and let focus move on.
    Tab,
    /// Open the focused item's submenu and focus its first item.
    OpenSub,
    /// Close this submenu and go back to its item.
    CloseSub,
    /// A printable character, for typeahead.
    Type,
}

/// The meaning of `key` in a menu (`in_sub` for a submenu) whose focused item opens a submenu (`on_sub_trigger`), or
/// `None` to leave it alone. Right opens a submenu and Left closes it, swapped right to left (`rtl`). While a
/// typeahead search is under way (`typing`: a letter within [`TYPEAHEAD_MS`]), Space is part of the search, as the
/// APG asks, rather than choosing the item.
///
/// Not NavigationMenu's `menu_key` (navigation_menu.rs), which maps keys on the top-level row (Left and Right move
/// between items, Down opens a panel); the Menubar's equivalent is `menubar_key` (menubar.rs).
pub(crate) fn menu_key(key: &str, in_sub: bool, on_sub_trigger: bool, rtl: bool, typing: bool) -> Option<MenuKey> {
    use MenuKey::*;
    let (forward, back) = if rtl { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
    match key {
        " " if typing => Some(Type),
        "ArrowDown" => Some(Next),
        "ArrowUp" => Some(Previous),
        "Home" => Some(First),
        "End" => Some(Last),
        "Enter" | " " if on_sub_trigger => Some(OpenSub),
        "Enter" | " " => Some(Activate),
        "Escape" => Some(Close),
        "Tab" => Some(Tab),
        k if k == forward && on_sub_trigger => Some(OpenSub),
        k if k == back && in_sub => Some(CloseSub),
        k if k.chars().count() == 1 => Some(Type),
        _ => None,
    }
}

/// The item to focus after `key`, skipping `disabled` ones and wrapping at both ends; from nothing focused, Down
/// goes to the first and Up to the last. `None` when no item can take focus. DropdownMenu passes its items in
/// document order, read from the DOM when the key is pressed; the Menubar passes its own item data, with separators
/// counted as disabled.
///
/// Not NavigationMenu's `menu_step` (navigation_menu.rs), which is the open/close state machine of its panels.
pub(crate) fn menu_step(disabled: &[bool], current: Option<usize>, key: MenuKey) -> Option<usize> {
    let n = disabled.len();
    let enabled = |i: &usize| !disabled[*i];
    let current = current.filter(|&i| i < n);
    match (key, current) {
        (MenuKey::First, _) | (MenuKey::Next, None) => (0..n).find(enabled),
        (MenuKey::Last, _) | (MenuKey::Previous, None) => (0..n).rev().find(enabled),
        (MenuKey::Next, Some(i)) => (1..=n).map(|k| (i + k) % n).find(enabled),
        (MenuKey::Previous, Some(i)) => (1..=n).map(|k| (i + n - k) % n).find(enabled),
        (_, current) => current,
    }
}

/// How long typeahead keeps the letters typed so far: after a longer pause the next letter starts a new search.
pub(crate) const TYPEAHEAD_MS: f64 = 500.0;

/// The typeahead search after `key`, given the letters typed `so_far`, the last at `at` and now `now` (in ms): a
/// pause longer than [`TYPEAHEAD_MS`] starts again.
pub(crate) fn typeahead_buffer(so_far: &str, at: f64, now: f64, key: &str) -> String {
    if now - at > TYPEAHEAD_MS {
        key.to_string()
    } else {
        format!("{so_far}{key}")
    }
}

/// The item typeahead lands on: the next enabled label after the `current` one that starts with `buffer` (ignoring
/// case), wrapping; one letter typed again cycles through the labels that start with it, round to `current` itself.
/// The Select's search, with disabled items left out.
pub(crate) fn menu_type_ahead(labels: &[&str], disabled: &[bool], current: Option<usize>, buffer: &str) -> Option<usize> {
    let shown: Vec<&str> = labels.iter().zip(disabled).map(|(l, d)| if *d { "" } else { *l }).collect();
    let last = shown.len().checked_sub(1)?;
    // With nothing focused, start from the last so that the search begins at the top.
    type_ahead(&shown, current.unwrap_or(last), buffer)
}

/// Focus the element `id` as soon as it can take focus (it is shown and visible), for up to 30 frames. In the
/// browser it starts a frame later (callers try [`focus_now`] first, or wait for a render); off the browser, where
/// nothing can focus inside the handler, it tries at once, so a quick next key lands on the new element.
///
/// Not the Menubar's `focus_script(id, wait)` (menubar.rs), which also reports whether focus landed, nor Popover's
/// `focus_script` (popover.rs), which puts focus back on a popover's trigger.
pub(crate) fn focus_script(id: &str) -> String {
    let first = if cfg!(target_arch = "wasm32") { "requestAnimationFrame(go)" } else { "go()" };
    format!(
        "(() => {{ let n = 30; const go = () => {{ const e = document.getElementById('{id}'); \
         if (e && e.getClientRects().length && getComputedStyle(e).visibility === 'visible') return e.focus(); \
         if (n-- > 0) requestAnimationFrame(go); }}; {first}; }})()",
        id = js_str(id)
    )
}

/// Focus the element `id` at once, inside the key or pointer handler, and say whether it took focus. An item of an
/// open menu does, so the next key goes to it even when keys come faster than frames; an item of a menu that is
/// still opening (hidden until it renders) does not, and the caller's script waits for it. Off the browser, never.
pub(crate) fn focus_now(id: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let document = web_sys::window().and_then(|w| w.document());
        let element = document.as_ref().and_then(|d| d.get_element_by_id(id)).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
        if let (Some(document), Some(element)) = (document, element) {
            let _ = element.focus();
            return document.active_element().is_some_and(|a| a == *element);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = id;
    false
}

/// Whether the element `id` is laid out right to left, so the arrows mirror. The Menubar, TreeView, Rating and
/// Resizable share it. In the browser it is read from the computed style when a key is pressed (so a `dir` set or
/// changed later counts). Off the browser it cannot be read inside the handler: it is the direction read once from
/// the webview ([`use_direction`] reads it on mount; an id read nowhere yet is read now and is left to right until
/// the answer comes), and a `dir` changed later is not seen.
pub(crate) fn is_rtl(id: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(w) = web_sys::window() {
            let el = w.document().and_then(|d| d.get_element_by_id(id));
            if let Some(Ok(Some(style))) = el.map(|el| w.get_computed_style(&el)) {
                return style.get_property_value("direction").is_ok_and(|d| d == "rtl");
            }
        }
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let (rtl, read) = DIRECTIONS.with_borrow_mut(|d| d.lookup(id));
        if let Some(read) = read {
            let (id, script) = (id.to_string(), direction_script(id));
            spawn(async move {
                // An eval sent while the page is still starting up may fail, and the element may not be there yet
                // (`null`): try a few times before leaving it to the next key.
                for _ in 0..DIRECTION_TRIES {
                    if let Ok(Some(rtl)) = document::eval(&script).join::<Option<bool>>().await {
                        if DIRECTIONS.with_borrow_mut(|d| d.learn(&id, read, rtl)) {
                            document::eval(&direction_mark_script(&id, rtl));
                        }
                        return;
                    }
                }
                DIRECTIONS.with_borrow_mut(|d| d.abandon(&id, read));
            });
        }
        rtl
    }
}

/// Read the direction of the element `id` (the component's root) from the webview once it is mounted, so the first
/// key already mirrors; forget it when the component goes, as scope-made ids are reused. An empty `id` reads nothing
/// (the hooks still run, so their order stays the same). In the browser, nothing.
pub(crate) fn use_direction(id: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let (read, gone) = (id.to_string(), id.to_string());
        use_effect(move || {
            if read.is_empty() {
                return;
            }
            DIRECTIONS.with_borrow_mut(|d| d.forget(&read));
            is_rtl(&read);
        });
        use_drop(move || DIRECTIONS.with_borrow_mut(|d| d.forget(&gone)));
    }
    #[cfg(target_arch = "wasm32")]
    let _ = id;
}

/// How many times a direction read is sent before it is left to the next key.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
const DIRECTION_TRIES: usize = 5;

/// Says whether the element `id` is laid out right to left, or `null` when it is not in the page. On mount the page's
/// edits and this script reach the webview separately, so it looks again every 50ms for up to two seconds (timers,
/// not frames, which a window that is not shown yet may not draw).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn direction_script(id: &str) -> String {
    format!(
        "const e = await new Promise((r) => {{ let n = 40; const go = () => {{ const e = document.getElementById('{}'); \
         if (e || n-- <= 0) r(e); else setTimeout(go, 50); }}; go(); }}); return e ? getComputedStyle(e).direction === 'rtl' : null;",
        js_str(id)
    )
}

/// Marks the element `id` with the direction Rust now holds for it (`data-direction`, off the browser only), so a
/// check in the webview can wait for the answer instead of guessing how long it takes.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn direction_mark_script(id: &str, rtl: bool) -> String {
    format!("document.getElementById('{}')?.setAttribute('data-direction', '{}');", js_str(id), if rtl { "rtl" } else { "ltr" })
}

/// What is known of one element's direction off the browser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
enum Direction {
    /// A read is under way; its answer counts only if it carries this number.
    Reading(u64),
    Known(bool),
}

/// The directions read off the browser, by element id, and the number the next read gets.
#[derive(Default)]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
struct Directions(std::collections::HashMap<String, Direction>, u64);

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
impl Directions {
    /// Whether `id` is known to be right to left, and the number of a read to start (`None` when its direction is
    /// known or a read is under way).
    fn lookup(&mut self, id: &str) -> (bool, Option<u64>) {
        match self.0.get(id) {
            Some(Direction::Known(rtl)) => (*rtl, None),
            Some(Direction::Reading(_)) => (false, None),
            None => {
                self.1 += 1;
                self.0.insert(id.to_string(), Direction::Reading(self.1));
                (false, Some(self.1))
            }
        }
    }

    /// Take the answer of read `read`, and say whether it counted: not when `id` was forgotten since (it unmounted)
    /// or another read has taken its place.
    fn learn(&mut self, id: &str, read: u64, rtl: bool) -> bool {
        let current = self.0.get_mut(id).filter(|d| **d == Direction::Reading(read));
        current.map(|d| *d = Direction::Known(rtl)).is_some()
    }

    /// Read `read` failed: forget `id` if that read is still the one under way, so the next key tries again.
    fn abandon(&mut self, id: &str, read: u64) {
        if self.0.get(id) == Some(&Direction::Reading(read)) {
            self.0.remove(id);
        }
    }

    fn forget(&mut self, id: &str) {
        self.0.remove(id);
    }
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static DIRECTIONS: std::cell::RefCell<Directions> = std::cell::RefCell::default();
}

#[cfg(test)]
mod tests {
    use super::*;
    use MenuKey::*;

    #[test]
    fn the_arrows_home_and_end_move_enter_and_space_activate_escape_and_tab_close() {
        for (key, want) in [("ArrowDown", Next), ("ArrowUp", Previous), ("Home", First), ("End", Last), ("Enter", Activate), (" ", Activate), ("Escape", Close), ("Tab", Tab)] {
            assert_eq!(menu_key(key, false, false, false, false), Some(want), "{key}");
            assert_eq!(menu_key(key, true, false, false, false), Some(want), "{key} in a submenu");
        }
        for key in ["F5", "Shift", "Esc", "PageDown", "Backspace"] {
            assert_eq!(menu_key(key, false, false, false, false), None, "{key} is left alone");
        }
    }

    #[test]
    fn letters_search_and_space_activates_unless_a_search_is_under_way() {
        assert_eq!(menu_key("d", false, false, false, false), Some(Type));
        assert_eq!(menu_key("É", false, false, false, false), Some(Type), "one character, not one byte");
        assert_eq!(menu_key(" ", false, false, false, false), Some(Activate));
        assert_eq!(menu_key(" ", false, false, false, true), Some(Type), "during a search Space is part of it (APG)");
        assert_eq!(menu_key(" ", true, true, false, true), Some(Type), "even on a submenu's item");
        assert_eq!(menu_key("Enter", false, false, false, true), Some(Activate), "Enter still chooses");
        assert_eq!(typeahead_buffer("save", 1000.0, 1100.0, " "), "save ");
        assert_eq!(menu_type_ahead(&["Save", "Save as", "Share"], &[false; 3], Some(0), "save "), Some(1), "a space narrows it");
    }

    #[test]
    fn right_opens_a_submenu_from_its_item_and_left_closes_it_swapped_right_to_left() {
        assert_eq!(menu_key("ArrowRight", false, true, false, false), Some(OpenSub));
        assert_eq!(menu_key("Enter", false, true, false, false), Some(OpenSub), "Enter on a submenu's item opens it too");
        assert_eq!(menu_key(" ", false, true, false, false), Some(OpenSub));
        assert_eq!(menu_key("ArrowRight", false, false, false, false), None, "no submenu to open");
        assert_eq!(menu_key("ArrowLeft", true, false, false, false), Some(CloseSub));
        assert_eq!(menu_key("ArrowLeft", false, false, false, false), None, "the top menu has nothing to go back to");
        assert_eq!(menu_key("ArrowLeft", false, true, true, false), Some(OpenSub), "right to left the submenu opens to the left");
        assert_eq!(menu_key("ArrowRight", true, false, true, false), Some(CloseSub));
        assert_eq!(menu_key("ArrowRight", true, false, false, false), None);
    }

    #[test]
    fn moving_wraps_and_skips_disabled_items() {
        let d = [false, true, false, false, true];
        assert_eq!(menu_step(&d, Some(0), Next), Some(2), "skips the disabled one");
        assert_eq!(menu_step(&d, Some(3), Next), Some(0), "wraps past the last enabled item");
        assert_eq!(menu_step(&d, Some(0), Previous), Some(3), "and the other way");
        assert_eq!(menu_step(&d, Some(2), Previous), Some(0));
        assert_eq!(menu_step(&d, Some(2), First), Some(0));
        assert_eq!(menu_step(&d, Some(0), Last), Some(3), "the last enabled item");
        assert_eq!(menu_step(&d, None, Next), Some(0), "from nothing, Down goes to the first");
        assert_eq!(menu_step(&d, None, Previous), Some(3), "and Up to the last");
        assert_eq!(menu_step(&[true, true], Some(0), Next), None, "every item disabled");
        assert_eq!(menu_step(&[], None, First), None, "no items");
        assert_eq!(menu_step(&[false], Some(0), Next), Some(0), "one item stays put");
        assert_eq!(menu_step(&d, Some(9), Next), Some(0), "an index past the end starts again");
        assert_eq!(menu_step(&d, Some(1), Activate), Some(1), "other keys keep the item");
    }

    #[test]
    fn the_typeahead_buffer_grows_while_typing_and_starts_again_after_a_pause() {
        assert_eq!(typeahead_buffer("", 0.0, 1000.0, "d"), "d");
        assert_eq!(typeahead_buffer("d", 1000.0, 1200.0, "u"), "du");
        assert_eq!(typeahead_buffer("du", 1200.0, 1200.0 + TYPEAHEAD_MS, "p"), "dup", "exactly the pause still counts");
        assert_eq!(typeahead_buffer("du", 1200.0, 1201.0 + TYPEAHEAD_MS, "a"), "a", "a longer pause starts again");
    }

    #[test]
    fn typing_finds_the_next_enabled_label_that_starts_with_it() {
        let labels = ["Edit", "Duplicate", "Delete", "Download", "Archive"];
        let d = [false, false, true, false, false];
        assert_eq!(menu_type_ahead(&labels, &d, Some(0), "d"), Some(1));
        assert_eq!(menu_type_ahead(&labels, &d, Some(1), "d"), Some(3), "the same letter cycles on, past the disabled Delete");
        assert_eq!(menu_type_ahead(&labels, &d, Some(3), "d"), Some(1), "and wraps");
        assert_eq!(menu_type_ahead(&labels, &d, Some(0), "dow"), Some(3), "more letters narrow it");
        assert_eq!(menu_type_ahead(&labels, &d, Some(0), "DE"), None, "Delete is disabled, case is ignored");
        assert_eq!(menu_type_ahead(&labels, &d, None, "e"), Some(0), "with nothing focused it starts at the top");
        assert_eq!(menu_type_ahead(&labels, &d, Some(0), "z"), None);
        assert_eq!(menu_type_ahead(&labels, &d, Some(0), ""), None);
        assert_eq!(menu_type_ahead(&[], &[], None, "a"), None);
    }

    #[test]
    fn the_focus_script_escapes_the_id_and_waits_for_the_item_to_show() {
        let focus = focus_script("x\ny");
        assert!(focus.contains(r"getElementById('x\ny')") && focus.contains("requestAnimationFrame") && focus.contains(".focus()"), "{focus}");
        assert!(focus.contains("visibility"), "it waits until the item can take focus: {focus}");
    }

    #[test]
    fn one_letter_wraps_round_to_the_focused_item_itself() {
        // The Menubar's one-letter search: the only match is the focused item, so it stays there.
        assert_eq!(menu_type_ahead(&["Cut", "Paste"], &[false, false], Some(0), "c"), Some(0));
        assert_eq!(menu_type_ahead(&["Cut", "Paste"], &[false, false], Some(9), "p"), Some(1), "an index past the end wraps");
    }

    #[test]
    fn first_and_last_find_the_ends_and_a_lone_item_stays_put() {
        // The Menubar's moves: a separator and a disabled item are both not focusable.
        let blocked = [true, false, true, false, true];
        assert_eq!(menu_step(&blocked, None, MenuKey::First), Some(1), "the first focusable item");
        assert_eq!(menu_step(&blocked, Some(1), MenuKey::Last), Some(3), "the last one");
        assert_eq!(menu_step(&[true, false, true], Some(1), MenuKey::Next), Some(1), "the only one stays put");
        assert_eq!(menu_step(&[true, false, true], Some(1), MenuKey::Previous), Some(1));
        assert_eq!(menu_step(&[true, true], None, MenuKey::First), None, "nothing to focus");
    }

    #[test]
    fn off_the_browser_focus_never_lands_at_once() {
        assert!(!focus_now("anything"), "so the caller falls back to the script");
    }

    #[test]
    fn off_the_browser_the_direction_is_read_once_and_left_to_right_until_known() {
        let mut d = Directions::default();
        let (rtl, read) = d.lookup("bar");
        assert!(!rtl && read.is_some(), "unknown: left to right, and read it");
        assert_eq!(d.lookup("bar"), (false, None), "a read under way is not started again");
        assert!(d.learn("bar", read.unwrap(), true));
        assert_eq!(d.lookup("bar"), (true, None), "then the answer, without another read");
        assert!(d.lookup("tree").1.is_some(), "each element on its own");
        d.forget("bar");
        assert!(d.lookup("bar").1.is_some(), "forgotten (unmounted, or the read failed): read again");
    }

    #[test]
    fn a_read_that_answers_after_its_element_was_forgotten_is_dropped() {
        let mut d = Directions::default();
        let old = d.lookup("bar").1.unwrap();
        d.forget("bar");
        assert!(!d.learn("bar", old, true), "unmounted while reading: the late answer does not bring it back");
        assert!(!d.lookup("bar").0);
        let new = d.lookup("bar").1;
        assert_eq!(new, None, "the lookup above started a fresh read");
        d.forget("bar");
        let fresh = d.lookup("bar").1.unwrap();
        assert!(!d.learn("bar", old, true), "an answer from an older read is not this one's");
        assert!(d.learn("bar", fresh, false) && !d.learn("bar", fresh, true), "and an answer counts once");
        assert_eq!(d.lookup("bar"), (false, None));
        d.abandon("bar", old);
        assert_eq!(d.lookup("bar"), (false, None), "a failed old read leaves a known entry alone");
        d.forget("bar");
        let failing = d.lookup("bar").1.unwrap();
        d.abandon("bar", failing);
        assert!(d.lookup("bar").1.is_some(), "its own failed read is tried again");
    }

    #[test]
    fn the_direction_script_escapes_and_waits() {
        let script = direction_script("a'b");
        assert!(script.contains(r"getElementById('a\'b')") && script.contains("direction === 'rtl'") && script.starts_with("const e"), "{script}");
        // The page's edits and the scripts reach the webview separately, so a just-mounted element may not be there yet.
        assert!(script.contains("setTimeout(go, 50)") && script.contains("n-- <= 0"), "it waits a while for the element: {script}");
        assert!(script.ends_with("return e ? getComputedStyle(e).direction === 'rtl' : null;"), "a missing element is not read as left to right: {script}");
        assert_eq!(direction_mark_script("a'b", true), r"document.getElementById('a\'b')?.setAttribute('data-direction', 'rtl');");
        assert!(direction_mark_script("x", false).contains("'ltr'"));
    }

    #[test]
    fn off_the_browser_the_focus_script_tries_at_once_then_waits_for_frames() {
        let focus = focus_script("x");
        assert!(focus.ends_with("}; go(); })()") && focus.contains("requestAnimationFrame(go)"), "{focus}");
    }
}
