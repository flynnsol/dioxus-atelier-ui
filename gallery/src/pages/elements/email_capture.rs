use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<input class="input" id="newsletter""#;

pub const SNIPPET: &str = r#"let mut joined = use_signal(|| 0);
EmailCapture {
    label: "Email address",
    button: "Join",
    success: "Thanks, you are on the list.",
    // Only a valid address arrives here, trimmed, once per submit. An empty or malformed one is
    // announced as an error instead.
    onsubmit: move |email: String| {
        subscribe(email);
        joined += 1;
    },
}"#;

pub fn demo() -> Element {
    rsx! { EmailCaptureDemo {} }
}

/// EmailCapture alone, with a line showing what `onsubmit` has received.
#[component]
fn EmailCaptureDemo() -> Element {
    let mut sent = use_signal(Vec::<String>::new);
    rsx! {
        div { class: "demo-form",
            p { class: "muted", "Submit it empty, then with a malformed address, then with a real one: each problem is announced, and only the valid address reaches onsubmit." }
            EmailCapture { id: "newsletter", button: "Join", onsubmit: move |email: String| sent.push(email) }
            p { class: "muted", id: "newsletter-sent",
                match sent.read().last() {
                    Some(last) => rsx! { "onsubmit received {last} ({sent.read().len()} in all)." },
                    None => rsx! { "onsubmit has not been called yet." },
                }
            }
        }
    }
}
