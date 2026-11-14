use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"aria-label="Show 2 more""#;

pub const SNIPPET: &str = r#"Breadcrumb {
    max_items: 3,   // keeps the first and last two; a "…" button holds the rest
    items: vec![
        BreadcrumbItem::link("Home", "/"),
        BreadcrumbItem::link("Docs", "/docs"),
        BreadcrumbItem::link("Components", "/docs/components"),
        BreadcrumbItem::link("Elements", "/elements"),
        BreadcrumbItem::text("Breadcrumb"),   // the last item gets aria-current="page"
    ],
}"#;

pub fn demo() -> Element {
    rsx! { BreadcrumbDemo {} }
}

/// A breadcrumb that folds its middle.
#[component]
fn BreadcrumbDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "The last item is the current page; a long trail folds its middle behind a button." }
            Breadcrumb {
                max_items: 3,
                items: vec![
                    BreadcrumbItem::link("Home", "/"),
                    BreadcrumbItem::link("Docs", "/docs"),
                    BreadcrumbItem::link("Components", "/docs/components"),
                    BreadcrumbItem::link("Elements", "/elements"),
                    BreadcrumbItem::text("Breadcrumb"),
                ],
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_breadcrumb_that_matches_its_example() {
        let html = render_at("/elements/breadcrumb");
        assert!(html.contains(r#"<nav class="breadcrumb" aria-label="Breadcrumb">"#), "{html}");
        assert!(html.contains(r#"aria-current="page">Breadcrumb</span>"#), "{html}");
        assert!(html.contains(r#"aria-label="Show 2 more""#), "{html}");
        for text in ["BreadcrumbItem::link(\"Home\", \"/\")", "max_items: 3", "BreadcrumbItem::text(\"Breadcrumb\")"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
