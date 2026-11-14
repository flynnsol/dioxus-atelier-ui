use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="otp""#;

pub const SNIPPET: &str = r#"let mut code = use_signal(String::new);
label { r#for: "otp-0", "Verification code" }   // the first box is {id}-0
OtpInput {
    id: "otp",
    label: "Verification code",   // names the group; each box is "Digit N of 6"
    value: code(),
    onchange: move |c| code.set(c),   // typing, Backspace and paste all report the whole code
    oncomplete: move |c| verify(c),   // once every box is full
}
OtpInput { id: "recovery", length: 8, numeric: false, name: "recovery" }   // letters too, submitted with a form"#;

pub fn demo() -> Element {
    rsx! { OtpInputDemo {} }
}

#[component]
fn OtpInputDemo() -> Element {
    let mut otp = use_signal(String::new);
    let mut otp_done = use_signal(|| None::<String>);
    rsx! {
        div {
            p { class: "muted", "One 44px box per digit. Typing moves on, Backspace steps back, the arrow keys move between boxes, and a pasted or autofilled code fills them all." }
            div { class: "field",
                label { class: "field-label", r#for: "otp-0", "Verification code" }
                OtpInput { id: "otp", label: "Verification code", value: otp(), onchange: move |c| otp.set(c), oncomplete: move |c| otp_done.set(Some(c)) }
                if let Some(code) = otp_done() {
                    p { class: "field-hint", role: "status", "Checking {code}…" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_an_otp_input_that_matches_its_example() {
        let html = render_at("/elements/otp-input");
        assert!(html.contains(r#"<div class="otp" role="group" aria-label="Verification code" id="otp">"#), "{html}");
        assert!(html.contains(r#"for="otp-0""#) && html.contains(r#"aria-label="Digit 6 of 6""#), "{html}");
        for text in ["OtpInput {", "onchange", "oncomplete", "numeric: false"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
