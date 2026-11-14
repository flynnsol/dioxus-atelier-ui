use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = "<dialog";

pub const SNIPPET: &str = r#"let mut open = use_signal(|| false);
button { onclick: move |_| open.set(true), "Open" }
Modal { open, title: "Unlock higher limits",
    p { "One clear action per modal." }
    Button { onclick: move |_| open.set(false), "Done" }
}"#;

pub fn demo() -> Element {
    rsx! { ModalDemo {} }
}

#[component]
fn ModalDemo() -> Element {
    let mut modal_open = use_signal(|| false);
    rsx! {
        p { class: "muted", "Escape, the close button or a click outside closes it. Focus stays inside and returns here." }
        button { class: "btn btn--primary btn--arrow", r#type: "button", onclick: move |_| modal_open.set(true),
            "Open modal"
            Arrow {}
        }
        Modal { open: modal_open, title: "Unlock higher limits",
            p { class: "muted", "One clear action per modal keeps the choice simple." }
            div { class: "modal-actions",
                button { class: "btn btn--primary", r#type: "button", onclick: move |_| modal_open.set(false), "Confirm" }
                button { class: "btn", r#type: "button", onclick: move |_| modal_open.set(false), "Not now" }
            }
        }
    }
}
