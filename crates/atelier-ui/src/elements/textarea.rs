use super::input::non_empty;
use dioxus::prelude::*;

/// A multi-line text box, styled from the tokens. Controlled like [`Input`](super::Input), with the same
/// rule for state attributes: `disabled`, `required` and `aria-invalid` are written only when they apply.
/// Prefer [`Field`](super::Field) with `control: FieldControl::Textarea`, which adds the label, hint and error.
#[component]
pub fn Textarea(
    #[props(default)] id: String,
    #[props(default)] name: String,
    #[props(default)] value: String,
    #[props(default)] placeholder: String,
    #[props(default = 4)] rows: u32,
    #[props(default)] required: bool,
    #[props(default)] disabled: bool,
    #[props(default)] invalid: bool,
    #[props(default)] describedby: String,
    /// The native `maxlength`: the browser stops typing and pasting past it (in UTF-16 code units).
    #[props(default, into)]
    maxlength: Option<u32>,
    #[props(default)] oninput: EventHandler<String>,
) -> Element {
    rsx! {
        textarea {
            class: "input input--textarea",
            id: non_empty(&id),
            name: non_empty(&name),
            rows: "{rows}",
            maxlength: maxlength.map(|n| n.to_string()),
            placeholder: non_empty(&placeholder),
            required: if required { Some("true") } else { None },
            disabled: if disabled { Some("true") } else { None },
            aria_invalid: if invalid { Some("true") } else { None },
            aria_describedby: non_empty(&describedby),
            // A property, so a parent that changes `value` updates the box even once the user has typed; the
            // text is for server rendering.
            value: "{value}",
            oninput: move |e: FormEvent| oninput.call(e.value()),
            "{value}"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn a_plain_textarea_has_the_input_look_and_no_state_attributes() {
        fn app() -> Element {
            rsx! { Textarea { id: "msg", value: "Hello", placeholder: "Say something" } }
        }
        let html = render(app);
        assert!(html.contains("<textarea") && html.contains(r#"class="input input--textarea""#), "{html}");
        assert!(html.contains(r#"id="msg""#) && html.contains(r#"rows="4""#) && html.contains(r#"placeholder="Say something""#), "{html}");
        assert!(html.contains(">Hello</textarea>"), "the value is the content: {html}");
        for attr in ["disabled", "required", "aria-invalid", "aria-describedby", "name="] {
            assert!(!html.contains(attr), "{attr} must be absent: {html}");
        }
    }

    #[test]
    fn the_value_is_bound_as_a_property_and_kept_as_text_for_server_rendering() {
        // The web renderer assigns `value` as the `.value` property, so a parent that changes `value` (a Clear
        // button, a limit) updates the box even after the user has typed; text content alone stops counting then.
        fn app() -> Element {
            rsx! { Textarea { id: "msg", value: "Hi there" } }
        }
        let html = render(app);
        assert!(html.contains(r#"value="Hi there""#), "the value property: {html}");
        assert!(html.contains(">Hi there</textarea>"), "the text for server rendering: {html}");
    }

    #[test]
    fn state_is_written_only_when_it_applies() {
        fn app() -> Element {
            rsx! { Textarea { id: "m", name: "message", rows: 6, required: true, disabled: true, invalid: true, describedby: "m-hint m-error" } }
        }
        let html = render(app);
        assert!(html.contains(r#"name="message""#) && html.contains(r#"rows="6""#), "{html}");
        assert!(html.contains("required") && html.contains("disabled"), "{html}");
        assert!(html.contains(r#"aria-invalid="true""#) && html.contains(r#"aria-describedby="m-hint m-error""#), "{html}");
        assert!(!html.contains("maxlength"), "{html}");
    }

    #[test]
    fn maxlength_is_the_native_attribute() {
        fn app() -> Element {
            rsx! { Textarea { id: "m", maxlength: 280u32 } }
        }
        assert!(render(app).contains(r#"maxlength="280""#));
    }
}
