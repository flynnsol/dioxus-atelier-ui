use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="spinner""#;

pub const SNIPPET: &str = r#"Spinner {}                                // announces "Loading"
Spinner { label: "Saving your changes" }  // the label is read out, not shown

// It sizes with its text, so set the font size around it.
span { style: "font-size: var(--text-h2)", Spinner {} }

// In a button: a button's content is not a live region, so the spinner's label becomes the
// button's accessible name ("Saving"); hide the visible words so the name is not doubled.
Button { variant: ButtonVariant::Primary, disabled: true,
    Spinner { label: "Saving" }
    span { aria_hidden: "true", "Saving…" }
}"#;

pub fn demo() -> Element {
    rsx! { SpinnerDemo {} }
}

/// The spinner at three text sizes, with its read-out label, and inside a button.
#[component]
fn SpinnerDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "It sizes with the text around it and holds still for reduced motion." }
            div { class: "element-row",
                for (size, name) in [("--text-small", "Small text"), ("--text-body", "Body text"), ("--text-h2", "Heading")] {
                    span { key: "{size}", style: "font-size: var({size})", Spinner { label: name } }
                }
            }
            h2 { class: "element-subtitle", "Labels" }
            p { class: "muted", "A status region reads its label out: Loading, unless you name the wait." }
            div { class: "element-row",
                Spinner {}
                Spinner { label: "Saving your changes" }
            }
            h2 { class: "element-subtitle", "In a button" }
            p { class: "muted", "A button's content is not a live region, so the spinner's label names the button; the visible words are hidden so it is not said twice." }
            div { class: "element-row",
                Button { variant: ButtonVariant::Primary, disabled: true,
                    Spinner { label: "Saving" }
                    span { aria_hidden: "true", "Saving…" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_spinner_sizes_labels_and_a_spinner_in_a_button() {
        let demo = demo_html("spinner");
        for (size, name) in [("--text-small", "Small text"), ("--text-body", "Body text"), ("--text-h2", "Heading")] {
            assert!(demo.contains(&format!("font-size: var({size})")), "no {size} spinner: {demo}");
            assert!(demo.contains(&format!(r#"<span class="sr-only">{name}</span>"#)), "the {size} spinner is not labelled {name}: {demo}");
        }
        assert!(!super::SNIPPET.contains("speaks"), "a button's content is not a live region");
        assert!(demo.contains(r#"<span class="sr-only">Saving your changes</span>"#), "{demo}");
        let button = demo.split("<button").nth(1).unwrap_or_else(|| panic!("no button: {demo}"));
        assert!(button.split("</button>").next().unwrap().contains(r#"class="spinner""#), "the button holds no spinner: {demo}");
        for text in ["Spinner {}", "label: \"Saving your changes\"", "Button {"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
