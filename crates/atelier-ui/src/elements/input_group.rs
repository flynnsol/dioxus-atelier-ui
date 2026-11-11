//! An input with a prefix or a suffix (text, an icon or a button) inside one shared border.

use super::input::non_empty;
use dioxus::prelude::*;

/// An input with a prefix or a suffix inside one shared border, such as
/// `InputGroup { prefix: rsx! { "https://" }, Input { id: "site" } }`.
///
/// The group draws the border and the input inside drops its own, so the addons and the input read as
/// one control; the border takes the focus colour while anything inside has focus. An addon is text, an
/// icon or a [`Button`](super::Button). Text addons stay readable by screen readers; mark a purely
/// decorative icon `aria-hidden` yourself. A button stays a native button with its own tab stop, after
/// the input. A non-empty `label` makes the box a `role="group"` with that name. The input still needs
/// its own label (a `<label for>` or a [`Field`](super::Field)). The box and every button keep a 44px
/// touch target, and the colours come from tokens, so it follows the light and dark themes.
#[component]
pub fn InputGroup(
    #[props(default)] prefix: Option<Element>,
    #[props(default)] suffix: Option<Element>,
    /// Names the group for assistive technology; when empty, no role is written.
    #[props(default)] label: String,
    /// Extra classes for the wrapper.
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let class = if class.is_empty() { "input-group".to_string() } else { format!("input-group {class}") };
    let role = if label.is_empty() { None } else { Some("group") };
    rsx! {
        div { class: "{class}", role, aria_label: non_empty(&label),
            if let Some(prefix) = prefix {
                span { class: "input-group-addon input-group-addon--prefix", {prefix} }
            }
            {children}
            if let Some(suffix) = suffix {
                span { class: "input-group-addon input-group-addon--suffix", {suffix} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::{render, Button, Input};
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn it_wraps_the_input_and_its_addons_in_one_box() {
        fn app() -> Element {
            rsx! {
                InputGroup { prefix: rsx! { "https://" }, suffix: rsx! { ".com" }, Input { id: "site" } }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="input-group">"#), "{html}");
        let prefix = html.find(r#"<span class="input-group-addon input-group-addon--prefix">https://</span>"#).expect(&html);
        let input = html.find("<input").expect(&html);
        let suffix = html.find(r#"<span class="input-group-addon input-group-addon--suffix">.com</span>"#).expect(&html);
        assert!(prefix < input && input < suffix, "prefix, input, suffix in reading order: {html}");
        // Text addons are read with the input, not hidden, and add no tab stops of their own.
        assert!(!html.contains("aria-hidden") && !html.contains("tabindex"), "{html}");
        assert!(!html.contains("role="), "an unnamed group needs no role: {html}");
    }

    #[test]
    fn a_label_names_the_group_and_absent_addons_are_not_written() {
        fn app() -> Element {
            rsx! {
                InputGroup { label: "Search", class: "wide", suffix: rsx! { Button { "Go" } },
                    Input { id: "q" }
                }
            }
        }
        let html = render(app);
        let open = &html[..html.find('>').unwrap()];
        assert!(open.contains(r#"class="input-group wide""#), "{open}");
        assert!(open.contains(r#"role="group""#) && open.contains(r#"aria-label="Search""#), "{open}");
        assert!(!html.contains("input-group-addon--prefix"), "{html}");
        // A button suffix stays a native button: Tab reaches the input, then the button.
        assert!(html.contains(r#"<span class="input-group-addon input-group-addon--suffix"><button"#), "{html}");
        assert!(html.find("<input").unwrap() < html.find("<button").unwrap(), "{html}");
    }

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn the_group_draws_one_border_from_tokens_and_keeps_the_touch_target() {
        let group = declarations(".input-group");
        assert!(group.contains("border: 1px solid var(--color-border)") && group.contains("min-height: 44px"), "{group}");
        let inner = declarations(".input-group > .input");
        assert!(inner.contains("border: 0") && !inner.contains("min-height"), "the inner input keeps its 44px: {inner}");
        assert!(declarations(".input-group:focus-within").contains("border-color: var(--color-accent-text)"));
        for rule in [".input-group", ".input-group > .input", ".input-group-addon", ".input-group-addon > .btn", ".input-group:focus-within"] {
            assert!(!declarations(rule).contains('#'), "{rule} must use tokens only");
        }
    }

    #[test]
    fn the_border_stops_animating_for_reduced_motion() {
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|s| &s[..s.find('}').unwrap()])
            .find(|s| s.contains(".input-group"))
            .expect("a reduced-motion rule for the input group");
        assert!(reduced.contains("transition: none"), "{reduced}");
    }
}
