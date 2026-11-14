//! An application menu bar (the WAI-ARIA menubar pattern): a row of menu buttons, each opening a menu of commands,
//! with arrow-key movement between and within the menus.

use std::rc::Rc;

use dioxus::prelude::*;

use super::popover::{js_str, outside_press_script, stop_listening, Listening};

/// What a [`MenubarItem`] is: a command, a check box, one of a set of radio choices, or a rule between groups.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenubarItemKind {
    /// A command (`role="menuitem"`).
    #[default]
    Action,
    /// An on/off setting (`role="menuitemcheckbox"`), checked or not.
    Checkbox(bool),
    /// One of a set of choices (`role="menuitemradio"`), the chosen one or not. A set runs between separators.
    Radio(bool),
    /// A rule between groups of items (`role="separator"`); never focused.
    Separator,
}

/// One entry in a [`MenubarMenu`]. Build it with [`MenubarItem::action`], [`MenubarItem::checkbox`],
/// [`MenubarItem::radio`] or [`MenubarItem::separator`], then [`MenubarItem::shortcut`] and [`MenubarItem::disabled`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenubarItem {
    /// What `onselect` receives when the item is chosen; unique within the bar.
    pub id: String,
    /// The text, which is also the item's name and what type-ahead matches.
    pub label: String,
    /// A command, a check box, a radio choice or a separator.
    pub kind: MenubarItemKind,
    /// A keyboard shortcut to show beside the label, written as `aria-keyshortcuts` wants it ("Control+S",
    /// "Meta+Shift+Z"). Only a hint: the bar does not bind it. Left out when empty.
    pub shortcut: String,
    /// Shown dimmed, skipped by the arrow keys and type-ahead, and never chosen.
    pub disabled: bool,
}

impl MenubarItem {
    /// A command.
    pub fn action(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), ..Self::default() }
    }
    /// An on/off setting; the caller flips `checked` in `onselect`.
    pub fn checkbox(id: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Self { kind: MenubarItemKind::Checkbox(checked), ..Self::action(id, label) }
    }
    /// One of a set of choices; the caller moves `checked` in `onselect`.
    pub fn radio(id: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Self { kind: MenubarItemKind::Radio(checked), ..Self::action(id, label) }
    }
    /// A rule between groups.
    pub fn separator() -> Self {
        Self { kind: MenubarItemKind::Separator, ..Self::default() }
    }
    /// Show `keys` (in `aria-keyshortcuts` form, such as "Control+S") as a hint.
    pub fn shortcut(self, keys: impl Into<String>) -> Self {
        Self { shortcut: keys.into(), ..self }
    }
    /// Dim the item and take it out of the keyboard's reach.
    pub fn disabled(self, disabled: bool) -> Self {
        Self { disabled, ..self }
    }
    /// Whether focus may land on it: not a separator and not disabled.
    pub fn focusable(&self) -> bool {
        self.kind != MenubarItemKind::Separator && !self.disabled
    }
}

/// One top-level menu of a [`Menubar`]: its button's label and its items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenubarMenu {
    /// The button's text, which type-ahead matches on the bar.
    pub label: String,
    /// The menu's entries, in order.
    pub items: Vec<MenubarItem>,
}

impl MenubarMenu {
    /// A menu called `label` holding `items`.
    pub fn new(label: impl Into<String>, items: Vec<MenubarItem>) -> Self {
        Self { label: label.into(), items }
    }
}

/// What a key does in a [`Menubar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenubarKey {
    /// The next menu along the bar (Right, or Left right to left).
    Next,
    /// The previous menu along the bar.
    Previous,
    /// Down: open the menu, or the next item in it.
    Down,
    /// Up: open the menu at its last item, or the previous item.
    Up,
    /// Home: the first menu, or the first item.
    First,
    /// End: the last menu, or the last item.
    Last,
    /// Enter or Space: open the menu, or choose the item.
    Activate,
    /// Escape: close the menu and go back to its button.
    Close,
    /// Tab: close the menu and let focus leave the bar.
    Tab,
    /// A printable character, lower-cased: type-ahead to the next label that starts with it.
    Char(char),
}

/// The meaning of `key` in a menu bar, or `None` to leave it to the browser. `modified` is whether Control, Alt or
/// Meta is held (those keys are someone else's shortcut, so never type-ahead). Right to left (`rtl`), Left is next.
pub fn menubar_key(key: &str, modified: bool, rtl: bool) -> Option<MenubarKey> {
    use MenubarKey::*;
    let (right, left) = if rtl { (Previous, Next) } else { (Next, Previous) };
    let mut chars = key.chars();
    match key {
        "ArrowRight" => Some(right),
        "ArrowLeft" => Some(left),
        "ArrowDown" => Some(Down),
        "ArrowUp" => Some(Up),
        "Home" => Some(First),
        "End" => Some(Last),
        "Enter" | " " => Some(Activate),
        "Escape" => Some(Close),
        "Tab" => Some(Tab),
        _ => match (chars.next(), chars.next()) {
            (Some(c), None) if !modified && !c.is_whitespace() && !c.is_control() => c.to_lowercase().next().map(Char),
            _ => None,
        },
    }
}

