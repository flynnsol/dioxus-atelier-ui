//! DropdownMenu: a button that opens a menu of actions, on the WAI-ARIA menu button pattern, with roving focus,
//! typeahead, checkable items, labelled groups and one level of submenus.
//!
//! Focus is roving focus with real DOM focus (not `aria-activedescendant`): every item is `tabindex="-1"` except
//! the focused one, which is `tabindex="0"`, and the arrow keys, typeahead and the pointer move DOM focus from item
//! to item. A screen reader then follows focus without any extra wiring, and Tab from an item leaves the menu.
//!
//! The menu logic (the [`MenuRoot`] and [`MenuList`] contexts, the item, group, separator and submenu parts and
//! [`menu_key`]) is shared with ContextMenu, which opens the same parts at the pointer.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::{current_scope_id, Task};
use dioxus::prelude::*;

use super::input::non_empty;
use super::navigation_menu::{panel_place, GUTTER};
use super::popover::{focus_back_script, js_str, keep_clear_script, outside_press_script, popover_flip, stop_listening, Listening, PopoverPlacement, PopoverRect};
use super::select::{now_ms, type_ahead};

/// How long typeahead keeps the letters typed so far: after a longer pause the next letter starts a new search.
pub(crate) const TYPEAHEAD_MS: f64 = 500.0;
/// The space between a menu and its trigger, in CSS pixels (`--space-2`).
const GAP: f64 = 8.0;

/// What a key means in a menu.
///
/// Not NavigationMenu's `MenuKey` (navigation_menu.rs), which moves between the top-level links and triggers of a
/// header row, nor the Menubar's `MenubarKey` (menubar.rs), which also moves between the bar's menus: this one is for
/// a vertical `role="menu"` with submenus and typeahead.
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
/// goes to the first and Up to the last. `None` when no item can take focus. The items are the menu's, in document
/// order, read from the DOM when the key is pressed.
///
/// Not NavigationMenu's `menu_step` (navigation_menu.rs), which is the open/close state machine of its panels; the
/// Menubar's item moves are `step_enabled` in menubar.rs, which works on its own item data rather than the DOM.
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
/// case), wrapping; one letter typed again cycles through the labels that start with it. The Select's search, with
/// disabled items left out. The Menubar's `typeahead` (menubar.rs) matches one character only, without a buffer.
pub(crate) fn menu_type_ahead(labels: &[&str], disabled: &[bool], current: Option<usize>, buffer: &str) -> Option<usize> {
    let shown: Vec<&str> = labels.iter().zip(disabled).map(|(l, d)| if *d { "" } else { *l }).collect();
    let last = shown.len().checked_sub(1)?;
    // With nothing focused, start from the last so that the search begins at the top.
    type_ahead(&shown, current.unwrap_or(last), buffer)
}

/// On a closed menu's trigger, Down opens it at the first item and Up at the last; Enter and Space click it.
pub(crate) fn trigger_key(key: &str) -> Option<MenuKey> {
    match key {
        "ArrowDown" => Some(MenuKey::First),
        "ArrowUp" => Some(MenuKey::Last),
        _ => None,
    }
}

/// Which side of its trigger a [`DropdownMenu`] opens on; it flips to the other when there is no room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropdownMenuPlacement {
    #[default]
    Bottom,
    Top,
}

impl DropdownMenuPlacement {
    fn slug(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Top => "top",
        }
    }
}

/// Where a menu `width` by `height` opens from 48rem: the side (`placement`, or the other when only that has room)
/// and its shift along the inline axis from the trigger's start edge, so it stays 16px inside a viewport `vw` wide.
pub(crate) fn menu_place(placement: DropdownMenuPlacement, trigger: PopoverRect, width: f64, height: f64, vw: f64, vh: f64, rtl: bool) -> (DropdownMenuPlacement, f64) {
    let rect = |width, height| PopoverRect { x: 0.0, y: 0.0, width, height };
    let preferred = match placement {
        DropdownMenuPlacement::Bottom => PopoverPlacement::Bottom,
        DropdownMenuPlacement::Top => PopoverPlacement::Top,
    };
    let side = match popover_flip(preferred, trigger, rect(width, height), rect(vw, vh), GAP, rtl) {
        PopoverPlacement::Top => DropdownMenuPlacement::Top,
        _ => DropdownMenuPlacement::Bottom,
    };
    let start = if rtl { vw - GUTTER - (trigger.x + trigger.width) } else { trigger.x - GUTTER };
    (side, panel_place(start, width, vw - 2.0 * GUTTER).0)
}

/// Focus the element `id` as soon as it can take focus (it is shown and visible), for up to 30 frames.
///
/// Not the Menubar's `focus_script(id, wait)` (menubar.rs), which waits on its own popup's state, nor Popover's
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
/// still opening (hidden until it renders) does not, and [`focus_script`] waits for it. Off the browser, never.
/// The Menubar has its own `focus_now` (menubar.rs) doing the same; one could serve both.
fn focus_now(id: &str) -> bool {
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

/// Whether the mouse has really moved over the menu whose top panel is `panel` since it opened: the open script marks
/// the panel (`data-pointer="moved"`) on the first `pointermove` with a movement. Until then hover does nothing, so a
/// menu that opens under a resting pointer (from the keyboard, say) keeps focus on its first item: Firefox sends a
/// pointer event to the item that appears under the pointer. Off the browser, never.
fn pointer_moved(panel: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let panel = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(panel));
        panel.and_then(|p| p.get_attribute("data-pointer")).as_deref() == Some("moved")
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = panel;
        false
    }
}

/// Forget any earlier pointer movement on the menu panel `p` (a JS variable) and mark the first real one; see
/// [`pointer_moved`]. Shared with ContextMenu.
pub(crate) const TRACK_POINTER: &str = "delete p.dataset.pointer; p.onpointermove = (e) => { if (e.movementX || e.movementY) p.dataset.pointer = 'moved'; };";

