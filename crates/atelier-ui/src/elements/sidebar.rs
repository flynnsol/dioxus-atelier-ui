//! A side navigation: named sections of links, a menu button on a phone and an optional icon rail from its breakpoint.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::{DynamicNode, TemplateNode};
use dioxus::prelude::*;

use super::navigation_menu::plain_click;
use super::popover::js_str;

/// Where a [`Sidebar`] turns from a phone menu into a column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarBreakpoint {
    /// From 48rem.
    #[default]
    Md,
    /// From 64rem.
    Lg,
}

/// What reaches a [`Sidebar`]'s phone menu: its button, a chosen item, or Escape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarInput {
    Toggle,
    Choose,
    Escape,
}

/// The phone menu's next open state, and whether focus goes back to the menu button.
pub fn sidebar_step(open: bool, input: SidebarInput) -> (bool, bool) {
    match input {
        SidebarInput::Toggle => (!open, false),
        SidebarInput::Choose => (false, false),
        SidebarInput::Escape => (false, open),
    }
}

/// What a key on a [`SidebarItem`] means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarKey {
    Next,
    Previous,
    First,
    Last,
}

/// The meaning of `key` on an item, or `None` to leave it to the browser: with Alt, Control, Meta or Shift held it is
/// always the browser's (a shortcut, or selecting text).
pub fn sidebar_key(key: &str, modifiers: Modifiers) -> Option<SidebarKey> {
    if modifiers.intersects(Modifiers::ALT | Modifiers::CONTROL | Modifiers::META | Modifiers::SHIFT) {
        return None;
    }
    match key {
        "ArrowDown" => Some(SidebarKey::Next),
        "ArrowUp" => Some(SidebarKey::Previous),
        "Home" => Some(SidebarKey::First),
        "End" => Some(SidebarKey::Last),
        _ => None,
    }
}

/// The item to focus after `key`, from item `current` of `len`; it stops at both ends.
pub fn sidebar_move(current: usize, len: usize, key: SidebarKey) -> usize {
    let last = len.saturating_sub(1);
    match key {
        SidebarKey::Next => (current + 1).min(last),
        SidebarKey::Previous => current.min(last).saturating_sub(1),
        SidebarKey::First => 0,
        SidebarKey::Last => last,
    }
}

/// `value` when it is safe to write into the style attribute as a length, else `0px`: empty values and anything that
/// could end the declaration or the attribute (`;`, braces, angle brackets, quotes, a backslash) are refused.
pub fn sidebar_sticky_top(value: &str) -> &str {
    let v = value.trim();
    if v.is_empty() || v.contains([';', '{', '}', '<', '>', '"', '\'', '\\']) {
        "0px"
    } else {
        v
    }
}

/// The first letter of an item's text, upper-cased, for the rail when the item has no icon; `None` when the text is
/// not plain text that can be read here.
fn initial_of(children: &Element) -> Option<String> {
    let node = children.as_ref().ok()?;
    node.template.roots.iter().find_map(|root| {
        let text: &str = match root {
            TemplateNode::Text { text } => text,
            TemplateNode::Dynamic { id } => match node.dynamic_nodes.get(*id)? {
                DynamicNode::Text(t) => &t.value,
                _ => return None,
            },
            _ => return None,
        };
        text.trim().chars().next().map(|c| c.to_uppercase().collect())
    })
}

/// Focus the item `key` leads to, counting the sidebar's own items in the order they are in the page now (so items
/// rendered conditionally count too): the script sends where `item` is and how many there are, and gets back the
/// index to focus.
fn move_script(panel: &str, item: &str) -> String {
    format!(
        "const l = [...(document.getElementById('{panel}')?.querySelectorAll('.sidebar-nav-item') || [])].filter((a) => a.getClientRects().length); \
         dioxus.send([Math.max(l.indexOf(document.getElementById('{item}')), 0), l.length]); \
         const t = await dioxus.recv(); l[t]?.focus();",
        panel = js_str(panel),
        item = js_str(item),
    )
}

/// Focus the menu button `toggle`, unless it is not shown (from the breakpoint), where focus stays where it is.
fn focus_toggle_script(toggle: &str) -> String {
    format!("const t = document.getElementById('{}'); if (t && getComputedStyle(t).display !== 'none') t.focus();", js_str(toggle))
}

/// Shared by the parts of one sidebar.
#[derive(Clone)]
struct Side {
    base: String,
    open: Signal<bool>,
    items: Rc<Cell<usize>>,
    sections: Rc<Cell<usize>>,
}

