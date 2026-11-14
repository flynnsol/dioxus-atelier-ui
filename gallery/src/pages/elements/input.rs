use super::FORM_GRID;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"type="password""#;

pub const SNIPPET: &str = r#"let mut name = use_signal(String::new);
// Without Field: lay out the label yourself and give the input an id for its `for`.
label { r#for: "input-name", "Name" }
Input { id: "input-name", value: name(), placeholder: "Ada Lovelace", oninput: move |v: String| name.set(v) }
// The type picks the phone keyboard and the browser's autofill.
Input { id: "input-password", input_type: InputType::Password, autocomplete: "current-password" }
Input { id: "input-search", input_type: InputType::Search }
Input { id: "input-number", input_type: InputType::Number }
Input { id: "input-tel", input_type: InputType::Tel, autocomplete: "tel" }
Input { id: "input-url", input_type: InputType::Url }
Input { id: "input-email", input_type: InputType::Email, required: true }
Input { id: "input-locked", value: "Read only for now", disabled: true }   // skipped by Tab
Input { id: "input-code", value: "AB-12", invalid: true, describedby: "input-code-error" }   // aria-invalid
p { id: "input-code-error", "Codes are four digits." }
// For a prefix or suffix inside the border, wrap it in an InputGroup; Field adds the label, hint and error for you."#;

pub fn demo() -> Element {
    rsx! { InputDemo {} }
}

/// Input on its own: each type (the phone keyboard and autofill it brings), then the disabled and invalid states.
#[component]
fn InputDemo() -> Element {
    let mut name = use_signal(String::new);
    let types = [
        ("input-password", "Password", InputType::Password, "current-password"),
        ("input-search", "Search", InputType::Search, ""),
        ("input-number", "Quantity", InputType::Number, ""),
        ("input-tel", "Phone", InputType::Tel, "tel"),
        ("input-url", "Website", InputType::Url, "url"),
        ("input-email", "Email", InputType::Email, "email"),
    ];
    rsx! {
        div { style: "display: grid; gap: var(--space-6);",
            p { class: "muted", "The bare control, without Field: you lay out the label. Its type picks the phone keyboard and the browser's autofill." }
            div { style: FORM_GRID,
                div { class: "field",
                    label { class: "field-label", r#for: "input-name", "Name" }
                    Input { id: "input-name", value: name(), placeholder: "Ada Lovelace", oninput: move |v: String| name.set(v) }
                }
                for (id, label, kind, autocomplete) in types {
                    div { key: "{id}", class: "field",
                        label { class: "field-label", r#for: "{id}", "{label}" }
                        Input { id: id, input_type: kind, autocomplete: autocomplete, required: kind == InputType::Email }
                    }
                }
            }
            div { style: FORM_GRID,
                div { class: "field",
                    label { class: "field-label", r#for: "input-locked", "Disabled" }
                    Input { id: "input-locked", value: "Read only for now", disabled: true }
                }
                div { class: "field",
                    label { class: "field-label", r#for: "input-code", "Invalid" }
                    Input { id: "input-code", value: "AB-12", invalid: true, describedby: "input-code-error" }
                    p { class: "field-hint", id: "input-code-error", "Codes are four digits." }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn the_input_page_shows_its_types_and_states_and_matches_its_example() {
        let demo = demo_html("input");
        for t in ["text", "email", "password", "search", "number", "tel", "url"] {
            assert!(demo.contains(&format!(r#"type="{t}""#)), "{t}: {demo}");
        }
        assert!(demo.contains(r#"disabled="true""#) && demo.contains(r#"aria-invalid="true""#), "{demo}");
        assert!(demo.contains(r#"aria-describedby="input-code-error""#), "{demo}");
        assert!(!demo.contains("<form") && !demo.contains(r#"class="field-error""#), "no Field on the Input page: {demo}");
        for text in ["let mut name = use_signal", "Input {", "InputType::Password", "InputType::Url", "disabled: true", "invalid: true", "describedby:", "InputGroup"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