/// On opening: on a phone (when the CSS makes the menu a fixed sheet) keep the trigger in sight and send `[rtl]`;
/// from 48rem send the trigger's box, the menu's size, the viewport and `rtl`; later, send `[]` on the first press
/// outside the menu.
fn open_script(id: &str) -> String {
    let menu = format!("{id}-menu");
    format!(
        "(() => {{ const w = document.getElementById('{w}'), t = document.getElementById('{t}'), p = document.getElementById('{p}'); \
         if (!w || !t || !p) return; {clear}; {TRACK_POINTER} const rtl = getComputedStyle(w).direction === 'rtl' ? 1 : 0; \
         if (getComputedStyle(p).position === 'fixed') return dioxus.send([rtl]); const r = t.getBoundingClientRect(); \
         dioxus.send([r.left, r.top, r.width, r.height, p.offsetWidth, p.offsetHeight, document.documentElement.clientWidth, innerHeight, rtl]); }})(); {outside}",
        w = js_str(id),
        t = js_str(&format!("{id}-trigger")),
        p = js_str(&menu),
        clear = keep_clear_script(id, ".dropdown-menu-trigger", &menu),
        outside = outside_press_script(id, "[]"),
    )
}

/// From 48rem, send a submenu's item box, the submenu's size and the viewport; on a phone, where it opens in place,
/// send `[]`.
fn sub_place_script(trigger: &str, panel: &str) -> String {
    format!(
        "(() => {{ const t = document.getElementById('{t}'), p = document.getElementById('{p}'); \
         if (!t || !p || !matchMedia('(min-width: 48rem)').matches) return dioxus.send([]); const r = t.getBoundingClientRect(); \
         dioxus.send([r.left, r.top, r.width, r.height, p.offsetWidth, p.offsetHeight, document.documentElement.clientWidth, innerHeight]); }})()",
        t = js_str(trigger),
        p = js_str(panel),
    )
}

/// The whole menu, shared by every part of it: whether it is open, where focus goes back to, and who to tell.
#[derive(Clone)]
pub(crate) struct MenuRoot {
    pub open: Signal<bool>,
    /// Right to left, measured on opening: Left and Right swap for submenus.
    pub rtl: Rc<Cell<bool>>,
    /// The element focus returns to: the trigger, or a context menu's target.
    pub back: String,
    /// The top menu's id.
    pub panel: String,
    /// A root element whose `menuBack` property (set by its open script) holds the element that had focus before
    /// the menu opened, which focus goes back to first; `None` for the DropdownMenu, whose trigger is always it.
    pub restore: Option<String>,
    pub onopenchange: EventHandler<bool>,
}

/// Put focus back when it is in `panel` (after a press outside it has gone elsewhere): on the element remembered on
/// `restore`'s root (`menuBack`) while it is still in the page and can take focus, else on `back`.
pub(crate) fn return_focus_script(panel: &str, back: &str, restore: Option<&str>) -> String {
    let remembered = restore.map_or("null".to_string(), |r| format!("document.getElementById('{}')?.menuBack", js_str(r)));
    format!(
        "(() => {{ if (!document.getElementById('{panel}')?.contains(document.activeElement)) return; const b = {remembered}; \
         if (b && b.isConnected && b !== document.body) {{ b.focus(); if (document.activeElement === b) return; }} \
         document.getElementById('{back}')?.focus(); }})()",
        panel = js_str(panel),
        back = js_str(back),
    )
}

impl MenuRoot {
    /// Open or close the menu and tell the owner, if that changes it.
    pub(crate) fn set_open(&self, open: bool) {
        let mut state = self.open;
        if *state.peek() != open {
            state.set(open);
            self.onopenchange.call(open);
        }
    }

    /// Close every menu; with `back`, first put focus back where it came from (it is in the menu, which hides).
    pub(crate) fn close(&self, back: bool) {
        if back {
            if self.restore.is_none() {
                document::eval(&focus_back_script(&self.panel, &self.back));
            } else {
                document::eval(&return_focus_script(&self.panel, &self.back, self.restore.as_deref()));
            }
        }
        self.set_open(false);
    }
}

/// The selector for a menu's own items, relative to its `role="menu"` element: direct items, items in a group, and
/// submenu items, but not the items inside a submenu.
const OWN_ITEMS: &str = ":scope > [role^=menuitem], :scope > [role=group] > [role^=menuitem], :scope > .dropdown-menu-sub > [role^=menuitem], :scope > [role=group] > .dropdown-menu-sub > [role^=menuitem]";

/// One of a menu's items as the keys see it: its number (the `n` of its `{menu}-item-{n}` id), its label and whether
/// it is disabled.
pub(crate) type OrderedItem = (usize, String, bool);

/// The menu `menu`'s own items in document order, read from the DOM when a key is pressed, so items that are
/// rendered conditionally, reordered or keyed are always counted where they are. Off the browser, none.
fn dom_items(menu: &str) -> Vec<OrderedItem> {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let prefix = format!("{menu}-item-");
        let panel = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(menu));
        let Some(nodes) = panel.and_then(|p| p.query_selector_all(OWN_ITEMS).ok()) else { return Vec::new() };
        (0..nodes.length())
            .filter_map(|k| nodes.item(k)?.dyn_into::<web_sys::Element>().ok())
            .filter_map(|e| {
                let n = e.id().strip_prefix(&prefix)?.parse().ok()?;
                let label = e.query_selector(".dropdown-menu-item-label").ok().flatten().and_then(|l| l.text_content()).unwrap_or_default();
                Some((n, label, e.get_attribute("aria-disabled").as_deref() == Some("true")))
            })
            .collect()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (menu, OWN_ITEMS);
        Vec::new()
    }
}

/// The number of the item `key` lands on, given the items in document `order` and the focused one's number
/// (`active`, which may name an item that has since gone: then it counts as nothing focused).
pub(crate) fn order_step(order: &[OrderedItem], active: Option<usize>, key: MenuKey) -> Option<usize> {
    let disabled: Vec<bool> = order.iter().map(|o| o.2).collect();
    let current = active.and_then(|a| order.iter().position(|o| o.0 == a));
    menu_step(&disabled, current, key).map(|p| order[p].0)
}

