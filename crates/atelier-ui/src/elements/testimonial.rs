//! A quote from a customer with their avatar, name and role.

use dioxus::prelude::*;

use super::avatar::{Avatar, AvatarSize};

/// How big a [`Testimonial`] is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TestimonialVariant {
    /// A large quote with roomy padding, for one testimonial on its own.
    #[default]
    Large,
    /// Body-size text and a small avatar, for a grid of several.
    Compact,
}

impl TestimonialVariant {
    fn class(self) -> &'static str {
        match self {
            TestimonialVariant::Large => "testimonial testimonial--large",
            TestimonialVariant::Compact => "testimonial testimonial--compact",
        }
    }

    fn avatar(self) -> AvatarSize {
        match self {
            TestimonialVariant::Large => AvatarSize::Large,
            TestimonialVariant::Compact => AvatarSize::Small,
        }
    }
}

/// The paragraphs of a quote: split at blank lines, each trimmed, empty ones dropped. A quote of only spaces has
/// none.
pub fn quote_paragraphs(quote: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in quote.lines().chain(std::iter::once("")) {
        if line.trim().is_empty() {
            if !current.is_empty() {
                out.push(current.join(" "));
                current.clear();
            }
        } else {
            current.push(line.trim());
        }
    }
    out
}

/// A quote with the person who said it, such as `Testimonial { quote: "It just works.", name: "Ada Lovelace", role: "CTO, Engines Ltd" }`.
///
/// A `figure`: the `quote` in a `blockquote` (one paragraph per blank-line-separated block, wrapping however long its
/// words), then a `figcaption` with the person's [`Avatar`] (their picture from `avatar`, or their initials), `name`
/// and `role`. The avatar and the large quote mark are decorative and hidden from assistive technology, since the
/// caption names the person. `variant` picks the large or the compact size. Tokens only; nothing moves.
#[component]
pub fn Testimonial(
    /// What they said; a blank line starts a new paragraph.
    #[props(into)]
    quote: String,
    /// Who said it.
    #[props(into)]
    name: String,
    /// Their role or company, shown under the name.
    #[props(default, into)]
    role: String,
    /// The URL of their picture; without one the avatar shows their initials.
    #[props(default, into)]
    avatar: Option<String>,
    /// Large or compact.
    #[props(default)]
    variant: TestimonialVariant,
) -> Element {
    rsx! {
        figure { class: variant.class(),
            svg { class: "testimonial-mark", view_box: "0 0 32 24", fill: "currentColor", "aria-hidden": "true", "focusable": "false",
                path { d: "M0 24V14C0 6 4 1 12 0l1 4c-4 1-6 4-6 8h6v12zm19 0V14c0-8 4-13 12-14l1 4c-4 1-6 4-6 8h6v12z" }
            }
            blockquote { class: "testimonial-quote",
                for (i, paragraph) in quote_paragraphs(&quote).into_iter().enumerate() {
                    p { key: "{i}", "{paragraph}" }
                }
            }
            figcaption { class: "testimonial-caption",
                span { class: "testimonial-avatar", "aria-hidden": "true",
                    Avatar { name: name.clone(), src: avatar, size: variant.avatar() }
                }
                span { class: "testimonial-person",
                    span { class: "testimonial-name", "{name}" }
                    if !role.is_empty() {
                        span { class: "testimonial-role", "{role}" }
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
    use crate::styles::css;

    #[test]
    fn a_quote_splits_into_paragraphs_at_blank_lines() {
        assert_eq!(quote_paragraphs("One line."), ["One line."]);
        assert_eq!(quote_paragraphs("First\nstill first.\n\n  Second.  \n\n\n"), ["First still first.", "Second."]);
        assert_eq!(quote_paragraphs("\n  \nA\n \t\nB"), ["A", "B"], "lines of only spaces are blank");
        assert!(quote_paragraphs("").is_empty());
        assert!(quote_paragraphs("  \n\n ").is_empty());
    }

    #[test]
    fn a_testimonial_is_a_figure_with_a_blockquote_and_a_caption_naming_the_person() {
        fn app() -> Element {
            rsx! { Testimonial { quote: "It just works.\n\nEvery time.", name: "Ada Lovelace", role: "CTO, Engines Ltd" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<figure class="testimonial testimonial--large"><svg class="testimonial-mark""#), "{html}");
        assert!(html.contains(r#"aria-hidden="true" focusable="false"><path"#), "the quote mark is decorative: {html}");
        assert!(html.contains(r#"<blockquote class="testimonial-quote"><p>It just works.</p><p>Every time.</p></blockquote>"#), "{html}");
        assert!(html.contains(r#"<figcaption class="testimonial-caption"><span class="testimonial-avatar" aria-hidden="true"><span class="avatar avatar--lg""#), "{html}");
        assert!(html.contains(">AL</span>"), "initials without a picture: {html}");
        assert!(html.ends_with(r#"<span class="testimonial-person"><span class="testimonial-name">Ada Lovelace</span><span class="testimonial-role">CTO, Engines Ltd</span></span></figcaption></figure>"#), "{html}");
    }

    #[test]
    fn the_compact_variant_has_a_small_avatar_with_a_picture_and_no_empty_role() {
        fn app() -> Element {
            rsx! { Testimonial { quote: "Short.", name: "Grace Hopper", avatar: "/grace.png", variant: TestimonialVariant::Compact } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<figure class="testimonial testimonial--compact">"#), "{html}");
        assert!(html.contains(r#"class="avatar avatar--sm""#) && html.contains(r#"src="/grace.png""#), "{html}");
        assert!(!html.contains("testimonial-role"), "{html}");
    }

    fn rule(selector: &str) -> &'static str {
        css::rule(css::section("Testimonial"), selector)
    }

    #[test]
    fn it_is_drawn_from_tokens_and_long_quotes_wrap() {
        // 1px: the border; 48rem: the wide-screen breakpoint the gallery and the other components use.
        css::assert_tokens_only("Testimonial", &["1px", "48rem"]);
        assert!(rule(".testimonial").contains("min-width: 0") && rule(".testimonial").contains("margin: 0"));
        assert!(rule(".testimonial-quote").contains("overflow-wrap: anywhere"), "a long word wraps");
        assert!(rule(".testimonial--large .testimonial-quote").contains("font-size: var(--text-quote)"));
        assert!(rule(".testimonial-role").contains("color: var(--color-text-muted)"));
        assert!(rule(".testimonial-caption").contains("margin-top: auto"), "side by side, the captions line up at the foot");
        assert!(!css::section("Testimonial").contains("transition"), "nothing moves");
    }
}
