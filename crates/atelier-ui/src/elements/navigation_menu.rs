//! A header menu: plain links and triggers that open panels of link cards, with a disclosure list on a phone.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;

use super::popover::{focus_back_script, js_str, outside_press_script, stop_listening, Listening};

/// How long the pointer rests on a trigger before its panel opens.
pub(crate) const INTENT_MS: u32 = 150;
/// How long the pointer may be away before a panel that hover opened closes.
pub(crate) const CLOSE_MS: u32 = 300;
/// The space kept clear between a wide-layout panel and the viewport's edges, in CSS pixels (`--space-4`).
pub(crate) const GUTTER: f64 = 16.0;
/// The widest a panel gets, in rem; the same number as `min(52rem, ...)` in the stylesheet.
pub(crate) const PANEL_REM: f64 = 52.0;

/// Which top-level item's panel is open, and whether hover (rather than a click or a key) opened it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MenuState {
    pub open: Option<usize>,
    pub by_hover: bool,
}

/// Something that happened to the menu; the index is the top-level item's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuEvent {
    Click(usize),
    /// Opened from the keyboard.
    Open(usize),
    /// The hover intent delay ran out.
    Hover(usize),
    /// The pointer stayed away long enough.
    Leave,
    Escape,
    /// Focus left item `i`.
    Blur(usize),
    Outside,
    /// Focus moved to another top-level item with an arrow key.
    Move,
}

/// What a key on a top-level item means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuKey {
    Enter,
    Next,
    Previous,
    First,
    Last,
    Close,
}

/// The menu after `e`. Only one panel is ever open. A panel the pointer opened or switched to belongs to
/// hover: leaving closes it, and a click pins it rather than closing it. Hover never unpins a pinned panel.
pub(crate) fn menu_step(s: MenuState, e: MenuEvent) -> MenuState {
    use MenuEvent::*;
    let closed = MenuState::default();
    match e {
        Click(i) if s.open == Some(i) && !s.by_hover => closed,
        Click(i) | Open(i) => MenuState { open: Some(i), by_hover: false },
        Hover(i) if s.open == Some(i) => s,
        Hover(i) => MenuState { open: Some(i), by_hover: true },
        Leave if s.by_hover => closed,
        Blur(i) if s.open == Some(i) => closed,
        Escape | Outside | Move => closed,
        Leave | Blur(_) => s,
    }
}

/// What to do when the pointer enters top-level item `target` (`None` for a plain link): after how many
/// milliseconds to send which event, or `None` to cancel anything pending.
pub(crate) fn hover_plan(s: MenuState, target: Option<usize>) -> Option<(u32, MenuEvent)> {
    match (target, s.open) {
        (Some(i), Some(j)) if i == j => None,
        (Some(i), Some(_)) => Some((0, MenuEvent::Hover(i))),
        (Some(i), None) => Some((INTENT_MS, MenuEvent::Hover(i))),
        (None, Some(_)) if s.by_hover => Some((CLOSE_MS, MenuEvent::Leave)),
        (None, _) => None,
    }
}

/// The meaning of `key` on a top-level trigger (`on_trigger`) or plain link, or `None` to leave it alone.
/// Right to left (`rtl`), the left arrow goes to the next item.
pub(crate) fn menu_key(key: &str, on_trigger: bool, rtl: bool) -> Option<MenuKey> {
    let (right, left) = if rtl { (MenuKey::Previous, MenuKey::Next) } else { (MenuKey::Next, MenuKey::Previous) };
    match key {
        "Enter" | " " | "ArrowDown" if on_trigger => Some(MenuKey::Enter),
        "ArrowRight" => Some(right),
        "ArrowLeft" => Some(left),
        "Home" => Some(MenuKey::First),
        "End" => Some(MenuKey::Last),
        "Escape" => Some(MenuKey::Close),
        _ => None,
    }
}

/// The top-level item to focus after `key`, wrapping at both ends.
pub(crate) fn menu_move(current: usize, len: usize, key: MenuKey) -> usize {
    if len == 0 {
        return 0;
    }
    match key {
        MenuKey::Next => (current + 1) % len,
        MenuKey::Previous => (current + len - 1) % len,
        MenuKey::First => 0,
        MenuKey::Last => len - 1,
        _ => current,
    }
}

