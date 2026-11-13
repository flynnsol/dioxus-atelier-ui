//! Accordions following the WAI-ARIA accordion pattern: each header is one button with
//! `aria-expanded` and `aria-controls`, its panel a region labelled by that button. Inside an
//! [`AccordionGroup`], ArrowDown/ArrowUp move focus to the next/previous header and Home/End to the
//! first/last; like the APG example, the arrows stop at the ends rather than wrapping.

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

/// Which items of an [`AccordionGroup`] are open: the items toggled so far, by scope id, override
/// each item's `initially_open`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct GroupOpen {
    /// Items whose state was set by a toggle, and that state.
    set: Vec<(usize, bool)>,
    /// An exclusive opening closed everything else, so items not in `set` are closed.
    others_closed: bool,
}

impl GroupOpen {
    pub(crate) fn is_open(&self, id: usize, initially_open: bool) -> bool {
        match self.set.iter().find(|(i, _)| *i == id) {
            Some(&(_, open)) => open,
            None => initially_open && !self.others_closed,
        }
    }

    /// The state after the item `id` is toggled while `currently_open` says whether it was open.
    /// An exclusive group (`multiple` false) closes every other item when one opens.
    pub(crate) fn toggled(&self, id: usize, currently_open: bool, multiple: bool) -> GroupOpen {
        if !multiple && !currently_open {
            return GroupOpen { set: vec![(id, true)], others_closed: true };
        }
        let mut set: Vec<(usize, bool)> = self.set.iter().copied().filter(|(i, _)| *i != id).collect();
        set.push((id, !currently_open));
        GroupOpen { set, others_closed: self.others_closed }
    }
}

/// A movement between the headers of a group, requested from the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HeaderKey {
    Next,
    Previous,
    First,
    Last,
}

/// The movement for a key name, or none when a modifier (Ctrl, Alt, Meta or Shift) is held, so
/// browser and assistive-technology shortcuts such as Ctrl+Home keep working. Enter and Space are
/// left to the button, which toggles on them.
pub(crate) fn header_key(name: &str, modified: bool) -> Option<HeaderKey> {
    if modified {
        return None;
    }
    match name {
        "ArrowDown" => Some(HeaderKey::Next),
        "ArrowUp" => Some(HeaderKey::Previous),
        "Home" => Some(HeaderKey::First),
        "End" => Some(HeaderKey::Last),
        _ => None,
    }
}

impl HeaderKey {
    /// The index of the header to focus, as a JavaScript expression over the current header's index
    /// `i` and the number of headers `n` (at least 1). The arrows stop at the ends: no wrapping.
    pub(crate) fn target_js(self) -> &'static str {
        match self {
            HeaderKey::Next => "Math.min(i + 1, n - 1)",
            HeaderKey::Previous => "Math.max(i - 1, 0)",
            HeaderKey::First => "0",
            HeaderKey::Last => "n - 1",
        }
    }
}

/// The script that finds the header's own group's headers in DOM order (not those of a nested
/// group) and focuses the one `key` moves to. One eval with nothing sent back, so a held key
/// cannot act on a stale index and no receiver is left waiting.
pub(crate) fn focus_script(head_id: &str, key: HeaderKey) -> String {
    format!(
        "const me = document.getElementById('{head_id}'); const g = me?.closest('.accordion-group'); \
         const heads = g ? [...g.querySelectorAll('.accordion-head')].filter(h => h.closest('.accordion-group') === g) : []; \
         const i = heads.indexOf(me), n = heads.length; if (i >= 0) heads[{}].focus();",
        key.target_js()
    )
}

/// Whether an item shows open: a controlled `open` wins, then the group's state, then its own.
pub(crate) fn shown_open(controlled: Option<bool>, group: Option<bool>, own: bool) -> bool {
    controlled.or(group).unwrap_or(own)
}

#[derive(Clone, Copy)]
struct GroupContext {
    open: Signal<GroupOpen>,
    multiple: ReadSignal<bool>,
}

