use dioxus::prelude::*;

/// Which way a [`Separator`] runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SeparatorOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl SeparatorOrientation {
    fn name(self) -> &'static str {
        match self {
            SeparatorOrientation::Horizontal => "horizontal",
            SeparatorOrientation::Vertical => "vertical",
        }
    }
}

/// A hairline between groups of content, such as `Separator {}` or `Separator { label: "or" }` with the
/// label centred on the line. It is a `role="separator"` with its `aria-orientation`; a label also becomes
/// its accessible name, as a separator's children are not read. Set `decorative` for a purely visual line:
/// it gets `role="none"`, and any label is read as ordinary text.
#[component]
pub fn Separator(
    #[props(default)] orientation: SeparatorOrientation,
    #[props(default)] decorative: bool,
    #[props(into)] label: Option<String>,
) -> Element {
    let class = format!("separator separator--{}", orientation.name());
    let (role, aria_orientation, aria_label) = if decorative {
        ("none", None, None)
    } else {
        ("separator", Some(orientation.name()), label.clone())
    };
    rsx! {
        div { class, role, aria_orientation, aria_label,
            if let Some(label) = label {
                span { class: "separator-label", "{label}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn a_plain_separator_is_a_horizontal_separator() {
        fn app() -> Element {
            rsx! { Separator {} }
        }
        assert_eq!(
            render(app),
            r#"<div class="separator separator--horizontal" role="separator" aria-orientation="horizontal"></div>"#
        );
    }

    #[test]
    fn a_vertical_separator_says_so() {
        fn app() -> Element {
            rsx! { Separator { orientation: SeparatorOrientation::Vertical } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="separator separator--vertical""#), "{html}");
        assert!(html.contains(r#"aria-orientation="vertical""#), "{html}");
    }

    #[test]
    fn a_decorative_separator_is_hidden_from_assistive_tech() {
        fn app() -> Element {
            rsx! { Separator { decorative: true } }
        }
        let html = render(app);
        assert!(html.contains(r#"role="none""#), "{html}");
        assert!(!html.contains("separator\"") && !html.contains("aria-orientation"), "{html}");
    }

    #[test]
    fn a_label_is_centred_and_names_the_separator() {
        // A separator's children are presentational, so the label is also given as its accessible name.
        fn app() -> Element {
            rsx! { Separator { label: "or" } }
        }
        let html = render(app);
        assert!(html.contains(r#"aria-label="or""#), "{html}");
        assert!(html.contains(r#"<span class="separator-label">or</span>"#), "{html}");
    }

    #[test]
    fn a_decorative_label_is_read_as_plain_text() {
        fn app() -> Element {
            rsx! { Separator { decorative: true, label: "or" } }
        }
        let html = render(app);
        assert!(!html.contains("aria-label"), "{html}");
        assert!(html.contains(r#"<span class="separator-label">or</span>"#), "{html}");
    }

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn the_line_and_label_are_drawn_from_tokens() {
        let line = declarations(".separator::before, .separator::after");
        assert!(line.contains("var(--color-border)"), "{line}");
        let base = declarations(".separator");
        assert!(base.contains("var(--color-text-muted)") && base.contains("var(--space-"), "{base}");
        assert!(!base.contains('#') && !line.contains('#'), "no raw colours");
        // Static, so there is nothing for reduced motion to switch off.
        assert!(!base.contains("transition") && !base.contains("animation"), "{base}");
    }

    #[test]
    fn the_separator_rules_sit_at_the_top_level_of_the_stylesheet() {
        // An unclosed block would swallow every rule after it into a media query.
        let opens = COMPONENTS_SRC.matches('{').count();
        let closes = COMPONENTS_SRC.matches('}').count();
        assert_eq!(opens, closes, "unbalanced braces in atelier-ui.css");
    }
}