/// The number of the item a typeahead `buffer` lands on, given the items in document `order` and the focused one's
/// number (`active`).
pub(crate) fn order_type_ahead(order: &[OrderedItem], active: Option<usize>, buffer: &str) -> Option<usize> {
    let labels: Vec<&str> = order.iter().map(|o| o.1.as_str()).collect();
    let disabled: Vec<bool> = order.iter().map(|o| o.2).collect();
    let current = active.and_then(|a| order.iter().position(|o| o.0 == a));
    menu_type_ahead(&labels, &disabled, current, buffer).map(|p| order[p].0)
}

/// One menu, the top one or a submenu, provided as a context to its items. Each item takes a number for its id when
/// it first renders; the order the keys and typeahead follow is read from the DOM when a key is pressed, so items may
/// be rendered conditionally, reordered or keyed.
#[derive(Clone)]
pub(crate) struct MenuList {
    /// The `role="menu"` element's id; item `n` is `{id}-item-{n}`.
    pub id: String,
    /// The next item number: numbers are never reused, so ids stay unique as items come and go.
    next: Rc<Cell<usize>>,
    /// The focused item's number (the item with `tabindex="0"`).
    pub active: Signal<Option<usize>>,
    typed: Signal<(String, f64)>,
    /// The number of the item whose submenu is open.
    pub open_sub: Signal<Option<usize>>,
    /// For a submenu: its parent menu and the number of its item there.
    parent: Option<(Rc<MenuList>, usize)>,
    pub root: MenuRoot,
}

/// Make a menu's [`MenuList`] and provide it to the items rendered inside this component.
pub(crate) fn use_menu_list(id: String, parent: Option<(MenuList, usize)>, root: MenuRoot) -> MenuList {
    let active = use_signal(|| None);
    let typed = use_signal(|| (String::new(), f64::NEG_INFINITY));
    let open_sub = use_signal(|| None);
    use_context_provider(|| MenuList { id, next: Rc::default(), active, typed, open_sub, parent: parent.map(|(p, i)| (Rc::new(p), i)), root })
}

impl MenuList {
    pub(crate) fn item_id(&self, i: usize) -> String {
        format!("{}-item-{i}", self.id)
    }

    fn take_number(&self) -> usize {
        self.next.replace(self.next.get() + 1)
    }

    /// Whether a typeahead search is under way: a letter typed within [`TYPEAHEAD_MS`].
    fn typing(&self) -> bool {
        let (so_far, at) = self.typed.peek().clone();
        !so_far.is_empty() && now_ms() - at <= TYPEAHEAD_MS
    }

    /// Focus item `i`, closing another item's submenu.
    pub(crate) fn focus(&self, i: usize) {
        let mut sub = self.open_sub;
        if sub.peek().is_some_and(|s| s != i) {
            sub.set(None);
        }
        let mut active = self.active;
        if *active.peek() != Some(i) {
            active.set(Some(i));
        }
        let id = self.item_id(i);
        if !focus_now(&id) {
            document::eval(&focus_script(&id));
        }
    }

    /// Focus the item `key` (First or Last) lands on, from nothing focused.
    pub(crate) fn focus_end(&self, key: MenuKey) {
        if let Some(i) = order_step(&dom_items(&self.id), None, key) {
            self.focus(i);
        }
    }

    /// Forget the focused item and close any submenu, once the menu has closed.
    pub(crate) fn reset(&self) {
        let (mut active, mut sub) = (self.active, self.open_sub);
        if active.peek().is_some() {
            active.set(None);
        }
        if sub.peek().is_some() {
            sub.set(None);
        }
    }

    /// For a submenu: close it and focus its item in the parent menu.
    fn close_sub(&self) {
        if let Some((parent, i)) = &self.parent {
            let mut sub = parent.open_sub;
            sub.set(None);
            parent.focus(*i);
        }
    }

    /// The menu's keys: the arrows, Home and End move, letters (and Space during a search) search, Escape closes this
    /// menu, Left closes a submenu, Tab closes everything. Items handle Enter, Space and Right themselves.
    pub(crate) fn keydown(&self, e: &KeyboardEvent) {
        let in_sub = self.parent.is_some();
        if in_sub {
            // A submenu's keys are its own; they must not move the parent menu too.
            e.stop_propagation();
        }
        let m = e.modifiers();
        if m.ctrl() || m.meta() || m.alt() {
            return;
        }
        let key = e.key().to_string();
        let Some(action) = menu_key(&key, in_sub, false, self.root.rtl.get(), self.typing()) else { return };
        match action {
            MenuKey::Tab => self.root.close(false),
            MenuKey::Close if !in_sub => {
                e.prevent_default();
                // Escape must not also close a dialog around the menu.
                e.stop_propagation();
                self.root.close(true);
            }
            MenuKey::Close | MenuKey::CloseSub => {
                e.prevent_default();
                self.close_sub();
            }
            MenuKey::Type => {
                let now = now_ms();
                let (so_far, at) = self.typed.peek().clone();
                let buffer = typeahead_buffer(&so_far, at, now, &key);
                let mut typed = self.typed;
                typed.set((buffer.clone(), now));
                // Space is never left to the page (it would scroll), found or not.
                if key == " " {
                    e.prevent_default();
                }
                let active = *self.active.peek();
                if let Some(i) = order_type_ahead(&dom_items(&self.id), active, &buffer) {
                    e.prevent_default();
                    self.focus(i);
                }
            }
            MenuKey::Activate | MenuKey::OpenSub => {}
            step => {
                e.prevent_default();
                // Copy the focused item out first: a read guard held in the `if let` across `focus` would panic.
                let active = *self.active.peek();
                if let Some(i) = order_step(&dom_items(&self.id), active, step) {
                    self.focus(i);
                }
            }
        }
    }
}

