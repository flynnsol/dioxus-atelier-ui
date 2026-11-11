use super::Demo;
use crate::code::Code;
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

/// The design tokens, shown live: they follow the theme toggle.
#[component]
pub fn Foundations() -> Element {
    rsx! {
        section { class: "section container",
            span { class: "pill", "Foundations" }
            h1 { class: "page-title", "Design tokens" }
            p { class: "hero-lede",
                "Every component uses these variables and nothing else. Override them in a stylesheet loaded after the tokens."
            }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Setup" }
            p { class: "muted",
                "Wrap the app in ThemeProvider. In a web build the stylesheets and fonts are linked in the page head at build time; a fullstack app adds them with Styles and Fonts."
            }
            Code { snippet: snippets::SETUP }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Colour" }
            Swatches {}
            Code { snippet: snippets::COLOUR }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Type" }
            TypeSpecimen {}
            Code { snippet: snippets::TYPE }
        }
    }
}

/// The live demo and code for a foundation's own page, by registry slug.
/// ThemeProvider and Styles show the colour tokens they supply, which follow the theme toggle; Fonts shows the type.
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
        for entry in all().iter().filter(|e| e.category == Category::Foundations) {
            let html = render_at(&entry.route().to_string());
            assert_eq!(html.matches("<h1").count(), 1, "{}", entry.name);
            let demo = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{} has no demo", entry.name));
            let (demo, code) = demo.split_once(r#"class="component-page-code""#).unwrap_or_else(|| panic!("{} has no code", entry.name));
            assert!(demo.contains(r#"class="component-page-demo-fill""#), "{}: the demo does not fill its slot: {demo}", entry.name);
            let marker = if entry.slug == "fonts" { "type-specimen" } else { "swatch-chip" };
            assert!(demo.contains(marker), "{}: the demo has no {marker}: {demo}", entry.name);
            assert!(code.contains(&format!("{} {{", entry.name)), "{}: the code does not use it: {code}", entry.name);
            assert!(!html.contains("See it on the"), "{}: a demo page still links to the long page", entry.name);
        }
    }

    #[test]
    fn an_entry_without_its_own_demo_yet_shows_its_code_and_the_link() {
        let html = render_at("/elements/button");
        assert!(html.contains(r#"href="/elements""#), "the link to the long page is gone: {html}");
        let code = html.split(r#"class="component-page-code""#).nth(1).unwrap_or_else(|| panic!("no code: {html}"));
        assert!(code.contains("Button {"), "{code}");
    }
}
