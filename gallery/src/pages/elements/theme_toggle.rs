use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="theme-toggle-demo""#;

pub const SNIPPET: &str = r#"// Under the app's ThemeProvider, which applies the theme to <html data-theme> and remembers it.
ThemeProvider {
    header {
        ThemeToggle {}   // "Switch to dark theme" while light is shown, then "Switch to light theme"
    }
}

// Anywhere below it, read what is shown with use_theme():
let dark = use_theme().resolved() == Resolved::Dark;"#;

pub fn demo() -> Element {
    rsx! { ThemeToggleDemo {} }
}

/// A toolbar with the toggle and a line that says which theme is shown; it is the same theme as the header's.
#[component]
fn ThemeToggleDemo() -> Element {
    let shown = match use_theme().resolved() {
        Resolved::Light => "light",
        Resolved::Dark => "dark",
    };
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-4);",
            ThemeToggle { id: "theme-toggle-demo" }
            p { id: "theme-toggle-shown", style: "margin: 0;", "The {shown} theme is shown, here and in the header." }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_a_named_toggle_and_the_theme_shown_like_its_example() {
        let html = render_at("/elements/theme-toggle");
        assert!(html.contains(r#"<button id="theme-toggle-demo" class="btn theme-toggle" type="button" aria-label="Switch to dark theme">"#), "{html}");
        assert!(html.contains("The light theme is shown"), "{html}");
        for text in ["ThemeToggle {}", "ThemeProvider {", "use_theme()"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
