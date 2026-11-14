use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<span class="task-detail">Waiting on the build</span>"#;

pub const SNIPPET: &str = r#"ul { class: "my-tasks",
    li { Task { state: TaskState::Done, title: "Write the changelog" } }
    li { Task { state: TaskState::Running, title: "Build the site", detail: "Step 3 of 5" } }
    li { Task { title: "Upload the build", detail: "Waiting on the build" } }   // Pending by default
    li { Task { state: TaskState::Failed, title: "Check the links",
        p { "2 links return 404" }   // children sit under the title
    } }
}
// Read aloud as "Running: Build the site"; the icon holds still for reduced motion.
Task { state: next(state), title: "Publish the release" }   // Pending, Running, Done, Failed"#;

pub fn demo() -> Element {
    rsx! { TaskDemo {} }
}

/// The four states in a list, and one task whose state a button moves on.
#[component]
fn TaskDemo() -> Element {
    let mut state = use_signal(|| TaskState::Pending);
    let next = move |_| {
        state.set(match state() {
            TaskState::Pending => TaskState::Running,
            TaskState::Running => TaskState::Done,
            TaskState::Done => TaskState::Failed,
            TaskState::Failed => TaskState::Pending,
        })
    };
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
            p { class: "muted", "Each state has its own icon and is read as words before the title." }
            ul { style: "display: grid; gap: var(--space-3); margin: 0; padding: 0; list-style: none;",
                li { Task { state: TaskState::Done, title: "Write the changelog" } }
                li { Task { state: TaskState::Running, title: "Build the site", detail: "Step 3 of 5" } }
                li { Task { title: "Upload the build", detail: "Waiting on the build" } }
                li {
                    Task { state: TaskState::Failed, title: "Check the links",
                        p { class: "muted", style: "margin: 0;", "2 links return 404" }
                    }
                }
            }
            div { class: "element-row",
                Button { id: "task-next", size: ButtonSize::Small, variant: ButtonVariant::Secondary, onclick: next, "Next state" }
                div { id: "task-live", Task { state: state(), title: "Publish the release" } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_every_state_like_its_example() {
        let html = render_at("/elements/task");
        for state in ["done", "running", "pending", "failed"] {
            assert!(html.contains(&format!(r#"class="task task--{state}""#)), "{state}: {html}");
        }
        assert!(html.contains(r#"<span class="sr-only">Running: </span>Build the site"#), "{html}");
        for text in ["Task {", "TaskState::Running", "TaskState::Failed", "detail:", "Waiting on the build", "2 links return 404"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(!super::SNIPPET.contains("Queue {"), "the Task example should show tasks, not a Queue");
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
