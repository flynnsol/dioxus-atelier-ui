use dioxus::prelude::*;

/// What a screen shows when it has nothing to show: an optional icon, a headline, a line of text (the
/// children) and an optional action, centred.
///
/// The icon is decorative and hidden from assistive tech; the headline carries the meaning. It is an `h2`
/// by default; set `level` (2 to 6) to fit the page's outline.
#[component]
pub fn EmptyState(
    #[props(into)] title: String,
    #[props(default = 2)] level: u8,
    icon: Option<Element>,
    action: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "empty-state",
            if let Some(icon) = icon {
                div { class: "empty-state-icon", aria_hidden: "true", {icon} }
            }
            match level {
                3 => rsx! { h3 { class: "empty-state-title", "{title}" } },
                4 => rsx! { h4 { class: "empty-state-title", "{title}" } },
                5 => rsx! { h5 { class: "empty-state-title", "{title}" } },
                6 => rsx! { h6 { class: "empty-state-title", "{title}" } },
                _ => rsx! { h2 { class: "empty-state-title", "{title}" } },
            }
            div { class: "empty-state-text", {children} }
            if let Some(action) = action {
                div { class: "empty-state-action", {action} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn a_headline_alone_is_an_h2_with_no_icon_or_action() {
        fn app() -> Element {
            rsx! { EmptyState { title: "No projects yet" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="empty-state">"#), "{html}");
        assert!(html.contains(r#"<h2 class="empty-state-title">No projects yet</h2>"#), "{html}");
        assert!(!html.contains("empty-state-icon") && !html.contains("empty-state-action"), "{html}");
    }

    #[test]
    fn icon_text_and_action_fill_their_slots() {
        fn app() -> Element {
            rsx! {
                EmptyState {
                    icon: rsx! { svg { class: "glyph" } },
                    title: "Nothing found",
                    action: rsx! { button { "Clear filters" } },
                    "Try a different search."
                }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<div class="empty-state-icon" aria-hidden="true"><svg class="glyph"></svg></div>"#), "{html}");
        assert!(html.contains(r#"<div class="empty-state-text">Try a different search.</div>"#), "{html}");
        assert!(html.contains(r#"<div class="empty-state-action"><button>Clear filters</button></div>"#), "{html}");
        let (icon, title, text, action) =
            (html.find("-icon").unwrap(), html.find("-title").unwrap(), html.find("-text").unwrap(), html.find("-action").unwrap());
        assert!(icon < title && title < text && text < action, "slots are in reading order: {html}");
    }

    #[test]
    fn level_sets_the_heading() {
        fn app() -> Element {
            rsx! { EmptyState { title: "Inbox zero", level: 3 } }
        }
        assert!(render(app).contains(r#"<h3 class="empty-state-title">Inbox zero</h3>"#));
    }

    #[test]
    fn it_is_centred_and_drawn_from_tokens() {
        let rule = declarations(".empty-state");
        assert!(rule.contains("text-align: center") && rule.contains("var(--space-"), "{rule}");
        assert!(declarations(".empty-state-icon").contains("var(--color-text-muted)"));
        assert!(declarations(".empty-state-text").contains("var(--color-text-muted)"));
        assert!(declarations(".empty-state-text:empty").contains("display: none"));
    }
}