impl Side {
    fn item(&self, i: usize) -> String {
        format!("{}-item-{i}", self.base)
    }
    fn panel(&self) -> String {
        format!("{}-panel", self.base)
    }
    fn send(&self, input: SidebarInput) -> bool {
        let mut open = self.open;
        let (next, focus) = sidebar_step(*open.peek(), input);
        if next != *open.peek() {
            open.set(next);
        }
        focus
    }
}

/// A side navigation: `SidebarSection`s of `SidebarItem` links.
///
/// On a phone it is a menu button (named `toggle_label`, else `label`) over a closed panel: the button opens and
/// closes it, choosing an item closes it, and Escape closes it and puts focus back on the button. A closed panel is
/// not displayed, so its links are out of the tab order. From `breakpoint` (48rem, or 64rem with `Lg`) the panel is always shown as a sticky column,
/// `sticky_top` below the top of the viewport (the height of a sticky header), that scrolls inside itself when it
/// is taller than the screen. With `collapsible`, a "Sidebar labels" button there (`aria-expanded`, controlling the
/// panel) folds it to a 44px rail: each item shows its icon, or the first letter of its text when it has none, and
/// its label is clipped but still read as the link's name. Labels are cut short with an ellipsis, or with
/// `wrap_labels` run onto more lines. Up, Down, Home and End move focus between the items in
/// page order; Tab still visits each one. The current item's accent bar sits on its start edge (the right, right to
/// left) and stays visible in forced colours. Colours, spacing, radii and type come from tokens; reduced motion drops
/// the transitions. `data-ready` appears once it is live in the browser.
#[component]
pub fn Sidebar(
    /// Names the navigation landmark, for example "Documentation".
    #[props(into)]
    label: String,
    /// The `nav`'s id, and the prefix of every other id: `{id}-toggle`, `{id}-panel`, `{id}-item-{n}` for the `n`th
    /// item to render (counted from 0 across the sections) and `{id}-section-{n}` for the heading of the `n`th section
    /// that has a title (sections without one are not counted). Made up when empty.
    #[props(default, into)]
    id: String,
    /// The phone menu button's text; `label` when empty.
    #[props(default, into)]
    toggle_label: String,
    /// Adds a button, from the breakpoint, that folds the sidebar to a rail and back.
    #[props(default)]
    collapsible: bool,
    /// Starts as the rail (with `collapsible`). Read once.
    #[props(default)]
    default_collapsed: bool,
    /// How far below the top of the viewport the column sticks, as a CSS length or `var()`, such as
    /// `"4rem"`; the column is never taller than the viewport below it. A value that could break out of the style
    /// attribute is replaced by `0px` (see [`sidebar_sticky_top`]).
    #[props(default = "0px".to_string(), into)]
    sticky_top: String,
    /// Where it becomes a column: [`SidebarBreakpoint::Md`] (48rem) or `Lg` (64rem).
    #[props(default)]
    breakpoint: SidebarBreakpoint,
    /// Lets a long label run onto more lines instead of ending in an ellipsis. The rail still clips it.
    #[props(default)]
    wrap_labels: bool,
    /// The `SidebarSection`s.
    children: Element,
) -> Element {
    let base = if id.is_empty() { format!("sidebar-{}", dioxus::core::current_scope_id().0) } else { id };
    let open = use_signal(|| false);
    let mut collapsed = use_signal(|| collapsible && default_collapsed);
    let mut ready = use_signal(|| false);
    let side = use_context_provider(|| Side { base: base.clone(), open, items: Rc::default(), sections: Rc::default() });
    use_effect(move || ready.set(true));
    let (toggle, panel) = (format!("{base}-toggle"), side.panel());
    let focus_toggle = focus_toggle_script(&toggle);
    let (esc, click) = (side.clone(), side.clone());
    let is_open = open();
    let rail = collapsible && collapsed();
    let state = if is_open { "open" } else { "closed" };
    let button_text = if toggle_label.is_empty() { label.clone() } else { toggle_label };
    let mut class = String::from("sidebar-nav");
    for (on, modifier) in [(rail, " sidebar-nav--collapsed"), (breakpoint == SidebarBreakpoint::Lg, " sidebar-nav--lg"), (wrap_labels, " sidebar-nav--wrap")] {
        if on {
            class.push_str(modifier);
        }
    }
    rsx! {
        nav {
            class: "{class}",
            id: "{base}",
            aria_label: "{label}",
            style: "--sidebar-nav-top: {sidebar_sticky_top(&sticky_top)};",
            "data-state": state,
            "data-ready": if ready() { Some("true") } else { None },
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Escape {
                    if *esc.open.peek() {
                        e.prevent_default();
                    }
                    if esc.send(SidebarInput::Escape) {
                        document::eval(&focus_toggle);
                    }
                }
            },
            button {
                class: "sidebar-nav-toggle",
                id: "{toggle}",
                r#type: "button",
                aria_expanded: "{is_open}",
                aria_controls: "{panel}",
                onclick: move |_| {
                    click.send(SidebarInput::Toggle);
                },
                "{button_text}"
                svg { class: "sidebar-nav-chevron", view_box: "0 0 16 16", "aria-hidden": "true", "focusable": "false",
                    path { d: "M4 6l4 4 4-4", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
                }
            }
            div { class: "sidebar-nav-panel", id: "{panel}", "data-state": state,
                if collapsible {
                    button {
                        class: "sidebar-nav-collapse",
                        r#type: "button",
                        aria_expanded: "{!rail}",
                        aria_controls: "{panel}",
                        onclick: move |_| collapsed.toggle(),
                        svg { class: "sidebar-nav-collapse-icon", view_box: "0 0 16 16", "aria-hidden": "true", "focusable": "false",
                            path { d: "M10 4l-4 4 4 4", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
                        }
                        span { class: "sidebar-nav-collapse-label", "Sidebar labels" }
                    }
                }
                {children}
            }
        }
    }
}

/// A group of [`SidebarItem`]s in a [`Sidebar`]: a list, named by its `title` when it has one.
#[component]
pub fn SidebarSection(
    /// A short heading over the items, such as "Getting started"; it names the list. Left out when empty.
    #[props(default, into)]
    title: String,
    /// The `SidebarItem`s.
    children: Element,
) -> Element {
    let side = use_context::<Side>();
    let heading = use_hook(|| (!title.is_empty()).then(|| format!("{}-section-{}", side.base, side.sections.replace(side.sections.get() + 1))));
    rsx! {
        div { class: "sidebar-nav-section",
            if let Some(id) = &heading {
                p { class: "sidebar-nav-heading", id: "{id}", "{title}" }
            }
            ul { class: "sidebar-nav-list", aria_labelledby: heading.clone(), {children} }
        }
    }
}

/// A link in a [`SidebarSection`]. Choosing it closes the phone menu.
#[component]
pub fn SidebarItem(
    /// Where the link goes.
    #[props(into)]
    href: String,
    /// Marks the link as the page you are on (`aria-current="page"`): bold, tinted and with an accent bar.
    #[props(default)]
    current: bool,
    /// A decorative icon (an inline SVG) before the text; hidden from screen readers. The rail shows only this.
    #[props(default)]
    icon: Option<Element>,
    /// What the rail shows for an item with no `icon`, hidden from screen readers; the first letter of the text when
    /// empty (or a dot when the text is not plain text).
    #[props(default, into)]
    initial: String,
    /// Takes over a plain left click: the browser's navigation is prevented and this gets `href`, for example to
    /// push a router route. Clicks with a modifier key are left to the browser.
    #[props(default)]
    onnavigate: Option<EventHandler<String>>,
    /// The link text.
    children: Element,
) -> Element {
    let side = use_context::<Side>();
    let i = use_hook(|| side.items.replace(side.items.get() + 1));
    let (choose, script) = (side.clone(), move_script(&side.panel(), &side.item(i)));
    let to = href.clone();
    let letter = if icon.is_some() {
        None
    } else if initial.is_empty() {
        Some(initial_of(&children).unwrap_or_else(|| "•".to_string()))
    } else {
        Some(initial)
    };
    rsx! {
        li {
            a {
                class: "sidebar-nav-item",
                id: side.item(i),
                href: "{href}",
                aria_current: if current { Some("page") } else { None },
                onclick: move |e: MouseEvent| {
                    if let (Some(go), true) = (&onnavigate, plain_click(e.trigger_button(), e.modifiers())) {
                        e.prevent_default();
                        go.call(to.clone());
                    }
                    choose.send(SidebarInput::Choose);
                },
                onkeydown: move |e: KeyboardEvent| {
                    let Some(k) = sidebar_key(&e.key().to_string(), e.modifiers()) else { return };
                    e.prevent_default();
                    let script = script.clone();
                    spawn(async move {
                        let mut eval = document::eval(&script);
                        if let Ok([at, len]) = eval.recv::<[usize; 2]>().await {
                            let _ = eval.send(sidebar_move(at, len, k));
                        }
                    });
                },
                if let Some(icon) = icon {
                    span { class: "sidebar-nav-icon", aria_hidden: "true", {icon} }
                }
                if let Some(letter) = letter {
                    span { class: "sidebar-nav-initial", aria_hidden: "true", "{letter}" }
                }
                span { class: "sidebar-nav-label", {children} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;
    use SidebarInput::*;

    #[test]
    fn the_menu_button_opens_and_closes_and_choosing_an_item_closes_it() {
        assert_eq!(sidebar_step(false, Toggle), (true, false));
        assert_eq!(sidebar_step(true, Toggle), (false, false));
        assert_eq!(sidebar_step(true, Choose), (false, false));
        assert_eq!(sidebar_step(false, Choose), (false, false));
    }

    #[test]
    fn escape_closes_an_open_menu_and_returns_focus_to_its_button_only_when_it_was_open() {
        assert_eq!(sidebar_step(true, Escape), (false, true));
        assert_eq!(sidebar_step(false, Escape), (false, false), "closed already: focus stays where it is");
        // And only to a button that is shown: from the breakpoint it is not, so focus stays put.
        let script = focus_toggle_script("s'-toggle");
        assert!(script.contains(r"getElementById('s\'-toggle')") && script.contains("display !== 'none'"), "{script}");
    }

    #[test]
    fn up_down_home_and_end_move_between_items_and_other_keys_are_the_browsers() {
        let none = Modifiers::empty();
        assert_eq!(sidebar_key("ArrowDown", none), Some(SidebarKey::Next));
        assert_eq!(sidebar_key("ArrowUp", none), Some(SidebarKey::Previous));
        assert_eq!(sidebar_key("Home", none), Some(SidebarKey::First));
        assert_eq!(sidebar_key("End", none), Some(SidebarKey::Last));
        for key in ["ArrowLeft", "ArrowRight", "Tab", "Enter", " ", "Escape", "a", "Down"] {
            assert_eq!(sidebar_key(key, none), None, "{key}");
        }
    }

    #[test]
    fn with_a_modifier_held_the_keys_are_left_to_the_browser() {
        for m in [Modifiers::ALT, Modifiers::CONTROL, Modifiers::META, Modifiers::SHIFT, Modifiers::CONTROL | Modifiers::SHIFT] {
            for key in ["ArrowDown", "ArrowUp", "Home", "End"] {
                assert_eq!(sidebar_key(key, m), None, "{m:?}+{key}");
            }
        }
    }

    #[test]
    fn moving_stops_at_both_ends_and_never_leaves_the_list() {
        assert_eq!(sidebar_move(0, 4, SidebarKey::Next), 1);
        assert_eq!(sidebar_move(3, 4, SidebarKey::Next), 3, "the last item stays");
        assert_eq!(sidebar_move(0, 4, SidebarKey::Previous), 0, "the first item stays");
        assert_eq!(sidebar_move(2, 4, SidebarKey::Previous), 1);
        assert_eq!(sidebar_move(2, 4, SidebarKey::First), 0);
        assert_eq!(sidebar_move(1, 4, SidebarKey::Last), 3);
        assert_eq!(sidebar_move(9, 4, SidebarKey::Next), 3, "an index past the end is pulled back");
        for key in [SidebarKey::Next, SidebarKey::Previous, SidebarKey::First, SidebarKey::Last] {
            assert_eq!(sidebar_move(0, 0, key), 0, "no items: {key:?}");
            assert_eq!(sidebar_move(0, 1, key), 0, "one item: {key:?}");
        }
    }

    #[test]
    fn the_keys_count_the_items_in_the_page_not_as_they_first_rendered() {
        let script = move_script("s'-panel", "s-item-2");
        assert!(script.contains(r"getElementById('s\'-panel')?.querySelectorAll('.sidebar-nav-item')"), "{script}");
        assert!(script.contains("l.indexOf(document.getElementById('s-item-2'))") && script.contains("l[t]?.focus()"), "{script}");
    }

    #[test]
    fn a_sticky_top_that_could_break_out_of_the_style_attribute_is_refused() {
        assert_eq!(sidebar_sticky_top("4rem"), "4rem");
        assert_eq!(sidebar_sticky_top(" var(--sidebar-top) "), "var(--sidebar-top)");
        assert_eq!(sidebar_sticky_top("calc(2rem + 1px)"), "calc(2rem + 1px)");
        for bad in ["", "  ", "0; color: red", "1px}body{", "1px\" onclick=\"x", "<b>", "1px'", "1px\\;"] {
            assert_eq!(sidebar_sticky_top(bad), "0px", "{bad:?}");
        }
        fn app() -> Element {
            rsx! { Sidebar { id: "x", label: "X", sticky_top: "1px; background: red", SidebarSection { SidebarItem { href: "/", "A" } } } }
        }
        assert!(render(app).contains(r#"style="--sidebar-nav-top: 0px;""#));
    }

    fn sample() -> Element {
        rsx! {
            Sidebar { id: "s", label: "Docs",
                SidebarSection { title: "Start",
                    SidebarItem { href: "/intro", current: true, icon: rsx! { svg {} }, "Intro" }
                    SidebarItem { href: "/install", "install guide" }
                }
                SidebarSection {
                    SidebarItem { href: "/api", initial: "Σ", "API" }
                }
            }
        }
    }

    /// The tag of the first element in `html` whose markup contains `needle`, from `<` to `>`.
    fn tag<'a>(html: &'a str, needle: &str) -> &'a str {
        let at = html.find(needle).unwrap_or_else(|| panic!("{needle} missing from {html}"));
        let start = html[..at].rfind('<').unwrap();
        &html[start..at + html[at..].find('>').unwrap() + 1]
    }

    #[test]
    fn it_renders_a_named_nav_with_a_closed_menu_button_that_controls_its_panel() {
        let html = render(sample);
        let nav = tag(&html, r#"class="sidebar-nav""#);
        for attr in [r#"id="s""#, r#"aria-label="Docs""#, r#"style="--sidebar-nav-top: 0px;""#, r#"data-state="closed""#] {
            assert!(nav.contains(attr), "{attr}: {nav}");
        }
        let toggle = tag(&html, r#"id="s-toggle""#);
        for attr in [r#"type="button""#, r#"aria-expanded="false""#, r#"aria-controls="s-panel""#] {
            assert!(toggle.contains(attr), "{attr}: {toggle}");
        }
        assert!(html.contains(r#"aria-controls="s-panel">Docs<svg class="sidebar-nav-chevron""#), "its text is the label: {html}");
        assert!(tag(&html, r#"id="s-panel""#).contains(r#"data-state="closed""#));
        assert!(!html.contains("sidebar-nav-collapse"), "no rail button unless asked for: {html}");
    }

    #[test]
    fn sections_are_lists_named_by_their_titles_and_items_are_links_with_one_current() {
        let html = render(sample);
        assert!(html.contains(r#"<p class="sidebar-nav-heading" id="s-section-0">Start</p><ul class="sidebar-nav-list" aria-labelledby="s-section-0">"#), "{html}");
        let intro = tag(&html, r#"id="s-item-0""#);
        assert!(intro.contains(r#"href="/intro""#) && intro.contains(r#"aria-current="page""#), "{intro}");
        assert!(html.contains(r#"<span class="sidebar-nav-icon" aria-hidden="true"><svg></svg></span><span class="sidebar-nav-label">Intro</span>"#), "{html}");
        assert!(!tag(&html, r#"id="s-item-1""#).contains("aria-current"));
        assert!(html.contains(r#"<div class="sidebar-nav-section"><ul class="sidebar-nav-list"><li><a class="sidebar-nav-item" id="s-item-2""#), "an untitled section: {html}");
        assert_eq!(html.matches("aria-current").count(), 1, "{html}");
    }

    #[test]
    fn an_item_with_no_icon_has_a_hidden_initial_for_the_rail_and_keeps_its_text_as_its_name() {
        let html = render(sample);
        assert!(html.contains(r#"<span class="sidebar-nav-initial" aria-hidden="true">I</span><span class="sidebar-nav-label">install guide</span>"#), "{html}");
        assert!(html.contains(r#"<span class="sidebar-nav-initial" aria-hidden="true">Σ</span><span class="sidebar-nav-label">API</span>"#), "an own initial: {html}");
        assert_eq!(html.matches("sidebar-nav-initial").count(), 2, "not for the item with an icon: {html}");
        fn dynamic() -> Element {
            let name = "zeta";
            rsx! { Sidebar { id: "d", label: "D", SidebarSection { SidebarItem { href: "/", "{name}" } SidebarItem { href: "/", span { "x" } } } } }
        }
        let html = render(dynamic);
        assert!(html.contains(r#"aria-hidden="true">Z</span><span class="sidebar-nav-label">zeta</span>"#), "{html}");
        assert!(html.contains(r#"aria-hidden="true">•</span><span class="sidebar-nav-label"><span>x</span>"#), "not plain text: a dot: {html}");
    }

    #[test]
    fn a_collapsible_sidebar_has_a_rail_button_with_a_fixed_name_and_can_start_as_a_rail_below_a_sticky_header() {
        fn app() -> Element {
            rsx! {
                Sidebar { id: "r", label: "Admin", collapsible: true, default_collapsed: true, sticky_top: "4rem", toggle_label: "Menu",
                    SidebarSection { SidebarItem { href: "/", icon: rsx! { svg {} }, "Home" } }
                }
            }
        }
        let html = render(app);
        let nav = tag(&html, r#"id="r""#);
        assert!(nav.contains(r#"class="sidebar-nav sidebar-nav--collapsed""#) && nav.contains(r#"style="--sidebar-nav-top: 4rem;""#), "{nav}");
        assert!(html.contains(r#"aria-controls="r-panel">Menu<svg"#), "the phone button's own text: {html}");
        let button = tag(&html, r#"class="sidebar-nav-collapse""#);
        for attr in [r#"type="button""#, r#"aria-expanded="false""#, r#"aria-controls="r-panel""#] {
            assert!(button.contains(attr), "{attr}: {button}");
        }
        assert!(html.contains(r#"<span class="sidebar-nav-collapse-label">Sidebar labels</span>"#), "{html}");
        fn open() -> Element {
            rsx! { Sidebar { id: "o", label: "O", collapsible: true, SidebarSection { SidebarItem { href: "/", "A" } } } }
        }
        let html = render(open);
        assert!(tag(&html, r#"class="sidebar-nav-collapse""#).contains(r#"aria-expanded="true""#));
        assert!(html.contains(">Sidebar labels</span>"), "the same name either way: {html}");
    }

    #[test]
    fn a_wide_breakpoint_and_wrapped_labels_are_classes_on_the_nav_and_the_defaults_add_neither() {
        assert_eq!(SidebarBreakpoint::default(), SidebarBreakpoint::Md);
        fn app() -> Element {
            rsx! {
                Sidebar { id: "w", label: "W", breakpoint: SidebarBreakpoint::Lg, wrap_labels: true, collapsible: true, default_collapsed: true,
                    SidebarSection { SidebarItem { href: "/", "A" } }
                }
            }
        }
        assert!(tag(&render(app), r#"id="w""#).contains(r#"class="sidebar-nav sidebar-nav--collapsed sidebar-nav--lg sidebar-nav--wrap""#));
        assert!(render(sample).contains(r#"<nav class="sidebar-nav" id="s""#), "the defaults render as before");
    }

    #[test]
    fn two_sidebars_never_share_ids() {
        fn app() -> Element {
            rsx! {
                Sidebar { label: "One", SidebarSection { title: "A", SidebarItem { href: "/", "x" } } }
                Sidebar { label: "Two", SidebarSection { title: "B", SidebarItem { href: "/", "y" } } }
            }
        }
        let html = render(app);
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        assert_eq!(ids.len(), 10, "{html}");
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "duplicate ids: {ids:?}");
    }

    #[test]
    fn onnavigate_takes_plain_clicks_and_leaves_modified_ones_to_the_browser() {
        use dioxus::html::input_data::MouseButton;
        // The item hands a click to onnavigate exactly when it is plain (the browser test clicks for real).
        assert!(plain_click(Some(MouseButton::Primary), Modifiers::empty()));
        assert!(plain_click(None, Modifiers::empty()), "Enter on a focused link");
        for m in [Modifiers::CONTROL, Modifiers::META, Modifiers::SHIFT, Modifiers::ALT] {
            assert!(!plain_click(Some(MouseButton::Primary), m), "{m:?}");
        }
        assert!(!plain_click(Some(MouseButton::Auxiliary), Modifiers::empty()), "a middle click opens a tab");
    }

    fn section() -> &'static str {
        let start = COMPONENTS_SRC.find("/* Sidebar").expect("Sidebar section");
        let end = start + COMPONENTS_SRC[start..].find("/* end Sidebar */").expect("end of Sidebar");
        &COMPONENTS_SRC[start..end]
    }

    /// The block of the `@media` rule whose condition is `query`, in the Sidebar section.
    fn media(query: &str) -> &'static str {
        let css = section();
        let at = css.find(&format!("@media {query} {{")).unwrap_or_else(|| panic!("no {query} block"));
        let body = &css[at..];
        &body[..body.find("\n}").unwrap()]
    }

    /// The declarations of the rule whose selector is exactly `selector`, at the start of a line in `css`, whitespace
    /// squashed to single spaces.
    fn declarations_in(css: &str, selector: &str) -> String {
        let pattern = format!("{selector} {{");
        let at = css
            .match_indices(&pattern)
            .map(|(i, _)| i)
            .find(|i| css[..*i].trim_end_matches(' ').ends_with('\n'))
            .unwrap_or_else(|| panic!("{selector} rule missing from {css}"));
        let body = &css[at + pattern.len()..];
        body[..body.find('}').unwrap()].split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn declarations(selector: &str) -> String {
        declarations_in(section(), selector)
    }

    /// Per breakpoint: its media query, and the selectors its wide rules start with for the nav, for parts inside it and
    /// for the rail. Each scope sits in `:where()`, so the rules weigh what they did before there was a choice.
    const WIDE: [(&str, &str, &str, &str); 2] = [
        ("(min-width: 48rem)", ".sidebar-nav:where(:not(.sidebar-nav--lg))", ":where(.sidebar-nav:not(.sidebar-nav--lg))", ".sidebar-nav--collapsed:where(:not(.sidebar-nav--lg))"),
        ("(min-width: 64rem)", ".sidebar-nav--lg", ":where(.sidebar-nav--lg)", ".sidebar-nav--collapsed:where(.sidebar-nav--lg)"),
    ];

    #[test]
    fn on_a_phone_the_panel_is_a_closed_menu_and_from_its_breakpoint_a_sticky_column_that_scrolls_inside_itself() {
        assert!(declarations(".sidebar-nav-panel").contains("display: none"), "closed is out of the tab order");
        assert!(declarations(r#".sidebar-nav-panel[data-state="open"]"#).contains("display: grid"));
        assert!(declarations(".sidebar-nav-toggle").contains("min-height: 44px"));
        assert!(declarations(".sidebar-nav-item").contains("min-height: 44px"));
        assert!(declarations(".sidebar-nav-collapse").contains("display: none"), "no rail on a phone");
        assert!(declarations(".sidebar-nav-collapse").contains("min-height: 44px"));
        assert!(declarations(".sidebar-nav-initial").contains("display: none"), "the initial only in the rail");
        for (query, nav, inside, rail) in WIDE {
            let wide = media(query);
            assert!(declarations_in(wide, &format!("{inside} .sidebar-nav-toggle")).contains("display: none"), "{query}");
            assert!(declarations_in(wide, &format!("{inside} .sidebar-nav-panel")).contains("display: grid"), "{query}");
            assert!(declarations_in(wide, &format!("{inside} .sidebar-nav-collapse")).contains("display: inline-flex"), "{query}");
            let column = declarations_in(wide, nav);
            for d in ["position: sticky", "top: var(--sidebar-nav-top)", "overflow-y: auto", "max-height: calc(100vh - var(--sidebar-nav-top))", "max-height: calc(100dvh - var(--sidebar-nav-top))"] {
                assert!(column.contains(d), "{query}: {d} missing from {column}");
            }
            assert!(column.find("100vh").unwrap() < column.find("100dvh").unwrap(), "the dynamic viewport after its fallback");
            // The rail keeps each label as the link's name, clipped rather than removed, and shows an initial for an
            // item with no icon in the same 44px square.
            let clip = declarations_in(wide, &format!("{rail} :is(.sidebar-nav-label, .sidebar-nav-heading, .sidebar-nav-collapse-label)"));
            assert!(clip.contains("clip: rect(0 0 0 0)") && clip.contains("position: absolute") && !clip.contains("display: none"), "{query}: {clip}");
            assert!(declarations_in(wide, &format!("{rail} .sidebar-nav-item")).contains("width: 44px"), "{query}");
            assert!(declarations_in(wide, &format!("{rail} .sidebar-nav-initial")).contains("display: inline-grid"), "{query}");
        }
    }

    #[test]
    fn both_breakpoints_have_the_same_wide_rules_each_for_its_own_sidebars() {
        let rules = |query: &str, nav: &str, inside: &str, rail: &str| {
            let block = media(query).replace(rail, "RAIL").replace(inside, "IN").replace(nav, "NAV");
            assert!(!block.contains("sidebar-nav--lg"), "{query}: an unscoped selector: {block}");
            block[block.find('{').unwrap()..].to_string()
        };
        let [(q1, n1, i1, r1), (q2, n2, i2, r2)] = WIDE;
        assert_eq!(rules(q1, n1, i1, r1), rules(q2, n2, i2, r2), "the two blocks drifted apart");
        for line in media(q1).lines().skip(1).filter(|l| l.starts_with("  .") || l.starts_with("  :")) {
            assert!(line.contains("not(.sidebar-nav--lg)"), "the 48rem rules leave a 64rem sidebar alone: {line}");
        }
    }

    #[test]
    fn wrapped_labels_break_onto_more_lines_and_the_rail_still_clips_them() {
        let wrap = declarations(".sidebar-nav--wrap .sidebar-nav-label");
        for d in ["white-space: normal", "overflow: visible", "overflow-wrap: anywhere"] {
            assert!(wrap.contains(d), "{d} missing from {wrap}");
        }
        assert!(section().find(".sidebar-nav--wrap .sidebar-nav-label").unwrap() < section().find("@media (min-width: 48rem)").unwrap(), "before the rail rules, which win");
    }

    #[test]
    fn the_current_item_is_marked_by_more_than_colour_on_its_start_edge_and_in_forced_colours() {
        let current = declarations(r#".sidebar-nav-item[aria-current="page"]"#);
        assert!(current.contains("font-weight: 700") && current.contains("color: var(--color-accent-text)") && current.contains("background: var(--color-surface-alt)"), "{current}");
        let bar = declarations(r#".sidebar-nav-item[aria-current="page"]::before"#);
        assert!(bar.contains("inset-inline-start: 0") && bar.contains("background: var(--color-accent)"), "a logical edge, so it follows the direction: {bar}");
        assert!(!section().contains("box-shadow: inset"), "a box shadow sits on the left whatever the direction");
        let forced = media("(forced-colors: active)");
        assert!(declarations_in(forced, r#".sidebar-nav-item[aria-current="page"]"#).contains("outline: 1px solid CanvasText"), "{forced}");
        assert!(declarations_in(forced, r#".sidebar-nav-item[aria-current="page"]::before"#).contains("background: Highlight"), "{forced}");
    }

    #[test]
    fn the_rail_buttons_arrow_is_mirrored_right_to_left() {
        assert!(declarations(r#"[dir="rtl"] .sidebar-nav-collapse-icon"#).contains("scale: -1 1"));
        assert!(declarations(".sidebar-nav-collapse-icon:dir(rtl)").contains("scale: -1 1"), "separate rules, so one unknown selector cannot drop both");
    }

    /// The lengths the sidebar may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 5] = [
        "1px",   // borders, and the forced-colours outline
        "44px",  // touch targets, and the rail's width
        "48rem", // the Md breakpoint (a media query cannot read a custom property)
        "64rem", // the Lg breakpoint
        "16rem", // the column's width, --sidebar-nav-width (override it to change it)
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_no_raw_colours_lengths_radii_or_type_sizes() {
        let css = section();
        assert!(!css.contains('#'), "raw colour in {css}");
        for word in css.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
            let is_length = word.starts_with(|c: char| c.is_ascii_digit() || c == '.') && ["px", "em"].iter().any(|u| word.ends_with(u));
            assert!(!is_length || OWN_LENGTHS.contains(&word), "raw length {word} in the Sidebar CSS");
        }
        for (property, token) in [("border-radius:", "var(--radius-"), ("font-size:", "var(--text-")] {
            for (at, _) in css.match_indices(property) {
                assert!(css[at + property.len()..].trim_start().starts_with(token), "{}", &css[at..at + 60]);
            }
        }
        assert!(!css.contains("max-width") && !css.contains("width <"), "phone first");
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "unbalanced braces");
    }

    #[test]
    fn reduced_motion_drops_the_turn_and_the_tints() {
        let reduced = media("(prefers-reduced-motion: reduce)");
        for part in [".sidebar-nav-chevron", ".sidebar-nav-item", ".sidebar-nav-collapse-icon"] {
            assert!(reduced.contains(part), "{part}: {reduced}");
        }
        assert!(reduced.contains("transition: none !important"), "{reduced}");
    }
}