/// Which menu is open and where focus is: on button `active`, or on item `item` of the open menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenubarState {
    /// The button in the tab order (roving tabindex), and the open menu's button while one is open.
    pub active: usize,
    /// The open menu, if any.
    pub open: Option<usize>,
    /// The focused item of the open menu; `None` while focus is on a button.
    pub item: Option<usize>,
}

/// Something that happened to a [`Menubar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenubarEvent {
    /// A key, from wherever focus is.
    Key(MenubarKey),
    /// A press on button `i`: it opens its menu, or closes it when it is open.
    Click(usize),
    /// A mouse moved onto button `i`.
    Hover(usize),
    /// A press on item `j` of the open menu.
    Choose(usize),
    /// A press outside the bar and its menus.
    Outside,
}

/// The bar after `e`, for `menus`. Only one menu is open at a time.
pub fn menubar_step(s: MenubarState, e: MenubarEvent, menus: &[MenubarMenu]) -> MenubarState {
    use MenubarKey::*;
    let n = menus.len();
    if n == 0 {
        return s;
    }
    let closed = MenubarState { open: None, item: None, ..s };
    // Open menu `i`, with focus on its button (`item` is `None`) or on item `item`.
    let open = |i: usize, item: Option<usize>| MenubarState { active: i, open: Some(i), item };
    let first = |i: usize| ends(&menus[i].items, true);
    let last = |i: usize| ends(&menus[i].items, false);
    let labels: Vec<(&str, bool)> = menus.iter().map(|m| (m.label.as_str(), true)).collect();
    match (e, s.open.filter(|&m| m < n), s.item) {
        (MenubarEvent::Click(i), ..) if i < n => if s.open == Some(i) { MenubarState { active: i, ..closed } } else { open(i, None) },
        (MenubarEvent::Hover(i), Some(m), _) if i < n && i != m => open(i, None),
        (MenubarEvent::Outside, ..) => closed,
        (MenubarEvent::Choose(_), ..) if menubar_chosen(s, e, menus).is_some() => closed,
        // In a menu, with focus on item `j` of menu `m`.
        (MenubarEvent::Key(k), Some(m), Some(j)) => {
            let items: Vec<(&str, bool)> = menus[m].items.iter().map(|it| (it.label.as_str(), it.focusable())).collect();
            let item = |to: Option<usize>| MenubarState { item: to.or(Some(j)), ..s };
            match k {
                Down => item(step_enabled(&items, j, true)),
                Up => item(step_enabled(&items, j, false)),
                First => item(first(m)),
                Last => item(last(m)),
                Char(c) => item(typeahead(&items, j, c)),
                Next => open((m + 1) % n, first((m + 1) % n)),
                Previous => open((m + n - 1) % n, first((m + n - 1) % n)),
                Activate if menubar_chosen(s, e, menus).is_some() => MenubarState { active: m, ..closed },
                Activate => s,
                Close | Tab => MenubarState { active: m, ..closed },
            }
        }
        // On button `a`, its menu open or not.
        (MenubarEvent::Key(k), o, _) => {
            let a = s.active.min(n - 1);
            let go = |to: usize| MenubarState { active: to, open: o.map(|_| to), item: None };
            match k {
                Next => go((a + 1) % n),
                Previous => go((a + n - 1) % n),
                First => go(0),
                Last => go(n - 1),
                Char(c) => typeahead(&labels, a, c).map_or(s, go),
                Down | Activate => open(a, first(a)),
                Up => open(a, last(a)),
                Close | Tab => MenubarState { active: a, ..closed },
            }
        }
        _ => s,
    }
}

/// The first (or, not `from_start`, the last) focusable item.
fn ends(items: &[MenubarItem], from_start: bool) -> Option<usize> {
    if from_start {
        items.iter().position(MenubarItem::focusable)
    } else {
        items.iter().rposition(MenubarItem::focusable)
    }
}

/// The next (or previous) enabled entry after `from`, wrapping; `None` when there is none but `from`.
fn step_enabled(entries: &[(&str, bool)], from: usize, forward: bool) -> Option<usize> {
    let n = entries.len();
    (1..n).map(|k| if forward { (from + k) % n } else { (from + n - k) % n }).find(|&i| entries[i].1)
}

/// The next enabled entry after `from` whose label starts with `c` (ignoring case), wrapping round to `from` itself.
fn typeahead(entries: &[(&str, bool)], from: usize, c: char) -> Option<usize> {
    let n = entries.len();
    let starts = |i: usize| entries[i].1 && entries[i].0.trim_start().chars().next().and_then(|f| f.to_lowercase().next()) == Some(c);
    (1..=n).map(|k| (from + k) % n).find(|&i| starts(i))
}

