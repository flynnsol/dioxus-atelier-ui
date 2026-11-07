use dioxus::core::current_scope_id;
use dioxus::prelude::*;

/// Which item of an [`AccordionGroup`] is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GroupOpen {
    /// Nobody has clicked yet: each item shows its `initially_open`.
    Untouched,
    /// This item (by scope id) is the open one.
    Open(usize),
    /// The open item was closed.
    AllClosed,
}

impl GroupOpen {
    pub(crate) fn is_open(self, id: usize, initially_open: bool) -> bool {
        match self {
            GroupOpen::Untouched => initially_open,
            GroupOpen::Open(open) => open == id,
            GroupOpen::AllClosed => false,
        }
    }

    /// The state after the item `id` is toggled while `currently_open` says whether it was open.
    pub(crate) fn toggled(self, id: usize, currently_open: bool) -> GroupOpen {
        if currently_open {
            GroupOpen::AllClosed
        } else {
            GroupOpen::Open(id)
        }
    }
}

/// Keeps one [`Accordion`] open at a time: opening one closes the others, and opening the open
/// one closes it. Give at most one item `initially_open`.
#[component]
pub fn AccordionGroup(children: Element) -> Element {
    use_context_provider(|| Signal::new(GroupOpen::Untouched));
    rsx! { div { class: "accordion-group", {children} } }
}

/// A section that expands and collapses. The button controls a labelled region; the height
/// animates in CSS (grid rows) and closed content is not focusable. Inside an
/// [`AccordionGroup`] it opens exclusively; on its own it is independent.
///
/// Ids come from the component's scope, which is the same on the server and in the browser, so
/// hydration matches.
#[component]
pub fn Accordion(
    title: String,
    #[props(default)] initially_open: bool,
    children: Element,
) -> Element {
    let scope = current_scope_id().0;
    let group = try_use_context::<Signal<GroupOpen>>();
    let mut own = use_signal(|| initially_open);
    let open = match group {
        Some(group) => group().is_open(scope, initially_open),
        None => own(),
    };
    let head_id = format!("accordion-head-{scope}");
    let body_id = format!("accordion-body-{scope}");
    rsx! {
        div { class: if open { "accordion open" } else { "accordion" },
            button {
                id: "{head_id}",
                class: "accordion-head",
                r#type: "button",
                aria_expanded: "{open}",
                aria_controls: "{body_id}",
                onclick: move |_| match group {
                    Some(mut group) => {
                        let next = group().toggled(scope, open);
                        group.set(next);
                    }
                    None => own.toggle(),
                },
                "{title}"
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
        assert!(GroupOpen::Untouched.is_open(1, true));
        assert!(!GroupOpen::Untouched.is_open(2, false));
    }

    #[test]
    fn opening_one_closes_the_others() {
        let state = GroupOpen::Untouched.toggled(2, false);
        assert_eq!(state, GroupOpen::Open(2));
        assert!(state.is_open(2, false));
        assert!(!state.is_open(1, true), "an initially-open item closes once another opens");
    }

    #[test]
    fn toggling_the_open_one_closes_everything() {
        let state = GroupOpen::Open(2).toggled(2, true);
        assert_eq!(state, GroupOpen::AllClosed);
        assert!(!state.is_open(2, true) && !state.is_open(1, true));
    }

    #[test]
    fn opening_after_all_closed_opens_just_that_one() {
        assert_eq!(GroupOpen::AllClosed.toggled(3, false), GroupOpen::Open(3));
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
