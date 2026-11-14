use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="testimonials""#;

pub const SNIPPET: &str = r#"Testimonial {
    quote: "We moved our whole design system over in a week.\n\nThe components just fit.",   // a blank line: a new paragraph
    name: "Ada Lovelace",
    role: "Head of Design, Engines Ltd",
    avatar: "/people/ada.jpg",                  // optional: without a picture the avatar shows initials
}
Testimonial {
    quote: "Our dashboards finally look like one product.",
    name: "Grace Hopper",
    role: "Staff Engineer, Compilers Inc",
    variant: TestimonialVariant::Compact,       // body-size text and a small avatar, for a grid
}"#;

pub fn demo() -> Element {
    rsx! { TestimonialDemo {} }
}

/// One large quote over a row of compact ones, one of them long enough to wrap over several lines.
#[component]
fn TestimonialDemo() -> Element {
    rsx! {
        div { id: "testimonials", style: "display: grid; gap: var(--space-6);",
            p { class: "muted", "A figure with the quote in a blockquote and the person in its caption. The quote mark and the avatar are decorative; the caption names who said it." }
            Testimonial {
                quote: "We moved our whole design system over in a week.\n\nThe components just fit: the tokens, the motion and the dark mode all came along without a single override.",
                name: "Ada Lovelace",
                role: "Head of Design, Engines Ltd",
            }
            div { style: "display: grid; gap: var(--space-4); grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-32) * 2.25)), 1fr));",
                Testimonial {
                    quote: "Our dashboards finally look like one product.",
                    name: "Grace Hopper",
                    role: "Staff Engineer, Compilers Inc",
                    variant: TestimonialVariant::Compact,
                }
                Testimonial {
                    quote: "Accessibility reviews used to take a day per screen. Now the components arrive labelled, keyboard-ready and tested in every palette, so the reviews are about our content instead.",
                    name: "Katherine Johnson",
                    role: "Accessibility Lead, Orbital",
                    variant: TestimonialVariant::Compact,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_a_large_and_two_compact_quotes_that_match_their_example() {
        let html = render_at("/elements/testimonial");
        assert_eq!(html.matches(r#"<figure class="testimonial testimonial--large">"#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"<figure class="testimonial testimonial--compact">"#).count(), 2, "{html}");
        assert!(html.contains(r#"<blockquote class="testimonial-quote"><p>We moved our whole design system over in a week.</p><p>"#), "{html}");
        for text in ["Testimonial {", "quote:", "\\n\\n", "name:", "role:", "avatar:", "variant: TestimonialVariant::Compact", "Ada Lovelace", "Grace Hopper"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
