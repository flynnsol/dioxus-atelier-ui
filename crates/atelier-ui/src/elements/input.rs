use dioxus::prelude::*;

/// The kinds of text input. Pick the right one: phones show a fitting keyboard, and browsers offer
/// autofill and basic validation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputType {
    #[default]
    Text,
    Email,
    Password,
    Search,
    Number,
    Tel,
    Url,
}

impl InputType {
    pub fn as_str(self) -> &'static str {
        match self {
            InputType::Text => "text",
            InputType::Email => "email",
            InputType::Password => "password",
            InputType::Search => "search",
            InputType::Number => "number",
            InputType::Tel => "tel",
            InputType::Url => "url",
        }
    }
}

/// `Some(s)` unless `s` is empty: an attribute that is empty should not be written at all.
pub(crate) fn non_empty(s: &str) -> Option<String> {
    if s.is_empty() {
        None
    } else {
        Some(s.to_string())
    }
}

/// A text input, styled from the tokens. Controlled: pass `value` and update it from `oninput`.
///
/// Prefer [`Field`](super::Field), which adds the label, hint and error and wires them up. Use `Input`
/// on its own only when you lay out the label yourself, and then give it an `id` for the label's `for`.
///
/// State attributes (`disabled`, `required`, `aria-invalid`) are written only when they apply: the
/// browser treats the presence of a boolean attribute as true, whatever its value.
#[component]
pub fn Input(
    #[props(default)] id: String,
    #[props(default)] name: String,
    #[props(default)] input_type: InputType,
    #[props(default)] value: String,
    #[props(default)] placeholder: String,
    #[props(default)] autocomplete: String,
    #[props(default)] required: bool,
    #[props(default)] disabled: bool,
    #[props(default)] invalid: bool,
    /// Space-separated ids of the elements that describe this input (a hint, an error).
    #[props(default)] describedby: String,
    /// The native `maxlength`: the browser stops typing and pasting past it (in UTF-16 code units).
    #[props(default, into)]
    maxlength: Option<u32>,
    #[props(default)] oninput: EventHandler<String>,
) -> Element {
    rsx! {
        input {
            class: "input",
            id: non_empty(&id),
            name: non_empty(&name),
            r#type: input_type.as_str(),
            maxlength: maxlength.map(|n| n.to_string()),
            value: "{value}",
            placeholder: non_empty(&placeholder),
            autocomplete: non_empty(&autocomplete),
            required: if required { Some("true") } else { None },
            disabled: if disabled { Some("true") } else { None },
            aria_invalid: if invalid { Some("true") } else { None },
            aria_describedby: non_empty(&describedby),
            oninput: move |e: FormEvent| oninput.call(e.value()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn input_types_map_to_html_types() {
        assert_eq!(InputType::Text.as_str(), "text");
        assert_eq!(InputType::Email.as_str(), "email");
        assert_eq!(InputType::Password.as_str(), "password");
        assert_eq!(InputType::Search.as_str(), "search");
        assert_eq!(InputType::Number.as_str(), "number");
        assert_eq!(InputType::Tel.as_str(), "tel");
        assert_eq!(InputType::Url.as_str(), "url");
        assert_eq!(InputType::default(), InputType::Text);
    }

    #[test]
    fn a_plain_input_carries_no_state_attributes() {
        fn app() -> Element {
            rsx! { Input { id: "name", placeholder: "Your name" } }
        }
        let html = render(app);
        assert!(html.contains("<input") && html.contains(r#"class="input""#) && html.contains(r#"type="text""#), "{html}");
        assert!(html.contains(r#"id="name""#) && html.contains(r#"placeholder="Your name""#));
        // The browser treats the presence of these as true, whatever their value.
        for attr in ["disabled", "required", "aria-invalid", "aria-describedby", "name="] {
            assert!(!html.contains(attr), "{attr} must be absent: {html}");
        }
    }

    #[test]
    fn state_is_written_only_when_it_applies() {
        fn app() -> Element {
            rsx! { Input { id: "e", name: "email", input_type: InputType::Email, value: "a@b.c", required: true, disabled: true, invalid: true, describedby: "e-hint e-error" } }
        }
        let html = render(app);
        assert!(html.contains(r#"type="email""#) && html.contains(r#"name="email""#) && html.contains(r#"value="a@b.c""#), "{html}");
        assert!(html.contains("required") && html.contains("disabled"), "{html}");
        assert!(html.contains(r#"aria-invalid="true""#) && html.contains(r#"aria-describedby="e-hint e-error""#), "{html}");
        assert!(!html.contains("maxlength"), "{html}");
    }

    #[test]
    fn maxlength_is_the_native_attribute() {
        fn app() -> Element {
            rsx! { Input { id: "n", maxlength: 12u32 } }
        }
        assert!(render(app).contains(r#"maxlength="12""#));
    }
}
