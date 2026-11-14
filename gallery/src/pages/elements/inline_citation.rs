use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<span class="citation" id="cite-1""#;

pub const SNIPPET: &str = r##"p {
    "Dioxus renders on the web, the desktop and the server"
    InlineCitation { index: 1, title: "Dioxus guide", href: "https://dioxuslabs.com/learn", id: "cite-1" }   // a new tab
    ", and every colour comes from the tokens"
    InlineCitation { index: 2, title: "Atelier tokens", href: "/foundations/theme-provider" }   // stays in the tab
    "."
    InlineCitation { index: 3, title: "A printed style guide" }   // no href: a button; the card has the title only
}   // hover or focus opens the card (a sheet at the foot of a phone); Escape closes it; javascript: is never written"##;

pub fn demo() -> Element {
    rsx! { InlineCitationDemo {} }
}

/// Citations in running text: two links that open their card on hover or focus, and one with no link.
#[component]
fn InlineCitationDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Hover a number or move focus to it to open its card; Escape closes it. On a phone the card is a sheet at the foot of the screen." }
            // A line may break on either side of a citation (an inline block), which left a comma or the number
            // alone at the start of a line, so each number is held to its word and punctuation. The card inherits
            // the nowrap; these titles and links are short enough to fit it at any width.
            p { style: "max-width: 40rem;",
                "Dioxus renders the same components on the web, the desktop and the "
                span { style: "white-space: nowrap;",
                    "server"
                    InlineCitation { index: 1, title: "Dioxus guide", href: "https://dioxuslabs.com/learn", id: "cite-1" }
                    ","
                }
                " and every colour here comes from the theme "
                span { style: "white-space: nowrap;",
                    "tokens"
                    InlineCitation { index: 2, title: "Atelier tokens", href: "/foundations/theme-provider", id: "cite-2" }
                    "."
                }
            }
            p { style: "max-width: 40rem;",
                "A source with no link, such as a printed book, is a button, and its card shows only the "
                span { style: "white-space: nowrap;",
                    "title"
                    InlineCitation { index: 3, title: "A printed style guide", id: "cite-3" }
                    "."
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_citations_in_a_sentence_as_links_and_a_button() {
        let demo = demo_html("inline-citation");
        assert!(demo.contains(r#"<span class="citation" id="cite-1" data-state="closed">"#), "{demo}");
        assert!(demo.contains(r#"rel="noopener noreferrer" aria-label="Source 1: Dioxus guide" aria-describedby="cite-1-card">1</a>"#), "{demo}");
        assert!(demo.contains(r#"<a class="citation-trigger" href="/foundations/theme-provider" aria-label="Source 2: Atelier tokens""#), "{demo}");
        assert!(demo.contains(r#"<button class="citation-trigger" type="button" aria-label="Source 3: A printed style guide""#), "{demo}");
        assert!(!demo.contains("sources-list"), "{demo}");
        for text in ["InlineCitation {", "index", "href", "id: \"cite-1\""] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