/// Number an item of the menu around it: the menu and the item's number, or `None` outside a menu.
fn use_item() -> Option<(MenuList, usize)> {
    let list = try_use_context::<MenuList>();
    let i = use_hook(|| list.as_ref().map(MenuList::take_number));
    list.zip(i)
}

/// What kind of item a [`MenuItem`] is, and whether a checkable one is checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ItemKind {
    Plain,
    Checkbox(bool),
    Radio(bool),
}

/// The one item implementation behind [`DropdownMenuItem`], [`DropdownMenuCheckboxItem`] and
/// [`DropdownMenuRadioItem`].
#[component]
fn MenuItem(label: String, kind: ItemKind, disabled: bool, keep_open: bool, onselect: EventHandler<()>) -> Element {
    let Some((list, i)) = use_item() else { return rsx! {} };
    let focused = (list.active)() == Some(i);
    let (role, checked) = match kind {
        ItemKind::Plain => ("menuitem", None),
        ItemKind::Checkbox(c) => ("menuitemcheckbox", Some(c)),
        ItemKind::Radio(c) => ("menuitemradio", Some(c)),
    };
    let choose = {
        let root = list.root.clone();
        move || {
            if !disabled {
                onselect.call(());
                if !keep_open {
                    root.close(true);
                }
            }
        }
    };
    let (click, key) = (choose.clone(), choose);
    let (hover, keys) = (list.clone(), list.clone());
    rsx! {
        div {
            class: "dropdown-menu-item",
            id: list.item_id(i),
            role,
            tabindex: if focused { "0" } else { "-1" },
            aria_checked: checked.map(|c| c.to_string()),
            aria_disabled: if disabled { Some("true") } else { None },
            onclick: move |_| click(),
            // Moving the mouse over an item focuses it; a menu that opens under a resting pointer does not.
            onpointermove: move |e: PointerEvent| {
                if e.pointer_type() == "mouse" && !disabled && *hover.active.peek() != Some(i) && pointer_moved(&hover.root.panel) {
                    hover.focus(i);
                }
            },
            onkeydown: move |e: KeyboardEvent| {
                if menu_key(&e.key().to_string(), keys.parent.is_some(), false, false, keys.typing()) == Some(MenuKey::Activate) {
                    e.prevent_default();
                    e.stop_propagation();
                    key();
                }
            },
            if checked.is_some() {
                span { class: "dropdown-menu-check", aria_hidden: "true" }
            }
            span { class: "dropdown-menu-item-label", "{label}" }
        }
    }
}

/// An action in a [`DropdownMenu`] (or a ContextMenu), such as `DropdownMenuItem { label: "Rename", onselect }`.
///
/// A `role="menuitem"` 44px row. Click, Enter or Space call `onselect`, then close the menu and put focus back on
/// its trigger. A `disabled` item is `aria-disabled`, muted, skipped by the arrow keys and typeahead, and does
/// nothing when clicked. `label` is its text and what typeahead matches. Outside a menu it renders nothing.
///
/// Items may be rendered conditionally, reordered or keyed: the keys and typeahead follow their order on screen,
/// read when a key is pressed, and an item's id (`{menu}-item-{n}`) is never reused by another.
#[component]
pub fn DropdownMenuItem(
    /// The item's text, also matched by typeahead.
    #[props(into)]
    label: String,
    /// Shown muted, skipped by the keys and inert.
    #[props(default)]
    disabled: bool,
    /// Called when the item is chosen, before the menu closes.
    #[props(default)]
    onselect: EventHandler<()>,
) -> Element {
    rsx! { MenuItem { label, kind: ItemKind::Plain, disabled, keep_open: false, onselect } }
}

/// An on/off setting in a menu, such as `DropdownMenuCheckboxItem { label: "Word wrap", checked, oncheckedchange }`.
///
/// A `role="menuitemcheckbox"` with `aria-checked` and a tick when checked. Choosing it calls `oncheckedchange` with
/// the new state (the owner keeps it); then the menu closes, unless `keep_open`, which leaves it open to change
/// several settings in a row. Like every item it may be rendered conditionally, reordered or keyed (see
/// [`DropdownMenuItem`]).
#[component]
pub fn DropdownMenuCheckboxItem(
    /// The item's text, also matched by typeahead.
    #[props(into)]
    label: String,
    /// Whether it is on.
    checked: bool,
    /// Shown muted, skipped by the keys and inert.
    #[props(default)]
    disabled: bool,
    /// Leave the menu open when it is chosen.
    #[props(default)]
    keep_open: bool,
    /// Gets the new state when the item is chosen.
    #[props(default)]
    oncheckedchange: EventHandler<bool>,
) -> Element {
    rsx! { MenuItem { label, kind: ItemKind::Checkbox(checked), disabled, keep_open, onselect: move |_| oncheckedchange.call(!checked) } }
}

/// One choice of several in a menu, such as `DropdownMenuRadioItem { label: "Name", checked: sort() == "name", onselect }`.
///
/// A `role="menuitemradio"` with `aria-checked` and a dot when checked. Put the choices in a [`DropdownMenuGroup`],
/// which names them; the owner keeps which one is checked, from `onselect`. The menu then closes, unless
/// `keep_open`. Like every item it may be rendered conditionally, reordered or keyed (see [`DropdownMenuItem`]).
#[component]
pub fn DropdownMenuRadioItem(
    /// The item's text, also matched by typeahead.
    #[props(into)]
    label: String,
    /// Whether it is the chosen one.
    checked: bool,
    /// Shown muted, skipped by the keys and inert.
    #[props(default)]
    disabled: bool,
    /// Leave the menu open when it is chosen.
    #[props(default)]
    keep_open: bool,
    /// Called when the item is chosen.
    #[props(default)]
    onselect: EventHandler<()>,
) -> Element {
    rsx! { MenuItem { label, kind: ItemKind::Radio(checked), disabled, keep_open, onselect } }
}

