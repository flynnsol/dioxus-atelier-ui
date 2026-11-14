use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="tool-call tool-call--failed""#;

pub const SNIPPET: &str = r#"ToolCall { name: "search_docs", input: "{{ \"query\": \"signals\" }}" }   // Running, closed
ToolCall {
    name: "read_file",
    state: ToolCallState::Done,   // Running, Done or Failed: shown as text and an icon
    input: "src/main.rs",         // each part sits in a labelled code region
    output: "fn main() { ... }",
    open: Some(true),             // overrides the user's toggle; closed by default
}"#;

pub fn demo() -> Element {
    rsx! { ToolCallDemo {} }
}

/// A running, a done and a failed tool call.
#[component]
fn ToolCallDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "The state shows as text and an icon, not colour alone; the header is a native button with a 44px target." }
            div { style: "display: grid; gap: var(--space-3); max-width: 40rem;",
                ToolCall { name: "search_docs", input: "{{ \"query\": \"signals\" }}" }
                ToolCall { name: "read_file", state: ToolCallState::Done, input: "src/main.rs", output: "fn main() {{ launch(app); }}", open: Some(true) }
                ToolCall { name: "run_tests", state: ToolCallState::Failed, input: "cargo test", output: "1 test failed" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_tool_calls_that_match_their_example() {
        let html = render_at("/elements/tool-call");
        for class in ["tool-call tool-call--running", "tool-call tool-call--done open", "tool-call tool-call--failed"] {
            assert!(html.contains(&format!(r#"class="{class}""#)), "{class}: {html}");
        }
        for text in ["ToolCall {", "ToolCallState::Done", "input", "output", "open: Some"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
