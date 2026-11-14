use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="reasoning reasoning--streaming open""#;

pub const SNIPPET: &str = r#"Reasoning { streaming: true, "Reading the thread..." }   // open, labelled Thinking
Reasoning { "Done thinking." }                               // closed, labelled Thought
Reasoning {
    streaming: is_streaming(),   // opens while true, closes when false, unless the user toggled it
    label: "Planning",           // replaces Thinking and Thought
    open: Some(true),            // overrides everything; listen with ontoggle
    ontoggle: move |open: bool| log(open),
    "The thinking goes here."
}"#;

pub fn demo() -> Element {
    rsx! { ReasoningDemo {} }
}

/// A streaming reasoning block with a button to finish it, and one already done.
#[component]
fn ReasoningDemo() -> Element {
    let mut thinking = use_signal(|| true);
    rsx! {
        div {
            p { class: "muted", "If you open or close it yourself, it stays that way. The toggle is a native button with a 44px target." }
            div { class: "element-row",
                Button { size: ButtonSize::Small, variant: ButtonVariant::Secondary, onclick: move |_| thinking.toggle(),
                    if thinking() { "Finish streaming" } else { "Stream again" }
                }
            }
            div { class: "demo-reasoning",
                Reasoning { streaming: thinking(), "Reading the thread, then counting who agreed to ship on Friday." }
                Reasoning { "This one finished earlier, so it starts closed." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_reasoning_that_matches_its_example() {
        let html = render_at("/elements/reasoning");
        assert!(html.contains(r#"class="reasoning reasoning--streaming open""#), "{html}");
        assert!(html.contains(r#"class="reasoning""#) && html.contains(">Thought<"), "{html}");
        for text in ["Reasoning {", "streaming", "label", "open: Some"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
