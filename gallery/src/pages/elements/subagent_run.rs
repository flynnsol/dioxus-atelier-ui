use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="subagent subagent--running open""#;

pub const SNIPPET: &str = r#"SubagentRun {
    name: "researcher",
    task: "Find why the retry test is flaky",
    state: ToolCallState::Done,   // Running (open, busy), Done or Failed, shown as an icon and in words
    duration_ms: 12_000.0,        // "12s" beside the state
    result: "The test reads the wall clock; a fake clock fixes it.",
    ToolCall { name: "grep", state: ToolCallState::Done, input: "retry", output: "3 matches" }
    Task { state: TaskState::Done, title: "Read the CI log" }
    SubagentRun { name: "verifier", state: ToolCallState::Failed,   // runs nest; the indent stops at 3 levels
        result: "Could not reproduce locally",
    }
}"#;

pub fn demo() -> Element {
    rsx! { SubagentRunDemo {} }
}

/// A run with a nested run, that a button moves from running to done or failed.
#[component]
fn SubagentRunDemo() -> Element {
    let mut state = use_signal(|| ToolCallState::Running);
    let result = match state() {
        ToolCallState::Running => None,
        ToolCallState::Done => Some("The test reads the wall clock; a fake clock fixes it."),
        ToolCallState::Failed => Some("Stopped: the CI log was not available."),
    };
    let nested = if state() == ToolCallState::Running { ToolCallState::Running } else { ToolCallState::Failed };
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: 44rem;",
            p { class: "muted", "Open while it runs and closed when it finishes, unless you chose. Each nested run indents by a rail, up to three levels." }
            div { class: "element-row",
                Button { id: "subagent-done", size: ButtonSize::Small, onclick: move |_| state.set(ToolCallState::Done), "Finish" }
                Button { id: "subagent-fail", size: ButtonSize::Small, onclick: move |_| state.set(ToolCallState::Failed), "Fail" }
                Button { id: "subagent-restart", size: ButtonSize::Small, variant: ButtonVariant::Ghost, onclick: move |_| state.set(ToolCallState::Running), "Run again" }
            }
            div { id: "subagent-demo",
                SubagentRun {
                    name: "researcher",
                    task: "Find why the retry test is flaky",
                    state: state(),
                    duration_ms: if state() == ToolCallState::Running { None } else { Some(12_000.0) },
                    result: result.map(String::from),
                    ToolCall { name: "grep", state: ToolCallState::Done, input: "retry", output: "3 matches" }
                    Task { state: TaskState::Done, title: "Read the CI log" }
                    SubagentRun { name: "verifier", state: nested, result: if nested == ToolCallState::Failed { Some("Could not reproduce locally".to_string()) } else { None },
                        ToolCall { name: "cargo test", state: nested, input: "retry" }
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
    fn its_page_shows_a_running_run_with_a_nested_one_like_its_example() {
        let html = render_at("/elements/subagent-run");
        assert!(html.contains(super::MARKER) && html.contains(r#"data-depth="1""#), "{html}");
        assert!(html.contains("tool-call tool-call--done") && html.contains("task task--done"), "{html}");
        for text in ["SubagentRun {", "ToolCall {", "Task {", "ToolCallState::Failed", "duration_ms", "result:", "Find why the retry test is flaky"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
