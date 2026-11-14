use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="reasoning chain-of-thought chain-of-thought--streaming open""#;

pub const SNIPPET: &str = r#"ChainOfThought {
    streaming: is_streaming(),   // open with "Thinking..." and a spinner while true
    duration_ms: 12_000.0,       // once done: "Thought for 12s", and it closes unless the user toggled it
    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Search, "Searched the issues for flaky tests" }
    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Read, "Read the CI log" }
    ChainOfThoughtStep { "Narrowed it to the clock in the retry test" }
}
ChainOfThought { label: "Compared two fixes", open: Some(true), ontoggle: move |open: bool| log(open),
    ChainOfThoughtStep { "A fake clock, or a longer timeout" }
}"#;

pub fn demo() -> Element {
    rsx! { ChainOfThoughtDemo {} }
}

/// A chain that streams until the button finishes it, and one already done.
#[component]
fn ChainOfThoughtDemo() -> Element {
    let mut thinking = use_signal(|| true);
    rsx! {
        div {
            p { class: "muted", "The summary is a native button with a 44px target. It stays open or closed once you choose." }
            div { class: "element-row",
                Button { id: "chain-finish", size: ButtonSize::Small, variant: ButtonVariant::Secondary, onclick: move |_| thinking.toggle(),
                    if thinking() { "Finish thinking" } else { "Think again" }
                }
            }
            div { id: "chain-demo", style: "display: grid; gap: var(--space-4); max-width: 40rem; margin-top: var(--space-4);",
                ChainOfThought { streaming: thinking(), duration_ms: 12_000.0,
                    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Search, "Searched the issues for flaky tests" }
                    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Read, "Read the CI log" }
                    ChainOfThoughtStep { "Narrowed it to the clock in the retry test" }
                }
                ChainOfThought { label: "Compared two fixes",
                    ChainOfThoughtStep { "A fake clock, or a longer timeout" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_a_streaming_chain_and_a_done_one_that_match_the_example() {
        let html = render_at("/elements/chain-of-thought");
        assert!(html.contains(super::MARKER) && html.contains(">Thinking...<"), "{html}");
        assert!(html.contains(r#"class="reasoning chain-of-thought""#) && html.contains(">Compared two fixes<"), "{html}");
        for text in ["ChainOfThought {", "ChainOfThoughtStep {", "streaming", "duration_ms", "label:", "open: Some", "ontoggle", "Searched the issues for flaky tests", "Read the CI log"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