/// Where a wide-layout panel goes so that it stays `GUTTER` inside a `viewport` that wide: its shift along
/// the inline axis from its trigger's start edge, and the widest it may be. `start` is the trigger's distance
/// from the viewport's start edge (the left, or the right when right to left); `width` is the panel's widest.
pub(crate) fn panel_place(start: f64, width: f64, viewport: f64) -> (f64, f64) {
    let max = (viewport - 2.0 * GUTTER).max(0.0);
    let width = width.min(max);
    (0f64.min(viewport - GUTTER - width - start).max(GUTTER - start), max)
}

/// Measure, for the wide layout only, where the trigger's item starts, the root font size and the viewport
/// width (without its scrollbar); send an empty list on a phone.
fn place_script(base: &str, trigger: &str) -> String {
    let (base, trigger) = (js_str(base), js_str(trigger));
    format!(
        "const m = document.getElementById('{base}'), li = document.getElementById('{trigger}')?.closest('li'); \
         if (!m || !li || !matchMedia('(min-width: 48rem)').matches) {{ dioxus.send([]); }} else {{ \
         const r = li.getBoundingClientRect(), vw = document.documentElement.clientWidth; \
         dioxus.send([getComputedStyle(m).direction === 'rtl' ? document.documentElement.getBoundingClientRect().right - r.right : r.left, parseFloat(getComputedStyle(document.documentElement).fontSize), vw]); }}"
    )
}

/// Whether a click is a plain one, which a card's `onnavigate` takes over: the primary button (or none, for a click
/// from the keyboard) and no modifier key.
pub(crate) fn plain_click(button: Option<dioxus::html::input_data::MouseButton>, modifiers: Modifiers) -> bool {
    button.is_none_or(|b| b == dioxus::html::input_data::MouseButton::Primary) && modifiers.is_empty()
}

fn focus(id: &str) {
    document::eval(&format!("document.getElementById('{}')?.focus()", js_str(id)));
}

/// Shared by every part of one menu.
#[derive(Clone)]
struct Menu {
    base: String,
    state: Signal<MenuState>,
    /// The open panel's index, shift and widest, once measured.
    place: Signal<Option<(usize, f64, f64)>>,
    count: Rc<Cell<usize>>,
    timer: Rc<Cell<Option<Task>>>,
    rtl: Rc<Cell<bool>>,
}

impl Menu {
    fn item(&self, i: usize) -> String {
        format!("{}-item-{i}", self.base)
    }
    fn panel(&self, i: usize) -> String {
        format!("{}-panel-{i}", self.base)
    }
    fn send(&self, e: MenuEvent) {
        let mut state = self.state;
        // Copy the state out first: a read guard held across `set` would panic.
        let now = *state.peek();
        let next = menu_step(now, e);
        if next != now {
            state.set(next);
        }
    }
    fn cancel(&self) {
        if let Some(t) = self.timer.take() {
            t.cancel();
        }
    }
    /// Send `e` after `ms`, unless something else is scheduled first. Hover only acts on the wide layout.
    fn schedule(&self, ms: u32, e: MenuEvent) {
        self.cancel();
        let menu = self.clone();
        let script = format!("await new Promise((r) => setTimeout(r, {ms})); dioxus.send(matchMedia('(min-width: 48rem)').matches);");
        self.timer.set(Some(spawn(async move {
            if let Ok(true) = document::eval(&script).recv::<bool>().await {
                menu.send(e);
            }
        })));
    }
    fn pointer(&self, e: &PointerEvent, target: Option<usize>) {
        if e.pointer_type() == "mouse" {
            let now = *self.state.peek();
            match hover_plan(now, target) {
                Some((ms, ev)) => self.schedule(ms, ev),
                None => self.cancel(),
            }
        }
    }
    /// The arrows, Home and End on top-level item `i`.
    fn keys(&self, e: &KeyboardEvent, i: usize, on_trigger: bool) -> Option<MenuKey> {
        let key = menu_key(&e.key().to_string(), on_trigger, self.rtl.get());
        if let Some(k @ (MenuKey::Next | MenuKey::Previous | MenuKey::First | MenuKey::Last)) = key {
            e.prevent_default();
            self.cancel();
            self.send(MenuEvent::Move);
            focus(&self.item(menu_move(i, self.count.get(), k)));
        }
        key
    }
}

