//! The browser's own `<select>`, styled from the tokens.

use super::input::non_empty;
use super::select::SelectOption;
use dioxus::prelude::*;

/// The browser's own `<select>`, styled from the tokens. Use it where the platform picker matters (a
/// phone's wheel, a long list, a form without script); use [`Select`](super::Select) for a drop-down
/// that looks the same everywhere.
///
/// Controlled: pass `value` and update it from `oninput`. A non-empty `placeholder` adds a first,
/// disabled option with an empty value, chosen while `value` matches no option, so `required` stops an
/// empty submit. State attributes are written only when they apply.
#[component]
pub fn NativeSelect(
    options: Vec<SelectOption>,
    #[props(default)] id: String,
    #[props(default)] name: String,
    #[props(default)] value: String,
    #[props(default)] placeholder: String,
    #[props(default)] required: bool,
    #[props(default)] disabled: bool,
    #[props(default)] invalid: bool,
    #[props(default)] describedby: String,
    /// Extra classes for the wrapper.
    #[props(default)] class: String,
    /// The accessible name when there is no `<label for>`.
    #[props(default)] aria_label: String,
    #[props(default)] oninput: EventHandler<String>,
) -> Element {
    let matched = options.iter().any(|o| o.value == value);
    let wrapper_class = if class.is_empty() { "native-select".to_string() } else { format!("native-select {class}") };
    let on = |b: bool| if b { Some("true") } else { None };
    rsx! {
        div { class: "{wrapper_class}",
            select {
                class: "input native-select-control",
                id: non_empty(&id),
                name: non_empty(&name),
                required: on(required),
                disabled: on(disabled),
                aria_invalid: on(invalid),
                aria_describedby: non_empty(&describedby),
                aria_label: non_empty(&aria_label),
                oninput: move |evt: FormEvent| oninput.call(evt.value()),
                if !placeholder.is_empty() {
                    option { value: "", disabled: "true", selected: on(!matched), "{placeholder}" }
                }
                for option in options.iter() {
                    option { key: "{option.value}", value: "{option.value}", selected: on(option.value == value), "{option.label}" }
                }
            }
            span { class: "select-chevron", aria_hidden: "true" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    fn plans() -> Vec<SelectOption> {
        vec![SelectOption::new("free", "Free"), SelectOption::new("pro", "Pro"), SelectOption::new("team", "Team")]
    }

    #[test]
    fn it_is_a_native_select_with_one_option_per_choice_and_the_current_one_selected() {
        fn app() -> Element {
            rsx! { NativeSelect { id: "plan", name: "plan", options: plans(), value: "pro" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<div class="native-select">"#), "{html}");
        assert!(html.contains("<select") && html.contains(r#"class="input native-select-control""#), "{html}");
        assert!(html.contains(r#"id="plan""#) && html.contains(r#"name="plan""#), "{html}");
        assert_eq!(html.matches("<option").count(), 3, "{html}");
        assert_eq!(html.matches("selected").count(), 1, "{html}");
        assert!(html.contains(r#"<option value="pro" selected="true">Pro</option>"#), "{html}");
        assert!(html.contains(r#"class="select-chevron" aria-hidden="true""#), "{html}");
        assert!(!html.contains("role="), "a native select needs no ARIA role: {html}");
    }

    #[test]
    fn a_placeholder_is_a_disabled_empty_first_option_chosen_while_nothing_matches() {
        fn empty() -> Element {
            rsx! { NativeSelect { options: plans(), placeholder: "Choose a plan" } }
        }
        fn chosen() -> Element {
            rsx! { NativeSelect { options: plans(), value: "team", placeholder: "Choose a plan" } }
        }
        let html = render(empty);
        assert!(html.contains(r#"<option value="" disabled="true" selected="true">Choose a plan</option>"#), "{html}");
        assert_eq!(html.matches("selected").count(), 1, "{html}");
        let html = render(chosen);
        assert!(html.contains(r#"<option value="" disabled="true">Choose a plan</option>"#), "{html}");
        assert!(html.contains(r#"<option value="team" selected="true">Team</option>"#), "{html}");
    }

    #[test]
    fn state_is_written_only_when_it_applies() {
        fn plain() -> Element {
            rsx! { NativeSelect { options: plans() } }
        }
        let html = render(plain);
        for attr in [" id=", " name=", "disabled", "required", "aria-invalid", "aria-describedby", "aria-label", "selected"] {
            assert!(!html.contains(attr), "{attr} must be absent: {html}");
        }
        fn all() -> Element {
            rsx! {
                NativeSelect { id: "s", options: plans(), required: true, disabled: true, invalid: true, describedby: "s-error", class: "narrow", aria_label: "Plan" }
            }
        }
        let html = render(all);
        assert!(html.contains(r#"<div class="native-select narrow">"#), "{html}");
        assert!(html.contains("required") && html.contains("disabled"), "{html}");
        assert!(html.contains(r#"aria-invalid="true""#) && html.contains(r#"aria-describedby="s-error""#), "{html}");
        assert!(html.contains(r#"aria-label="Plan""#), "{html}");
    }
}
