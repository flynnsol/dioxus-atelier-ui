//! The layout every component page shares, so a new component needs only its data.
#![cfg_attr(not(test), expect(dead_code, reason = "used by the component page tickets"))]

use crate::code::Code;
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

/// A component's page: title and summary, live demo, code example, props table and accessibility notes.
#[component]
pub fn ComponentPage(
    #[props(into)] title: String,
    #[props(default, into)] summary: String,
    #[props(default)] demo: Option<Element>,
    #[props(default)] code: Option<&'static str>,
    #[props(default)] props: Vec<PropDoc>,
    #[props(default)] notes: Vec<&'static str>,
) -> Element {
    let columns = ["Name", "Type", "Default", "Description"].map(TableColumn::new).to_vec();
    let rows: Vec<TableRow> = props.iter().map(|p| TableRow::new(p.name, [p.name, p.ty, p.default, p.description])).collect();
    rsx! {
        section { class: "section container component-page",
            h1 { class: "page-title", "{title}" }
            if !summary.is_empty() {
                p { class: "hero-lede component-page-summary", "{summary}" }
            }
            if let Some(demo) = demo {
                div { class: "component-page-demo", {demo} }
            }
            if let Some(snippet) = code {
                div { class: "component-page-code",
                    h2 { class: "section-title", "Code" }
                    Code { snippet }
                }
            }
            if !rows.is_empty() {
                div { class: "component-page-props",
                    h2 { class: "section-title", "Props" }
                    Table { caption: "{title} props", columns, rows, sticky_header: false }
                }
            }
            if !notes.is_empty() {
                div { class: "component-page-notes",
                    h2 { class: "section-title", "Accessibility" }
                    ul {
                        for note in notes {
                            li { key: "{note}", "{note}" }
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
        let order = ["component-page-summary", "component-page-demo", "component-page-code", "component-page-props", "component-page-notes"];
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

    #[test]
    fn the_sections_are_styled_from_tokens() {
        let css = include_str!("../assets/gallery.css");
        let at = css.find(".component-page-demo {").expect("rule");
        let rule = &css[at..at + css[at..].find('}').unwrap()];
        assert!(rule.contains("var(--color-border)") && rule.contains("var(--radius-card)"), "{rule}");
    }
}
