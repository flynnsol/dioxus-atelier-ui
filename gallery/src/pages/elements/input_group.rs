use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="input-group""#;

pub const SNIPPET: &str = r#"let mut site = use_signal(String::new);
label { r#for: "site", "Website" }
InputGroup { prefix: rsx! { "https://" }, suffix: rsx! { ".com" },   // text addons are read with the input
    Input { id: "site", value: site(), oninput: move |v: String| site.set(v) }
}
label { r#for: "q", "Search" }
InputGroup { label: "Search", suffix: rsx! { Button { "Go" } },   // a button keeps its own tab stop
    Input { id: "q", input_type: InputType::Search }
}"#;

pub fn demo() -> Element {
    rsx! { InputGroupDemo {} }
}

#[component]
fn InputGroupDemo() -> Element {
    let mut site = use_signal(String::new);
    rsx! {
        div {
            p { class: "muted", "The border lights up while anything inside has focus; a button keeps its own tab stop and its 44px target." }
            div { style: "display: grid; gap: var(--space-4); max-width: 24rem;",
                div { class: "field",
                    label { class: "field-label", r#for: "site", "Website" }
                    InputGroup { prefix: rsx! { "https://" }, suffix: rsx! { ".com" },
                        Input { id: "site", value: site(), oninput: move |v: String| site.set(v) }
                    }
                }
                div { class: "field",
                    label { class: "field-label", r#for: "q", "Search" }
                    InputGroup { label: "Search", suffix: rsx! { Button { "Go" } },
                        Input { id: "q", input_type: InputType::Search }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_input_groups_that_match_their_example() {
        let html = render_at("/elements/input-group");
        assert!(html.contains(r#"<span class="input-group-addon input-group-addon--prefix">https://</span>"#), "{html}");
        assert!(html.contains(r#"class="input-group" role="group" aria-label="Search""#), "{html}");
        for text in ["InputGroup {", "prefix: rsx!", "suffix: rsx! { Button"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
