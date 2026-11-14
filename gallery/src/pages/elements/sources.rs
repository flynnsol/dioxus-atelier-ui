use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<ol class="sources-list" aria-labelledby="references-label">"#;

pub const SNIPPET: &str = r##"Sources {
    id: "references",      // each item gets references-N, so a citation can use href: "#references-N"
    label: "References",   // names the list; "Sources" by default
    items: vec![
        Source::new("Dioxus guide", "https://dioxuslabs.com/learn"),   // a new tab, rel="noopener noreferrer"
        Source::new("Atelier tokens", "/foundations/theme-provider"),  // a relative link stays in the tab
        Source::unlinked("A printed style guide"),                     // just the title
        Source::new("Not a link", "javascript:alert(1)"),              // an unsafe href is dropped
    ],
}   // an ordered list; each link is a 44px target"##;

pub fn demo() -> Element {
    rsx! { SourcesDemo {} }
}

/// A references list with every kind of entry, and a sources footer under a short answer.
#[component]
fn SourcesDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "An ordered list whose numbers match the citations. Only http, https and relative links are written, and a new tab is announced." }
            div { style: "max-width: 40rem;",
                Sources {
                    id: "references",
                    label: "References",
                    items: vec![
                        Source::new("Dioxus guide", "https://dioxuslabs.com/learn"),
                        Source::new("Atelier tokens", "/foundations/theme-provider"),
                        Source::unlinked("A printed style guide"),
                        Source::new("A link that is not written", "javascript:alert(1)"),
                    ],
                }
            }
            h2 { class: "element-subtitle", "Under an answer" }
            div { class: "card", style: "display: grid; gap: var(--space-3); max-width: 40rem;",
                p { style: "margin: 0;", "Signals hold state, and a component reads them to update when they change [1]. Effects run after the render [2]." }
                Sources {
                    id: "answer-sources",
                    items: vec![
                        Source::new("Reactivity in Dioxus", "https://dioxuslabs.com/learn/0.7/essentials/basics/reactivity"),
                        Source::new("Effects", "https://dioxuslabs.com/learn/0.7/essentials/basics/effects"),
                    ],
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_a_references_list_and_a_sources_footer() {
        let demo = demo_html("sources");
        assert!(demo.contains(r#"<p class="sources-label" id="references-label">References</p>"#), "{demo}");
        assert_eq!(demo.matches(r#"class="sources-item""#).count(), 6, "four references and two sources: {demo}");
        assert!(demo.contains(r#"<span class="sr-only"> (opens in a new tab)</span>"#), "{demo}");
        assert!(demo.contains(r#"<a class="sources-link" href="/foundations/theme-provider">"#), "{demo}");
        assert!(demo.contains(r#"<span class="sources-title">"#), "an unlinked source: {demo}");
        assert!(demo.contains(r#"<p class="sources-label" id="answer-sources-label">Sources</p>"#), "{demo}");
        assert!(!demo.contains(r#"class="citation""#), "{demo}");
        for text in ["Sources {", "Source::new", "Source::unlinked", "label: \"References\"", "id:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
