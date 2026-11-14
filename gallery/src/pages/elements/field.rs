use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<form id="signup""#;

pub const SNIPPET: &str = r#"let mut email = use_signal(String::new);
let mut nickname = use_signal(String::new);
let mut about = use_signal(String::new);
form { onsubmit: move |e| { e.prevent_default(); /* check the fields, set `error`, or finish */ }, novalidate: "true",
    Field {
        id: "email",
        label: "Email",
        input_type: InputType::Email,
        autocomplete: "email",
        required: true,
        hint: "We never share it.",
        value: email(),
        error: error(),            // empty means no error; set it to announce one
        oninput: move |v: String| email.set(v),
    }
    Field {
        id: "nickname",
        label: "Nickname",
        hint: "Optional.",
        maxlength: 24,                 // the native limit
        show_count: true,              // "21 characters left", read on focus; spoken only at 20 left and none left
        value: nickname(),
        oninput: move |v: String| nickname.set(v),
    }
    Field {                                  // the same label, hint and error around the custom Select
        id: "role",
        label: "Role",
        control: FieldControl::Select,
        options: vec![SelectOption::new("design", "Designer"), SelectOption::new("dev", "Developer"), SelectOption::new("lead", "Manager")],
        placeholder: "Choose a role",
        value: role(),
        oninput: move |v: String| role.set(v),
    }
    Field { id: "about", label: "About you", control: FieldControl::Textarea, hint: "Optional.", value: about(), oninput: move |v: String| about.set(v) }
    Field { id: "plan", label: "Plan", value: "Free", disabled: true }      // a disabled field is skipped by the keyboard
    Button { submit: true, variant: ButtonVariant::Primary, "Sign up" }
    if let Some(address) = done() { p { role: "status", "Thanks, {address}." } }
}"#;

pub fn demo() -> Element {
    rsx! { FieldDemo {} }
}

/// Good enough for a demo: something before an @, and a dot after it.
fn looks_like_an_email(s: &str) -> bool {
    match s.split_once('@') {
        Some((name, host)) => !name.is_empty() && host.contains('.') && !host.starts_with('.') && !host.ends_with('.'),
        None => false,
    }
}

/// A sign-up form: Field's label, hint, required marker and error around each kind of control, and the
/// message flow of a failed submit (the error is announced and focus moves to the field).
#[component]
fn FieldDemo() -> Element {
    let mut email = use_signal(String::new);
    let mut nickname = use_signal(String::new);
    let mut about = use_signal(String::new);
    let mut role = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut done = use_signal(|| None::<String>);
    rsx! {
        div {
            p { class: "muted", "Sign up with an empty or malformed email: the error is announced, the field is marked invalid and focus returns to it." }
            form {
                id: "signup",
                class: "demo-form",
                // Our own message replaces the browser's validation bubble.
                novalidate: "true",
                onsubmit: move |e| {
                    e.prevent_default();
                    if looks_like_an_email(&email()) {
                        error.set(String::new());
                        done.set(Some(email()));
                    } else {
                        done.set(None);
                        error.set("Enter an email address like name@example.com.".to_string());
                        // Move focus to the field that needs fixing.
                        document::eval("document.getElementById('email').focus()");
                    }
                },
                Field {
                    id: "email",
                    label: "Email",
                    input_type: InputType::Email,
                    autocomplete: "email",
                    required: true,
                    hint: "We never share it.",
                    value: email(),
                    error: error(),
                    oninput: move |v: String| {
                        email.set(v);
                        error.set(String::new());
                    },
                }
                Field {
                    id: "nickname",
                    label: "Nickname",
                    hint: "Optional.",
                    maxlength: 24,
                    show_count: true,
                    value: nickname(),
                    oninput: move |v: String| nickname.set(v),
                }
                Field {
                    id: "role",
                    label: "Role",
                    control: FieldControl::Select,
                    options: vec![SelectOption::new("design", "Designer"), SelectOption::new("dev", "Developer"), SelectOption::new("lead", "Manager")],
                    placeholder: "Choose a role",
                    value: role(),
                    oninput: move |v: String| role.set(v),
                }
                Field {
                    id: "about",
                    label: "About you",
                    control: FieldControl::Textarea,
                    hint: "Optional.",
                    value: about(),
                    oninput: move |v: String| about.set(v),
                }
                Field { id: "plan", label: "Plan", value: "Free", disabled: true }
                div { class: "element-row",
                    Button { submit: true, variant: ButtonVariant::Primary, "Sign up" }
                    if let Some(address) = done() {
                        p { id: "form-done", class: "muted", role: "status", "Thanks, {address}." }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn the_nickname_has_a_native_limit_and_a_count_read_on_focus_as_in_its_example() {
        let demo = demo_html("field");
        assert!(demo.contains(r#"maxlength="24""#) && demo.contains(r#"aria-describedby="nickname-hint nickname-count""#), "{demo}");
        assert!(demo.contains(r#"<p class="field-hint field-count" id="nickname-count">24 characters left</p>"#), "{demo}");
        for text in ["maxlength: 24", "show_count: true"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
