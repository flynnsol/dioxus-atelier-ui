//! The Foundations pages: one module per component, each with its demo, its code example and its marker.

use super::{page, Page};

pub mod fonts;
pub mod styles;
pub mod theme_provider;

/// Every Foundations page, in registry order. Its demo, snippet and marker come from the component's module.
pub const PAGES: &[Page] = &[
    page!("theme-provider", theme_provider),
    page!("styles", styles),
    page!("fonts", fonts),
];

#[cfg(test)]
mod tests {
    use crate::registry::Category;

    #[test]
    fn an_unknown_foundation_has_no_demo() {
        assert!(crate::pages::find(Category::Foundations, "nope").is_none());
    }

    #[test]
    fn each_foundation_example_shows_only_its_own_setup() {
        use super::{fonts, styles, theme_provider};
        for (code, has, lacks) in [(styles::SNIPPET, "Styles {", "Fonts {"), (fonts::SNIPPET, "Fonts {", "Styles {")] {
            assert!(code.contains(has) && !code.contains(lacks) && !code.contains("ThemeProvider {"), "{code}");
        }
        assert!(!theme_provider::SNIPPET.contains("Styles {") && !theme_provider::SNIPPET.contains("Fonts {"));
    }
}
