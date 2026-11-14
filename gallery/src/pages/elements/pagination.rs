use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<li class="pagination-compact">Page 4 of 12</li>"#;

pub const SNIPPET: &str = r#"let mut page = use_signal(|| 4);
Pagination {   // a nav landmark; pages are 1-based
    page: page(),
    total: 12,
    label: "Results pages",
    onchange: move |p| page.set(p),   // buttons that call back
}
Pagination { page: 2, total: 12, href: "/posts?page=" }   // links to /posts?page=1, /posts?page=3 and so on"#;

pub fn demo() -> Element {
    rsx! { PaginationDemo {} }
}

/// Pagination on page 4 of 12.
#[component]
fn PaginationDemo() -> Element {
    let mut results_page = use_signal(|| 4);
    rsx! {
        div {
            Pagination { page: results_page(), total: 12, label: "Results pages", onchange: move |p| results_page.set(p) }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_pagination_that_matches_its_example() {
        let html = render_at("/elements/pagination");
        assert!(html.contains(r#"<nav class="pagination" aria-label="Results pages">"#), "{html}");
        assert!(html.contains(r#"aria-label="Page 4" aria-current="page">4</button>"#), "{html}");
        assert!(html.contains(r#"<li class="pagination-compact">Page 4 of 12</li>"#), "{html}");
        for text in ["Pagination {", "total: 12", "onchange", "href: \"/posts?page=\""] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
