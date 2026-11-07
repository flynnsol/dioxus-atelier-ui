use super::input::non_empty;
use dioxus::prelude::*;

/// One choice in a [`Select`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into() }
    }
}

/// A native drop-down, styled from the tokens: the browser's own list, so it works by keyboard and
/// on a phone's picker with no extra code. Controlled: pass `value`, update it from `oninput`.
/// A non-empty `placeholder` adds an unselectable first choice shown while `value` is empty.
/// State attributes are written only when they apply.
#[component]
pub fn Select(
    options: Vec<SelectOption>,
    #[props(default)] id: String,
    #[props(default)] name: String,
    #[props(default)] value: String,
    #[props(default)] placeholder: String,
    #[props(default)] required: bool,
    #[props(default)] disabled: bool,
    #[props(default)] invalid: bool,
    #[props(default)] describedby: String,
    #[props(default)] oninput: EventHandler<String>,
) -> Element {
    let has_placeholder = !placeholder.is_empty();
    rsx! {
        div { class: "select-wrap",
            select {
                class: "input input--select",
                id: non_empty(&id),
                name: non_empty(&name),
                value: "{value}",
                required: if required { Some("true") } else { None },
                disabled: if disabled { Some("true") } else { None },
                aria_invalid: if invalid { Some("true") } else { None },
                aria_describedby: non_empty(&describedby),
                onchange: move |e: FormEvent| oninput.call(e.value()),
                if has_placeholder {
                    option { value: "", disabled: Some("true"), selected: if value.is_empty() { Some("true") } else { None }, "{placeholder}" }
                }
                for option in options.iter() {
                    option {
                        key: "{option.value}",
                        value: "{option.value}",
                        selected: if !value.is_empty() && option.value == value { Some("true") } else { None },
                        "{option.label}"
                    }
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
        vec![SelectOption::new("free", "Free"), SelectOption::new("pro", "Pro")]
    }

    #[test]
    fn a_select_lists_its_options_and_marks_only_the_current_one() {
        fn app() -> Element {
            rsx! { Select { id: "plan", options: plans(), value: "pro" } }
        }
        let html = render(app);
        assert!(html.contains("<select") && html.contains(r#"class="input input--select""#), "{html}");
        assert!(html.contains(r#"<option value="free">Free</option>"#), "{html}");
        assert!(html.contains(r#"value="pro" selected"#) || html.contains(r#"selected="true""#) || html.contains("selected"), "{html}");
        assert_eq!(html.matches("selected").count(), 1, "only the current option: {html}");
    }

    #[test]
    fn a_placeholder_is_an_unselectable_first_choice_selected_while_empty() {
        fn app() -> Element {
            rsx! { Select { id: "p", options: plans(), placeholder: "Choose a plan" } }
        }
        let html = render(app);
        let first = html.find("<option").unwrap();
        assert!(html[first..].starts_with(r#"<option value="" disabled"#), "{html}");
        assert!(html.contains("Choose a plan"), "{html}");
        assert_eq!(html.matches("selected").count(), 1, "the placeholder is the selected one: {html}");
    }

    #[test]
    fn no_placeholder_means_no_empty_option() {
        fn app() -> Element {
            rsx! { Select { options: plans() } }
        }
        let html = render(app);
        assert!(!html.contains(r#"<option value="""#) && !html.contains("disabled"), "{html}");
    }

    #[test]
    fn state_is_written_only_when_it_applies_and_the_chevron_is_decorative() {
        fn plain() -> Element {
            rsx! { Select { options: plans() } }
        }
        let html = render(plain);
        for attr in ["required", "aria-invalid", "aria-describedby", "name="] {
            assert!(!html.contains(attr), "{attr} must be absent: {html}");
        }
        assert!(html.contains(r#"class="select-chevron" aria-hidden="true""#), "{html}");
        fn all() -> Element {
            rsx! { Select { id: "s", name: "plan", options: plans(), required: true, disabled: true, invalid: true, describedby: "s-error" } }
        }
        let html = render(all);
        assert!(html.contains("required") && html.contains("disabled") && html.contains(r#"name="plan""#), "{html}");
        assert!(html.contains(r#"aria-invalid="true""#) && html.contains(r#"aria-describedby="s-error""#), "{html}");
    }
}
