use super::task::{queue_counts, QueueCounts, QueueItem, TaskState};
use super::{Progress, Task};
use dioxus::prelude::*;

/// One planned step: a title, its state and an optional detail line. The same shape as a queue's items.
pub type PlanStep = QueueItem;

/// The step being worked on: the first running one, else the next pending one, else none (all finished).
pub(crate) fn plan_current(states: &[TaskState]) -> Option<usize> {
    states.iter().position(|s| *s == TaskState::Running).or_else(|| states.iter().position(|s| *s == TaskState::Pending))
}

/// How far along a plan is, in words: "2 of 5 steps done", with ", 1 failed" when any failed, or "No steps".
pub(crate) fn plan_summary(counts: &QueueCounts) -> String {
    match (counts.total(), counts.failed) {
        (0, _) => "No steps".to_string(),
        (1, 0) => format!("{} of 1 step done", counts.done),
        (t, 0) => format!("{} of {t} steps done", counts.done),
        (t, f) => format!("{} of {t} steps done, {f} failed", counts.done),
    }
}

/// The title of an agent view: a `p` by default, or an `h2` to `h6` when `level` is given (clamped to that range), so
/// it can join the page's outline and be reached by heading navigation. Shared by [`Plan`] and the Trace.
pub(crate) fn title_element(level: Option<u8>, id: String, class: &'static str, text: String) -> Element {
    match level.map(|l| l.clamp(2, 6)) {
        None => rsx! { p { id, class, "{text}" } },
        Some(2) => rsx! { h2 { id, class, "{text}" } },
        Some(3) => rsx! { h3 { id, class, "{text}" } },
        Some(4) => rsx! { h4 { id, class, "{text}" } },
        Some(5) => rsx! { h5 { id, class, "{text}" } },
        Some(_) => rsx! { h6 { id, class, "{text}" } },
    }
}

