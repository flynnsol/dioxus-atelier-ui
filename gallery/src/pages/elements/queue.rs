use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"aria-label="Release checklist""#;

pub const SNIPPET: &str = r#"Queue {
    label: "Release checklist",   // the group's name
    items: vec![
        QueueItem::new("Bump the version", TaskState::Done),
        QueueItem::new("Run the tests", TaskState::Running).detail("214 of 480"),
        QueueItem::new("Build the docs", TaskState::Pending),
        QueueItem::new("Tag the release", TaskState::Pending),
        QueueItem::new("Announce it", TaskState::Pending),
    ],
    default_done_open: true,   // where the Done section starts (the default); the reader's choice then wins
}
// Only the summary ("4 remaining, 1 done") is a live region, so each change is announced once."#;

const TITLES: [&str; 5] = ["Bump the version", "Run the tests", "Build the docs", "Tag the release", "Announce it"];

/// The queue after `step` moves: each finishes the running item and starts the next; the docs fail on the way.
fn items(step: usize) -> Vec<QueueItem> {
    TITLES
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let state = match (i + 1).cmp(&step) {
                _ if i == 2 && step > 3 => TaskState::Failed,
                std::cmp::Ordering::Less => TaskState::Done,
                std::cmp::Ordering::Equal => TaskState::Running,
                std::cmp::Ordering::Greater => TaskState::Pending,
            };
            let item = QueueItem::new(*title, state);
            if i == 1 && state == TaskState::Running { item.detail("214 of 480") } else { item }
        })
        .collect()
}

pub fn demo() -> Element {
    rsx! { QueueDemo {} }
}

/// A release checklist that a button moves on one step at a time.
#[component]
fn QueueDemo() -> Element {
    let mut step = use_signal(|| 2usize);
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
            div { class: "element-row",
                Button { id: "queue-advance", size: ButtonSize::Small, variant: ButtonVariant::Secondary, disabled: step() > TITLES.len(),
                    onclick: move |_| step += 1, "Advance"
                }
                Button { id: "queue-reset", size: ButtonSize::Small, variant: ButtonVariant::Ghost, onclick: move |_| step.set(2), "Reset" }
            }
            div { id: "queue-demo",
                Queue { label: "Release checklist", items: items(step()), default_done_open: true }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::items;
    use crate::testing::render_at;
    use atelier_ui::prelude::TaskState::*;

    #[test]
    fn each_step_finishes_the_running_item_and_starts_the_next() {
        let states = |step| items(step).iter().map(|i| i.state).collect::<Vec<_>>();
        assert_eq!(states(2), [Done, Running, Pending, Pending, Pending]);
        assert_eq!(states(4), [Done, Done, Failed, Running, Pending]);
        assert_eq!(states(6), [Done, Done, Failed, Done, Done]);
    }

    #[test]
    fn its_page_shows_a_queue_that_matches_its_example() {
        let html = render_at("/elements/queue");
        assert!(html.contains(r#"aria-live="polite" aria-atomic="true">4 remaining, 1 done</p>"#), "{html}");
        assert!(html.contains("queue-toggle") && html.contains("Run the tests"), "{html}");
        for text in ["Queue {", "QueueItem::new", ".detail(", "default_done_open", "Release checklist", "TaskState::Running"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
