//! What the menus share: typeahead over item labels and moving DOM focus to an item. DropdownMenu (and ContextMenu,
//! through it) and the Menubar use both; TreeView, Rating and Dropzone reuse the pieces through dropdown_menu.rs.
//! NavigationMenu's top-level row moves one item at a time and has no typeahead, so it keeps its own `focus`. The
//! right-to-left check for arrow keys, [`is_rtl`], is here too, for the Menubar, TreeView and Rating.

use super::popover::js_str;
use super::select::type_ahead;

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

/// Focus the element `id` as soon as it can take focus (it is shown and visible), for up to 30 frames.
///
/// Not the Menubar's `focus_script(id, wait)` (menubar.rs), which also reports whether focus landed, nor Popover's
/// `focus_script` (popover.rs), which puts focus back on a popover's trigger.
pub(crate) fn focus_script(id: &str) -> String {
    format!(
        "(() => {{ let n = 30; const go = () => {{ const e = document.getElementById('{id}'); \
         if (e && e.getClientRects().length && getComputedStyle(e).visibility === 'visible') return e.focus(); \
         if (n-- > 0) requestAnimationFrame(go); }}; requestAnimationFrame(go); }})()",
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

/// Whether the element `id` is laid out right to left, read from its computed style when a key is pressed (so a `dir`
/// set or changed later counts), so the arrows mirror. The Menubar, TreeView and Rating share it. Off the browser,
/// never.
pub(crate) fn is_rtl(id: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        let el = w.document().and_then(|d| d.get_element_by_id(id));
        if let Some(Ok(Some(style))) = el.map(|el| w.get_computed_style(&el)) {
            return style.get_property_value("direction").is_ok_and(|d| d == "rtl");
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = id;
    false
}

#[cfg(test)]
mod tests {
    // The typeahead and focus_script tests that came with the code from DropdownMenu stay in dropdown_menu.rs, which
    // re-exports these helpers; these cover what the Menubar now relies on.
    use super::*;

    #[test]
    fn one_letter_wraps_round_to_the_focused_item_itself() {
        // The Menubar's one-letter search: the only match is the focused item, so it stays there.
        assert_eq!(menu_type_ahead(&["Cut", "Paste"], &[false, false], Some(0), "c"), Some(0));
        assert_eq!(menu_type_ahead(&["Cut", "Paste"], &[false, false], Some(9), "p"), Some(1), "an index past the end wraps");
    }

    #[test]
    fn off_the_browser_focus_never_lands_at_once() {
        assert!(!focus_now("anything"), "so the caller falls back to the script");
    }

    #[test]
    fn off_the_browser_nothing_runs_right_to_left() {
        assert!(!is_rtl("anything"));
    }
}