/// The steps a plan will take and how far along it is, such as
/// `Plan { title: "Migrate the database", steps: vec![PlanStep::new("Back up", TaskState::Done)] }`.
///
/// A named group: a title, a summary ("2 of 5 steps done", a polite live region, the only one) and a progress bar,
/// then the steps as an ordered list of [`Task`]s. The step being worked on (the first running one, else the next
/// pending one) is marked `aria-current="step"` and drawn with an accent edge and a "Now" tag, so it does not rest
/// on colour. Not interactive. The title is a paragraph unless `heading_level: Some(2..=6)` makes it that heading
/// (out-of-range levels are clamped), so it can sit in the page's outline. Colours come from tokens; the running icon
/// holds still under reduced motion.
#[component]
pub fn Plan(
    steps: Vec<PlanStep>,
    #[props(into, default = "Plan".to_string())] title: String,
    #[props(default)] heading_level: Option<u8>,
) -> Element {
    let scope = dioxus::core::current_scope_id().0;
    let title_id = format!("plan-title-{scope}");
    let states: Vec<TaskState> = steps.iter().map(|s| s.state).collect();
    let counts = queue_counts(states.iter().copied());
    let current = plan_current(&states);
    rsx! {
        div { class: "plan", role: "group", aria_labelledby: "{title_id}",
            div { class: "plan-head",
                {title_element(heading_level, title_id.clone(), "plan-title", title.clone())}
                p { class: "plan-summary", aria_live: "polite", aria_atomic: "true", "{plan_summary(&counts)}" }
            }
            Progress { value: counts.done as f64, max: counts.total().max(1) as f64, label: "{title} progress" }
            ol { class: "plan-steps",
                for (i, step) in steps.into_iter().enumerate() {
                    li {
                        key: "{i}-{step.title}",
                        class: if current == Some(i) { "plan-step plan-step--current" } else { "plan-step" },
                        aria_current: if current == Some(i) { Some("step") } else { None },
                        Task { state: step.state, title: step.title, detail: step.detail }
                        if current == Some(i) {
                            span { class: "plan-now", aria_hidden: "true", "Now" }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use TaskState::*;

    fn section() -> &'static str {
        crate::styles::css_section("Plan")
    }

    #[test]
    fn the_current_step_is_the_running_one_else_the_next_pending_one() {
        assert_eq!(plan_current(&[Done, Running, Pending]), Some(1));
        assert_eq!(plan_current(&[Done, Pending, Running]), Some(2), "running wins over an earlier pending step");
        assert_eq!(plan_current(&[Done, Failed, Pending]), Some(2));
        assert_eq!(plan_current(&[Done, Failed]), None);
        assert_eq!(plan_current(&[]), None);
    }

    #[test]
    fn the_summary_says_how_many_steps_are_done() {
        assert_eq!(plan_summary(&queue_counts([])), "No steps");
        assert_eq!(plan_summary(&queue_counts([Running])), "0 of 1 step done");
        assert_eq!(plan_summary(&queue_counts([Done, Done, Running, Pending])), "2 of 4 steps done");
        assert_eq!(plan_summary(&queue_counts([Done, Failed, Pending])), "1 of 3 steps done, 1 failed");
    }

    #[test]
    fn it_renders_a_named_group_with_progress_and_marks_the_current_step() {
        fn app() -> Element {
            let steps = vec![
                PlanStep::new("Back up the data", Done),
                PlanStep::new("Run the migration", Running).detail("Table 3 of 8"),
                PlanStep::new("Check the counts", Pending),
            ];
            rsx! { Plan { title: "Migrate the database", steps } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="plan" role="group" aria-labelledby="plan-title-"#), "{html}");
        assert!(html.contains(r#"class="plan-title">Migrate the database</p>"#), "{html}");
        assert_eq!(html.matches("aria-live").count(), 1, "only the summary is live: {html}");
        assert!(html.contains(r#"aria-live="polite" aria-atomic="true">1 of 3 steps done</p>"#), "{html}");
        assert!(html.contains(r#"role="progressbar" aria-label="Migrate the database progress""#) && html.contains(r#"aria-valuemax="3""#), "{html}");
        assert!(html.contains(r#"aria-valuenow="1""#), "{html}");
        assert!(html.contains(r#"<ol class="plan-steps">"#), "{html}");
        assert_eq!(html.matches(r#"aria-current="step""#).count(), 1, "{html}");
        assert!(html.contains(r#"<li class="plan-step plan-step--current" aria-current="step"><div class="task task--running">"#), "{html}");
        assert!(html.contains(r#"<span class="plan-now" aria-hidden="true">Now</span>"#), "{html}");
    }

    #[test]
    fn an_empty_or_finished_plan_marks_no_step_and_its_bar_stays_valid() {
        fn app() -> Element {
            rsx! {
                Plan { steps: vec![] }
                Plan { title: "Done", steps: vec![PlanStep::new("Ship", Done)] }
            }
        }
        let html = render(app);
        assert!(!html.contains("aria-current") && html.contains(">No steps<") && html.contains(">1 of 1 step done<"), "{html}");
        assert!(html.contains(r#"aria-valuemax="1" aria-valuenow="0""#) && html.contains("width: 100%;"), "{html}");
    }

    /// The lengths the plan may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 1] = [
        "1px", // the plan's border
    ];

    #[test]
    fn the_title_is_a_paragraph_or_the_heading_level_asked_for() {
        fn app() -> Element {
            rsx! {
                Plan { title: "Plain", steps: vec![] }
                Plan { title: "Second", heading_level: 2, steps: vec![] }
                Plan { title: "Fourth", heading_level: 4, steps: vec![] }
                Plan { title: "Too high", heading_level: 1, steps: vec![] }
                Plan { title: "Too low", heading_level: 9, steps: vec![] }
            }
        }
        let html = render(app);
        for (tag, text) in [("p", "Plain"), ("h2", "Second"), ("h4", "Fourth"), ("h2", "Too high"), ("h6", "Too low")] {
            let at = html.find(&format!(">{text}</{tag}>")).unwrap_or_else(|| panic!("{text} in a {tag}: {html}"));
            let open = &html[..at];
            let open = &open[open.rfind('<').unwrap()..];
            assert!(open.starts_with(&format!("<{tag} id=\"plan-title-")) && open.contains(r#"class="plan-title""#), "{open}");
        }
        assert!(!html.contains("<h1"), "never a second page title: {html}");
    }

    #[test]
    fn it_is_drawn_from_tokens() {
        let css = section();
        crate::styles::assert_tokens_only(css, &OWN_LENGTHS);
        assert!(css.contains(".plan-step--current {") && css.contains("var(--color-accent"), "{css}");
        assert!(css.contains(".plan-title {") && css.contains("font-size: var(--text-body)"), "a heading keeps the card's size: {css}");
    }
}
