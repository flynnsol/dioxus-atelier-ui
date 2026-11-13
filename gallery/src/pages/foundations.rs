use super::Demo;
use crate::snippets;
use atelier_ui::prelude::*;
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

/// The live demo and code for a foundation's own page, by registry slug. ThemeProvider shows the theme it
/// provides and sets it; Styles shows the colour tokens it loads, which follow the theme; Fonts shows the type.
pub fn demo(slug: &str) -> Option<Demo> {
    let view = match slug {
        "theme-provider" => rsx! { ThemeChoice {} },
        "styles" => rsx! { Swatches {} },
        "fonts" => rsx! { TypeSpecimen {} },
        _ => return None,
    };
    Some(Demo { view, code: snippets::snippet(slug)? })
}

/// The theme context ThemeProvider gives the app: the reader's choice, what is shown, and the palette.
#[component]
fn ThemeChoice() -> Element {
    let theme = use_theme();
    rsx! {
        div {
            p { class: "muted", "Every page sits inside one ThemeProvider. These set the same choice as the header does." }
            div { class: "element-row", role: "group", aria_label: "Theme",
                for (choice, name) in [(Theme::Light, "Light"), (Theme::Dark, "Dark"), (Theme::System, "System")] {
                    Toggle { key: "{name}", pressed: theme.theme() == choice, onchange: move |_| theme.set(choice), "{name}" }
                }
            }
            p { role: "status", "Showing {theme.resolved().as_str()} in {theme.palette().label()}" }
        }
    }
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
            ("theme-provider", r#"role="group" aria-label="Theme""#, "ThemeProvider {"),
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
        }
    }

    #[test]
    fn an_unknown_foundation_has_no_demo() {
        assert!(super::demo("nope").is_none());
    }

    #[test]
    fn the_styles_page_shows_every_colour_token_and_only_its_own_setup() {
        let html = render_at("/foundations/styles");
        for token in super::COLOR_TOKENS {
            assert!(html.contains(token), "the swatches leave out {token}");
            assert!(atelier_ui::styles::TOKENS_SRC.contains(token), "{token} is not defined in atelier-tokens.css");
        }
        let code = html.split(r#"class="component-page-code""#).nth(1).unwrap_or_else(|| panic!("no code: {html}"));
        assert!(code.contains("Styles {") && !code.contains("ThemeProvider {") && !code.contains("Fonts {"), "{code}");
    }

    /// ThemeProvider's page shows the context it provides: a pressed toggle for the current choice and what is shown.
    #[test]
    fn the_theme_provider_page_sets_the_theme_and_shows_what_it_resolves_to() {
        let html = render_at("/foundations/theme-provider");
        let demo = html.split(r#"class="component-page-demo""#).nth(1).unwrap().split(r#"class="component-page-code""#).next().unwrap();
        assert_eq!(demo.matches(r#"aria-pressed="true""#).count(), 1, "one choice is pressed: {demo}");
        assert!(demo.contains(r#"aria-pressed="true">System</button>"#), "System is the default: {demo}");
        assert!(demo.contains("Showing light in Emerald Lab"), "{demo}");
        assert!(!demo.contains("swatch-chip"), "the swatches are the Styles page's: {demo}");
        for text in ["ThemeProvider {", "use_theme()", "Theme::Light", "Theme::System", "theme.set(", "theme.resolved()", "theme.palette()"] {
            assert!(crate::snippets::THEME_PROVIDER.contains(text), "the example leaves out {text:?}");
        }
        for (code, has, lacks) in [(crate::snippets::STYLES, "Styles {", "Fonts {"), (crate::snippets::FONTS, "Fonts {", "Styles {")] {
            assert!(code.contains(has) && !code.contains(lacks) && !code.contains("ThemeProvider {"), "{code}");
        }
    }
}
