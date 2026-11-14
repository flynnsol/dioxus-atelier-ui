//! A list row (leading media, a title and a description, trailing actions) and a named group of them.

use dioxus::prelude::*;

use super::input::non_empty;

/// One row of a list, such as `Item { title: "Q3 report", description: "PDF, 2.4 MB", href: "/files/q3" }`. An `li`:
/// put it in an [`ItemGroup`] or another list.
///
/// The main part holds the leading `media` (an avatar, an icon), the `title` and the `description`. With `href` it is a
/// link, with `onclick` a native button, otherwise plain content; it is at least 44px tall and its title wraps rather
/// than widening the page. The trailing `actions` sit beside it, never inside the link or button. `selected` writes
/// `aria-current="true"` and draws an accent bar and a bolder title, so it does not rest on colour; `disabled` turns
/// the button off, or drops the link's href and marks it `aria-disabled`. Tokens only; the hover fill holds still for
/// reduced motion.
#[component]
pub fn Item(
    #[props(into)] title: String,
    #[props(default, into)] description: String,
    #[props(default)] media: Option<Element>,
    #[props(default)] actions: Option<Element>,
    #[props(default, into)] href: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)] selected: bool,
    #[props(default)] disabled: bool,
    #[props(default)] id: String,
) -> Element {
    let state = if disabled {
        " item--disabled"
    } else if selected {
        " item--selected"
    } else {
        ""
    };
    let current = (selected && !disabled).then_some("true");
    let body = rsx! {
        if let Some(media) = media {
            span { class: "item-media", {media} }
        }
        span { class: "item-text",
            span { class: "item-title", "{title}" }
            if !description.is_empty() {
                span { class: "item-description", "{description}" }
            }
        }
    };
    rsx! {
        li { class: "item{state}", id: non_empty(&id),
            match (href, onclick) {
                (Some(href), _) => rsx! {
                    a {
                        class: "item-main",
                        href: (!disabled).then_some(href),
                        aria_current: current,
                        aria_disabled: disabled.then_some("true"),
                        {body}
                    }
                },
                (None, Some(onclick)) => rsx! {
                    button {
                        class: "item-main",
                        r#type: "button",
                        disabled: disabled.then_some("true"),
                        aria_current: current,
                        onclick: move |e| onclick.call(e),
                        {body}
                    }
                },
                (None, None) => rsx! {
                    div { class: "item-main", {body} }
                },
            }
            if let Some(actions) = actions {
                div { class: "item-actions", {actions} }
            }
        }
    }
}

