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
            div { class: "grid-4",
                for token in COLOR_TOKENS {
                    div { class: "swatch", key: "{token}",
                        div { class: "swatch-chip", style: "background: var({token})" }
                        div { class: "swatch-meta", code { "{token}" } }
                    }
                }
            }
            Code { snippet: snippets::COLOUR }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Type" }
            div { class: "card type-specimen",
                p { class: "type-display", "Space Grotesk display" }
                p { class: "type-h2", "Heading two" }
                p { "Body text in Inter, set at the body size with a comfortable line height." }
                p { class: "muted", "Muted text for captions and supporting lines." }
            }
            Code { snippet: snippets::TYPE }
        }
    }
}
