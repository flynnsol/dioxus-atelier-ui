//! Stylesheets shipped with the crate.
//!
//! Plain CSS: `tokens.css` defines the design variables (override them in your own
//! stylesheet loaded after it) and `components.css` styles the components using only
//! those variables.

use dioxus::prelude::*;

/// Design tokens, as a bundled asset.
pub const TOKENS_CSS: Asset = asset!("/assets/tokens.css");
/// Component styles, as a bundled asset.
pub const COMPONENTS_CSS: Asset = asset!("/assets/components.css");

/// Raw CSS sources, for tests and for consumers who inline styles.
pub const TOKENS_SRC: &str = include_str!("../assets/tokens.css");
pub const COMPONENTS_SRC: &str = include_str!("../assets/components.css");

/// Loads the tokens, then the component styles. Render it once near the app root.
#[component]
pub fn Styles() -> Element {
    rsx! {
        document::Stylesheet { href: TOKENS_CSS }
        document::Stylesheet { href: COMPONENTS_CSS }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_define_core_variables_for_light_and_dark() {
        for var in ["--color-bg", "--color-text", "--color-accent", "--radius-card"] {
            assert!(TOKENS_SRC.contains(var), "missing {var}");
        }
        assert!(TOKENS_SRC.contains(r#":root[data-theme="dark"]"#));
    }

    #[test]
    fn default_look_is_emerald_lab_with_space_grotesk() {
        assert!(TOKENS_SRC.contains("--color-accent: #0fb58a;"), "light accent");
        assert!(TOKENS_SRC.contains("--color-accent: #2fe0b0;"), "dark accent");
        assert!(TOKENS_SRC.contains(r#"--font-display: "Space Grotesk""#));
        assert!(!TOKENS_SRC.contains("Playfair"));
    }

    #[test]
    fn components_use_variables_not_raw_colours() {
        let raw = COMPONENTS_SRC
            .lines()
            .filter(|l| !l.trim_start().starts_with("/*"))
            .any(|l| l.contains('#') && l.contains(':') && !l.contains("var("));
        assert!(!raw, "components.css contains a raw hex colour");
    }
}