/// A named list of [`Item`]s, such as `ItemGroup { label: "Recent files", Item { title: "Q3 report" } }`.
///
/// The `label` is shown above the list and names it (`aria-labelledby`); the list keeps `role="list"`, which some
/// browsers drop from a list without bullets. The rows sit on one surface, with a hairline between them unless
/// `separated` is false.
#[component]
pub fn ItemGroup(
    #[props(into)] label: String,
    #[props(default = true)] separated: bool,
    #[props(default)] id: String,
    children: Element,
) -> Element {
    let base = if id.is_empty() { format!("item-group-{}", dioxus::core::current_scope_id().0) } else { id };
    let class = if separated { "item-group item-group--separated" } else { "item-group" };
    rsx! {
        div { class, id: "{base}",
            p { class: "item-group-label", id: "{base}-label", "{label}" }
            ul { class: "item-list", role: "list", aria_labelledby: "{base}-label", {children} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn a_plain_item_shows_its_media_title_description_and_actions_in_a_list_item() {
        fn app() -> Element {
            rsx! {
                Item {
                    id: "report",
                    title: "Q3 report",
                    description: "PDF, 2.4 MB",
                    media: rsx! { span { class: "glyph", "R" } },
                    actions: rsx! { button { "Share" } },
                }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<li class="item" id="report"><div class="item-main">"#), "{html}");
        assert!(html.contains(r#"<span class="item-media"><span class="glyph">R</span></span>"#), "{html}");
        assert!(html.contains(r#"<span class="item-text"><span class="item-title">Q3 report</span><span class="item-description">PDF, 2.4 MB</span></span>"#), "{html}");
        assert!(html.contains(r#"</div><div class="item-actions"><button>Share</button></div></li>"#), "the actions sit outside the main part: {html}");
    }

    #[test]
    fn with_href_the_main_part_is_a_link_and_selected_marks_it_current() {
        fn app() -> Element {
            rsx! { Item { title: "Inbox", href: "/inbox", selected: true } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<li class="item item--selected"><a class="item-main" href="/inbox" aria-current="true">"#), "{html}");
        assert!(!html.contains("item-media") && !html.contains("item-description") && !html.contains("item-actions"), "nothing empty is drawn: {html}");
    }

    #[test]
    fn with_onclick_the_main_part_is_a_button_and_disabled_turns_it_off() {
        fn app() -> Element {
            rsx! {
                Item { title: "Archive", onclick: move |_| {}, disabled: true }
                Item { title: "Spam", onclick: move |_| {}, selected: true }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<li class="item item--disabled"><button class="item-main" type="button" disabled="true">"#), "{html}");
        assert!(html.contains(r#"<li class="item item--selected"><button class="item-main" type="button" aria-current="true">"#), "{html}");
    }

    #[test]
    fn a_disabled_link_loses_its_href_and_says_it_is_disabled() {
        fn app() -> Element {
            rsx! { Item { title: "Billing", href: "/billing", disabled: true } }
        }
        let html = render(app);
        assert!(html.contains(r#"<a class="item-main" aria-disabled="true">"#), "{html}");
        assert!(!html.contains("href"), "{html}");
    }

    #[test]
    fn a_group_is_a_list_named_by_its_visible_label_with_separators_by_default() {
        fn app() -> Element {
            rsx! {
                ItemGroup { id: "files", label: "Recent files",
                    Item { title: "A" }
                    Item { title: "B" }
                }
                ItemGroup { id: "plain", label: "Plain", separated: false, Item { title: "C" } }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<div class="item-group item-group--separated" id="files"><p class="item-group-label" id="files-label">Recent files</p><ul class="item-list" role="list" aria-labelledby="files-label"><li class="item">"#), "{html}");
        assert!(html.contains(r#"<div class="item-group" id="plain">"#), "{html}");
        assert_eq!(html.matches(r#"<li class="item">"#).count(), 3);
    }

    fn section() -> &'static str {
        let start = COMPONENTS_SRC.find("/* Item").expect("Item section");
        let end = start + COMPONENTS_SRC[start..].find("/* end Item */").expect("end of Item");
        &COMPONENTS_SRC[start..end]
    }

    fn rule(selector: &str) -> &'static str {
        let css = section();
        let at = css.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &css[at..];
        &body[body.find('{').unwrap() + 1..body.find('}').unwrap()]
    }

    #[test]
    fn rows_are_44px_targets_that_wrap_rather_than_widen_the_page() {
        assert!(rule(".item-main").contains("min-height: 44px") && rule(".item-main").contains("min-width: 0"));
        assert!(rule(".item-title").contains("overflow-wrap: anywhere"), "a long word wraps");
        assert!(rule(".item-actions").contains("flex: none"));
        assert!(rule(".item-group--separated .item + .item").contains("border-top: 1px solid var(--color-border)"));
    }

    #[test]
    fn it_is_drawn_from_tokens_marks_selection_without_colour_alone_and_holds_still_for_reduced_motion() {
        let css = section();
        assert!(!css.contains('#'), "raw colour in {css}");
        for word in css.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
            // A number, or a fraction such as .5em; not a class such as .item, which also ends in "em".
            let number = word.trim_start_matches('.').starts_with(|c: char| c.is_ascii_digit());
            let is_length = number && ["px", "em"].iter().any(|u| word.ends_with(u));
            assert!(!is_length || ["1px", "44px"].contains(&word), "raw length {word} in the Item CSS");
        }
        for (property, token) in [("border-radius:", "var(--radius-"), ("font-size:", "var(--text-")] {
            for (at, _) in css.match_indices(property) {
                assert!(css[at + property.len()..].trim_start().starts_with(token), "{}", &css[at..at + 40]);
            }
        }
        assert!(rule(".item--selected::before").contains("background: var(--color-accent)"), "a bar at the start edge");
        assert!(rule(".item--selected .item-title").contains("font-weight: 700"));
        assert!(rule(".item--disabled .item-main").contains("color: var(--color-text-muted)"));
        let reduced = css.split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion block");
        assert!(reduced.contains(".item-main") && reduced.contains("transition: none !important"), "{reduced}");
        assert_eq!(css.matches('{').count(), css.matches('}').count());
    }
}
