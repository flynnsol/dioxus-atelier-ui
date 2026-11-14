//! A side navigation: named sections of links, a menu button on a phone and an optional icon rail from 48rem.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

use super::navigation_menu::plain_click;
use super::popover::js_str;

/// What reaches a [`Sidebar`]'s phone menu: its button, a chosen item, or a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarInput {
    Toggle,
    Choose,
    Escape,
    OtherKey,
}

/// The phone menu's next open state, and whether focus goes back to the menu button.
pub fn sidebar_step(open: bool, input: SidebarInput) -> (bool, bool) {
    match input {
        SidebarInput::Toggle => (!open, false),
        SidebarInput::Choose => (false, false),
        SidebarInput::Escape => (false, open),
        SidebarInput::OtherKey => (open, false),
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

/// The meaning of `key` on an item, or `None` to leave it to the browser.
pub fn sidebar_key(key: &str) -> Option<SidebarKey> {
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

/// The rail button's name: what pressing it does.
fn collapse_label(collapsed: bool) -> &'static str {
    if collapsed {
        "Show labels"
    } else {
        "Hide labels"
    }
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
}

/// A side navigation: `SidebarSection`s of `SidebarItem` links.
///
/// On a phone it is a menu button (named `toggle_label`, else `label`) over a closed panel: the button opens and
/// closes it, choosing an item closes it, and Escape closes it and puts focus back on the button. A closed panel is
/// not displayed, so its links are out of the tab order. From 48rem the panel is always shown as a sticky column,
/// `sticky_top` below the top of the viewport (the height of a sticky header), that scrolls inside itself when it
/// is taller than the screen. With `collapsible`, a button there folds it to a 44px rail of icons, its labels
/// clipped but still read as each link's name, so give every item an `icon`. Up, Down, Home and End move focus
/// between the items; Tab still visits each one. Colours, spacing, radii and type come from tokens; reduced motion
/// drops the transitions. `data-ready` appears once it is live in the browser.
///
/// Limitation: items and sections are counted as they first render, so keep the set of them fixed.
#[component]
pub fn Sidebar(
    /// Names the navigation landmark, for example "Documentation".
    #[props(into)]
    label: String,
    /// The `nav`'s id, and the prefix of every other id: `{id}-toggle`, `{id}-panel`, item `n` (counted from 0
    /// across the sections) `{id}-item-{n}` and section `n`'s title `{id}-section-{n}`. Made up when empty.
    #[props(default, into)]
    id: String,
    /// The phone menu button's text; `label` when empty.
    #[props(default, into)]
    toggle_label: String,
    /// Adds a button, from 48rem, that folds the sidebar to a rail of icons and back.
    #[props(default)]
    collapsible: bool,
    /// Starts as the rail (with `collapsible`). Read once.
    #[props(default)]
    default_collapsed: bool,
    /// How far below the top of the viewport the column sticks from 48rem, as a CSS length such as `"4rem"`; the
    /// column is never taller than the viewport below it.
    #[props(default = "0px".to_string(), into)]
    sticky_top: String,
    /// The `SidebarSection`s.
    children: Element,
) -> Element {
    let base = if id.is_empty() { format!("sidebar-{}", dioxus::core::current_scope_id().0) } else { id };
    let mut open = use_signal(|| false);
    let mut collapsed = use_signal(|| collapsible && default_collapsed);
    let mut ready = use_signal(|| false);
    use_context_provider(|| Side { base: base.clone(), open, items: Rc::default(), sections: Rc::default() });
    use_effect(move || ready.set(true));
    let (toggle, panel) = (format!("{base}-toggle"), format!("{base}-panel"));
    let focus_toggle = format!("document.getElementById('{}')?.focus()", js_str(&toggle));
    let mut send = move |input: SidebarInput| {
        let (next, focus) = sidebar_step(*open.peek(), input);
        if next != *open.peek() {
            open.set(next);
        }
        if focus {
            document::eval(&focus_toggle);
        }
    };
    let mut send_key = send.clone();
    let is_open = open();
    let rail = collapsible && collapsed();
    let state = if is_open { "open" } else { "closed" };
    let button_text = if toggle_label.is_empty() { label.clone() } else { toggle_label };
    rsx! {
        nav {
            class: if rail { "sidebar-nav sidebar-nav--collapsed" } else { "sidebar-nav" },
            id: "{base}",
            aria_label: "{label}",
            style: "--sidebar-nav-top: {sticky_top};",
            "data-state": state,
            "data-ready": if ready() { Some("true") } else { None },
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Escape {
                    if *open.peek() {
                        e.prevent_default();
                    }
                    send_key(SidebarInput::Escape);
                }
            },
            button {
                class: "sidebar-nav-toggle",
                id: "{toggle}",
                r#type: "button",
                aria_expanded: "{is_open}",
                aria_controls: "{panel}",
                onclick: move |_| send(SidebarInput::Toggle),
                "{button_text}"
                svg { class: "sidebar-nav-chevron", view_box: "0 0 16 16", "aria-hidden": "true", "focusable": "false",
                    path { d: "M4 6l4 4 4-4", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
                }
            }
            div { class: "sidebar-nav-panel", id: "{panel}", "data-state": state,
                if collapsible {
                    button { class: "sidebar-nav-collapse", r#type: "button", onclick: move |_| collapsed.toggle(),
                        svg { class: "sidebar-nav-collapse-icon", view_box: "0 0 16 16", "aria-hidden": "true", "focusable": "false",
                            path { d: "M10 4l-4 4 4 4", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
                        }
                        span { class: "sidebar-nav-collapse-label", "{collapse_label(rail)}" }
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
    /// Takes over a plain left click: the browser's navigation is prevented and this gets `href`, for example to
    /// push a router route. Clicks with a modifier key are left to the browser.
    #[props(default)]
    onnavigate: Option<EventHandler<String>>,
    /// The link text.
    children: Element,
) -> Element {
    let side = use_context::<Side>();
    let i = use_hook(|| side.items.replace(side.items.get() + 1));
    let (keys, mut open) = (side.clone(), side.open);
    let to = href.clone();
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
                    if *open.peek() {
                        open.set(false);
                    }
                },
                onkeydown: move |e: KeyboardEvent| {
                    if let Some(k) = sidebar_key(&e.key().to_string()) {
                        e.prevent_default();
                        let next = keys.item(sidebar_move(i, keys.items.get(), k));
                        document::eval(&format!("document.getElementById('{}')?.focus()", js_str(&next)));
                    }
                },
                if let Some(icon) = icon {
                    span { class: "sidebar-nav-icon", aria_hidden: "true", {icon} }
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
        assert_eq!(sidebar_step(true, OtherKey), (true, false));
        assert_eq!(sidebar_step(false, OtherKey), (false, false));
    }

    #[test]
    fn up_down_home_and_end_move_between_items_and_other_keys_are_the_browsers() {
        assert_eq!(sidebar_key("ArrowDown"), Some(SidebarKey::Next));
        assert_eq!(sidebar_key("ArrowUp"), Some(SidebarKey::Previous));
        assert_eq!(sidebar_key("Home"), Some(SidebarKey::First));
        assert_eq!(sidebar_key("End"), Some(SidebarKey::Last));
        for key in ["ArrowLeft", "ArrowRight", "Tab", "Enter", " ", "Escape", "a", "Down"] {
            assert_eq!(sidebar_key(key), None, "{key}");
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

    fn sample() -> Element {
        rsx! {
            Sidebar { id: "s", label: "Docs",
                SidebarSection { title: "Start",
                    SidebarItem { href: "/intro", current: true, icon: rsx! { svg {} }, "Intro" }
                    SidebarItem { href: "/install", "Install" }
                }
                SidebarSection {
                    SidebarItem { href: "/api", "API" }
                }
            }
        }
    }

    #[test]
    fn it_renders_a_named_nav_with_a_closed_menu_button_that_controls_its_panel() {
        let html = render(sample);
        assert!(html.starts_with(r#"<nav class="sidebar-nav" id="s" aria-label="Docs" style="--sidebar-nav-top: 0px;" data-state="closed">"#), "{html}");
        assert!(
            html.contains(r#"<button class="sidebar-nav-toggle" id="s-toggle" type="button" aria-expanded="false" aria-controls="s-panel">Docs<svg class="sidebar-nav-chevron""#),
            "{html}"
        );
        assert!(html.contains(r#"<div class="sidebar-nav-panel" id="s-panel" data-state="closed">"#), "{html}");
        assert!(!html.contains("sidebar-nav-collapse"), "no rail button unless asked for: {html}");
    }

    #[test]
    fn sections_are_lists_named_by_their_titles_and_items_are_links_with_one_current() {
        let html = render(sample);
        assert!(
            html.contains(r#"<div class="sidebar-nav-section"><p class="sidebar-nav-heading" id="s-section-0">Start</p><ul class="sidebar-nav-list" aria-labelledby="s-section-0">"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<li><a class="sidebar-nav-item" id="s-item-0" href="/intro" aria-current="page"><span class="sidebar-nav-icon" aria-hidden="true"><svg></svg></span><span class="sidebar-nav-label">Intro</span></a></li>"#),
            "{html}"
        );
        assert!(html.contains(r#"<li><a class="sidebar-nav-item" id="s-item-1" href="/install"><span class="sidebar-nav-label">Install</span></a></li>"#), "{html}");
        assert!(html.contains(r#"<div class="sidebar-nav-section"><ul class="sidebar-nav-list"><li><a class="sidebar-nav-item" id="s-item-2" href="/api">"#), "an untitled section: {html}");
        assert_eq!(html.matches("aria-current").count(), 1, "{html}");
    }

    #[test]
    fn a_collapsible_sidebar_has_a_rail_button_and_can_start_as_a_rail_below_a_sticky_header() {
        fn app() -> Element {
            rsx! {
                Sidebar { id: "r", label: "Admin", collapsible: true, default_collapsed: true, sticky_top: "4rem", toggle_label: "Menu",
                    SidebarSection { SidebarItem { href: "/", icon: rsx! { svg {} }, "Home" } }
                }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<nav class="sidebar-nav sidebar-nav--collapsed" id="r" aria-label="Admin" style="--sidebar-nav-top: 4rem;""#), "{html}");
        assert!(html.contains(r#"aria-controls="r-panel">Menu<svg"#), "the phone button's own text: {html}");
        assert!(
            html.contains(r#"<button class="sidebar-nav-collapse" type="button"><svg class="sidebar-nav-collapse-icon""#),
            "{html}"
        );
        assert!(html.contains(r#"<span class="sidebar-nav-collapse-label">Show labels</span>"#), "{html}");
        assert_eq!(collapse_label(true), "Show labels", "the rail");
        assert_eq!(collapse_label(false), "Hide labels");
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

    fn section() -> &'static str {
        let start = COMPONENTS_SRC.find("/* Sidebar").expect("Sidebar section");
        let end = start + COMPONENTS_SRC[start..].find("/* end Sidebar */").expect("end of Sidebar");
        &COMPONENTS_SRC[start..end]
    }

    fn declarations(selector: &str) -> String {
        let css = section();
        let at = css.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &css[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn on_a_phone_the_panel_is_a_closed_menu_and_from_48rem_a_sticky_column_that_scrolls_inside_itself() {
        assert!(declarations(".sidebar-nav-panel").contains("display: none"), "closed is out of the tab order");
        assert!(declarations(r#".sidebar-nav-panel[data-state="open"]"#).contains("display: grid"));
        assert!(declarations(".sidebar-nav-toggle").contains("min-height: 44px"));
        assert!(declarations(".sidebar-nav-item").contains("min-height: 44px"));
        assert!(declarations(".sidebar-nav-collapse").contains("display: none"), "no rail on a phone");
        let wide = section().split("@media (min-width: 48rem) {").nth(1).expect("a 48rem block");
        let wide = &wide[..wide.find("\n}").unwrap()];
        for rule in [
            ".sidebar-nav-toggle { display: none; }",
            "position: sticky",
            "top: var(--sidebar-nav-top)",
            "overflow-y: auto",
            "max-height: calc(100vh - var(--sidebar-nav-top))",
            "max-height: calc(100dvh - var(--sidebar-nav-top))",
        ] {
            assert!(wide.contains(rule), "{rule} missing from {wide}");
        }
        assert!(wide.find("100vh").unwrap() < wide.find("100dvh").unwrap(), "the dynamic viewport after its fallback");
        // The rail keeps each label as the link's name, clipped rather than removed.
        let rail = wide.split(".sidebar-nav--collapsed :is(.sidebar-nav-label, .sidebar-nav-heading, .sidebar-nav-collapse-label) {").nth(1).expect("a rail rule");
        let rail = &rail[..rail.find('}').unwrap()];
        assert!(rail.contains("clip: rect(0 0 0 0)") && rail.contains("position: absolute") && !rail.contains("display: none"), "{rail}");
        assert!(wide.contains(".sidebar-nav--collapsed .sidebar-nav-item { width: 44px;"), "{wide}");
    }

    #[test]
    fn the_current_item_is_marked_by_more_than_colour() {
        let current = declarations(r#".sidebar-nav-item[aria-current="page"]"#);
        assert!(current.contains("font-weight: 700") && current.contains("box-shadow: inset"), "{current}");
        assert!(current.contains("color: var(--color-accent-text)") && current.contains("background: var(--color-surface-alt)"), "{current}");
    }

    /// The lengths the sidebar may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 4] = [
        "1px",   // borders
        "44px",  // touch targets, and the rail's width
        "48rem", // the breakpoint (a media query cannot read a custom property)
        "16rem", // the column's width from 48rem, --sidebar-nav-width (override it to change it)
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
        let reduced = section().split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion block");
        let reduced = &reduced[..reduced.find("\n}").unwrap()];
        for part in [".sidebar-nav-chevron", ".sidebar-nav-item", ".sidebar-nav-collapse-icon"] {
            assert!(reduced.contains(part), "{part}: {reduced}");
        }
        assert!(reduced.contains("transition: none !important"), "{reduced}");
    }
}
