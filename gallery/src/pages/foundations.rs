use super::Demo;
use crate::snippets;
use dioxus::prelude::*;

/// Colour roles, in the order shown. Each must exist in `atelier-tokens.css` (tested).
pub const COLOR_TOKENS: [&str; 14] = [
    "--color-bg",
    "--color-surface",
    "--color-surface-alt",
    "--color-text",
    "--color-text-muted",
    "--color-border",
    "--color-accent",
    "--color-accent-hover",
    "--color-accent-text",
    "--color-accent-contrast",
    "--color-danger",
    "--color-success",
    "--color-warning",
    "--color-info",
];

/// The live demo and code for a foundation's own page, by registry slug.
/// ThemeProvider and Styles show the colour tokens they supply, which follow the theme toggle; Fonts shows the type.
/// The code is SETUP on all three: the page is about adding the component to an app, and the demo shows what it brings.
pub fn demo(slug: &str) -> Option<Demo> {
    let view = match slug {
        "theme-provider" | "styles" => rsx! { Swatches {} },
        "fonts" => rsx! { TypeSpecimen {} },
        _ => return None,
    };
    Some(Demo { view, code: snippets::snippet(slug)? })
}

#[component]
fn Swatches() -> Element {
    rsx! {
        div { class: "grid-4",
            for token in COLOR_TOKENS {
                div { class: "swatch", key: "{token}",
                    div { class: "swatch-chip", style: "background: var({token})" }
                    div { class: "swatch-meta", code { "{token}" } }
                }
            }
        }
    }
}

#[component]
fn TypeSpecimen() -> Element {
    rsx! {
        div { class: "card type-specimen",
            p { class: "type-display", "Space Grotesk display" }
            p { class: "type-h2", "Heading two" }
            p { "Body text in Inter, set at the body size with a comfortable line height." }
            p { class: "muted", "Muted text for captions and supporting lines." }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::{all, Category};
    use crate::testing::render_at;

    #[test]
    fn every_foundation_has_its_own_page_with_a_demo_and_its_code() {
        // (slug, a mark of its demo, a mark of its code)
        let expected = [
            ("theme-provider", "swatch-chip", "ThemeProvider {"),
            ("styles", "swatch-chip", "Styles {"),
            ("fonts", "type-specimen", "Fonts {"),
        ];
        let slugs: Vec<&str> = all().iter().filter(|e| e.category == Category::Foundations).map(|e| e.slug).collect();
        assert_eq!(slugs, expected.map(|(slug, ..)| slug), "every foundation is in the table");
        for (slug, demo_mark, code_mark) in expected {
            let html = render_at(&format!("/foundations/{slug}"));
            assert_eq!(html.matches("<h1").count(), 1, "{slug}");
            let demo = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{slug} has no demo"));
            let (demo, code) = demo.split_once(r#"class="component-page-code""#).unwrap_or_else(|| panic!("{slug} has no code"));
            assert!(demo.contains(r#"class="component-page-demo-fill""#), "{slug}: the demo does not fill its slot: {demo}");
            assert!(demo.contains(demo_mark), "{slug}: the demo has no {demo_mark}: {demo}");
            assert!(code.contains(code_mark), "{slug}: the code has no {code_mark}: {code}");
            assert!(!html.contains("See it on the"), "{slug}: a demo page still links to the long page");
        }
    }

    #[test]
    fn an_unknown_foundation_has_no_demo() {
        assert!(super::demo("nope").is_none());
    }

    #[test]
    fn the_theme_provider_page_shows_every_colour_token_and_the_setup() {
        let html = render_at("/foundations/theme-provider");
        for token in super::COLOR_TOKENS {
            assert!(html.contains(token), "the swatches leave out {token}");
            assert!(atelier_ui::styles::TOKENS_SRC.contains(token), "{token} is not defined in atelier-tokens.css");
        }
        let code = html.split(r#"class="component-page-code""#).nth(1).unwrap_or_else(|| panic!("no code: {html}"));
        assert!(code.contains("ThemeProvider {") && code.contains("Styles {") && code.contains("Fonts {"), "{code}");
    }
}
