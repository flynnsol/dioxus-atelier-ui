use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<article class="prose">"#;

pub const SNIPPET: &str = r#"h1 { class: "h1", "Display heading" }   // also .h2, .h3 and .h4, on any element
p { class: "lead", "An opening paragraph, larger and quieter." }
p { class: "muted", "A caption or supporting line." }
// .prose styles the plain tags inside it: h1-h4, p, ul, ol, blockquote, code, pre, a and hr
article { class: "prose",
    h2 { "Release notes" }
    p { "Run " code { "cargo add atelier-ui" } " and read the " a { href: "/docs", "guide" } "." }
    ul { li { "Typography classes" } li { "A prose wrapper" } }
    blockquote { p { "Type is the voice of the page." } }
    hr {}
}"#;

pub fn demo() -> Element {
    rsx! { TypographyDemo {} }
}

/// The typography classes and a prose block. Typography is CSS classes, not a component.
#[component]
fn TypographyDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "The classes go on any element; the prose wrapper styles plain headings, lists, quotes, inline code, links and rules." }
            div { class: "card", style: "display: grid; gap: var(--space-3); margin-bottom: var(--space-6);",
                p { class: "h3", "Heading three, as a class" }
                p { class: "lead", "A lead paragraph opens a page: larger, with a quieter colour." }
                p { class: "muted", "Muted text for captions and supporting lines." }
            }
            article { class: "prose",
                h2 { "Release notes" }
                p {
                    "Add the crate with " code { "cargo add atelier-ui" } ", then read the "
                    a { href: "https://dioxuslabs.com", "Dioxus guide" } " for the basics."
                }
                h3 { "What is new" }
                ul {
                    li { "Typography classes from the type tokens" }
                    li { "A prose wrapper for long-form text" }
                }
                ol {
                    li { "Wrap the text in an element with the prose class" }
                    li { "Write plain tags inside it" }
                }
                blockquote { p { "Type is the voice of the page." } }
                hr {}
                p { "Everything above follows the theme and the palette." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_typography_classes_that_match_its_example() {
        let html = render_at("/elements/typography");
        for class in [r#"class="prose""#, r#"class="h3""#, r#"class="lead""#] {
            assert!(html.contains(class), "the page leaves out {class}");
        }
        for tag in ["<blockquote>", "<ul>", "<ol>", "<code>", "<hr", "<a "] {
            assert!(html.contains(tag), "the prose demo leaves out {tag}");
        }
        for text in ["class: \"prose\"", "class: \"h1\"", "class: \"lead\"", "class: \"muted\"", "blockquote", "code"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
