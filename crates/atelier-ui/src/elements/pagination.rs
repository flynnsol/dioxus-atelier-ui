use dioxus::prelude::*;

/// One slot in a [`Pagination`] row: a page number, or a gap drawn as "…".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageItem {
    Page(usize),
    Ellipsis,
}

/// The slots for `page` of `total`: the first and last pages, `siblings` either side of the current one,
/// and an ellipsis for each gap. A gap of one page shows that page, since "…" would save nothing.
pub fn pagination_items(page: usize, total: usize, siblings: usize) -> Vec<PageItem> {
    if total == 0 {
        return Vec::new();
    }
    let page = page.clamp(1, total);
    let mut wanted: Vec<usize> = (page.saturating_sub(siblings).max(1)..=(page + siblings).min(total)).collect();
    wanted.extend([1, total]);
    wanted.sort_unstable();
    wanted.dedup();
    let mut items = Vec::new();
    for (i, &n) in wanted.iter().enumerate() {
        match i.checked_sub(1).map(|p| n - wanted[p]) {
            Some(2) => items.push(PageItem::Page(n - 1)),
            Some(gap) if gap > 2 => items.push(PageItem::Ellipsis),
            _ => {}
        }
        items.push(PageItem::Page(n));
    }
    items
}

/// Page controls with previous and next, such as `Pagination { page: page(), total: 12, onchange: move |p| page.set(p) }`.
///
/// It is a `nav` landmark named by `label` around an ordered list. Pages are 1-based. The current page
/// carries `aria-current="page"`; each number is named "Page N"; gaps show a "…" hidden from screen
/// readers. Previous and next are disabled at the ends. Without `href` every control is a native button
/// that calls `onchange`; with `href` each one is a link to `href` followed by its page number, such as
/// `href: "/posts?page="`. On a phone the numbers give way to a compact "Page 3 of 12" between previous
/// and next; from 48rem the numbers show. Every control is a 44px target, drawn from tokens.
#[component]
pub fn Pagination(
    page: usize,
    total: usize,
    /// How many pages to show either side of the current one.
    #[props(default = 1)]
    siblings: usize,
    /// Names the navigation landmark.
    #[props(default = "Pagination".to_string(), into)]
    label: String,
    #[props(into)] href: Option<String>,
    onchange: Option<EventHandler<usize>>,
) -> Element {
    let page = page.clamp(1, total.max(1));
    // One control: a link or a button to `target`, or a dead end when `target` is `None`.
    let control = move |target: Option<usize>, class: &'static str, name: String, current: bool, text: String| {
        let current = current.then_some("page");
        let go = move |_| {
            if let (Some(p), Some(onchange)) = (target, onchange) {
                onchange.call(p);
            }
        };
        match &href {
            Some(base) => {
                let link = target.filter(|_| current.is_none()).map(|p| format!("{base}{p}"));
                let dead = (target.is_none()).then_some("true");
                rsx! { a { class, href: link, aria_label: "{name}", aria_current: current, aria_disabled: dead, onclick: go, "{text}" } }
            }
            None => rsx! {
                button { class, r#type: "button", aria_label: "{name}", aria_current: current, disabled: target.is_none(), onclick: go, "{text}" }
            },
        }
    };
    rsx! {
        nav { class: "pagination", aria_label: "{label}",
            ol { class: "pagination-list",
                li { class: "pagination-item",
                    {control((page > 1).then(|| page - 1), "pagination-link pagination-step", "Previous page".into(), false, "‹ Previous".into())}
                }
                li { class: "pagination-compact", "Page {page} of {total}" }
                for item in pagination_items(page, total, siblings) {
                    li { class: "pagination-item pagination-item--page",
                        match item {
                            PageItem::Page(n) => control(Some(n), "pagination-link", format!("Page {n}"), n == page, n.to_string()),
                            PageItem::Ellipsis => rsx! { span { class: "pagination-ellipsis", aria_hidden: "true", "…" } },
                        }
                    }
                }
                li { class: "pagination-item",
                    {control((page < total).then(|| page + 1), "pagination-link pagination-step", "Next page".into(), false, "Next ›".into())}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PageItem::{Ellipsis, Page};
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn short_runs_show_every_page_and_long_runs_fold_into_an_ellipsis() {
        assert_eq!(pagination_items(1, 3, 1), vec![Page(1), Page(2), Page(3)]);
        assert_eq!(pagination_items(1, 10, 1), vec![Page(1), Page(2), Ellipsis, Page(10)]);
        assert_eq!(pagination_items(5, 10, 1), vec![Page(1), Ellipsis, Page(4), Page(5), Page(6), Ellipsis, Page(10)]);
        assert_eq!(pagination_items(10, 10, 1), vec![Page(1), Ellipsis, Page(9), Page(10)]);
        // A gap of a single page shows the page.
        assert_eq!(pagination_items(4, 7, 1), vec![Page(1), Page(2), Page(3), Page(4), Page(5), Page(6), Page(7)]);
        assert_eq!(pagination_items(1, 0, 1), vec![]);
    }

    #[test]
    fn it_is_a_labelled_landmark_with_the_current_page_marked() {
        fn app() -> Element {
            rsx! { Pagination { page: 5, total: 10 } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<nav class="pagination" aria-label="Pagination">"#), "{html}");
        assert!(html.contains(r#"<ol class="pagination-list">"#), "{html}");
        assert_eq!(html.matches(r#"aria-current="page""#).count(), 1, "{html}");
        assert!(html.contains(r#"aria-label="Page 5" aria-current="page">5</button>"#), "{html}");
        assert!(html.contains(r#"aria-label="Previous page""#) && html.contains(r#"aria-label="Next page""#), "{html}");
        // The ellipsis is drawn, not read out; every control is a native button in the tab order.
        assert_eq!(html.matches(r#"<span class="pagination-ellipsis" aria-hidden="true">…</span>"#).count(), 2, "{html}");
        assert!(!html.contains("tabindex"), "{html}");
    }

    #[test]
    fn previous_and_next_are_disabled_at_the_ends() {
        fn first() -> Element {
            rsx! { Pagination { page: 1, total: 3 } }
        }
        let html = render(first);
        assert!(html.contains(r#"aria-label="Previous page" disabled=true"#), "{html}");
        assert!(!html.contains(r#"aria-label="Next page" disabled"#), "{html}");
        fn last() -> Element {
            rsx! { Pagination { page: 3, total: 3 } }
        }
        assert!(render(last).contains(r#"aria-label="Next page" disabled=true"#));
    }

    #[test]
    fn with_an_href_prefix_the_pages_are_links() {
        fn app() -> Element {
            rsx! { Pagination { page: 1, total: 3, href: "/posts?page=" } }
        }
        let html = render(app);
        assert!(html.contains(r#"href="/posts?page=2" aria-label="Page 2">2</a>"#), "{html}");
        assert!(html.contains(r#"href="/posts?page=2" aria-label="Next page""#), "{html}");
        // The current page and a previous link from page one lead nowhere, so they have no href.
        assert!(html.contains(r#"<a class="pagination-link" aria-label="Page 1" aria-current="page">1</a>"#), "{html}");
        assert!(html.contains(r#"<a class="pagination-link pagination-step" aria-label="Previous page" aria-disabled="true">"#), "{html}");
        assert!(!html.contains("<button"), "{html}");
    }

    #[test]
    fn the_compact_form_says_where_you_are() {
        fn app() -> Element {
            rsx! { Pagination { page: 3, total: 10, label: "Results pages" } }
        }
        let html = render(app);
        assert!(html.contains(r#"aria-label="Results pages""#), "{html}");
        assert!(html.contains(r#"<li class="pagination-compact">Page 3 of 10</li>"#), "{html}");
    }

    #[test]
    fn the_targets_are_44px_drawn_from_tokens_and_still_for_reduced_motion() {
        let rules = COMPONENTS_SRC.split("/* Pagination:").nth(1).expect("pagination rules");
        let rules = rules.split("\n/* ").next().unwrap();
        assert!(rules.contains("min-height: 44px") && rules.contains("min-width: 44px"), "{rules}");
        assert!(rules.contains("var(--color-accent)") && rules.contains("var(--color-border)"), "{rules}");
        assert!(!rules.contains('#'), "no raw colours: {rules}");
        // A phone shows only previous, "Page 3 of 10" and next; the numbers come back from 48rem.
        assert!(rules.contains("@media (min-width: 48rem)"), "{rules}");
        assert!(rules.contains("prefers-reduced-motion: reduce"), "{rules}");
        assert_eq!(COMPONENTS_SRC.matches('{').count(), COMPONENTS_SRC.matches('}').count(), "unbalanced braces");
    }
}
