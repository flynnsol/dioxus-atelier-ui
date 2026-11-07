use dioxus::prelude::*;

/// A code example under a demo. Focusable so a keyboard user can scroll a long line.
#[component]
pub fn Code(snippet: &'static str) -> Element {
    rsx! {
        pre { class: "code", tabindex: "0", aria_label: "Code example",
            code { "{snippet}" }
        }
    }
}