/// A hairline between groups of items in a menu: `role="separator"`, not focusable. It may be rendered
/// conditionally like the items: the keys never count it.
#[component]
pub fn DropdownMenuSeparator() -> Element {
    rsx! { div { class: "dropdown-menu-separator", role: "separator" } }
}

/// A labelled set of items in a menu, such as `DropdownMenuGroup { label: "Sort by", DropdownMenuRadioItem { .. } }`.
///
/// A `role="group"` named by its small muted `label`, which is drawn above the items (and hidden from screen readers
/// on its own, as it is already the group's name). Its items are part of the menu's keys like any other, in their
/// order on screen; the group and its items may be rendered conditionally, reordered or keyed. Outside a menu it
/// renders nothing.
#[component]
pub fn DropdownMenuGroup(
    /// The group's name, shown above its items.
    #[props(into)]
    label: String,
    /// The group's items.
    children: Element,
) -> Element {
    let Some(list) = try_use_context::<MenuList>() else { return rsx! {} };
    let id = format!("{}-group-{}", list.id, current_scope_id().0);
    rsx! {
        div { class: "dropdown-menu-group", role: "group", aria_labelledby: "{id}",
            div { class: "dropdown-menu-label", id: "{id}", aria_hidden: "true", "{label}" }
            {children}
        }
    }
}

