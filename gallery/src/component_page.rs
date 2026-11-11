//! The layout every component page shares, so a new component needs only its data.

use crate::code::Code;
use crate::registry::{self, Entry};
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

/// A link to a neighbouring component's page.
#[derive(Clone, PartialEq, Debug)]
pub struct PageLink {
    pub title: String,
    pub to: Route,
}

impl PageLink {
    fn of(entry: &Entry) -> Self {
        Self { title: entry.name.to_string(), to: entry.route() }
    }
}

/// The entries either side of `entry` in `registry::all()` order, which runs straight on across categories.
pub fn neighbours(entry: &Entry) -> (Option<PageLink>, Option<PageLink>) {
    let all = registry::all();
    let Some(i) = all.iter().position(|e| e == entry) else { return (None, None) };
    (i.checked_sub(1).map(|p| PageLink::of(&all[p])), all.get(i + 1).map(PageLink::of))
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
                    Code { snippet }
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
        assert!(html.contains(r#"<pre class="code" tabindex="0" aria-label="Code example">"#), "{html}");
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

    /// The previous and next nav of the page at `path`, if it has one.
    fn page_turn(path: &str) -> Option<String> {
        let html = crate::testing::render_at(path);
        let nav = html.split(r#"aria-label="Previous and next components""#).nth(1)?;
        Some(nav.split("</nav>").next().unwrap().to_string())
    }

    #[test]
    fn previous_and_next_follow_registry_order_across_categories_and_stop_at_the_ends() {
        let all = crate::registry::all();
        let (first, last) = (all[0], all[all.len() - 1]);
        let nav = page_turn(&first.route().to_string()).expect("the first page has a next link");
        assert!(!nav.contains(r#"rel="prev""#), "{nav}");
        assert!(nav.contains(&format!(r#"href="{}""#, all[1].route())) && nav.contains(r#"rel="next""#) && nav.contains(all[1].name), "{nav}");
        let nav = page_turn(&last.route().to_string()).expect("the last page has a previous link");
        assert!(!nav.contains(r#"rel="next""#), "{nav}");
        assert!(nav.contains(&format!(r#"href="{}""#, all[all.len() - 2].route())) && nav.contains(r#"rel="prev""#), "{nav}");
        // The last Foundations entry leads on to the first Motion entry.
        let at = all.iter().rposition(|e| e.category == crate::registry::Category::Foundations).unwrap();
        let nav = page_turn(&all[at].route().to_string()).unwrap();
        let (prev, next) = nav.split_once(r#"rel="next""#).expect("a next link");
        assert!(prev.contains(r#"rel="prev""#) && prev.contains(&format!(r#"href="{}""#, all[at - 1].route())), "{nav}");
        assert!(next.contains(all[at + 1].name) && all[at + 1].category == crate::registry::Category::Motion, "{nav}");
        for (i, entry) in all.iter().enumerate() {
            let nav = page_turn(&entry.route().to_string()).unwrap_or_else(|| panic!("{} has no previous and next nav", entry.name));
            assert_eq!(nav.contains(r#"rel="prev""#), i > 0, "{}", entry.name);
            assert_eq!(nav.contains(r#"rel="next""#), i + 1 < all.len(), "{}", entry.name);
        }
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
}
