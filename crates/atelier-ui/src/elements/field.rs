use super::combobox::Combobox;
use super::input::{non_empty, Input, InputType};
use super::select::{Select, SelectOption};
use super::textarea::Textarea;
use dioxus::core::current_scope_id;
use dioxus::prelude::*;

/// Which control a [`Field`] wraps. More may be added, so a `match` on it needs a wildcard arm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldControl {
    /// A one-line text input (the default).
    #[default]
    Input,
    /// A multi-line text box.
    Textarea,
    /// The custom drop-down, [`Select`]; pass `options`.
    Select,
    /// A text input with a filtered list, [`Combobox`]; pass `options`. In a Field it is strict (only an option is
    /// a value) and says "No matches"; for free text or another empty message, use a `Combobox` with a `label`.
    Combobox,
}

/// A labelled control (a text input, a textarea, a drop-down or a combobox) with an optional hint and error, wired for assistive technology: the label's
/// `for` points at the input, `aria-describedby` lists the hint and the error that are present, and
/// `aria-invalid` is set while there is an error.
///
/// The error message sits in a polite live region that is always in the page, empty until there is an
/// error, so screen readers announce it when it appears. Ids come from `id`, or from the component's
/// scope (the same on the server and in the browser) when none is given.
#[component]
pub fn Field(
    label: String,
    #[props(default)] id: String,
    #[props(default)] name: String,
    #[props(default)] control: FieldControl,
    #[props(default)] input_type: InputType,
    #[props(default = 4)] rows: u32,
    #[props(default)] options: Vec<SelectOption>,
    #[props(default)] value: String,
    #[props(default)] placeholder: String,
    #[props(default)] autocomplete: String,
    #[props(default)] hint: String,
    #[props(default)] error: String,
    #[props(default)] required: bool,
    #[props(default)] disabled: bool,
    /// Ids of more elements that describe the control, after the hint and error (such as an error shown elsewhere).
    #[props(default)]
    describedby: String,
    /// Marks the control `aria-invalid` without an error of its own (one shown elsewhere, named in `describedby`).
    #[props(default)]
    invalid: bool,
    #[props(default)] oninput: EventHandler<String>,
) -> Element {
    let base = if id.is_empty() { format!("field-{}", current_scope_id().0) } else { id };
    let hint_id = format!("{base}-hint");
    let error_id = format!("{base}-error");
    let mut described = Vec::new();
    if !hint.is_empty() {
        described.push(hint_id.clone());
    }
    if !error.is_empty() {
        described.push(error_id.clone());
    }
    described.extend(describedby.split_whitespace().map(String::from));
    let invalid = invalid || !error.is_empty();
    rsx! {
        div { class: "field",
            label { class: "field-label", r#for: "{base}", id: "{base}-label",
                "{label}"
                if required {
                    span { class: "field-required", aria_hidden: "true", "*" }
                }
            }
            match control {
                FieldControl::Input => rsx! {
                    Input {
                        id: base.clone(),
                        name,
                        input_type,
                        value,
                        placeholder,
                        autocomplete,
                        required,
                        disabled,
                        invalid,
                        describedby: described.join(" "),
                        oninput,
                    }
                },
                FieldControl::Textarea => rsx! {
                    Textarea {
                        id: base.clone(),
                        name,
                        value,
                        placeholder,
                        rows,
                        required,
                        disabled,
                        invalid,
                        describedby: described.join(" "),
                        oninput,
                    }
                },
                FieldControl::Select => rsx! {
                    Select {
                        id: base.clone(),
                        name,
                        options,
                        value,
                        placeholder,
                        required,
                        disabled,
                        invalid,
                        describedby: described.join(" "),
                        oninput,
                    }
                },
                FieldControl::Combobox => rsx! {
                    Combobox {
                        id: base.clone(),
                        label_id: format!("{base}-label"),
                        name,
                        options,
                        value,
                        placeholder,
                        required,
                        disabled,
                        invalid,
                        describedby: described.join(" "),
                        oninput,
                    }
                },
            }
            if let Some(hint) = non_empty(&hint) {
                p { class: "field-hint", id: "{hint_id}", "{hint}" }
            }
            p { class: "field-error", id: "{error_id}", aria_live: "polite",
                if invalid {
                    span { aria_hidden: "true", "!" }
                    span { "{error}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    fn attr<'a>(html: &'a str, name: &str) -> &'a str {
        let at = html.find(&format!(r#"{name}=""#)).unwrap_or_else(|| panic!("{name} missing: {html}"));
        let start = at + name.len() + 2;
        &html[start..start + html[start..].find('"').unwrap()]
    }

    #[test]
    fn the_label_points_at_the_input() {
        fn app() -> Element {
            rsx! { Field { label: "Email" } }
        }
        let html = render(app);
        let for_id = attr(&html, "for");
        assert!(html.contains(&format!(r#"<input id="{for_id}""#)) || html.contains(&format!(r#"id="{for_id}""#)), "{html}");
        assert!(html.contains("<label") && html.contains("Email"), "{html}");
    }

    #[test]
    fn an_explicit_id_is_used_for_the_input_and_its_hint_and_error() {
        fn app() -> Element {
            rsx! { Field { id: "email", label: "Email", hint: "We never share it.", error: "Enter a valid email." } }
        }
        let html = render(app);
        assert!(html.contains(r#"id="email""#) && html.contains(r#"for="email""#), "{html}");
        assert!(html.contains(r#"id="email-hint""#) && html.contains("We never share it."), "{html}");
        assert!(html.contains(r#"id="email-error""#) && html.contains("Enter a valid email."), "{html}");
        assert!(html.contains(r#"aria-describedby="email-hint email-error""#), "{html}");
        assert!(html.contains(r#"aria-invalid="true""#));
    }

    #[test]
    fn without_an_error_the_field_is_valid_and_the_live_region_is_present_but_empty() {
        fn app() -> Element {
            rsx! { Field { id: "n", label: "Name", hint: "As on your card." } }
        }
        let html = render(app);
        assert!(!html.contains("aria-invalid"), "{html}");
        assert!(html.contains(r#"aria-describedby="n-hint""#), "{html}");
        // The live region exists before an error appears, so screen readers announce it when it does.
        assert!(html.contains(r#"id="n-error""#) && html.contains(r#"aria-live="polite""#), "{html}");
        assert!(!html.contains("Enter"), "{html}");
    }

    #[test]
    fn no_hint_and_no_error_means_nothing_to_describe_it() {
        fn app() -> Element {
            rsx! { Field { id: "p", label: "Plain" } }
        }
        assert!(!render(app).contains("aria-describedby"));
    }

    #[test]
    fn required_is_marked_for_everyone() {
        fn app() -> Element {
            rsx! { Field { id: "r", label: "Email", required: true } }
        }
        let html = render(app);
        assert!(html.contains("required"), "{html}");
        assert!(html.contains(r#"class="field-required" aria-hidden="true""#), "the asterisk is decorative: {html}");
    }

    #[test]
    fn two_fields_never_share_ids() {
        fn app() -> Element {
            rsx! {
                Field { label: "One", hint: "a" }
                Field { label: "Two", hint: "b" }
            }
        }
        let html = render(app);
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len(), "duplicate ids: {ids:?}");
    }

    #[test]
    fn a_textarea_field_is_wired_like_an_input_field() {
        fn app() -> Element {
            rsx! { Field { id: "msg", label: "Message", control: FieldControl::Textarea, hint: "Be kind.", error: "Too short.", rows: 6 } }
        }
        let html = render(app);
        assert!(html.contains("<textarea") && !html.contains("<input"), "{html}");
        assert!(html.contains(r#"for="msg""#) && html.contains(r#"id="msg""#) && html.contains(r#"rows="6""#), "{html}");
        assert!(html.contains(r#"aria-describedby="msg-hint msg-error""#) && html.contains(r#"aria-invalid="true""#), "{html}");
    }

    #[test]
    fn a_select_field_is_wired_like_an_input_field() {
        fn app() -> Element {
            rsx! {
                Field {
                    id: "plan",
                    label: "Plan",
                    control: FieldControl::Select,
                    options: vec![SelectOption::new("free", "Free"), SelectOption::new("pro", "Pro")],
                    placeholder: "Choose a plan",
                    required: true,
                    error: "Pick one.",
                }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"role="combobox""#) && !html.contains("<textarea"), "{html}");
        assert!(html.contains(r#"for="plan""#) && html.contains(r#"id="plan""#) && html.contains("Choose a plan"), "{html}");
        assert!(html.contains(r#"aria-describedby="plan-error""#) && html.contains(r#"aria-invalid="true""#) && html.contains(r#"aria-required="true""#), "{html}");
        assert!(html.contains(r#"role="option""#) && html.contains("Pro"), "{html}");
    }

    #[test]
    fn a_combobox_field_labels_its_input_and_describes_it_with_the_hint_and_error() {
        fn app() -> Element {
            rsx! {
                Field {
                    label: "City",
                    id: "city",
                    control: FieldControl::Combobox,
                    options: vec![SelectOption::new("lisbon", "Lisbon"), SelectOption::new("porto", "Porto")],
                    hint: "Type to narrow the list.",
                    error: "Pick a city.",
                    required: true,
                }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<label class="field-label" for="city" id="city-label">"#), "{html}");
        assert!(html.contains(r#"role="listbox" aria-labelledby="city-label""#), "the label names the list too: {html}");
        let input = &html[html.find(r#"<input class="input combobox-input" id="city""#).expect("the combobox input takes the id")..];
        let input = &input[..input.find('>').unwrap()];
        assert!(input.contains(r#"role="combobox""#) && input.contains(r#"aria-describedby="city-hint city-error""#), "{input}");
        assert!(input.contains(r#"aria-invalid="true""#) && input.contains(r#"aria-required="true""#), "{input}");
        assert_eq!(html.matches(r#"role="option""#).count(), 2, "{html}");
    }

    #[test]
    fn the_default_control_is_still_an_input() {
        fn app() -> Element {
            rsx! { Field { label: "Name" } }
        }
        let html = render(app);
        assert!(html.contains("<input") && !html.contains("<textarea") && !html.contains("<select"), "{html}");
    }
}