/// A header menu: `NavigationItem` links and `NavigationTrigger`s, each with a `NavigationPanel` of
/// `NavigationLinkCard`s.
///
/// From 48rem the items sit in a row and a panel drops below its trigger as a card, moved and narrowed as
/// needed to stay inside the viewport; below 48rem they stack and a panel opens in place, as a disclosure.
/// A trigger is a native button with `aria-expanded` and `aria-controls`; a closed panel is not displayed,
/// so it is out of the tab order. Click, Enter, Space or ArrowDown open a panel (the keys also move focus to
/// its first link); Escape closes it and puts focus back on its trigger; Left, Right (swapped right to
/// left), Home and End move between the top-level items; tabbing out or pressing outside closes it. Only
/// one panel is open at a time. With a mouse on the wide layout, a trigger opens after a short rest and
/// moving between triggers keeps a panel open. Colours, spacing, radii and type sizes come from tokens;
/// reduced motion drops the fade. `data-ready` appears on the `nav` once the menu is live in the browser,
/// and `data-listening` while it listens for a press outside an open panel.
///
/// Limitations: items are counted as they first render, so keep the set of items fixed; and a panel is
/// placed when it opens, so resizing the window while one is open can leave it overhanging until it is
/// opened again.
#[component]
pub fn NavigationMenu(
    /// Names the navigation landmark, for example "Main".
    #[props(into)]
    label: String,
    /// The `nav`'s id, and the prefix of every other id: item `n` (links and triggers, counted from 0 in
    /// order) is `{id}-item-{n}` and a trigger's panel `{id}-panel-{n}`. Made up when empty.
    #[props(default)]
    id: String,
    /// The items: `NavigationItem`s and `NavigationTrigger`s.
    children: Element,
) -> Element {
    let base = if id.is_empty() { format!("navigation-menu-{}", dioxus::core::current_scope_id().0) } else { id };
    let state = use_signal(MenuState::default);
    let mut place = use_signal(|| None);
    let mut ready = use_signal(|| false);
    let menu = use_context_provider(|| Menu { base: base.clone(), state, place, count: Rc::default(), timer: Rc::default(), rtl: Rc::default() });
    let listening = use_hook(|| Rc::new(Listening::default()));
    let placing = use_hook(|| Rc::new(Cell::new(None::<Task>)));

    let mount = menu.clone();
    use_effect(move || {
        let menu = mount.clone();
        spawn(async move {
            let script = format!("dioxus.send(getComputedStyle(document.getElementById('{}')).direction === 'rtl')", js_str(&menu.base));
            if let Ok(rtl) = document::eval(&script).recv::<bool>().await {
                menu.rtl.set(rtl);
            }
            ready.set(true);
        });
    });

    let open = state().open;
    let (watch, watching, measuring) = (menu.clone(), listening.clone(), placing.clone());
    use_effect(use_reactive!(|open| {
        stop_listening(&watching);
        if let Some(t) = measuring.take() {
            t.cancel();
        }
        place.set(None);
        let Some(i) = open else {
            watch.cancel();
            return;
        };
        let menu = watch.clone();
        let mut outside = document::eval(&outside_press_script(&menu.base, "true"));
        let task = spawn(async move {
            if outside.recv::<bool>().await.is_ok() {
                menu.send(MenuEvent::Outside);
            }
        });
        watching.set(Some((task, outside)));
        let (menu, script) = (watch.clone(), place_script(&watch.base, &watch.item(i)));
        measuring.set(Some(spawn(async move {
            if let Ok(m) = document::eval(&script).recv::<Vec<f64>>().await {
                // Only for the panel still open: copy the state out rather than hold a read guard over the set.
                let still_open = menu.state.peek().open == Some(i);
                if let (&[start, rem, viewport], true) = (&m[..], still_open) {
                    let (shift, max) = panel_place(start, PANEL_REM * rem, viewport);
                    place.set(Some((i, shift, max)));
                }
            }
        })));
    }));
    let (dropping, dropped, unplaced) = (menu.clone(), listening.clone(), placing.clone());
    use_drop(move || {
        stop_listening(&dropped);
        if let Some(t) = unplaced.take() {
            t.cancel();
        }
        dropping.cancel();
    });

    let (keys, leave) = (menu.clone(), menu.clone());
    rsx! {
        nav {
            class: "navigation-menu",
            id: "{base}",
            aria_label: "{label}",
            "data-state": if open.is_some() { "open" } else { "closed" },
            "data-ready": if ready() { Some("true") } else { None },
            onkeydown: move |e: KeyboardEvent| {
                let open = keys.state.peek().open;
                if let (Some(MenuKey::Close), Some(i)) = (menu_key(&e.key().to_string(), false, false), open) {
                    e.prevent_default();
                    keys.send(MenuEvent::Escape);
                    document::eval(&focus_back_script(&keys.panel(i), &keys.item(i)));
                }
            },
            onpointerleave: move |e: PointerEvent| {
                if e.pointer_type() == "mouse" {
                    leave.schedule(CLOSE_MS, MenuEvent::Leave);
                }
            },
            ul { class: "navigation-menu-list", {children} }
        }
    }
}