/// The item `onselect` is called with when `e` happens in state `s`: an item chosen with Enter, Space or a press.
pub fn menubar_chosen(s: MenubarState, e: MenubarEvent, menus: &[MenubarMenu]) -> Option<&MenubarItem> {
    let j = match (e, s.item) {
        (MenubarEvent::Choose(j), _) => j,
        (MenubarEvent::Key(MenubarKey::Activate), Some(j)) => j,
        _ => return None,
    };
    menus.get(s.open?)?.items.get(j).filter(|it| it.focusable())
}

/// The shortcut hint as shown: `Control` as `Ctrl`, `Meta` as `Cmd` and the `+` between keys as a space.
pub fn menubar_shortcut_hint(keys: &str) -> String {
    keys.split('+')
        .filter(|k| !k.is_empty())
        .map(|k| match k {
            "Control" => "Ctrl",
            "Meta" => "Cmd",
            k => k,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Focus the element `id` once it is shown: a menu that has just opened is drawn on the next frame or so.
fn focus_script(id: &str) -> String {
    format!(
        "(() => {{ let n = 20; const go = () => {{ const e = document.getElementById('{}'); \
         if (e && e.getClientRects().length) e.focus(); else if (n-- > 0) requestAnimationFrame(go); }}; go(); }})()",
        js_str(id)
    )
}

/// Shared by the bar's handlers.
#[derive(Clone, PartialEq)]
struct Bar {
    base: String,
    menus: Rc<Vec<MenubarMenu>>,
    state: Signal<MenubarState>,
    rtl: Signal<bool>,
    onselect: EventHandler<String>,
}

impl Bar {
    fn trigger(&self, i: usize) -> String {
        format!("{}-trigger-{i}", self.base)
    }
    /// Apply `e` from state `from`, call `onselect` for a chosen item, and move focus where the new state puts it
    /// when `focus` is set.
    fn send(&self, from: MenubarState, e: MenubarEvent, focus: bool) {
        if let Some(item) = menubar_chosen(from, e, &self.menus) {
            self.onselect.call(item.id.clone());
        }
        let next = menubar_step(from, e, &self.menus);
        let mut state = self.state;
        if next != *state.peek() {
            state.set(next);
        }
        if focus {
            let id = match next.item {
                Some(j) => item_id(&self.base, next.active, j),
                None => self.trigger(next.active),
            };
            document::eval(&focus_script(&id));
        }
    }
    /// A key from a button (`from` has no item) or from an item.
    fn key(&self, e: &KeyboardEvent, from: MenubarState) {
        let m = e.modifiers();
        let modified = m.ctrl() || m.alt() || m.meta();
        let Some(key) = menubar_key(&e.key().to_string(), modified, *self.rtl.peek()) else { return };
        let leave_alone = key == MenubarKey::Tab || (key == MenubarKey::Close && from.open.is_none());
        if !leave_alone {
            e.prevent_default();
            e.stop_propagation();
        }
        self.send(from, MenubarEvent::Key(key), key != MenubarKey::Tab);
    }
}

/// The state a key on button `i` starts from. Focus lags a frame behind a menu that has just opened, so while the
/// state already has focus in a menu a quick second key belongs there; otherwise the key is on this button.
fn from_button(now: MenubarState, i: usize) -> MenubarState {
    if now.item.is_some() {
        now
    } else {
        MenubarState { active: i, ..now }
    }
}

/// The state a key on item `j` of menu `i` starts from: the state's own place while it has focus in a menu (it may
/// have moved on a frame ahead of focus), else this item.
fn from_item(now: MenubarState, i: usize, j: usize) -> MenubarState {
    if now.item.is_some() {
        now
    } else {
        MenubarState { active: i, open: Some(i), item: Some(j) }
    }
}

fn item_id(base: &str, i: usize, j: usize) -> String {
    format!("{base}-item-{i}-{j}")
}

/// An application menu bar, such as File, Edit and View along the top of an editor (the WAI-ARIA menubar pattern).
///
/// The bar is `role="menubar"`, named by `label`; each menu's button is a `role="menuitem"` that opens a
/// `role="menu"` of commands (`menuitem`), check boxes (`menuitemcheckbox`) and radio choices (`menuitemradio`),
/// split by separators. Only one button is in the tab order (a roving tabindex). Left and Right move between the
/// buttons, wrapping, and while a menu is open they open the next one; Down, Enter or Space open a menu at its first
/// item and Up at its last; in a menu Up and Down move, Home and End go to the ends, and a letter jumps to the next
/// item that starts with it (on the bar, to the next menu). Enter, Space or a press chooses an item: `onselect` gets
/// its id, the menu closes and focus goes back to its button; Escape does the same without choosing. Tab or a press
/// outside closes it. Disabled items are shown dimmed and skipped. With a mouse, moving onto another button while a
/// menu is open opens that one. A shortcut is shown as a hint and named in `aria-keyshortcuts`, but not bound.
///
/// On a phone the bar keeps its row and scrolls sideways inside itself (never the page), and an open menu is a
/// sheet at the bottom of the screen; from 48rem a menu drops down under its button. Colours, spacing, radii and type
/// sizes come from tokens; reduced motion drops the tint fades. `data-ready` appears once the bar is live in the
/// browser, and `data-listening` while it listens for a press outside an open menu.
///
/// Limitations: no submenus; a menu near the end edge of a wide window is not moved back inside it.
#[component]
pub fn Menubar(
    /// Names the menu bar, for example "Editor".
    #[props(into)]
    label: String,
    /// The menus, in order along the bar. Keep the set fixed while the bar is shown.
    menus: Vec<MenubarMenu>,
    /// Called with an item's `id` when it is chosen; flip a check box or move a radio choice here.
    #[props(default)]
    onselect: EventHandler<String>,
    /// The root's id and the prefix of every other id: button `i` is `{id}-trigger-{i}`, its menu `{id}-menu-{i}` and
    /// item `j` of it `{id}-item-{i}-{j}`. Made up when empty.
    #[props(default)]
    id: String,
) -> Element {
    let base = if id.is_empty() { format!("menubar-{}", dioxus::core::current_scope_id().0) } else { id };
    let state = use_signal(MenubarState::default);
    let mut rtl = use_signal(|| false);
    let mut ready = use_signal(|| false);
    let bar = Bar { base: base.clone(), menus: Rc::new(menus), state, rtl, onselect };
    let listening = use_hook(|| Rc::new(Listening::default()));

    let mount = base.clone();
    use_effect(move || {
        let script = format!("dioxus.send(getComputedStyle(document.getElementById('{}')).direction === 'rtl')", js_str(&mount));
        spawn(async move {
            if let Ok(r) = document::eval(&script).recv::<bool>().await {
                rtl.set(r);
            }
            ready.set(true);
        });
    });

    let s = state();
    let open = s.open.is_some();
    let (watch, watching) = (bar.clone(), listening.clone());
    use_effect(use_reactive!(|open| {
        stop_listening(&watching);
        if !open {
            return;
        }
        let bar = watch.clone();
        let mut outside = document::eval(&outside_press_script(&bar.base, "true"));
        let task = spawn(async move {
            if outside.recv::<bool>().await.is_ok() {
                let now = *bar.state.peek();
                bar.send(now, MenubarEvent::Outside, false);
            }
        });
        watching.set(Some((task, outside)));
    }));
    use_drop(move || stop_listening(&listening));

    rsx! {
        div {
            class: "menubar",
            id: "{base}",
            "data-state": if open { "open" } else { "closed" },
            "data-ready": if ready() { Some("true") } else { None },
            div { class: "menubar-bar", role: "menubar", aria_label: "{label}",
                for (i, menu) in bar.menus.iter().enumerate() {
                    MenubarPart { key: "{i}", bar: bar.clone(), i, menu: menu.clone(), s }
                }
            }
        }
    }
}

/// One menu of a [`Menubar`]: its button and its popup.
#[component]
fn MenubarPart(bar: Bar, i: usize, menu: MenubarMenu, s: MenubarState) -> Element {
    let open = s.open == Some(i);
    let (click, hover, keys) = (bar.clone(), bar.clone(), bar.clone());
    rsx! {
        div { class: "menubar-menu", role: "none",
            button {
                class: "menubar-trigger",
                id: bar.trigger(i),
                r#type: "button",
                role: "menuitem",
                aria_haspopup: "menu",
                aria_expanded: "{open}",
                aria_controls: "{bar.base}-menu-{i}",
                tabindex: if s.active == i { "0" } else { "-1" },
                onclick: move |_| {
                    let now = *click.state.peek();
                    click.send(now, MenubarEvent::Click(i), true);
                },
                onpointerenter: move |e: PointerEvent| {
                    if e.pointer_type() == "mouse" {
                        let now = *hover.state.peek();
                        if now.open.is_some() && now.open != Some(i) {
                            hover.send(now, MenubarEvent::Hover(i), true);
                        }
                    }
                },
                onkeydown: move |e: KeyboardEvent| {
                    let now = *keys.state.peek();
                    keys.key(&e, from_button(now, i));
                },
                // Space would also press the button on release in some browsers, undoing what the key did.
                onkeyup: move |e: KeyboardEvent| {
                    if e.key() == Key::Character(" ".into()) {
                        e.prevent_default();
                    }
                },
                "{menu.label}"
            }
            div {
                class: "menubar-popup",
                id: "{bar.base}-menu-{i}",
                role: "menu",
                aria_labelledby: bar.trigger(i),
                "data-state": if open { "open" } else { "closed" },
                for (j, item) in menu.items.iter().enumerate() {
                    if item.kind == MenubarItemKind::Separator {
                        div { key: "{j}", class: "menubar-separator", role: "separator" }
                    } else {
                        MenubarEntry { key: "{j}", bar: bar.clone(), i, j, item: item.clone() }
                    }
                }
            }
        }
    }
}

/// One item of an open menu.
#[component]
fn MenubarEntry(bar: Bar, i: usize, j: usize, item: MenubarItem) -> Element {
    let (role, checked) = match item.kind {
        MenubarItemKind::Checkbox(c) => ("menuitemcheckbox", Some(c)),
        MenubarItemKind::Radio(c) => ("menuitemradio", Some(c)),
        _ => ("menuitem", None),
    };
    let mark = match item.kind {
        MenubarItemKind::Checkbox(true) => "✓",
        MenubarItemKind::Radio(true) => "•",
        _ => "",
    };
    let (click, keys) = (bar.clone(), bar.clone());
    rsx! {
        div {
            class: "menubar-item",
            id: item_id(&bar.base, i, j),
            role,
            tabindex: "-1",
            aria_checked: checked.map(|c| c.to_string()),
            aria_disabled: if item.disabled { Some("true") } else { None },
            aria_keyshortcuts: if item.shortcut.is_empty() { None } else { Some(item.shortcut.clone()) },
            onclick: move |_| {
                let now = *click.state.peek();
                click.send(MenubarState { active: i, open: Some(i), ..now }, MenubarEvent::Choose(j), true);
            },
            onkeydown: move |e: KeyboardEvent| {
                let now = *keys.state.peek();
                keys.key(&e, from_item(now, i, j));
            },
            if checked.is_some() {
                span { class: "menubar-item-mark", aria_hidden: "true", "{mark}" }
            }
            span { class: "menubar-item-label", "{item.label}" }
            if !item.shortcut.is_empty() {
                span { class: "menubar-item-shortcut", aria_hidden: "true", {menubar_shortcut_hint(&item.shortcut)} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::css;
    use MenubarEvent::*;
    use MenubarKey::*;

    fn menus() -> Vec<MenubarMenu> {
        vec![
            MenubarMenu::new(
                "File",
                vec![
                    MenubarItem::action("new", "New").shortcut("Control+N"),
                    MenubarItem::action("open", "Open"),
                    MenubarItem::separator(),
                    MenubarItem::action("print", "Print").disabled(true),
                    MenubarItem::action("quit", "Quit"),
                ],
            ),
            MenubarMenu::new(
                "Edit",
                vec![MenubarItem::action("undo", "Undo").disabled(true), MenubarItem::action("cut", "Cut"), MenubarItem::action("copy", "Copy"), MenubarItem::action("paste", "Paste").disabled(true)],
            ),
            MenubarMenu::new("View", vec![MenubarItem::checkbox("wrap", "Word wrap", true), MenubarItem::separator(), MenubarItem::radio("z1", "Zoom 100%", true), MenubarItem::radio("z2", "Zoom 200%", false)]),
            MenubarMenu::new("Empty", vec![MenubarItem::separator(), MenubarItem::action("x", "Nothing").disabled(true)]),
        ]
    }

    fn st(active: usize, open: Option<usize>, item: Option<usize>) -> MenubarState {
        MenubarState { active, open, item }
    }

    fn step(s: MenubarState, e: MenubarEvent) -> MenubarState {
        menubar_step(s, e, &menus())
    }

    #[test]
    fn every_key_has_one_meaning_and_the_rest_are_left_alone() {
        let table = [
            ("ArrowRight", Some(Next)),
            ("ArrowLeft", Some(Previous)),
            ("ArrowDown", Some(Down)),
            ("ArrowUp", Some(Up)),
            ("Home", Some(First)),
            ("End", Some(Last)),
            ("Enter", Some(Activate)),
            (" ", Some(Activate)),
            ("Escape", Some(Close)),
            ("Tab", Some(Tab)),
            ("f", Some(Char('f'))),
            ("F", Some(Char('f'))),
            ("é", Some(Char('é'))),
            ("7", Some(Char('7'))),
            ("Shift", None),
            ("F5", None),
            ("Esc", None),
            ("PageDown", None),
            ("Backspace", None),
            ("", None),
        ];
        for (key, want) in table {
            assert_eq!(menubar_key(key, false, false), want, "{key:?}");
        }
    }

    #[test]
    fn right_to_left_swaps_left_and_right_only() {
        assert_eq!(menubar_key("ArrowLeft", false, true), Some(Next));
        assert_eq!(menubar_key("ArrowRight", false, true), Some(Previous));
        for key in ["ArrowDown", "ArrowUp", "Home", "End", "Enter", "Escape", "a"] {
            assert_eq!(menubar_key(key, false, true), menubar_key(key, false, false), "{key}");
        }
    }

    #[test]
    fn a_modifier_turns_off_type_ahead_but_not_the_named_keys() {
        assert_eq!(menubar_key("s", true, false), None, "Ctrl+S is the page's");
        assert_eq!(menubar_key("ArrowDown", true, false), Some(Down));
        assert_eq!(menubar_key("Escape", true, false), Some(Close));
    }

    #[test]
    fn on_the_bar_the_arrows_home_end_and_letters_move_between_buttons_and_wrap() {
        let bar = st(1, None, None);
        assert_eq!(step(bar, Key(Next)), st(2, None, None));
        assert_eq!(step(st(3, None, None), Key(Next)), st(0, None, None), "wraps at the end");
        assert_eq!(step(st(0, None, None), Key(Previous)), st(3, None, None), "and at the start");
        assert_eq!(step(bar, Key(First)), st(0, None, None));
        assert_eq!(step(bar, Key(Last)), st(3, None, None));
        assert_eq!(step(bar, Key(Char('v'))), st(2, None, None));
        assert_eq!(step(bar, Key(Char('e'))), st(3, None, None), "the next match after the current one");
        assert_eq!(step(st(3, None, None), Key(Char('e'))), st(1, None, None), "wrapping round");
        assert_eq!(step(bar, Key(Char('z'))), bar, "no match: no move");
        assert_eq!(step(bar, Key(Close)), bar, "Escape with nothing open does nothing");
        assert_eq!(step(bar, Key(Tab)), bar);
    }

    #[test]
    fn down_enter_and_space_open_at_the_first_focusable_item_and_up_at_the_last() {
        assert_eq!(step(st(0, None, None), Key(Down)), st(0, Some(0), Some(0)));
        assert_eq!(step(st(1, None, None), Key(Activate)), st(1, Some(1), Some(1)), "Undo is disabled: skipped");
        assert_eq!(step(st(0, None, None), Key(Up)), st(0, Some(0), Some(4)));
        assert_eq!(step(st(1, None, None), Key(Up)), st(1, Some(1), Some(2)), "Paste is disabled: skipped");
        assert_eq!(step(st(3, None, None), Key(Down)), st(3, Some(3), None), "nothing to focus: open, focus stays on the button");
    }

    #[test]
    fn with_a_menu_open_from_its_button_left_and_right_open_the_next_one() {
        let open = st(0, Some(0), None);
        assert_eq!(step(open, Key(Next)), st(1, Some(1), None));
        assert_eq!(step(open, Key(Previous)), st(3, Some(3), None));
        assert_eq!(step(open, Key(Last)), st(3, Some(3), None));
        assert_eq!(step(open, Key(Char('v'))), st(2, Some(2), None));
        assert_eq!(step(open, Key(Close)), st(0, None, None));
        assert_eq!(step(open, Key(Tab)), st(0, None, None));
        assert_eq!(step(open, Key(Down)), st(0, Some(0), Some(0)));
    }

    #[test]
    fn in_a_menu_up_down_home_end_and_letters_skip_disabled_items_and_separators_and_wrap() {
        let at = |j| st(0, Some(0), Some(j));
        assert_eq!(step(at(0), Key(Down)), at(1));
        assert_eq!(step(at(1), Key(Down)), at(4), "over the separator and the disabled Print");
        assert_eq!(step(at(4), Key(Down)), at(0), "wraps");
        assert_eq!(step(at(0), Key(Up)), at(4), "wraps back");
        assert_eq!(step(at(4), Key(Up)), at(1));
        assert_eq!(step(at(1), Key(First)), at(0));
        assert_eq!(step(at(0), Key(Last)), at(4));
        assert_eq!(step(at(0), Key(Char('q'))), at(4));
        assert_eq!(step(at(0), Key(Char('p'))), at(0), "Print is disabled: no match");
        assert_eq!(step(at(0), Key(Char('o'))), at(1));
        let edit = |j| st(1, Some(1), Some(j));
        assert_eq!(step(edit(1), Key(Up)), edit(2), "Undo is disabled: wraps to Copy");
        assert_eq!(step(edit(2), Key(Down)), edit(1), "Paste is disabled: wraps to Cut");
        assert_eq!(step(edit(2), Key(First)), edit(1));
        assert_eq!(step(edit(1), Key(Last)), edit(2));
        assert_eq!(step(edit(1), Key(Char('c'))), edit(2), "the next C after Cut is Copy");
        assert_eq!(step(edit(2), Key(Char('c'))), edit(1), "and back round to Cut");
    }

    #[test]
    fn in_a_menu_left_and_right_open_the_neighbour_at_its_first_item_and_escape_goes_back_to_the_button() {
        assert_eq!(step(st(0, Some(0), Some(4)), Key(Next)), st(1, Some(1), Some(1)));
        assert_eq!(step(st(0, Some(0), Some(1)), Key(Previous)), st(3, Some(3), None), "the empty menu opens with focus on its button");
        assert_eq!(step(st(3, Some(3), None), Key(Next)), st(0, Some(0), None));
        assert_eq!(step(st(2, Some(2), Some(2)), Key(Close)), st(2, None, None));
        assert_eq!(step(st(2, Some(2), Some(2)), Key(Tab)), st(2, None, None));
        assert_eq!(step(st(2, Some(2), Some(2)), Key(Activate)), st(2, None, None), "choosing closes");
        assert_eq!(step(st(2, Some(2), Some(2)), Outside), st(2, None, None));
    }

    #[test]
    fn a_press_toggles_its_menu_and_hover_switches_only_while_one_is_open() {
        assert_eq!(step(st(0, None, None), Click(2)), st(2, Some(2), None));
        assert_eq!(step(st(2, Some(2), None), Click(2)), st(2, None, None));
        assert_eq!(step(st(2, Some(2), Some(0)), Click(0)), st(0, Some(0), None));
        assert_eq!(step(st(0, None, None), Hover(2)), st(0, None, None), "nothing open: hover does nothing");
        assert_eq!(step(st(0, Some(0), Some(1)), Hover(2)), st(2, Some(2), None));
        assert_eq!(step(st(0, Some(0), Some(1)), Hover(0)), st(0, Some(0), Some(1)), "its own button: focus stays in the menu");
        assert_eq!(step(st(0, None, None), Outside), st(0, None, None));
    }

    #[test]
    fn a_press_on_an_item_chooses_it_unless_it_is_disabled_or_a_separator() {
        let open = st(0, Some(0), None);
        assert_eq!(step(open, Choose(1)), st(0, None, None));
        assert_eq!(menubar_chosen(open, Choose(1), &menus()).map(|i| i.id.as_str()), Some("open"));
        for j in [2, 3, 9] {
            assert_eq!(step(open, Choose(j)), open, "item {j}");
            assert_eq!(menubar_chosen(open, Choose(j), &menus()), None, "item {j}");
        }
        assert_eq!(menubar_chosen(st(0, None, None), Choose(1), &menus()), None, "no menu open");
        let at = st(2, Some(2), Some(0));
        assert_eq!(menubar_chosen(at, Key(Activate), &menus()).map(|i| i.id.as_str()), Some("wrap"));
        assert_eq!(menubar_chosen(at, Key(Down), &menus()), None);
        assert_eq!(menubar_chosen(st(2, None, None), Key(Activate), &menus()), None, "Enter on a button opens, it does not choose");
    }

    #[test]
    fn no_menus_or_an_out_of_range_state_never_panics() {
        let s = st(0, None, None);
        for e in [Key(Next), Key(Down), Key(Char('a')), Click(0), Hover(0), Choose(0), Outside] {
            assert_eq!(menubar_step(s, e, &[]), s, "{e:?}");
        }
        let stale = st(9, Some(9), Some(9));
        for e in [Key(Next), Key(Down), Key(Up), Key(Activate), Key(Char('a')), Choose(0)] {
            let _ = step(stale, e);
            let _ = menubar_chosen(stale, e, &menus());
        }
    }

    #[test]
    fn a_quick_second_key_follows_the_state_not_the_lagging_focus() {
        // Down on File opened it at New; focus is still on the button when Down comes again.
        let ahead = st(0, Some(0), Some(0));
        assert_eq!(from_button(ahead, 0), ahead);
        assert_eq!(step(from_button(ahead, 0), Key(Down)), st(0, Some(0), Some(1)), "the second Down moves in the menu");
        // Left from Edit opened File; focus is still on Edit's item when Left comes again.
        assert_eq!(from_item(ahead, 1, 3), ahead);
        assert_eq!(step(from_item(ahead, 1, 3), Key(Previous)), st(3, Some(3), None));
        // With no item focused, the key is where focus is.
        assert_eq!(from_button(st(0, None, None), 2), st(2, None, None));
        assert_eq!(from_button(st(0, Some(0), None), 2), st(2, Some(0), None));
        assert_eq!(from_item(st(1, Some(1), None), 1, 3), st(1, Some(1), Some(3)));
    }

    #[test]
    fn shortcut_hints_are_short() {
        assert_eq!(menubar_shortcut_hint("Control+S"), "Ctrl S");
        assert_eq!(menubar_shortcut_hint("Meta+Shift+Z"), "Cmd Shift Z");
        assert_eq!(menubar_shortcut_hint("F2"), "F2");
        assert_eq!(menubar_shortcut_hint(""), "");
    }

    fn app() -> Element {
        rsx! { Menubar { id: "mb", label: "Editor", menus: menus() } }
    }

    #[test]
    fn it_renders_a_named_menubar_of_menu_buttons_with_one_in_the_tab_order() {
        let html = render(app);
        assert!(html.starts_with(r#"<div class="menubar" id="mb" data-state="closed"><div class="menubar-bar" role="menubar" aria-label="Editor">"#), "{html}");
        assert!(
            html.contains(r#"<div class="menubar-menu" role="none"><button class="menubar-trigger" id="mb-trigger-0" type="button" role="menuitem" aria-haspopup="menu" aria-expanded="false" aria-controls="mb-menu-0" tabindex="0">File</button>"#),
            "{html}"
        );
        assert!(html.contains(r#"id="mb-trigger-1" type="button" role="menuitem" aria-haspopup="menu" aria-expanded="false" aria-controls="mb-menu-1" tabindex="-1">Edit</button>"#), "{html}");
        assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "roving tabindex: {html}");
        assert!(html.contains(r#"<div class="menubar-popup" id="mb-menu-0" role="menu" aria-labelledby="mb-trigger-0" data-state="closed">"#), "{html}");
    }

    #[test]
    fn items_have_their_roles_states_shortcuts_and_separators() {
        let html = render(app);
        assert!(
            html.contains(r#"<div class="menubar-item" id="mb-item-0-0" role="menuitem" tabindex="-1" aria-keyshortcuts="Control+N"><span class="menubar-item-label">New</span><span class="menubar-item-shortcut" aria-hidden="true">Ctrl N</span></div>"#),
            "{html}"
        );
        assert!(html.contains(r#"<div class="menubar-separator" role="separator"></div>"#), "{html}");
        assert!(html.contains(r#"<div class="menubar-item" id="mb-item-0-3" role="menuitem" tabindex="-1" aria-disabled="true"><span class="menubar-item-label">Print</span></div>"#), "{html}");
        assert!(
            html.contains(r#"<div class="menubar-item" id="mb-item-2-0" role="menuitemcheckbox" tabindex="-1" aria-checked="true"><span class="menubar-item-mark" aria-hidden="true">✓</span><span class="menubar-item-label">Word wrap</span></div>"#),
            "{html}"
        );
        assert!(html.contains(r#"id="mb-item-2-2" role="menuitemradio" tabindex="-1" aria-checked="true"><span class="menubar-item-mark" aria-hidden="true">•</span>"#), "{html}");
        assert!(html.contains(r#"id="mb-item-2-3" role="menuitemradio" tabindex="-1" aria-checked="false"><span class="menubar-item-mark" aria-hidden="true"></span>"#), "{html}");
    }

    #[test]
    fn two_bars_never_share_ids() {
        fn two() -> Element {
            let m = vec![MenubarMenu::new("A", vec![MenubarItem::action("a", "A")])];
            rsx! { Menubar { label: "One", menus: m.clone() } Menubar { label: "Two", menus: m } }
        }
        let html = render(two);
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        assert_eq!(ids.len(), 8, "{html}");
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "{ids:?}");
    }

    #[test]
    fn its_scripts_escape_the_ids() {
        let f = focus_script("a'b\n");
        assert!(f.contains(r"getElementById('a\'b\n')") && f.contains("getClientRects().length") && f.contains("requestAnimationFrame"), "{f}");
    }

    fn rule(selector: &str) -> &'static str {
        css::rule(css::section("Menubar"), selector)
    }

    /// The lengths the bar writes itself, each with its reason.
    const OWN: [&str; 9] = [
        "60dvh", // the phone sheet's tallest, as the popover's
        "1px",   // borders and the separator
        "100%",  // the bar never wider than its container; a menu just under its button
        "16%",   // the shadow's share of the text colour, as the popover's
        "2px",   // the focus ring and the open button's underline
        "44px",  // touch targets
        "48rem", // the breakpoint (a media query cannot read a custom property)
        "12rem", // the narrowest menu
        "22rem", // the widest menu
    ];

    #[test]
    fn it_is_drawn_from_tokens_only() {
        css::assert_tokens_only("Menubar", &OWN);
        let css = css::section("Menubar");
        assert!(css.contains("var(--color-surface)") && css.contains("var(--color-border)"));
    }

    #[test]
    fn targets_are_44px_and_closed_menus_take_no_room() {
        assert!(rule(".menubar-trigger").contains("min-height: 44px"));
        assert!(rule(".menubar-item").contains("min-height: 44px"));
        let popup = rule(".menubar-popup");
        assert!(popup.contains("display: none"), "{popup}");
        assert!(rule(r#".menubar-popup[data-state="open"]"#).contains("display: block"));
        assert!(rule(r#".menubar-item[aria-disabled="true"]"#).contains("cursor: not-allowed"));
        // The open button is marked by more than its tint.
        assert!(rule(r#".menubar-trigger[aria-expanded="true"]"#).contains("box-shadow: inset 0 -2px 0 var(--color-accent)"));
    }

    #[test]
    fn on_a_phone_the_bar_scrolls_sideways_inside_itself_and_a_menu_is_a_sheet_and_from_48rem_it_drops_down() {
        let bar = rule(".menubar-bar");
        assert!(bar.contains("overflow-x: auto") && bar.contains("max-width: 100%"), "{bar}");
        let popup = rule(".menubar-popup");
        assert!(popup.contains("position: fixed") && popup.contains("max-height: 60dvh"), "a bottom sheet the bar's scroller cannot clip: {popup}");
        let wide = css::section("Menubar").split("@media (min-width: 48rem) {").nth(1).expect("a 48rem block");
        assert!(wide.contains(".menubar-bar { overflow: visible; flex-wrap: wrap; }"), "{wide}");
        assert!(wide.contains(".menubar-menu { position: relative; }") && wide.contains("position: absolute"), "{wide}");
    }

    #[test]
    fn it_holds_still_for_reduced_motion() {
        let reduced = css::section("Menubar").split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion block");
        assert!(reduced.contains(".menubar-trigger") && reduced.contains(".menubar-item") && reduced.contains("transition: none !important"), "{reduced}");
    }
}
