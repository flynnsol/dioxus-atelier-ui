//! The layout every component page shares, so a new component needs only its data.

use crate::registry::Entry;
use crate::routes::Route;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// One row of a component's props table.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PropDoc {
    pub name: &'static str,
    pub ty: &'static str,
    /// Empty when the prop is required.
    pub default: &'static str,
    pub description: &'static str,
}

/// A link to a neighbouring component's page, for the previous and next pager.
#[derive(Clone, PartialEq, Debug)]
pub struct PageLink {
    pub title: &'static str,
    pub to: Route,
}

impl PageLink {
    pub fn of(entry: &'static Entry) -> Self {
        Self { title: entry.name, to: entry.route() }
    }
}

/// A component's page: title and summary, live demo, code example, props table, accessibility notes, then previous and next links.
#[component]
pub fn ComponentPage(
    #[props(into)] title: String,
    #[props(default, into)] summary: String,
    #[props(default)] demo: Option<Element>,
    #[props(default)] code: Option<&'static str>,
    #[props(default)] props: Vec<PropDoc>,
    #[props(default)] notes: Vec<&'static str>,
    #[props(default)] prev: Option<PageLink>,
    #[props(default)] next: Option<PageLink>,
) -> Element {
    let columns = ["Name", "Type", "Default", "Description"].map(TableColumn::new).to_vec();
    let rows: Vec<TableRow> = props.iter().map(|p| TableRow::new(p.name, [p.name, p.ty, p.default, p.description])).collect();
    rsx! {
        section { class: "section container component-page",
            h1 { class: "page-title", "{title}" }
            if !summary.trim().is_empty() {
                p { class: "hero-lede component-page-summary", "{summary}" }
            }
            if let Some(demo) = demo {
                div { class: "component-page-demo", {demo} }
            }
            if let Some(snippet) = code.filter(|s| !s.trim().is_empty()) {
                div { class: "component-page-code",
                    h2 { class: "section-title", "Code" }
                    // The library CodeBlock: a copy button over a scrollable region a keyboard user can focus (DAU-189).
                    CodeBlock { language: "Rust", label: "Code example", code: snippet }
                }
            }
            if !rows.is_empty() {
                div {
                    h2 { class: "section-title", "Props" }
                    Table { caption: "{title} props", columns, rows, sticky_header: false }
                }
            }
            if !notes.is_empty() {
                div { class: "component-page-notes",
                    h2 { class: "section-title", "Accessibility" }
                    ul {
                        for (i, note) in notes.iter().enumerate() {
                            li { key: "{i}", "{note}" }
                        }
                    }
                }
            }
            if prev.is_some() || next.is_some() {
                // The previous and next pager: links to the neighbouring entries in registry order.
                nav { class: "page-turn", aria_label: "Previous and next components",
                    if let Some(link) = prev {
                        Link { class: "page-turn-link page-turn-link--prev", rel: "prev", to: link.to,
                            span { class: "page-turn-dir", span { aria_hidden: "true", "← " } "Previous" }
                            span { class: "page-turn-title", "{link.title}" }
                        }
                    }
                    if let Some(link) = next {
                        Link { class: "page-turn-link page-turn-link--next", rel: "next", to: link.to,
                            span { class: "page-turn-dir", "Next" span { aria_hidden: "true", " →" } }
                            span { class: "page-turn-title", "{link.title}" }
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

    fn render(app: fn() -> Element) -> String {
        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
        dioxus_ssr::render(&vdom)
    }

    #[test]
    fn a_full_page_renders_every_section_in_order() {
        fn app() -> Element {
            rsx! {
                ComponentPage {
                    title: "Button",
                    summary: "A button in several variants.",
                    demo: rsx! { button { class: "btn", "Live demo" } },
                    code: Some("Button { \"Save\" }"),
                    props: vec![PropDoc { name: "variant", ty: "ButtonVariant", default: "Primary", description: "How it looks." }],
                    notes: vec!["Reachable with Tab.", "Activates on Enter or Space."],
                }
            }
        }
        let html = render(app);
        assert_eq!(html.matches("<h1").count(), 1, "{html}");
        assert!(html.contains(">Button</h1>") && html.contains("A button in several variants."), "{html}");
        assert!(html.contains("Live demo"), "{html}");
        assert_eq!(crate::testing::code_examples(&html).len(), 1, "{html}");
        assert!(html.contains("<table") && html.contains("<caption") && html.contains(">variant<") && html.contains("ButtonVariant"), "{html}");
        assert!(html.contains("<li>Reachable with Tab.</li>") && html.contains("<li>Activates on Enter or Space.</li>"), "{html}");
        let order = MARKERS;
        let at: Vec<usize> = order.iter().map(|c| html.find(c).unwrap_or_else(|| panic!("missing {c}: {html}"))).collect();
        assert!(at.windows(2).all(|w| w[0] < w[1]), "sections out of order: {html}");
    }

    #[test]
    fn a_minimal_page_has_only_its_title() {
        fn app() -> Element {
            rsx! { ComponentPage { title: "Kbd" } }
        }
        let html = render(app);
        assert!(html.contains(">Kbd</h1>"), "{html}");
        for absent in ["component-page-summary", "component-page-demo", "<pre", "<table", "<ul", "<h2"] {
            assert!(!html.contains(absent), "an empty section rendered ({absent}): {html}");
        }
    }

    /// One marker per optional section: summary, demo, code, props, notes.
    const MARKERS: [&str; 5] = ["component-page-summary", "component-page-demo", "component-page-code", r#"class="table-scroll""#, "component-page-notes"];

    fn only(html: &str, present: usize) {
        for (i, marker) in MARKERS.iter().enumerate() {
            assert_eq!(html.contains(marker), i == present, "section {i} ({marker}) wrong: {html}");
        }
    }

    #[test]
    fn each_section_renders_on_its_own() {
        fn summary() -> Element {
            rsx! { ComponentPage { title: "T", summary: "Just a summary." } }
        }
        fn demo() -> Element {
            rsx! { ComponentPage { title: "T", demo: rsx! { span { "demo" } } } }
        }
        fn code() -> Element {
            rsx! { ComponentPage { title: "T", code: Some("Kbd {}") } }
        }
        fn props() -> Element {
            rsx! { ComponentPage { title: "T", props: vec![PropDoc { name: "label", ty: "String", default: "", description: "Required." }] } }
        }
        fn notes() -> Element {
            rsx! { ComponentPage { title: "T", notes: vec!["A note."] } }
        }
        for (i, app) in [summary as fn() -> Element, demo, code, props, notes].into_iter().enumerate() {
            only(&render(app), i);
        }
        let html = render(props);
        assert!(html.contains(">label<") && html.contains("<td></td>"), "{html}");
    }

    #[test]
    fn blank_summary_and_code_render_nothing() {
        fn app() -> Element {
            rsx! { ComponentPage { title: "T", summary: "   ", code: Some("  \n") } }
        }
        let html = render(app);
        for absent in ["component-page-summary", "component-page-code", "<pre", "<h2"] {
            assert!(!html.contains(absent), "a blank section rendered ({absent}): {html}");
        }
    }

    #[test]
    fn duplicate_notes_survive_a_rerender() {
        static COUNT: GlobalSignal<usize> = Signal::global(|| 2);
        fn app() -> Element {
            rsx! { ComponentPage { title: "T", notes: vec!["Same."; COUNT()] } }
        }
        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
        vdom.in_runtime(|| *COUNT.write() = 3);
        vdom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
        let html = dioxus_ssr::render(&vdom);
        assert_eq!(html.matches("<li>Same.</li>").count(), 3, "{html}");
    }

    /// Each anchor in the previous and next nav of the page at `path`, one string per `<a …>…</a>`, in any attribute order.
    fn page_turn_links(path: &str) -> Vec<String> {
        let html = crate::testing::render_at(path);
        let nav = html.split("<nav ").find(|n| n.contains(r#"aria-label="Previous and next components""#)).unwrap_or_else(|| panic!("{path} has no previous and next nav: {html}"));
        let nav = nav.split("</nav>").next().unwrap();
        nav.split("<a ").skip(1).map(|a| a.split("</a>").next().unwrap().to_string()).collect()
    }

    /// The one anchor with `rel`, which must link to `to` and show `text` and the neighbour's name.
    fn assert_link(links: &[String], rel: &str, to: &crate::registry::Entry, text: &str) {
        let found: Vec<&String> = links.iter().filter(|a| a.contains(&format!(r#"rel="{rel}""#))).collect();
        assert_eq!(found.len(), 1, "one {rel} link: {links:?}");
        let a = found[0];
        assert!(a.contains(&format!(r#"href="{}""#, to.route())), "{rel} should go to {}: {a}", to.route());
        assert!(a.contains(text) && a.contains(&format!(">{}</span>", to.name)), "{rel} should read {text} {}: {a}", to.name);
    }

    #[test]
    fn every_page_links_its_true_neighbours_in_registry_order_and_none_past_the_ends() {
        let all = crate::registry::all();
        for (i, entry) in all.iter().enumerate() {
            let links = page_turn_links(&entry.route().to_string());
            assert_eq!(links.len(), 1 + usize::from(i > 0 && i + 1 < all.len()), "{}: {links:?}", entry.name);
            match i.checked_sub(1) {
                Some(p) => assert_link(&links, "prev", &all[p], "Previous"),
                None => assert!(!links.iter().any(|a| a.contains(r#"rel="prev""#)), "the first page has no previous: {links:?}"),
            }
            match all.get(i + 1) {
                Some(n) => assert_link(&links, "next", n, "Next"),
                None => assert!(!links.iter().any(|a| a.contains(r#"rel="next""#)), "the last page has no next: {links:?}"),
            }
        }
    }

    #[test]
    fn the_pager_links_show_a_keyboard_ring_and_hold_still_for_reduced_motion() {
        let css: String = include_str!("../assets/gallery.css").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(css.contains(".page-turn-link:focus-visible { outline:"), "no focus ring");
        let reduced = css.split("@media (prefers-reduced-motion: reduce) {").skip(1).any(|b| b.split(" } }").next().unwrap().contains(".page-turn-link { transition: none;"));
        assert!(reduced, "no reduced-motion rule for .page-turn-link");
    }

    #[test]
    fn a_page_without_neighbours_has_no_previous_and_next_nav() {
        fn app() -> Element {
            rsx! { ComponentPage { title: "T" } }
        }
        assert!(!render(app).contains("<nav"));
    }

    #[test]
    fn the_sections_are_styled_from_tokens() {
        let css = include_str!("../assets/gallery.css");
        let at = css.find(".component-page-demo {").expect("rule");
        let rule = &css[at..at + css[at..].find('}').unwrap()];
        assert!(rule.contains("var(--color-border)") && rule.contains("var(--radius-card)"), "{rule}");
    }

    #[test]
    fn the_page_top_and_demo_spacing_rules_use_tokens_only() {
        // The values are measured by tests/browser/test_page_spacing.py; this only guards against raw sizes.
        let css = include_str!("../assets/gallery.css");
        let rules: Vec<&str> = css.lines().filter(|l| l.starts_with(".section.component-page") || l.starts_with(".component-page-demo-fill >")).collect();
        assert!(rules.len() >= 2, "the page-top and demo spacing rules are missing");
        for rule in rules {
            let body = rule.split_once('{').map_or("", |(_, b)| b);
            assert!(!body.contains("px"), "a raw size, not a token: {rule}");
        }
    }
}
