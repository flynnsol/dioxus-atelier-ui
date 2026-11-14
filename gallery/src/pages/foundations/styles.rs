use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = "swatch-chip";

pub const SNIPPET: &str = r#"// Fullstack apps (no static page head) link the stylesheets from the app:
fn Head() -> Element {
    rsx! {
        Styles {}   // atelier-tokens.css, then atelier-ui.css
    }
}

// Then build with the tokens, which follow light and dark:
div { style: "background: var(--color-surface); color: var(--color-text-muted)" }
// Override a token in your own stylesheet, loaded after them: :root { --color-accent: … }"#;

pub fn demo() -> Element {
    rsx! { Swatches {} }
}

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

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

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
}
