use dioxus::prelude::*;

use super::input::non_empty;
use crate::theme::{use_theme, Resolved};

/// The toggle's accessible name and its decorative glyph for the theme `shown`: the name says what a press does
/// ("Switch to dark theme" while light is shown), and the glyph is the theme it switches to (a moon, or a sun).
pub fn theme_toggle_label(shown: Resolved) -> (&'static str, &'static str) {
    match shown {
        Resolved::Light => ("Switch to dark theme", "☾"),
        Resolved::Dark => ("Switch to light theme", "☀"),
    }
}

/// A 44px round button that switches between the light and dark themes, such as `ThemeToggle {}`.
///
/// It reads and sets the theme through [`use_theme`], so it needs a [`ThemeProvider`](crate::theme::ThemeProvider)
/// above it, which applies the choice to `<html data-theme>` and remembers it in `localStorage`. A press switches
/// from what is shown (a system theme becomes the opposite explicit one). A native `<button>` (Enter and Space press
/// it), named by what it does ([`theme_toggle_label`]: "Switch to dark theme" or "Switch to light theme"), with a
/// decorative moon or sun that pops on hover. Colours come from tokens; it holds still for reduced motion.
#[component]
pub fn ThemeToggle(
    /// The button's `id`.
    #[props(default)]
    id: String,
    /// Extra classes for the button.
    #[props(default)]
    class: String,
) -> Element {
    let theme = use_theme();
    let (label, glyph) = theme_toggle_label(theme.resolved());
    let class = if class.is_empty() { "btn theme-toggle".to_string() } else { format!("btn theme-toggle {class}") };
    rsx! {
        button {
            id: non_empty(&id),
            class: "{class}",
            r#type: "button",
            aria_label: label,
            onclick: move |_| theme.toggle(),
            span { class: "icon-pop", aria_hidden: "true", "{glyph}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ThemeProvider;

    fn render(app: fn() -> Element) -> String {
        crate::elements::render(app)
    }

    #[test]
    fn the_name_says_what_a_press_does_and_the_glyph_is_where_it_goes() {
        assert_eq!(theme_toggle_label(Resolved::Light), ("Switch to dark theme", "☾"));
        assert_eq!(theme_toggle_label(Resolved::Dark), ("Switch to light theme", "☀"));
    }

    #[test]
    fn it_is_a_named_native_button_with_a_decorative_glyph() {
        fn app() -> Element {
            rsx! { ThemeProvider { ThemeToggle {} } }
        }
        assert_eq!(
            render(app),
            r#"<button class="btn theme-toggle" type="button" aria-label="Switch to dark theme"><span class="icon-pop" aria-hidden="true">☾</span></button>"#,
            "light is shown before the stored choice is read"
        );
        fn extra() -> Element {
            rsx! { ThemeProvider { ThemeToggle { id: "t", class: "toolbar-toggle" } } }
        }
        assert!(render(extra).starts_with(r#"<button id="t" class="btn theme-toggle toolbar-toggle" type="button""#), "{}", render(extra));
    }

    /// The lengths the toggle may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 1] = [
        "44px", // the round button, a touch target
    ];

    #[test]
    fn it_is_a_44px_circle_drawn_from_tokens() {
        crate::styles::css::assert_tokens_only("ThemeToggle", &OWN_LENGTHS);
        let css = crate::styles::css::section("ThemeToggle");
        let rule = crate::styles::css::rule(css, ".btn.theme-toggle");
        assert!(rule.contains("width: 44px") && rule.contains("height: 44px") && rule.contains("padding: 0"), "{rule}");
        // The glyph's hover pop is the shared .icon-pop, which the tokens' reduced-motion rule stills.
        assert!(crate::styles::COMPONENTS_SRC.contains(".icon-pop {"));
    }
}