/// An item that opens a submenu, such as `DropdownMenuSub { label: "Share", DropdownMenuItem { label: "Email" } }`.
///
/// A `role="menuitem"` with `aria-haspopup="menu"`, `aria-expanded` and `aria-controls` that opens a nested
/// `role="menu"` of its children. Right (Left right to left), Enter, Space or a click open it and focus its first
/// item; resting the mouse on it opens it; Left or Escape close it and put focus back on its item; choosing an item
/// in it closes every menu. From 48rem it opens beside its item (on the other side when there is no room); on a
/// phone it opens in place under its item, inside the sheet. One level is supported: a submenu inside a submenu is
/// not. It and its items may be rendered conditionally, reordered or keyed (see [`DropdownMenuItem`]). Outside a
/// menu it renders nothing.
#[component]
pub fn DropdownMenuSub(
    /// The item's text, also matched by typeahead.
    #[props(into)]
    label: String,
    /// Shown muted, skipped by the keys, and never opens.
    #[props(default)]
    disabled: bool,
    /// The submenu's items.
    children: Element,
) -> Element {
    let Some((parent, i)) = use_item() else { return rsx! {} };
    let trigger_id = parent.item_id(i);
    let list = use_menu_list(format!("{trigger_id}-menu"), Some((parent.clone(), i)), parent.root.clone());
    let open = (parent.open_sub)() == Some(i);
    let focused = (parent.active)() == Some(i);
    let mut side = use_signal(|| PopoverPlacement::End);
    let placing = use_hook(|| Rc::new(Cell::new(None::<Task>)));

    let (effect_list, effect_trigger, slot) = (list.clone(), trigger_id.clone(), placing.clone());
    use_effect(use_reactive!(|open| {
        if let Some(t) = slot.take() {
            t.cancel();
        }
        if !open {
            effect_list.reset();
            return;
        }
        let (script, rtl) = (sub_place_script(&effect_trigger, &effect_list.id), effect_list.root.rtl.get());
        slot.set(Some(spawn(async move {
            if let Ok(m) = document::eval(&script).recv::<Vec<f64>>().await {
                if let [x, y, w, h, pw, ph, vw, vh] = m[..] {
                    let r = |width, height| PopoverRect { x: 0.0, y: 0.0, width, height };
                    side.set(popover_flip(PopoverPlacement::End, PopoverRect { x, y, width: w, height: h }, r(pw, ph), r(vw, vh), 0.0, rtl));
                }
            }
        })));
    }));
    use_drop(move || {
        if let Some(t) = placing.take() {
            t.cancel();
        }
    });

    let show = {
        let (parent, list) = (parent.clone(), list.clone());
        move |into: bool| {
            if disabled {
                return;
            }
            parent.focus(i);
            let mut sub = parent.open_sub;
            if *sub.peek() != Some(i) {
                sub.set(Some(i));
            }
            if into {
                list.focus_end(MenuKey::First);
            }
        }
    };
    let (click, hover, key) = (show.clone(), show.clone(), show);
    let (toggle, keys, panel_keys, hover_list) = (parent.clone(), parent.clone(), list.clone(), parent.clone());
    let slug = if side() == PopoverPlacement::Start { "start" } else { "end" };
    rsx! {
        div { class: "dropdown-menu-sub dropdown-menu-sub--{slug}", "data-state": if open { "open" } else { "closed" },
            div {
                class: "dropdown-menu-item dropdown-menu-sub-trigger",
                id: "{trigger_id}",
                role: "menuitem",
                tabindex: if focused { "0" } else { "-1" },
                aria_haspopup: "menu",
                aria_expanded: "{open}",
                aria_controls: "{list.id}",
                aria_disabled: if disabled { Some("true") } else { None },
                onclick: move |_| {
                    if open {
                        let mut sub = toggle.open_sub;
                        sub.set(None);
                    } else {
                        click(true);
                    }
                },
                onpointermove: move |e: PointerEvent| {
                    let here = *hover_list.open_sub.peek() == Some(i) && *hover_list.active.peek() == Some(i);
                    if e.pointer_type() == "mouse" && !here && pointer_moved(&hover_list.root.panel) {
                        hover(false);
                    }
                },
                onkeydown: move |e: KeyboardEvent| {
                    if menu_key(&e.key().to_string(), keys.parent.is_some(), true, keys.root.rtl.get(), keys.typing()) == Some(MenuKey::OpenSub) {
                        e.prevent_default();
                        e.stop_propagation();
                        key(true);
                    }
                },
                span { class: "dropdown-menu-item-label", "{label}" }
                svg { class: "dropdown-menu-sub-chevron", view_box: "0 0 16 16", "aria-hidden": "true", "focusable": "false",
                    path { d: "M4 6l4 4 4-4", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
                }
            }
            div {
                class: "dropdown-menu-panel dropdown-menu-subpanel",
                id: "{list.id}",
                role: "menu",
                aria_labelledby: "{trigger_id}",
                tabindex: "-1",
                onkeydown: move |e: KeyboardEvent| panel_keys.keydown(&e),
                {children}
            }
        }
    }
}

/// A button that opens a menu of actions, such as
/// `DropdownMenu { trigger: rsx! { "Actions" }, DropdownMenuItem { label: "Rename", onselect } }`.
///
/// It follows the WAI-ARIA menu button pattern. The trigger is a 44px native button (`aria-haspopup="menu"`,
/// `aria-expanded`, `aria-controls`) with a chevron; `label` names it when it shows only an icon. A click, Enter,
/// Space or Down opens the menu at its first item and Up at its last. In the `role="menu"` (named by the trigger),
/// focus roves between the items (see the module docs): Up, Down, Home and End move, wrapping and skipping disabled
/// items; typing letters jumps to the next item that starts with them; Enter and Space choose; Escape closes it and
/// puts focus back on the trigger; Tab closes it and moves on; a press outside closes it and leaves focus where it
/// landed. Its children are [`DropdownMenuItem`], [`DropdownMenuCheckboxItem`], [`DropdownMenuRadioItem`],
/// [`DropdownMenuSeparator`], [`DropdownMenuGroup`] and [`DropdownMenuSub`].
///
/// From 48rem the menu opens on `placement` (below by default), flips to the other side when there is no room and
/// shifts back to stay 16px inside the viewport; below 48rem it is a sheet at the bottom of the screen (at the top
/// when the trigger is in the lower half). `onopenchange` hears every open and close. Colours come from tokens, so
/// it follows the light and dark themes and every palette; for reduced motion it appears without the fade and
/// slide. `data-listening` is on the root while it listens for a press outside.
///
/// Items may be rendered conditionally (`if`), reordered or keyed: the keys and typeahead follow their order on
/// screen, read from the DOM when a key is pressed, and item ids (`{id}-menu-item-{n}`) are never reused, so an item
/// shown again takes a new `n`.
#[component]
pub fn DropdownMenu(
    /// The trigger's content: text, or an icon with `label`.
    trigger: Element,
    /// The trigger's accessible name (`aria-label`), for a trigger that shows only an icon.
    #[props(default, into)]
    label: String,
    /// The side it opens on from 48rem.
    #[props(default)]
    placement: DropdownMenuPlacement,
    /// The root's id; the trigger is `{id}-trigger` and the menu `{id}-menu`. Made up when empty.
    #[props(default)]
    id: String,
    /// Hears every open (`true`) and close (`false`).
    #[props(default)]
    onopenchange: EventHandler<bool>,
    /// The menu's items.
    children: Element,
) -> Element {
    let base = if id.is_empty() { format!("dropdown-menu-{}", current_scope_id().0) } else { id };
    let (trigger_id, panel_id) = (format!("{base}-trigger"), format!("{base}-menu"));
    let open = use_signal(|| false);
    let rtl = use_hook(|| Rc::new(Cell::new(false)));
    let root = MenuRoot { open, rtl, back: trigger_id.clone(), panel: panel_id.clone(), restore: None, onopenchange };
    let list = use_menu_list(panel_id.clone(), None, root.clone());
    let shown = open();
    let mut side = use_signal(|| None::<DropdownMenuPlacement>);
    let mut shift = use_signal(|| None::<f64>);
    let listening = use_hook(|| Rc::new(Listening::default()));

    let (effect_id, effect_root, effect_list, slot) = (base.clone(), root.clone(), list.clone(), listening.clone());
    use_effect(use_reactive!(|(shown, placement)| {
        stop_listening(&slot);
        if !shown {
            side.set(None);
            shift.set(None);
            effect_list.reset();
            return;
        }
        let mut e = document::eval(&open_script(&effect_id));
        let root = effect_root.clone();
        let task = spawn(async move {
            if let Ok(m) = e.recv::<Vec<f64>>().await {
                if let Some(&rtl) = m.last() {
                    root.rtl.set(rtl > 0.0);
                }
                if let [x, y, w, h, pw, ph, vw, vh, rtl] = m[..] {
                    let (s, by) = menu_place(placement, PopoverRect { x, y, width: w, height: h }, pw, ph, vw, vh, rtl > 0.0);
                    side.set(Some(s));
                    shift.set(Some(by));
                }
            }
            if e.recv::<Vec<f64>>().await.is_ok() {
                root.close(false);
            }
        });
        slot.set(Some((task, e)));
    }));
    use_drop(move || stop_listening(&listening));

    let slug = side().unwrap_or(placement).slug();
    let style = shift().map(|s| format!("--dropdown-menu-shift: {s}px;"));
    let (click_root, click_list, key_root, key_list, panel_list) = (root.clone(), list.clone(), root.clone(), list.clone(), list.clone());
    rsx! {
        div { class: "dropdown-menu dropdown-menu--{slug}", id: "{base}", "data-state": if shown { "open" } else { "closed" },
            button {
                class: "popover-trigger dropdown-menu-trigger",
                id: "{trigger_id}",
                r#type: "button",
                aria_label: non_empty(&label),
                aria_haspopup: "menu",
                aria_expanded: "{shown}",
                aria_controls: "{panel_id}",
                onclick: move |_| {
                    if shown {
                        click_root.set_open(false);
                    } else {
                        click_root.set_open(true);
                        click_list.focus_end(MenuKey::First);
                    }
                },
                onkeydown: move |e: KeyboardEvent| {
                    let key = e.key().to_string();
                    if let Some(end) = trigger_key(&key) {
                        e.prevent_default();
                        key_root.set_open(true);
                        key_list.focus_end(end);
                    } else if key == "Escape" && shown {
                        e.prevent_default();
                        e.stop_propagation();
                        key_root.set_open(false);
                    }
                },
                {trigger}
                svg { class: "dropdown-menu-chevron", view_box: "0 0 16 16", "aria-hidden": "true", "focusable": "false",
                    path { d: "M4 6l4 4 4-4", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
                }
            }
            div {
                class: "dropdown-menu-panel",
                id: "{panel_id}",
                role: "menu",
                aria_labelledby: "{trigger_id}",
                tabindex: "-1",
                style,
                onkeydown: move |e: KeyboardEvent| panel_list.keydown(&e),
                {children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::css_guard;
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

    fn order(items: &[(usize, &str, bool)]) -> Vec<OrderedItem> {
        items.iter().map(|(n, l, d)| (*n, l.to_string(), *d)).collect()
    }

    #[test]
    fn the_keys_follow_the_document_order_whatever_the_item_numbers() {
        // Item 5 was rendered later (a conditional item shown again) but sits second; item 2 has gone.
        let o = order(&[(0, "New", false), (5, "Revert", false), (1, "Open", false), (3, "Save as", true), (4, "Close", false)]);
        assert_eq!(order_step(&o, Some(0), Next), Some(5));
        assert_eq!(order_step(&o, Some(5), Next), Some(1));
        assert_eq!(order_step(&o, Some(1), Next), Some(4), "past the disabled one");
        assert_eq!(order_step(&o, Some(4), Next), Some(0), "wraps");
        assert_eq!(order_step(&o, Some(2), Next), Some(0), "a focused item that has gone counts as nothing focused");
        assert_eq!(order_step(&o, None, Last), Some(4));
        assert_eq!(order_type_ahead(&o, Some(0), "r"), Some(5));
        assert_eq!(order_type_ahead(&o, Some(5), "o"), Some(1));
        assert_eq!(order_type_ahead(&o, Some(0), "s"), None, "Save as is disabled");
        assert_eq!(order_step(&[], None, First), None);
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
    fn on_the_trigger_down_opens_at_the_first_item_and_up_at_the_last() {
        assert_eq!(trigger_key("ArrowDown"), Some(First));
        assert_eq!(trigger_key("ArrowUp"), Some(Last));
        for key in ["Enter", " ", "Escape", "a", "Tab"] {
            assert_eq!(trigger_key(key), None, "{key}: Enter and Space click the button, which opens it");
        }
    }

    #[test]
    fn from_48rem_it_flips_when_there_is_no_room_and_shifts_back_from_the_edge() {
        use DropdownMenuPlacement::{Bottom, Top};
        let t = |x, y| PopoverRect { x, y, width: 100.0, height: 44.0 };
        // A 1280 by 800 viewport and a 200 by 150 menu; 16px gutters, so the room is 1248px from x = 16.
        assert_eq!(menu_place(Bottom, t(400.0, 300.0), 200.0, 150.0, 1280.0, 800.0, false), (Bottom, 0.0));
        assert_eq!(menu_place(Bottom, t(400.0, 700.0), 200.0, 150.0, 1280.0, 800.0, false), (Top, 0.0), "no room below");
        assert_eq!(menu_place(Top, t(400.0, 20.0), 200.0, 150.0, 1280.0, 800.0, false), (Bottom, 0.0), "no room above");
        assert_eq!(menu_place(Top, t(400.0, 300.0), 200.0, 150.0, 1280.0, 800.0, false), (Top, 0.0));
        let (_, shift) = menu_place(Bottom, t(1200.0, 300.0), 200.0, 150.0, 1280.0, 800.0, false);
        assert_eq!((shift, 1200.0 + shift + 200.0), (-136.0, 1264.0), "it moves back to end 16px from the edge");
        // Right to left it lines up with the trigger's right edge, so a trigger near the left edge pushes it right.
        let (_, shift) = menu_place(Bottom, t(10.0, 300.0), 200.0, 150.0, 1280.0, 800.0, true);
        assert_eq!((shift, 110.0 - shift - 200.0), (-106.0, 16.0));
        let (_, shift) = menu_place(Bottom, t(10.0, 300.0), 2000.0, 150.0, 1280.0, 800.0, false);
        assert_eq!(10.0 + shift, 16.0, "too wide: it starts on the gutter");
    }

    #[test]
    fn its_scripts_use_escaped_ids_and_wait_for_the_item_to_show() {
        let open = open_script("a'b");
        assert!(open.contains(r"getElementById('a\'b-trigger')") && open.contains(r"getElementById('a\'b-menu')"), "{open}");
        assert!(open.contains("pointerdown"), "it listens for a press outside: {open}");
        assert!(open.contains("dioxus.send([])"), "and reports it with an empty list: {open}");
        assert!(open.contains("dataset.sheet"), "it keeps the trigger clear of the phone sheet: {open}");
        assert!(open.contains(TRACK_POINTER) && TRACK_POINTER.contains("e.movementX || e.movementY"), "hover waits for the mouse to really move: {open}");
        assert!(open.contains("clientWidth") && open.contains("rtl"), "{open}");
        let focus = focus_script("x\ny");
        assert!(focus.contains(r"getElementById('x\ny')") && focus.contains("requestAnimationFrame") && focus.contains(".focus()"), "{focus}");
        assert!(focus.contains("visibility"), "it waits until the item can take focus: {focus}");
    }

    fn sample() -> Element {
        rsx! {
            DropdownMenu { id: "m", trigger: rsx! { "Actions" },
                DropdownMenuItem { label: "Edit" }
                DropdownMenuItem { label: "Archive", disabled: true }
                DropdownMenuSeparator {}
                DropdownMenuGroup { label: "View",
                    DropdownMenuCheckboxItem { label: "Grid", checked: true }
                    DropdownMenuRadioItem { label: "Name", checked: false }
                }
                DropdownMenuSub { label: "Share",
                    DropdownMenuItem { label: "Email" }
                }
            }
        }
    }

    fn tag<'a>(html: &'a str, needle: &str) -> &'a str {
        let at = html.find(needle).unwrap_or_else(|| panic!("no {needle}: {html}"));
        let start = html[..at].rfind('<').unwrap();
        &html[start..at + html[at..].find('>').unwrap()]
    }

    #[test]
    fn it_renders_a_closed_menu_button_that_controls_a_menu_named_by_it() {
        let html = render(sample);
        assert!(html.starts_with(r#"<div class="dropdown-menu dropdown-menu--bottom" id="m" data-state="closed">"#), "{html}");
        let trigger = tag(&html, r#"id="m-trigger""#);
        for want in [r#"type="button""#, r#"aria-haspopup="menu""#, r#"aria-expanded="false""#, r#"aria-controls="m-menu""#, "popover-trigger dropdown-menu-trigger"] {
            assert!(trigger.contains(want), "{want}: {trigger}");
        }
        let menu = tag(&html, r#"id="m-menu""#);
        assert!(menu.contains(r#"role="menu""#) && menu.contains(r#"aria-labelledby="m-trigger""#) && menu.contains(r#"tabindex="-1""#), "{menu}");
        assert!(!html.contains(r#"tabindex="0""#), "closed, no item is in the tab order: {html}");
    }

    #[test]
    fn its_items_are_menuitems_with_their_states() {
        let html = render(sample);
        let edit = tag(&html, r#"id="m-menu-item-0""#);
        assert!(edit.contains(r#"role="menuitem""#) && edit.contains(r#"tabindex="-1""#) && !edit.contains("aria-disabled"), "{edit}");
        assert!(tag(&html, r#"id="m-menu-item-1""#).contains(r#"aria-disabled="true""#), "{html}");
        let grid = tag(&html, r#"id="m-menu-item-2""#);
        assert!(grid.contains(r#"role="menuitemcheckbox""#) && grid.contains(r#"aria-checked="true""#), "{grid}");
        let name = tag(&html, r#"id="m-menu-item-3""#);
        assert!(name.contains(r#"role="menuitemradio""#) && name.contains(r#"aria-checked="false""#), "{name}");
        assert!(html.contains(r#"<div class="dropdown-menu-separator" role="separator"></div>"#), "{html}");
        let group = tag(&html, r#"role="group""#);
        let label = group.split(r#"aria-labelledby=""#).nth(1).unwrap().split('"').next().unwrap();
        assert!(html.contains(&format!(r#"<div class="dropdown-menu-label" id="{label}" aria-hidden="true">View</div>"#)), "{html}");
        assert!(html.contains(r#"<span class="dropdown-menu-item-label">Edit</span>"#), "{html}");
    }

    #[test]
    fn a_submenu_is_a_menuitem_that_controls_a_nested_menu() {
        let html = render(sample);
        let share = tag(&html, r#"id="m-menu-item-4""#);
        for want in [r#"role="menuitem""#, r#"aria-haspopup="menu""#, r#"aria-expanded="false""#, r#"aria-controls="m-menu-item-4-menu""#] {
            assert!(share.contains(want), "{want}: {share}");
        }
        let sub = tag(&html, r#"id="m-menu-item-4-menu""#);
        assert!(sub.contains(r#"role="menu""#) && sub.contains(r#"aria-labelledby="m-menu-item-4""#), "{sub}");
        assert!(tag(&html, r#"id="m-menu-item-4-menu-item-0""#).contains(r#"role="menuitem""#), "{html}");
    }

    #[test]
    fn two_menus_never_share_ids_and_parts_outside_a_menu_render_nothing() {
        fn app() -> Element {
            rsx! {
                DropdownMenu { trigger: rsx! { "A" }, DropdownMenuItem { label: "One" } }
                DropdownMenu { trigger: rsx! { "B" }, label: "More", placement: DropdownMenuPlacement::Top, DropdownMenuItem { label: "One" } }
            }
        }
        let html = render(app);
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "duplicate ids: {ids:?}");
        assert!(html.contains(r#"aria-label="More""#) && html.contains("dropdown-menu--top"), "{html}");
        fn alone() -> Element {
            rsx! { DropdownMenuItem { label: "Stray" } DropdownMenuSub { label: "S" } DropdownMenuGroup { label: "G" } }
        }
        assert_eq!(render(alone), "");
    }

    #[test]
    fn it_is_drawn_from_tokens_with_44px_items_and_a_sheet_on_a_phone() {
        css_guard::assert_tokens_only(
            "DropdownMenu",
            &[
                "1px",   // borders and the separator
                "2px",   // the keyboard focus ring (inset) and the tick's strokes
                "44px",  // touch targets
                "48rem", // the breakpoint
                "60dvh", // the phone sheet's height, as the Popover's
                "12rem", // the narrowest menu from 48rem
                "20rem", // the widest
                "100vw", // or the viewport, less the gutters
                "100%",  // beside or under the trigger
                "16%",   // the shadow's tint, as the Popover's
            ],
        );
        let css = css_guard::section("DropdownMenu");
        let item = css_guard::rule(css, ".dropdown-menu-item");
        assert!(item.contains("min-height: 44px"), "{item}");
        let panel = css_guard::rule(css, ".dropdown-menu-panel");
        assert!(panel.contains("display: none") && panel.contains("position: fixed") && panel.contains("z-index: 40"), "closed it takes no room; a sheet on a phone: {panel}");
        let wide = css.split("@media (min-width: 48rem) {").nth(1).expect("a 48rem block");
        assert!(wide.contains("position: absolute") && wide.contains("var(--dropdown-menu-shift, 0)"), "{wide}");
        assert!(css_guard::rule(css, r#".dropdown-menu-item[aria-disabled="true"]"#).contains("var(--color-text-muted)"));
        let reduced = css_guard::reduced_motion("DropdownMenu");
        assert!(reduced.contains(".dropdown-menu-panel") && reduced.contains("transform: none") && reduced.contains("transition: visibility 0s linear"), "{reduced}");
    }
}