/// Groups [`Accordion`]s. By default it is exclusive: opening one closes the others, and opening
/// the open one closes it (give at most one item `initially_open`). With `multiple`, each item
/// opens and closes by itself and several may be open. `multiple` can change while shown: after
/// a switch to exclusive, the items still open close at the next opening.
///
/// ArrowDown/ArrowUp move focus to the next/previous header, stopping at the ends, and Home/End
/// to the first/last header.
#[component]
pub fn AccordionGroup(#[props(default)] multiple: ReadSignal<bool>, children: Element) -> Element {
    use_context_provider(|| GroupContext { open: Signal::new(GroupOpen::default()), multiple });
    rsx! { div { class: "accordion-group", "data-multiple": "{multiple}", {children} } }
}

/// A section that expands and collapses. The button controls a labelled region; the height
/// animates in CSS (grid rows) and closed content is not focusable. Inside an
/// [`AccordionGroup`] it follows the group's mode; on its own it is independent.
///
/// Uncontrolled (the default), it starts as `initially_open` and keeps its own state, or the
/// group's. Controlled, pass `open` and update it from `onchange`: `open` then always decides,
/// `initially_open` is ignored and the group does not open or close it (the arrow keys still
/// reach it). `onchange` receives the requested state on every toggle, in both modes.
///
/// `title` is the visible title and the button's accessible name. `header` adds rich content
/// after it inside the same button, such as a badge or a count, and the name becomes the title
/// followed by that content, so it matches what is shown. The header content must not be
/// interactive (no links, buttons, inputs or tabindex): it sits inside a button, where nested
/// controls are invalid and cannot be reached.
///
/// Ids come from the component's scope, which is the same on the server and in the browser, so
/// hydration matches.
#[component]
pub fn Accordion(
    title: String,
    #[props(default)] initially_open: bool,
    open: Option<bool>,
    onchange: Option<EventHandler<bool>>,
    header: Option<Element>,
    children: Element,
) -> Element {
    let scope = current_scope_id().0;
    let group = try_use_context::<GroupContext>();
    let mut own = use_signal(|| initially_open);
    let shown = shown_open(open, group.map(|g| (g.open)().is_open(scope, initially_open)), own());
    let head_id = format!("accordion-head-{scope}");
    let body_id = format!("accordion-body-{scope}");
    let title_id = format!("accordion-title-{scope}");
    let meta_id = format!("accordion-meta-{scope}");
    let rich = header.is_some();
    let mut ready = use_signal(|| false);
    use_effect(move || ready.set(true));
    rsx! {
        div {
            class: if shown { "accordion open" } else { "accordion" },
            // Set once its handlers are live in the browser (effects do not run on the server).
            "data-ready": if ready() { Some("true") } else { None },
            button {
                id: "{head_id}",
                class: "accordion-head",
                r#type: "button",
                aria_expanded: "{shown}",
                aria_controls: "{body_id}",
                // Named by everything it shows, title first, so voice control can say what is seen.
                aria_labelledby: if rich { Some(format!("{title_id} {meta_id}")) } else { None },
                onclick: move |_| {
                    if let Some(onchange) = onchange {
                        onchange.call(!shown);
                    }
                    if open.is_some() {
                        return;
                    }
                    match group {
                        Some(mut g) => {
                            let next = (g.open)().toggled(scope, shown, (g.multiple)());
                            g.open.set(next);
                        }
                        None => own.toggle(),
                    }
                },
                onkeydown: move |evt: KeyboardEvent| {
                    let m = evt.modifiers();
                    let modified = m.ctrl() || m.alt() || m.meta() || m.shift();
                    let Some(key) = header_key(&evt.key().to_string(), modified) else { return };
                    if group.is_none() {
                        return;
                    }
                    evt.prevent_default();
                    document::eval(&focus_script(&format!("accordion-head-{scope}"), key));
                },
                if let Some(header) = header {
                    span { class: "accordion-label",
                        span { id: "{title_id}", class: "accordion-title", "{title}" }
                        span { id: "{meta_id}", class: "accordion-meta", {header} }
                    }
                } else {
                    "{title}"
                }
                span { class: "accordion-icon", aria_hidden: "true", "+" }
            }
            div {
                id: "{body_id}",
                class: "accordion-body",
                role: "region",
                aria_labelledby: "{head_id}",
                div { class: "accordion-inner", {children} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::render;

    fn attr<'a>(html: &'a str, name: &str, from: usize) -> &'a str {
        let at = html[from..].find(&format!(r#"{name}=""#)).map(|i| i + from).unwrap_or_else(|| panic!("{name} not found in {html}"));
        let start = at + name.len() + 2;
        &html[start..start + html[start..].find('"').unwrap()]
    }

    #[test]
    fn the_button_controls_a_labelled_region() {
        fn app() -> Element {
            rsx! { Accordion { title: "Shipping", p { "Free over 50." } } }
        }
        let html = render(app);
        assert!(html.contains("<button") && html.contains("Shipping"), "{html}");
        assert!(html.contains(r#"aria-expanded="false""#), "closed by default: {html}");
        let controls = attr(&html, "aria-controls", 0);
        let button_id = attr(&html, "id", 0);
        let region_at = html.find(r#"role="region""#).expect("region");
        assert_eq!(attr(&html, "aria-labelledby", region_at.saturating_sub(200)), button_id);
        assert!(html.contains(&format!(r#"id="{controls}""#)), "panel id matches aria-controls: {html}");
    }

    #[test]
    fn can_start_open() {
        fn app() -> Element {
            rsx! { Accordion { title: "Open", initially_open: true, "x" } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="accordion open""#) && html.contains(r#"aria-expanded="true""#), "{html}");
    }

    #[test]
    fn each_accordion_gets_its_own_ids() {
        fn app() -> Element {
            rsx! {
                Accordion { title: "One", "a" }
                Accordion { title: "Two", "b" }
            }
        }
        let html = render(app);
        let first = attr(&html, "aria-controls", 0).to_string();
        let second_from = html.find("Two").unwrap().saturating_sub(300);
        let second = attr(&html, "aria-controls", second_from).to_string();
        assert_ne!(first, second, "{html}");
    }

    #[test]
    fn closed_content_is_not_focusable_and_motion_is_cut_for_reduced_motion() {
        let css = crate::styles::COMPONENTS_SRC;
        let inner = css.split(".accordion-inner {").nth(1).unwrap().split('}').next().unwrap();
        assert!(inner.contains("visibility: hidden"), "{inner}");
        // Only the CSS that follows a reduced-motion media query (not the rules before the first one).
        let rm = css
            .split("prefers-reduced-motion")
            .skip(1)
            .find(|b| b.contains(".accordion-body"))
            .expect("accordion is covered by a reduced-motion rule");
        let rule = rm.split(".accordion-body").nth(1).unwrap().split('}').next().unwrap();
        assert!(rule.contains("transition: none"), "{rule}");
    }

    #[test]
    fn untouched_group_shows_each_items_initial_state() {
        let state = GroupOpen::default();
        assert!(state.is_open(1, true));
        assert!(!state.is_open(2, false));
    }

    #[test]
    fn opening_one_closes_the_others() {
        let state = GroupOpen::default().toggled(2, false, false);
        assert!(state.is_open(2, false));
        assert!(!state.is_open(1, true), "an initially-open item closes once another opens");
        assert!(!state.is_open(3, false));
    }

    #[test]
    fn toggling_the_open_one_closes_everything() {
        let state = GroupOpen::default().toggled(2, false, false).toggled(2, true, false);
        assert!(!state.is_open(2, true) && !state.is_open(1, true));
    }

    #[test]
    fn opening_after_all_closed_opens_just_that_one() {
        let state = GroupOpen::default().toggled(2, false, false).toggled(2, true, false).toggled(3, false, false);
        assert!(state.is_open(3, false) && !state.is_open(2, false) && !state.is_open(1, true));
    }

    #[test]
    fn a_multiple_group_opens_and_closes_each_item_by_itself() {
        let state = GroupOpen::default().toggled(2, false, true);
        assert!(state.is_open(2, false));
        assert!(state.is_open(1, true), "an initially-open item stays open when another opens");
        let state = state.toggled(3, false, true);
        assert!(state.is_open(2, false) && state.is_open(3, false), "several open at once");
        let state = state.toggled(2, true, true);
        assert!(!state.is_open(2, false) && state.is_open(3, false), "closing one leaves the others");
    }

    #[test]
    fn switching_a_multiple_group_to_exclusive_closes_the_rest_on_the_next_opening() {
        let state = GroupOpen::default().toggled(1, false, true).toggled(2, false, true);
        let state = state.toggled(3, false, false);
        assert!(state.is_open(3, false) && !state.is_open(1, false) && !state.is_open(2, false));
    }

    #[test]
    fn up_down_home_end_move_between_headers_without_wrapping() {
        assert_eq!(header_key("ArrowDown", false), Some(HeaderKey::Next));
        assert_eq!(header_key("ArrowUp", false), Some(HeaderKey::Previous));
        assert_eq!(header_key("Home", false), Some(HeaderKey::First));
        assert_eq!(header_key("End", false), Some(HeaderKey::Last));
        assert_eq!(header_key("ArrowRight", false), None);
        assert_eq!(header_key("Enter", false), None, "Enter and Space stay the button's own");
        // The target, as evaluated in the browser over the index i and the count n: clamped, not wrapped.
        assert_eq!(HeaderKey::Next.target_js(), "Math.min(i + 1, n - 1)", "the last header stays put");
        assert_eq!(HeaderKey::Previous.target_js(), "Math.max(i - 1, 0)", "the first header stays put");
        assert_eq!(HeaderKey::First.target_js(), "0");
        assert_eq!(HeaderKey::Last.target_js(), "n - 1");
    }

    #[test]
    fn keys_with_a_modifier_are_left_alone() {
        for name in ["ArrowDown", "ArrowUp", "Home", "End"] {
            assert_eq!(header_key(name, true), None, "Ctrl/Alt/Meta/Shift+{name} is not ours");
        }
    }

    #[test]
    fn the_focus_script_moves_only_among_its_own_groups_headers_in_one_eval() {
        let js = focus_script("accordion-head-7", HeaderKey::Last);
        assert!(js.contains("getElementById('accordion-head-7')") && js.contains("closest('.accordion-group')"), "{js}");
        assert!(js.contains("h.closest('.accordion-group') === g"), "a nested group's headers are not ours: {js}");
        assert!(js.contains("heads[n - 1].focus()") && js.contains("if (i >= 0)"), "{js}");
        assert!(!js.contains("dioxus.send") && !js.contains("dioxus.recv"), "no round trip to go stale or hang: {js}");
    }

    #[test]
    fn flipping_multiple_to_exclusive_with_two_open_keeps_them_until_the_next_opening() {
        let two = GroupOpen::default().toggled(1, false, true).toggled(2, false, true);
        assert!(two.is_open(1, false) && two.is_open(2, false));
        let closed = two.toggled(1, true, false);
        assert!(!closed.is_open(1, false) && closed.is_open(2, false), "closing in exclusive mode closes only that one");
        let opened = closed.toggled(3, false, false);
        assert!(opened.is_open(3, false) && !opened.is_open(2, false), "the next opening closes the rest");
    }

    #[test]
    fn controlled_open_wins_over_initially_open_and_the_group() {
        assert!(shown_open(Some(true), Some(false), false));
        assert!(!shown_open(Some(false), Some(true), true));
        assert!(shown_open(None, Some(true), false), "uncontrolled in a group: the group decides");
        assert!(shown_open(None, None, true), "uncontrolled alone: its own state");
        fn app() -> Element {
            rsx! {
                Accordion { title: "Shown", open: true, "a" }
                Accordion { title: "Hidden", open: false, initially_open: true, "b" }
            }
        }
        let html = render(app);
        assert_eq!(html.matches(r#"aria-expanded="true""#).count(), 1, "{html}");
        assert!(html.find(r#"aria-expanded="true""#) < html.find("Hidden"), "{html}");
    }

    #[test]
    fn a_multiple_group_renders_several_open_and_says_so() {
        fn app() -> Element {
            rsx! {
                AccordionGroup { multiple: true,
                    Accordion { title: "A", initially_open: true, "a" }
                    Accordion { title: "B", initially_open: true, "b" }
                    Accordion { title: "C", "c" }
                }
            }
        }
        let html = render(app);
        assert_eq!(html.matches(r#"aria-expanded="true""#).count(), 2, "{html}");
        assert!(html.contains(r#"data-multiple="true""#), "{html}");
    }

    #[test]
    fn a_rich_header_keeps_one_button_named_by_its_title() {
        fn app() -> Element {
            rsx! { Accordion { title: "Order #1042", header: rsx! { span { "Shipped" } }, "body" } }
        }
        let html = render(app);
        assert_eq!(html.matches("<button").count(), 1, "{html}");
        assert_eq!(html.matches("aria-expanded").count(), 1);
        assert_eq!(html.matches("aria-controls").count(), 1);
        // Labelled by the title and then the rich part, so the name is what is shown (label in name).
        let (title, meta) = attr(&html, "aria-labelledby", 0).split_once(' ').expect("two ids");
        let title_at = html.find(&format!(r#"id="{title}""#)).expect("the title has the first id");
        assert!(html[title_at..].starts_with(&format!(r#"id="{title}" class="accordion-title">Order #1042<"#)), "{html}");
        let meta_at = html.find(&format!(r#"id="{meta}""#)).expect("the rich part has the second id");
        assert!(html[meta_at..].contains("Shipped") && html[meta_at..].find("Shipped") < html[meta_at..].find("accordion-icon"), "{html}");
        assert!(!html.contains("aria-describedby"), "{html}");
    }

    #[test]
    fn a_plain_title_has_no_extra_labelling() {
        fn app() -> Element {
            rsx! { Accordion { title: "Plain", "x" } }
        }
        let html = render(app);
        let button = &html[..html.find("</button>").unwrap()];
        assert!(!button.contains("aria-labelledby") && !button.contains("aria-describedby"), "{button}");
    }

    #[test]
    fn an_open_item_styles_only_its_own_parts_so_nested_closed_items_stay_closed() {
        let css = crate::styles::COMPONENTS_SRC;
        let open_rules: Vec<&str> = css.lines().filter(|l| l.trim_start().starts_with(".accordion.open")).collect();
        assert!(open_rules.len() >= 3, "{open_rules:?}");
        for rule in open_rules {
            assert!(rule.starts_with(".accordion.open > "), "a descendant selector reaches nested items: {rule}");
        }
    }

    #[test]
    fn rich_header_parts_lay_out_from_tokens() {
        let css = crate::styles::COMPONENTS_SRC;
        let meta = css.split(".accordion-meta {").nth(1).expect(".accordion-meta rule").split('}').next().unwrap();
        assert!(meta.contains("var(--space-") && !meta.contains('#'), "{meta}");
        let head = css.split(".accordion-head {").nth(1).unwrap().split('}').next().unwrap();
        assert!(head.contains("min-height: 44px"), "{head}");
    }

    #[test]
    fn group_renders_one_open_item() {
        fn app() -> Element {
            rsx! {
                AccordionGroup {
                    Accordion { title: "A", initially_open: true, "a" }
                    Accordion { title: "B", "b" }
                    Accordion { title: "C", "c" }
                }
            }
        }
        let html = render(app);
        assert_eq!(html.matches(r#"aria-expanded="true""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"aria-expanded="false""#).count(), 2);
    }

    #[test]
    fn a_standalone_accordion_is_unaffected_by_groups() {
        fn app() -> Element {
            rsx! {
                Accordion { title: "A", initially_open: true, "a" }
                Accordion { title: "B", initially_open: true, "b" }
            }
        }
        assert_eq!(render(app).matches(r#"aria-expanded="true""#).count(), 2);
    }
}
