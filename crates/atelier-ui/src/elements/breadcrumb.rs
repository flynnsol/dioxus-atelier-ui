use dioxus::prelude::*;

/// One step in a [`Breadcrumb`] trail: its text and, unless it is not a page of its own, a link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreadcrumbItem {
    pub label: String,
    pub href: Option<String>,
}

impl BreadcrumbItem {
    /// A step that links to `href`.
    pub fn link(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self { label: label.into(), href: Some(href.into()) }
    }

    /// A step shown as plain text.
    pub fn text(label: impl Into<String>) -> Self {
        Self { label: label.into(), href: None }
    }
}

/// A trail of links from the top of the site down to this page, such as
/// `Breadcrumb { items: vec![BreadcrumbItem::link("Home", "/"), BreadcrumbItem::text("Pricing")] }`.
///
/// It is a `nav` landmark named by `label` around an ordered list. The last item is the current page:
/// plain text with `aria-current="page"`, never a link to itself. The `separator` between items is drawn
/// with `aria-hidden`, so it is not read out. Set `max_items` to collapse a long trail: the first item and
/// the last `max_items - 1` stay, and the middle hides behind a "…" button that names how many it holds.
/// Pressing it shows the whole trail and moves focus to the first item it revealed. Links and the button
/// are 44px touch targets.
#[component]
pub fn Breadcrumb(
    items: Vec<BreadcrumbItem>,
    /// Names the navigation landmark.
    #[props(default = "Breadcrumb".to_string(), into)]
    label: String,
    #[props(default = "/".to_string(), into)] separator: String,
    max_items: Option<usize>,
) -> Element {
    let mut expanded = use_signal(|| false);
    let list_id = format!("breadcrumb-{}", dioxus::core::current_scope_id().0);
    let last = items.len().saturating_sub(1);
    // How many middle items hide behind the button; never fewer than two, or the button saves nothing.
    let hidden = match max_items {
        Some(max) if !expanded() && max >= 2 && items.len() > max => items.len() - max,
        _ => 0,
    };
    let hidden = if hidden >= 2 { hidden } else { 0 };
    // `None` stands for the collapsed middle.
    let shown: Vec<Option<(usize, BreadcrumbItem)>> = if hidden > 0 {
        let tail = items.iter().cloned().enumerate().skip(1 + hidden).map(Some);
        std::iter::once(Some((0, items[0].clone()))).chain(std::iter::once(None)).chain(tail).collect()
    } else {
        items.iter().cloned().enumerate().map(Some).collect()
    };
    let reveal = {
        let list_id = list_id.clone();
        move |_| {
            expanded.set(true);
            // The button is gone once the trail is whole, so focus moves to the first item it held.
            document::eval(&format!(
                "requestAnimationFrame(() => document.querySelector('#{list_id} > li:nth-child(2) a')?.focus())"
            ));
        }
    };
    rsx! {
        nav { class: "breadcrumb", aria_label: "{label}",
            ol { class: "breadcrumb-list", id: "{list_id}",
                for (pos, entry) in shown.into_iter().enumerate() {
                    li { class: "breadcrumb-item",
                        if pos > 0 {
                            span { class: "breadcrumb-separator", aria_hidden: "true", "{separator}" }
                        }
                        match entry {
                            None => rsx! {
                                button { class: "breadcrumb-more", r#type: "button", aria_label: "Show {hidden} more", onclick: reveal.clone(), "…" }
                            },
                            Some((i, item)) if i == last => rsx! {
                                span { class: "breadcrumb-current", aria_current: "page", "{item.label}" }
                            },
                            Some((_, BreadcrumbItem { label, href: Some(href) })) => rsx! {
                                a { class: "breadcrumb-link", href: "{href}", "{label}" }
                            },
                            Some((_, item)) => rsx! {
                                span { class: "breadcrumb-text", "{item.label}" }
                            },
                        }
                    }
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

    fn trail(n: usize) -> Vec<BreadcrumbItem> {
        (1..=n).map(|i| BreadcrumbItem::link(format!("Step {i}"), format!("/{i}"))).collect()
    }

    #[test]
    fn it_is_a_labelled_navigation_landmark_with_an_ordered_list() {
        fn app() -> Element {
            rsx! { Breadcrumb { items: trail(3) } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<nav class="breadcrumb" aria-label="Breadcrumb">"#), "{html}");
        assert!(html.contains(r#"<ol class="breadcrumb-list""#), "{html}");
        assert_eq!(html.matches("<li class=\"breadcrumb-item\"").count(), 3, "{html}");
        assert!(html.contains(r#"<a class="breadcrumb-link" href="/1">Step 1</a>"#), "{html}");
    }

    #[test]
    fn the_landmark_label_can_be_changed() {
        fn app() -> Element {
            rsx! { Breadcrumb { label: "You are here", items: trail(2) } }
        }
        assert!(render(app).contains(r#"aria-label="You are here""#));
    }

    #[test]
    fn only_the_last_item_is_the_current_page() {
        fn app() -> Element {
            rsx! { Breadcrumb { items: trail(3) } }
        }
        let html = render(app);
        assert_eq!(html.matches(r#"aria-current="page""#).count(), 1, "{html}");
        // The current page is not a link back to itself.
        assert!(html.contains(r#"<span class="breadcrumb-current" aria-current="page">Step 3</span>"#), "{html}");
        assert!(!html.contains(r#"href="/3""#), "{html}");
    }

    #[test]
    fn separators_sit_between_items_and_are_not_read_out() {
        fn app() -> Element {
            rsx! { Breadcrumb { items: trail(3) } }
        }
        let html = render(app);
        assert_eq!(html.matches(r#"<span class="breadcrumb-separator" aria-hidden="true">/</span>"#).count(), 2, "{html}");
        fn custom() -> Element {
            rsx! { Breadcrumb { separator: "›", items: trail(2) } }
        }
        assert!(render(custom).contains(r#"aria-hidden="true">›</span>"#));
    }

    #[test]
    fn an_item_without_a_link_is_plain_text() {
        fn app() -> Element {
            rsx! { Breadcrumb { items: vec![BreadcrumbItem::text("Archive"), BreadcrumbItem::text("2026")] } }
        }
        let html = render(app);
        assert!(html.contains(r#"<span class="breadcrumb-text">Archive</span>"#), "{html}");
        assert!(!html.contains("<a"), "{html}");
    }

    #[test]
    fn a_long_trail_collapses_its_middle_behind_a_button() {
        fn app() -> Element {
            rsx! { Breadcrumb { max_items: 3, items: trail(6) } }
        }
        let html = render(app);
        // The first item and the last two stay; the three between hide behind one button.
        for shown in ["Step 1", "Step 5", "Step 6"] {
            assert!(html.contains(shown), "{shown} missing: {html}");
        }
        for hidden in ["Step 2", "Step 3", "Step 4"] {
            assert!(!html.contains(hidden), "{hidden} shown: {html}");
        }
        assert!(html.contains(r#"<button class="breadcrumb-more" type="button" aria-label="Show 3 more">…</button>"#), "{html}");
        assert_eq!(html.matches(r#"aria-current="page""#).count(), 1, "{html}");
        assert_eq!(html.matches("breadcrumb-separator").count(), 3, "{html}");
    }

    #[test]
    fn a_trail_within_the_limit_does_not_collapse() {
        fn app() -> Element {
            rsx! { Breadcrumb { max_items: 3, items: trail(3) } }
        }
        let html = render(app);
        assert!(!html.contains("breadcrumb-more") && html.contains("Step 2"), "{html}");
    }

    #[test]
    fn the_targets_are_44px_and_drawn_from_tokens() {
        let rules = COMPONENTS_SRC.split("/* Breadcrumb:").nth(1).expect("breadcrumb rules");
        let rules = rules.split("\n/* ").next().unwrap();
        assert!(rules.contains(".breadcrumb-link") && rules.contains(".breadcrumb-more"), "{rules}");
        assert!(rules.contains("min-height: 44px") && rules.contains("min-width: 44px"), "{rules}");
        assert!(rules.contains("var(--color-text-muted)") && rules.contains("var(--color-accent-text)"), "{rules}");
        assert!(!rules.contains('#'), "no raw colours: {rules}");
        assert!(rules.contains("prefers-reduced-motion"), "{rules}");
        assert_eq!(COMPONENTS_SRC.matches('{').count(), COMPONENTS_SRC.matches('}').count(), "unbalanced braces");
    }
}