/// A plain link at the top of a [`NavigationMenu`].
#[component]
pub fn NavigationItem(
    /// Where the link goes.
    #[props(into)]
    href: String,
    /// Marks the link as the page you are on (`aria-current="page"`).
    #[props(default)]
    current: bool,
    /// The link text.
    children: Element,
) -> Element {
    let menu = use_context::<Menu>();
    let i = use_hook(|| menu.count.replace(menu.count.get() + 1));
    let (hover, keys) = (menu.clone(), menu.clone());
    rsx! {
        li { class: "navigation-menu-item", onpointerenter: move |e| hover.pointer(&e, None),
            a {
                class: "navigation-menu-link",
                id: menu.item(i),
                href: "{href}",
                aria_current: if current { Some("page") } else { None },
                onkeydown: move |e: KeyboardEvent| {
                    keys.keys(&e, i, false);
                },
                {children}
            }
        }
    }
}

/// The top-level index of the trigger a [`NavigationPanel`] belongs to.
#[derive(Clone, Copy)]
struct PanelOf(usize);

/// A top-level button in a [`NavigationMenu`] that opens the [`NavigationPanel`] given as its child.
#[component]
pub fn NavigationTrigger(
    /// The button text; a chevron follows it and turns over when the panel is open.
    #[props(into)]
    label: String,
    /// Shows only the chevron, in a 44px square: `label` stays the button's name, visually hidden but read aloud. For
    /// a trigger beside a link that already says what it opens.
    #[props(default)]
    icon_only: bool,
    /// One `NavigationPanel`.
    children: Element,
) -> Element {
    let menu = use_context::<Menu>();
    let i = use_hook(|| menu.count.replace(menu.count.get() + 1));
    use_context_provider(|| PanelOf(i));
    let open = (menu.state)().open == Some(i);
    let (hover, keys, click, blur) = (menu.clone(), menu.clone(), menu.clone(), menu.clone());
    let enter = format!(
        "(() => {{ const t = document.getElementById('{}'), p = document.getElementById('{}'); let n = 20; \
         const go = () => {{ if (t?.getAttribute('aria-expanded') !== 'true' && n-- > 0) return requestAnimationFrame(go); \
         p && (p.querySelector('a[href], button:not([disabled])') || p).focus(); }}; go(); }})()",
        js_str(&menu.item(i)),
        js_str(&menu.panel(i)),
    );
    let trigger_id = js_str(&menu.item(i));
    rsx! {
        li {
            class: "navigation-menu-item",
            onpointerenter: move |e| hover.pointer(&e, Some(i)),
            onfocusout: move |_| {
                let (menu, id) = (blur.clone(), trigger_id.clone());
                spawn(async move {
                    let script = format!("await new Promise((r) => setTimeout(r, 0)); dioxus.send(!!document.getElementById('{id}')?.closest('li')?.contains(document.activeElement));");
                    if let Ok(false) = document::eval(&script).recv::<bool>().await {
                        menu.send(MenuEvent::Blur(i));
                    }
                });
            },
            button {
                class: if icon_only { "navigation-menu-trigger navigation-menu-trigger--icon" } else { "navigation-menu-trigger" },
                id: menu.item(i),
                r#type: "button",
                aria_expanded: "{open}",
                aria_controls: menu.panel(i),
                onclick: move |_| {
                    click.cancel();
                    click.send(MenuEvent::Click(i));
                },
                // Space would also click on release in some browsers, undoing the open.
                onkeyup: move |e: KeyboardEvent| {
                    if e.key() == Key::Character(" ".into()) {
                        e.prevent_default();
                    }
                },
                onkeydown: move |e: KeyboardEvent| {
                    if keys.keys(&e, i, true) == Some(MenuKey::Enter) {
                        e.prevent_default();
                        keys.cancel();
                        keys.send(MenuEvent::Open(i));
                        document::eval(&enter);
                    }
                },
                if icon_only {
                    span { class: "navigation-menu-trigger-label", "{label}" }
                } else {
                    "{label}"
                }
                svg { class: "navigation-menu-chevron", view_box: "0 0 16 16", "aria-hidden": "true", "focusable": "false",
                    path { d: "M4 6l4 4 4-4", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
                }
            }
            {children}
        }
    }
}

/// The panel a [`NavigationTrigger`] opens, as its only child.
#[component]
pub fn NavigationPanel(
    /// An optional block shown as one more column of the panel (last, and below the groups on a phone),
    /// such as an announcement with a link.
    #[props(default)]
    featured: Option<Element>,
    /// The groups of links. Wrap each group in `div { class: "navigation-menu-group" }`, optionally starting
    /// with a `p { class: "navigation-menu-group-title" }`, and fill it with `NavigationLinkCard`s. Each group
    /// is a column on the wide layout; the columns wrap rather than overflow.
    children: Element,
) -> Element {
    let menu = use_context::<Menu>();
    let PanelOf(i) = use_context::<PanelOf>();
    let open = (menu.state)().open == Some(i);
    let style = match (menu.place)() {
        Some((j, shift, max)) if j == i => Some(format!("--navigation-panel-shift: {shift}px; --navigation-panel-max: {max}px;")),
        _ => None,
    };
    rsx! {
        div { class: "navigation-menu-panel", id: menu.panel(i), "data-state": if open { "open" } else { "closed" }, tabindex: "-1", style,
            div { class: "navigation-menu-groups", {children} }
            if let Some(featured) = featured {
                div { class: "navigation-menu-featured", {featured} }
            }
        }
    }
}

/// A link in a [`NavigationPanel`]. Choosing it closes the panel.
#[component]
pub fn NavigationLinkCard(
    /// Where the link goes.
    #[props(into)]
    href: String,
    /// The link's name, in bold.
    #[props(into)]
    title: String,
    /// One short line under the title; cut off with an ellipsis when it does not fit. Left out when empty.
    #[props(default, into)]
    description: String,
    /// A decorative icon (an inline SVG) in a tinted tile before the text; hidden from screen readers.
    #[props(default)]
    icon: Option<Element>,
    /// Marks the card as the page you are on (`aria-current="page"`, drawn underlined and bolder).
    #[props(default)]
    current: bool,
    /// Takes over a plain left click: the browser's navigation is prevented and this gets `href`, for example to
    /// push a router route. Clicks with a modifier key are left to the browser (a new tab, a download).
    #[props(default)]
    onnavigate: Option<EventHandler<String>>,
) -> Element {
    let menu = try_use_context::<Menu>();
    let to = href.clone();
    rsx! {
        a {
            class: "navigation-link-card",
            href: "{href}",
            aria_current: if current { Some("page") } else { None },
            onclick: move |e: MouseEvent| {
                if let (Some(go), true) = (&onnavigate, plain_click(e.trigger_button(), e.modifiers())) {
                    e.prevent_default();
                    go.call(to.clone());
                }
                if let Some(menu) = &menu {
                    menu.send(MenuEvent::Outside);
                }
            },
            if let Some(icon) = icon {
                span { class: "navigation-link-card-icon", aria_hidden: "true", {icon} }
            }
            span { class: "navigation-link-card-text",
                span { class: "navigation-link-card-title", "{title}" }
                if !description.is_empty() {
                    span { class: "navigation-link-card-description", "{description}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;
    use MenuEvent::*;

    const CLOSED: MenuState = MenuState { open: None, by_hover: false };
    fn open(i: usize, by_hover: bool) -> MenuState {
        MenuState { open: Some(i), by_hover }
    }

    #[test]
    fn every_event_from_every_state() {
        let (pinned, hovered) = (open(1, false), open(1, true));
        // (event, from closed, from pinned 1, from hover-opened 1)
        let table = [
            (Click(1), open(1, false), CLOSED, open(1, false)),
            (Click(2), open(2, false), open(2, false), open(2, false)),
            (Open(1), open(1, false), pinned, open(1, false)),
            (Open(2), open(2, false), open(2, false), open(2, false)),
            (Hover(1), open(1, true), pinned, hovered),
            (Hover(2), open(2, true), open(2, true), open(2, true)),
            (Leave, CLOSED, pinned, CLOSED),
            (Escape, CLOSED, CLOSED, CLOSED),
            (Blur(1), CLOSED, CLOSED, CLOSED),
            (Blur(2), CLOSED, pinned, hovered),
            (Outside, CLOSED, CLOSED, CLOSED),
            (Move, CLOSED, CLOSED, CLOSED),
        ];
        for (event, from_closed, from_pinned, from_hovered) in table {
            assert_eq!(menu_step(CLOSED, event), from_closed, "{event:?} from closed");
            assert_eq!(menu_step(pinned, event), from_pinned, "{event:?} from pinned");
            assert_eq!(menu_step(hovered, event), from_hovered, "{event:?} from hover-opened");
        }
    }

    #[test]
    fn a_click_pinned_panel_is_not_unpinned_by_hover() {
        let pinned = menu_step(CLOSED, Click(0));
        assert_eq!(menu_step(pinned, Hover(0)), pinned);
        assert_eq!(menu_step(menu_step(pinned, Hover(0)), Leave), pinned, "and so leaving does not close it");
        // A panel the pointer switched to belongs to hover, so a click that lands just after the switch pins it
        // rather than closing it.
        assert_eq!(menu_step(menu_step(pinned, Hover(2)), Click(2)), open(2, false));
    }

    #[test]
    fn hover_waits_for_intent_but_switches_at_once_when_a_panel_is_open() {
        assert_eq!(hover_plan(CLOSED, Some(1)), Some((INTENT_MS, Hover(1))));
        assert_eq!(hover_plan(open(0, true), Some(1)), Some((0, Hover(1))));
        assert_eq!(hover_plan(open(1, true), Some(1)), None, "already open: nothing to wait for");
        assert_eq!(hover_plan(open(1, true), None), Some((CLOSE_MS, Leave)), "a plain link closes a hover-opened panel");
        assert_eq!(hover_plan(open(1, false), None), None);
        assert_eq!(hover_plan(CLOSED, None), None);
        assert!(INTENT_MS > 0 && INTENT_MS < CLOSE_MS);
    }

    #[test]
    fn keys_open_move_and_close() {
        for key in ["Enter", " ", "ArrowDown"] {
            assert_eq!(menu_key(key, true, false), Some(MenuKey::Enter), "{key}");
            assert_eq!(menu_key(key, false, false), None, "{key} on a plain link is the browser's");
        }
        assert_eq!(menu_key("ArrowRight", false, false), Some(MenuKey::Next));
        assert_eq!(menu_key("ArrowLeft", true, false), Some(MenuKey::Previous));
        assert_eq!(menu_key("Home", true, false), Some(MenuKey::First));
        assert_eq!(menu_key("End", false, false), Some(MenuKey::Last));
        assert_eq!(menu_key("Escape", true, false), Some(MenuKey::Close));
        for key in ["Tab", "a", "ArrowUp", "Esc"] {
            assert_eq!(menu_key(key, true, false), None, "{key}");
        }
    }

    #[test]
    fn right_to_left_swaps_the_arrows_only() {
        assert_eq!(menu_key("ArrowLeft", true, true), Some(MenuKey::Next));
        assert_eq!(menu_key("ArrowRight", false, true), Some(MenuKey::Previous));
        assert_eq!(menu_key("Home", false, true), Some(MenuKey::First));
        assert_eq!(menu_key("End", true, true), Some(MenuKey::Last));
        assert_eq!(menu_key("ArrowDown", true, true), Some(MenuKey::Enter));
    }

    #[test]
    fn left_and_right_wrap_around_the_items() {
        assert_eq!(menu_move(0, 3, MenuKey::Next), 1);
        assert_eq!(menu_move(2, 3, MenuKey::Next), 0);
        assert_eq!(menu_move(0, 3, MenuKey::Previous), 2);
        assert_eq!(menu_move(1, 3, MenuKey::First), 0);
        assert_eq!(menu_move(1, 3, MenuKey::Last), 2);
        assert_eq!(menu_move(0, 0, MenuKey::Next), 0, "no items: no move");
    }

    #[test]
    fn a_panel_stays_inside_the_viewport() {
        assert_eq!(panel_place(300.0, 700.0, 1280.0), (0.0, 1248.0), "it fits under its trigger");
        let (shift, max) = panel_place(700.0, 832.0, 960.0);
        assert_eq!((shift, max), (-588.0, 928.0), "it moves back from the end edge");
        assert_eq!(700.0 + shift + 832.0, 960.0 - GUTTER);
        let (shift, max) = panel_place(400.0, 832.0, 768.0);
        assert_eq!((shift, max), (-384.0, 736.0), "too wide: narrowed to the viewport and moved to its start");
        assert_eq!(panel_place(4.0, 200.0, 1000.0).0, 12.0, "it never starts inside the gutter");
        assert_eq!(panel_place(0.0, 100.0, 20.0), (16.0, 0.0), "a tiny viewport does not panic");
    }

    #[test]
    fn its_scripts_escape_the_ids() {
        let place = place_script("m'\n", "m'\n-item-0");
        assert!(place.contains(r"getElementById('m\'\n')") && place.contains("clientWidth") && place.contains("rtl"), "{place}");
        // Right to left, the start distance is from the page's right edge (not innerWidth, which counts the scrollbar).
        assert!(place.contains("document.documentElement.getBoundingClientRect().right - r.right"), "{place}");
    }

    fn sample() -> Element {
        rsx! {
            NavigationMenu { id: "m", label: "Main",
                NavigationItem { href: "/pricing", current: true, "Pricing" }
                NavigationTrigger { label: "Product",
                    NavigationPanel { featured: rsx! { p { "New" } },
                        NavigationLinkCard { href: "/a", title: "Analytics", description: "See what happens", icon: rsx! { svg {} } }
                        NavigationLinkCard { href: "/b", title: "Billing" }
                    }
                }
            }
        }
    }

    #[test]
    fn it_renders_a_named_list_of_links_and_closed_triggers_that_control_their_panels() {
        let html = render(sample);
        assert!(html.starts_with(r#"<nav class="navigation-menu" id="m" aria-label="Main" data-state="closed"><ul class="navigation-menu-list">"#), "{html}");
        assert!(html.contains(r#"<li class="navigation-menu-item"><a class="navigation-menu-link" id="m-item-0" href="/pricing" aria-current="page">Pricing</a></li>"#), "{html}");
        assert!(
            html.contains(r#"<button class="navigation-menu-trigger" id="m-item-1" type="button" aria-expanded="false" aria-controls="m-panel-1">Product<svg class="navigation-menu-chevron""#),
            "{html}"
        );
        assert!(html.contains(r#"<div class="navigation-menu-panel" id="m-panel-1" data-state="closed" tabindex="-1"><div class="navigation-menu-groups">"#), "{html}");
        assert!(html.contains(r#"<div class="navigation-menu-featured"><p>New</p></div>"#), "{html}");
    }

    #[test]
    fn a_link_card_has_a_title_and_an_optional_description_and_icon() {
        let html = render(sample);
        assert!(
            html.contains(r#"<a class="navigation-link-card" href="/a"><span class="navigation-link-card-icon" aria-hidden="true"><svg></svg></span><span class="navigation-link-card-text"><span class="navigation-link-card-title">Analytics</span><span class="navigation-link-card-description">See what happens</span></span></a>"#),
            "{html}"
        );
        assert!(html.contains(r#"<a class="navigation-link-card" href="/b"><span class="navigation-link-card-text"><span class="navigation-link-card-title">Billing</span></span></a>"#), "{html}");
    }

    #[test]
    fn two_menus_never_share_ids_and_a_plain_link_is_not_current_by_default() {
        fn app() -> Element {
            rsx! {
                NavigationMenu { label: "One", NavigationItem { href: "/", "Home" } NavigationTrigger { label: "A", NavigationPanel { "x" } } }
                NavigationMenu { label: "Two", NavigationItem { href: "/", "Home" } NavigationTrigger { label: "B", NavigationPanel { "y" } } }
            }
        }
        let html = render(app);
        assert!(!html.contains("aria-current"), "{html}");
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        assert_eq!(ids.len(), 8, "{html}");
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "duplicate ids: {ids:?}");
    }

    #[test]
    fn an_icon_only_trigger_keeps_its_label_as_a_visually_hidden_name_and_a_card_can_be_current() {
        fn app() -> Element {
            rsx! {
                NavigationMenu { id: "m", label: "Main",
                    NavigationTrigger { label: "Browse", icon_only: true,
                        NavigationPanel { NavigationLinkCard { href: "/a", title: "A", current: true } }
                    }
                }
            }
        }
        let html = render(app);
        let at = html.find(r#"id="m-item-0""#).unwrap();
        let button = &html[html[..at].rfind("<button").unwrap()..];
        let button = &button[..button.find("</button>").unwrap()];
        assert!(button.contains(r#"class="navigation-menu-trigger navigation-menu-trigger--icon""#), "{button}");
        assert!(button.contains(r#"<span class="navigation-menu-trigger-label">Browse</span><svg"#), "the name is the button's text: {button}");
        assert!(!button.contains("aria-label"), "{button}");
        assert!(html.contains(r#"<a class="navigation-link-card" href="/a" aria-current="page">"#), "{html}");
        // The hidden name uses the clip pattern (still read, and still there in forced colours), not transparent text.
        let label = declarations(".navigation-menu-trigger--icon .navigation-menu-trigger-label");
        assert!(label.contains("clip: rect(0 0 0 0)") && label.contains("position: absolute") && !label.contains("transparent"), "{label}");
        assert!(declarations(".navigation-menu-trigger--icon").contains("width: 44px"));
        // The current card is marked by more than colour.
        let current = declarations(r#".navigation-link-card[aria-current="page"] .navigation-link-card-title"#);
        assert!(current.contains("text-decoration-line: underline") && current.contains("font-weight: 700"), "{current}");
    }

    #[test]
    fn onnavigate_takes_plain_clicks_only() {
        use dioxus::html::input_data::MouseButton;
        assert!(plain_click(Some(MouseButton::Primary), Modifiers::empty()));
        assert!(plain_click(None, Modifiers::empty()), "Enter on a focused link");
        for m in [Modifiers::CONTROL, Modifiers::META, Modifiers::SHIFT, Modifiers::ALT] {
            assert!(!plain_click(Some(MouseButton::Primary), m), "{m:?} opens a tab or window");
        }
        assert!(!plain_click(Some(MouseButton::Auxiliary), Modifiers::empty()));
    }

    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    fn section() -> &'static str {
        let start = COMPONENTS_SRC.find("/* NavigationMenu").expect("NavigationMenu section");
        let end = start + COMPONENTS_SRC[start..].find("/* end NavigationMenu */").expect("end of NavigationMenu");
        &COMPONENTS_SRC[start..end]
    }

    #[test]
    fn closed_panels_are_hidden_out_of_the_tab_order_and_targets_are_44px() {
        let closed = declarations(".navigation-menu-panel");
        assert!(closed.contains("display: none") && closed.contains("visibility: hidden"), "{closed}");
        let open = declarations(r#".navigation-menu-panel[data-state="open"]"#);
        assert!(open.contains("display: grid") && open.contains("visibility: visible"), "{open}");
        for rule in [".navigation-menu-trigger, .navigation-menu-link", ".navigation-link-card"] {
            assert!(declarations(rule).contains("min-height: 44px"), "{rule}");
        }
        assert!(declarations(r#".navigation-menu-trigger[aria-expanded="true"] .navigation-menu-chevron"#).contains("rotate("));
    }

    /// The lengths the menu may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 5] = [
        "1px",   // borders
        "44px",  // touch targets
        "48rem", // the breakpoint (a media query cannot read a custom property)
        "52rem", // the widest panel, PANEL_REM
        "15rem", // the narrowest column before the panel wraps
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_no_raw_colours_lengths_radii_or_type_sizes() {
        let css = section();
        assert!(!css.contains('#'), "raw colour in {css}");
        for word in css.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
            let is_length = word.starts_with(|c: char| c.is_ascii_digit() || c == '.') && ["px", "em"].iter().any(|u| word.ends_with(u));
            assert!(!is_length || OWN_LENGTHS.contains(&word), "raw length {word} in the NavigationMenu CSS");
        }
        for (property, token) in [("border-radius:", "var(--radius-"), ("font-size:", "var(--text-")] {
            for (at, _) in css.match_indices(property) {
                assert!(css[at + property.len()..].trim_start().starts_with(token), "{}", &css[at..at + 60]);
            }
        }
        assert!(css.contains("min(52rem") && PANEL_REM == 52.0, "the stylesheet and PANEL_REM agree");
        assert!(css.contains("var(--color-surface)") && css.contains("var(--color-border)"));
    }

    #[test]
    fn it_is_a_disclosure_list_on_a_phone_and_dropdowns_under_their_triggers_from_48rem() {
        let wide = section().split("@media (min-width: 48rem) {").nth(1).expect("a 48rem block");
        assert!(wide.contains(".navigation-menu-list { flex-direction: row"), "{wide}");
        assert!(wide.contains(".navigation-menu-item { position: relative; }"), "{wide}");
        assert!(wide.contains("position: absolute") && wide.contains("inset-inline-start: var(--navigation-panel-shift, 0)"), "{wide}");
        assert!(declarations(".navigation-menu-list").contains("flex-direction: column"));
        let panel = declarations(".navigation-menu-panel");
        assert!(panel.contains("repeat(auto-fit, minmax(min(15rem, 100%), 1fr))") && panel.contains("padding-inline-start"), "{panel}");
        assert!(declarations(".navigation-menu-groups").contains("display: contents"), "groups and featured share the grid");
    }

    #[test]
    fn it_opens_without_the_fade_slide_or_turn_for_reduced_motion() {
        let reduced = section().split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion block");
        let reduced = &reduced[..reduced.find("\n}").unwrap()];
        assert!(reduced.contains(".navigation-menu-panel") && reduced.contains(".navigation-menu-chevron"), "{reduced}");
        assert!(reduced.contains("transition: none !important"), "beats the tokens' near-zero duration: {reduced}");
        assert_eq!(COMPONENTS_SRC.matches('{').count(), COMPONENTS_SRC.matches('}').count(), "unbalanced braces");
    }
}
