use dioxus::prelude::*;

use super::input::non_empty;

/// A checkbox toggles on Space only. It is drawn as a `<button>`, which would also activate on Enter.
pub(crate) fn blocks_key(key: &str) -> bool {
    key == "Enter"
}

/// The value after a toggle: an unchecked or mixed box becomes checked, a checked one is cleared.
pub(crate) fn toggled(checked: bool, indeterminate: bool) -> bool {
    indeterminate || !checked
}

/// A checkbox with its label, styled from the tokens. Controlled: pass `checked` and update it from
/// `onchange`, which receives the new value.
///
/// `indeterminate` shows a dash and reports `aria-checked="mixed"` (for a parent whose children are only
/// partly ticked); it wins over `checked`, and a toggle from it ticks the box. The whole label is the
/// 44px touch target. It is a `<button role="checkbox">`, so it takes focus and Space toggles it.
#[component]
pub fn Checkbox(
    #[props(into)] label: String,
    #[props(default)] checked: bool,
    #[props(default)] indeterminate: bool,
    #[props(default)] disabled: bool,
    #[props(default)] id: String,
    #[props(default)] onchange: EventHandler<bool>,
) -> Element {
    let state = if indeterminate { "mixed" } else if checked { "true" } else { "false" };
    rsx! {
        label { class: "checkbox",
            button {
                r#type: "button",
                class: "checkbox-box",
                role: "checkbox",
                id: non_empty(&id),
                aria_checked: state,
                disabled: if disabled { Some("true") } else { None },
                onkeydown: move |e: KeyboardEvent| {
                    if blocks_key(&e.key().to_string()) {
                        e.prevent_default();
                    }
                },
                onclick: move |_| onchange.call(toggled(checked, indeterminate)),
                span { class: "checkbox-mark", aria_hidden: "true" }
            }
            span { class: "checkbox-label", "{label}" }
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
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn renders_a_labelled_checkbox_button_that_is_unchecked_by_default() {
        fn app() -> Element {
            rsx! { Checkbox { label: "Email me updates" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<label class="checkbox">"#), "{html}");
        assert!(html.contains(r#"<span class="checkbox-label">Email me updates</span>"#), "{html}");
        assert!(html.contains(r#"role="checkbox""#) && html.contains(r#"aria-checked="false""#), "{html}");
        assert!(!html.contains("disabled") && !html.contains("id="), "{html}");
        // The mark is decorative; the label, not aria-label, names the control.
        assert!(html.contains(r#"<span class="checkbox-mark" aria-hidden="true"></span>"#), "{html}");
        assert!(!html.contains("aria-label"), "{html}");
    }

    #[test]
    fn aria_checked_reports_checked_and_mixed() {
        fn checked() -> Element {
            rsx! { Checkbox { label: "A", checked: true } }
        }
        fn mixed() -> Element {
            // Indeterminate wins over checked: a parent with some children ticked.
            rsx! { Checkbox { label: "A", checked: true, indeterminate: true } }
        }
        assert!(render(checked).contains(r#"aria-checked="true""#));
        assert!(render(mixed).contains(r#"aria-checked="mixed""#));
    }

    #[test]
    fn it_is_a_native_button_so_it_takes_focus_and_space_toggles_it() {
        fn app() -> Element {
            rsx! { Checkbox { label: "A", id: "terms", disabled: true } }
        }
        let html = render(app);
        // type="button": it never submits a form. No tabindex: it stays in the tab order.
        assert!(html.contains(r#"<button type="button" class="checkbox-box""#), "{html}");
        assert!(!html.contains("tabindex") && html.contains(r#"id="terms""#) && html.contains("disabled"), "{html}");
    }

    #[test]
    fn enter_does_not_toggle_but_space_does() {
        // A checkbox toggles on Space only; a button would also activate on Enter, so Enter is blocked.
        assert!(blocks_key("Enter"));
        assert!(!blocks_key(" ") && !blocks_key("Tab"));
    }

    #[test]
    fn toggling_ticks_an_unchecked_or_mixed_box_and_clears_a_checked_one() {
        assert!(toggled(false, false));
        assert!(toggled(true, true) && toggled(false, true));
        assert!(!toggled(true, false));
    }

    #[test]
    fn the_box_is_drawn_from_tokens_with_a_44px_target() {
        // The whole label is the target, so the small box still gets 44px.
        assert!(declarations(".checkbox").contains("min-height: 44px"));
        let boxed = declarations(".checkbox-box");
        assert!(boxed.contains("var(--color-surface)") && boxed.contains("var(--color-text-muted)"), "{boxed}");
        let on = declarations(r#".checkbox-box[aria-checked="true"], .checkbox-box[aria-checked="mixed"]"#);
        assert!(on.contains("var(--color-accent)"), "{on}");
        assert!(COMPONENTS_SRC.contains(r#".checkbox-box[aria-checked="mixed"] .checkbox-mark {"#));
    }

    #[test]
    fn the_small_box_itself_takes_a_44px_square_inside_its_label() {
        // As Badge's remove button: the box stays small, a 44px ::after is the button's own hit area. Only in a
        // Checkbox: the DataTable draws the same box inside its own 44px button. The square starts at the box's
        // start edge (the label's) and reaches over the gap towards the text, never out past the label's start, and
        // the label is at least 44px wide, so it never reaches a neighbour outside the label either.
        assert!(declarations(".checkbox-box").contains("position: relative"));
        assert!(declarations(".checkbox").contains("min-width: 44px"));
        let hit = declarations(".checkbox > .checkbox-box::after");
        assert!(hit.contains(r#"content: """#) && hit.contains("position: absolute"), "{hit}");
        assert!(hit.contains("inset-block: calc((1.25rem - 44px) / 2 - 2px)"), "44px tall round the box: {hit}");
        assert!(hit.contains("inset-inline: -2px calc(1.25rem - 46px)"), "44px wide from the box's start edge: {hit}");
    }

    #[test]
    fn the_box_stops_animating_for_reduced_motion() {
        assert!(declarations(".checkbox-box").contains("transition:"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .find(|b| b.contains(".checkbox-box"))
            .expect("a reduced-motion rule for the checkbox");
        assert!(reduced.contains("transition: none"), "{reduced}");
    }
}
