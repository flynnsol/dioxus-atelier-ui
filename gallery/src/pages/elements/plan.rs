use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"aria-label="Migrate the database progress""#;

pub const SNIPPET: &str = r#"Plan {
    title: "Migrate the database",   // names the group and its progress bar
    heading_level: Some(2),          // an h2 in the page outline; a p when left out
    steps: vec![
        PlanStep::new("Back up the data", TaskState::Done),
        PlanStep::new("Run the migration", TaskState::Running).detail("Table 3 of 8"),   // aria-current="step"
        PlanStep::new("Check the row counts", TaskState::Pending),
        PlanStep::new("Switch the app over", TaskState::Pending),
        PlanStep::new("Remove the old tables", TaskState::Pending),
    ],
}
// The summary ("1 of 5 steps done") is the one polite live region."#;

const STEPS: [&str; 5] = ["Back up the data", "Run the migration", "Check the row counts", "Switch the app over", "Remove the old tables"];

/// The plan with `done` steps finished and the next one running.
fn steps(done: usize) -> Vec<PlanStep> {
    STEPS
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let state = match i.cmp(&done) {
                std::cmp::Ordering::Less => TaskState::Done,
                std::cmp::Ordering::Equal => TaskState::Running,
                std::cmp::Ordering::Greater => TaskState::Pending,
            };
            let step = PlanStep::new(*title, state);
            if i == 1 && state == TaskState::Running { step.detail("Table 3 of 8") } else { step }
        })
        .collect()
}

pub fn demo() -> Element {
    rsx! { PlanDemo {} }
}

/// A migration plan that a button moves on one step at a time.
#[component]
fn PlanDemo() -> Element {
    let mut done = use_signal(|| 1usize);
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
            div { class: "element-row",
                Button { id: "plan-next", size: ButtonSize::Small, disabled: done() >= STEPS.len(), onclick: move |_| done += 1, "Finish this step" }
                Button { id: "plan-reset", size: ButtonSize::Small, variant: ButtonVariant::Ghost, onclick: move |_| done.set(1), "Reset" }
            }
            div { id: "plan-demo",
                Plan { title: "Migrate the database", heading_level: 2, steps: steps(done()) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::steps;
    use crate::testing::render_at;
    use atelier_ui::prelude::TaskState::*;

    #[test]
    fn each_step_finishes_one_and_starts_the_next() {
        let states = |n| steps(n).iter().map(|s| s.state).collect::<Vec<_>>();
        assert_eq!(states(1), [Done, Running, Pending, Pending, Pending]);
        assert_eq!(states(5), [Done; 5]);
    }

    #[test]
    fn its_page_shows_a_plan_with_its_current_step_like_its_example() {
        let html = render_at("/elements/plan");
        assert!(html.contains(r#"aria-current="step""#) && html.contains(">1 of 5 steps done<"), "{html}");
        for text in ["Plan {", "PlanStep::new", ".detail(", "title:", "Migrate the database", "TaskState::Running"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(html.contains(r#"class="plan-title">Migrate the database</h2>"#), "{html}");
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
