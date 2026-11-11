use dioxus::prelude::*;

/// Which way a [`ButtonGroup`] lays out its buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// The class list for a button group.
pub fn button_group_class(orientation: ButtonGroupOrientation, attached: bool) -> String {
    let mut c = String::from("button-group");
    c.push_str(match orientation {
        ButtonGroupOrientation::Horizontal => " button-group--horizontal",
        ButtonGroupOrientation::Vertical => " button-group--vertical",
    });
    if attached {
        c.push_str(" button-group--attached");
    }
    c
}

/// A set of related buttons, such as `ButtonGroup { label: "Text alignment", Button { "Left" } Button { "Right" } }`.
///
/// It is a `role="group"` named by `label`, so a screen reader announces the set before its buttons.
/// The buttons stay native buttons, each its own tab stop. Lay them out in a row (the default) or a
/// column with `orientation`; `attached` joins them into one bar with shared borders. Each button keeps
/// its 44px touch target, and the colours come from tokens, so it follows the light and dark themes.
#[component]
pub fn ButtonGroup(
    #[props(into)] label: String,
    #[props(default)] orientation: ButtonGroupOrientation,
    #[props(default)] attached: bool,
    children: Element,
) -> Element {
    rsx! {
        div { class: button_group_class(orientation, attached), role: "group", aria_label: "{label}", {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::{render, Button};
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn it_is_a_named_group_around_its_buttons() {
        fn app() -> Element {
            rsx! { ButtonGroup { label: "Text alignment", Button { "Left" } Button { "Right" } } }
        }
        let html = render(app);
        let open = &html[..html.find('>').expect("an opening tag")];
        assert!(open.starts_with("<div"), "{html}");
        assert!(open.contains(r#"class="button-group button-group--horizontal""#), "{open}");
        assert!(open.contains(r#"role="group""#) && open.contains(r#"aria-label="Text alignment""#), "{open}");
        // The buttons stay native buttons, each in the tab order.
        assert_eq!(html.matches("<button").count(), 2, "{html}");
        assert!(!html.contains("tabindex"), "{html}");
    }

    #[test]
    fn orientation_and_attached_change_only_the_class() {
        assert_eq!(button_group_class(ButtonGroupOrientation::Horizontal, false), "button-group button-group--horizontal");
        assert_eq!(button_group_class(ButtonGroupOrientation::Vertical, false), "button-group button-group--vertical");
        assert_eq!(
            button_group_class(ButtonGroupOrientation::Horizontal, true),
            "button-group button-group--horizontal button-group--attached"
        );
        fn app() -> Element {
            rsx! { ButtonGroup { label: "Zoom", orientation: ButtonGroupOrientation::Vertical, attached: true, Button { "In" } } }
        }
        assert!(render(app).contains(r#"class="button-group button-group--vertical button-group--attached""#));
    }

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn attached_buttons_share_borders_without_shrinking_the_touch_target() {
        assert!(declarations(".button-group--vertical").contains("flex-direction: column"));
        let attached = declarations(".button-group--attached > .btn");
        assert!(attached.contains("border-radius: 0"), "{attached}");
        for rule in [".button-group", ".button-group--attached > .btn", ".button-group--attached > .btn:focus-visible"] {
            let body = declarations(rule);
            assert!(!body.contains('#') && !body.contains("min-height") && !body.contains("height:"), "{rule}: {body}");
        }
        assert!(declarations(".button-group--attached > .btn:focus-visible").contains("z-index"), "focus ring on top");
    }
}
