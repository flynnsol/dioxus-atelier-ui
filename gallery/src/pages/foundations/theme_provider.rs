use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"role="group" aria-label="Theme""#;

pub const SNIPPET: &str = r#"fn App() -> Element {
    rsx! {
        // Provides light/dark and the palette; reads and saves the reader's choice.
        ThemeProvider {
            Router::<Route> {}
        }
    }
}

// Anywhere below it:
let theme = use_theme();
for (choice, name) in [(Theme::Light, "Light"), (Theme::Dark, "Dark"), (Theme::System, "System")] {
    Toggle { pressed: theme.theme() == choice, onchange: move |_| theme.set(choice), "{name}" }
}
p { "Showing {theme.resolved().as_str()} in {theme.palette().label()}" }   // System follows the device
// theme.toggle() flips light and dark; theme.set_palette(Palette::OceanGlass) picks a palette."#;

pub fn demo() -> Element {
    rsx! { ThemeChoice {} }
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

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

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
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
