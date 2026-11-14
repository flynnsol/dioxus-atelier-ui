use super::ToolCallState;
use dioxus::prelude::*;

/// Where a step of work is: waiting, running, done or failed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TaskState {
    #[default]
    Pending,
    Running,
    Done,
    Failed,
}

impl TaskState {
    pub(crate) fn slug(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }

    /// The state in words, read before the title, so it never rests on the icon or its colour alone.
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Running => "Running",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }

    /// Done or failed: nothing more will happen to it.
    pub fn is_finished(self) -> bool {
        matches!(self, Self::Done | Self::Failed)
    }

    /// The outline of its icon in a 24-unit box: a ring, a three-quarter arc that spins, a tick or a cross.
    fn icon_path(self) -> &'static str {
        match self {
            Self::Pending => "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18z",
            Self::Running => "M12 3a9 9 0 1 0 9 9",
            Self::Done => "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18zM8 12l3 3l5-6",
            Self::Failed => "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18zM9 9l6 6M15 9l-6 6",
        }
    }
}

impl From<ToolCallState> for TaskState {
    fn from(state: ToolCallState) -> Self {
        match state {
            ToolCallState::Running => Self::Running,
            ToolCallState::Done => Self::Done,
            ToolCallState::Failed => Self::Failed,
        }
    }
}

/// How many steps are in each state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct QueueCounts {
    /// Waiting to start.
    pub pending: usize,
    /// Under way.
    pub running: usize,
    /// Finished well.
    pub done: usize,
    /// Finished with an error.
    pub failed: usize,
}

impl QueueCounts {
    /// Pending or running: still to finish.
    pub fn remaining(&self) -> usize {
        self.pending + self.running
    }
    /// Done or failed.
    pub fn finished(&self) -> usize {
        self.done + self.failed
    }
    /// Every step.
    pub fn total(&self) -> usize {
        self.remaining() + self.finished()
    }
}

/// Counts the steps in each state.
pub(crate) fn queue_counts(states: impl IntoIterator<Item = TaskState>) -> QueueCounts {
    states.into_iter().fold(QueueCounts::default(), |mut c, s| {
        match s {
            TaskState::Pending => c.pending += 1,
            TaskState::Running => c.running += 1,
            TaskState::Done => c.done += 1,
            TaskState::Failed => c.failed += 1,
        }
        c
    })
}

/// The one line a [`Queue`] announces: "2 remaining, 3 done", with ", 1 failed" when any failed; at the end "All 5
/// done", or "Finished: 4 done, 1 failed" when any failed; and "No tasks" for an empty queue.
pub(crate) fn queue_summary(counts: &QueueCounts) -> String {
    match (counts.total(), counts.remaining(), counts.failed) {
        (0, _, _) => "No tasks".to_string(),
        (_, 0, 0) => format!("All {} done", counts.done),
        (_, 0, f) => format!("Finished: {} done, {f} failed", counts.done),
        (_, r, 0) => format!("{r} remaining, {} done", counts.done),
        (_, r, f) => format!("{r} remaining, {} done, {f} failed", counts.done),
    }
}

/// The decorative state icon shared by [`Task`] and the agent views built on it.
pub(crate) fn task_icon(state: TaskState) -> Element {
    rsx! {
        span { class: "task-icon task-icon--{state.slug()}", aria_hidden: "true",
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: state.icon_path() }
            }
        }
    }
}

/// A chevron that points to the inline end, for a disclosure button; the CSS turns it down when open.
pub(crate) fn chevron(class: &'static str) -> Element {
    rsx! {
        span { class: "{class}", aria_hidden: "true",
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M9 6l6 6l-6 6" }
            }
        }
    }
}

/// One step of work with its state, such as `Task { state: TaskState::Running, title: "Run the tests" }`.
///
/// The state shows as an icon (a ring, a spinning arc, a tick or a cross) and is read as words before the title
/// ("Running: Run the tests"), so it never rests on colour. An optional `detail` line and any children (sub-steps,
/// output) sit under the title. Not interactive. The arc holds still under reduced motion. Put tasks in a list of
/// your own, or let a [`Queue`] group them.
#[component]
pub fn Task(
    #[props(default)] state: TaskState,
    #[props(into)] title: String,
    #[props(default, into)] detail: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "task task--{state.slug()}",
            {task_icon(state)}
            div { class: "task-text",
                span { class: "task-title",
                    span { class: "sr-only", "{state.label()}: " }
                    "{title}"
                }
                if let Some(detail) = detail {
                    span { class: "task-detail", "{detail}" }
                }
                div { class: "task-children", {children} }
            }
        }
    }
}

/// One step of a [`Queue`]: a title, its state and an optional detail line.
#[derive(Clone, Debug, PartialEq)]
pub struct QueueItem {
    /// What the step does, shown as the task's title.
    pub title: String,
    /// Where it is: pending, running, done or failed.
    pub state: TaskState,
    /// An optional line under the title, such as a count or a file name.
    pub detail: Option<String>,
}

impl QueueItem {
    /// A step called `title` in `state`, with no detail line.
    pub fn new(title: impl Into<String>, state: TaskState) -> Self {
        Self { title: title.into(), state, detail: None }
    }

    /// Adds a detail line under the title.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// A queue of steps split into what remains (pending and running) and what is done (done and failed), with counts,
/// such as `Queue { label: "Release", items: vec![QueueItem::new("Bump the version", TaskState::Done)] }`.
///
/// It is a named group. Its summary line ("2 remaining, 3 done") is the only live region, polite, so a step
/// changing state is announced once, as the new totals, rather than as every row. Each section is a labelled list of
/// [`Task`]s, in the order given; the done section folds away behind a native 44px button with `aria-expanded` and
/// `aria-controls`. It starts open, or folded with `default_done_open: false`; as the name says, that is only where it
/// starts, and the reader's own choice then wins. With nothing finished yet the section is just its heading and a
/// line saying so, with no button and no empty list. Colours come from tokens.
#[component]
pub fn Queue(
    items: Vec<QueueItem>,
    #[props(into, default = "Tasks".to_string())] label: String,
    #[props(default = true)] default_done_open: bool,
) -> Element {
    let scope = dioxus::core::current_scope_id().0;
    let mut chosen = use_signal(|| None::<bool>);
    let shown = chosen().unwrap_or(default_done_open);
    let counts = queue_counts(items.iter().map(|i| i.state));
    let (finished, remaining): (Vec<QueueItem>, Vec<QueueItem>) = items.into_iter().partition(|i| i.state.is_finished());
    let remaining_id = format!("queue-remaining-{scope}");
    let done_id = format!("queue-done-{scope}");
    let toggle_id = format!("queue-done-toggle-{scope}");
    let open_class = if shown { " open" } else { "" };
    rsx! {
        div { class: "queue{open_class}", role: "group", aria_label: "{label}",
            p { class: "queue-summary", aria_live: "polite", aria_atomic: "true", "{queue_summary(&counts)}" }
            div { class: "queue-section",
                p { id: "{remaining_id}", class: "queue-heading",
                    "Remaining"
                    span { class: "queue-count", "{counts.remaining()}" }
                }
                if remaining.is_empty() {
                    p { class: "queue-empty", "Nothing left to do" }
                } else {
                    ul { class: "queue-list", aria_labelledby: "{remaining_id}",
                        for (i, item) in remaining.into_iter().enumerate() {
                            li { key: "{i}-{item.title}", Task { state: item.state, title: item.title, detail: item.detail } }
                        }
                    }
                }
            }
            div { class: "queue-section",
                if finished.is_empty() {
                    p { class: "queue-heading",
                        "Done"
                        span { class: "queue-count", "0" }
                    }
                    p { class: "queue-empty", "Nothing finished yet" }
                } else {
                    button {
                        id: "{toggle_id}",
                        class: "queue-toggle queue-heading",
                        r#type: "button",
                        aria_expanded: "{shown}",
                        aria_controls: "{done_id}",
                        onclick: move |_| chosen.set(Some(!shown)),
                        "Done"
                        span { class: "queue-count", "{counts.finished()}" }
                        {chevron("queue-chevron")}
                    }
                    ul { id: "{done_id}", class: "queue-list", aria_labelledby: "{toggle_id}", hidden: !shown,
                        for (i, item) in finished.into_iter().enumerate() {
                            li { key: "{i}-{item.title}", Task { state: item.state, title: item.title, detail: item.detail } }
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

    fn section() -> &'static str {
        crate::styles::css_section("Task and Queue")
    }

    fn attr<'a>(html: &'a str, name: &str) -> &'a str {
        let at = html.find(&format!(r#"{name}=""#)).unwrap_or_else(|| panic!("{name} not found in {html}"));
        let start = at + name.len() + 2;
        &html[start..start + html[start..].find('"').unwrap()]
    }

    #[test]
    fn it_counts_each_state_and_splits_remaining_from_finished() {
        use TaskState::*;
        let c = queue_counts([Pending, Running, Done, Done, Failed, Pending]);
        assert_eq!(c, QueueCounts { pending: 2, running: 1, done: 2, failed: 1 });
        assert_eq!((c.remaining(), c.finished(), c.total()), (3, 3, 6));
        assert_eq!(queue_counts([]), QueueCounts::default());
        assert!(Done.is_finished() && Failed.is_finished() && !Running.is_finished() && !Pending.is_finished());
        assert_eq!(TaskState::from(ToolCallState::Failed), Failed);
    }

    #[test]
    fn the_summary_reads_as_one_short_line() {
        use TaskState::*;
        assert_eq!(queue_summary(&queue_counts([])), "No tasks");
        assert_eq!(queue_summary(&queue_counts([Pending, Running, Done])), "2 remaining, 1 done");
        assert_eq!(queue_summary(&queue_counts([Pending, Done, Failed])), "1 remaining, 1 done, 1 failed");
        assert_eq!(queue_summary(&queue_counts([Done, Done])), "All 2 done");
        assert_eq!(queue_summary(&queue_counts([Done, Failed])), "Finished: 1 done, 1 failed");
    }

    #[test]
    fn a_task_shows_its_state_as_an_icon_and_reads_it_as_words() {
        fn app() -> Element {
            rsx! {
                Task { state: TaskState::Running, title: "Run the tests", detail: "214 of 480", "output" }
                Task { title: "Tag the release" }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<div class="task task--running">"#) && html.contains(r#"<div class="task task--pending">"#), "{html}");
        assert!(html.contains(r#"class="task-icon task-icon--running" aria-hidden="true""#), "{html}");
        assert!(html.contains(r#"<span class="sr-only">Running: </span>Run the tests"#), "{html}");
        assert!(html.contains(r#"<span class="task-detail">214 of 480</span>"#) && html.contains("output"), "{html}");
        assert!(!html.contains("<button"), "a task is not interactive: {html}");
    }

    #[test]
    fn a_queue_groups_remaining_and_done_with_counts_and_one_polite_summary() {
        fn app() -> Element {
            let items = vec![
                QueueItem::new("Bump the version", TaskState::Done),
                QueueItem::new("Run the tests", TaskState::Running).detail("214 of 480"),
                QueueItem::new("Build the docs", TaskState::Failed),
                QueueItem::new("Tag the release", TaskState::Pending),
            ];
            rsx! { Queue { label: "Release", items } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="queue open" role="group" aria-label="Release""#), "{html}");
        assert_eq!(html.matches("aria-live").count(), 1, "only the summary is live: {html}");
        assert!(html.contains(r#"aria-live="polite" aria-atomic="true">2 remaining, 1 done, 1 failed</p>"#), "{html}");
        let (remaining, done) = html.split_once("<button").unwrap();
        assert!(remaining.contains("Run the tests") && remaining.contains("Tag the release") && !remaining.contains("Bump"), "{remaining}");
        assert!(done.contains("Bump the version") && done.contains("Build the docs") && !done.contains("Tag"), "{done}");
        assert!(remaining.contains(r#"Remaining<span class="queue-count">2</span>"#), "{remaining}");
        assert!(done.contains(r#"Done<span class="queue-count">2</span>"#), "{done}");
        assert!(html.contains(r#"type="button""#) && html.contains(r#"aria-expanded="true""#), "{html}");
        let controls = attr(&html, "aria-controls");
        assert!(html.contains(&format!(r#"id="{controls}""#)), "the done list is the one the button controls: {html}");
        assert!(html.matches(r#"<ul class="queue-list" aria-labelledby=""#).count() == 1, "{html}");
    }

    #[test]
    fn the_done_section_can_start_folded_and_an_empty_remaining_says_so() {
        fn app() -> Element {
            rsx! { Queue { default_done_open: false, items: vec![QueueItem::new("Ship", TaskState::Done)] } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="queue" role="group" aria-label="Tasks""#), "{html}");
        let controls = attr(&html, "aria-controls");
        assert!(html.contains(r#"aria-expanded="false""#), "{html}");
        let list = &html[html.find(&format!(r#"<ul id="{controls}""#)).expect("the done list")..];
        let tag = &list[..list.find('>').unwrap()];
        assert!(tag.contains(" hidden"), "the folded list carries the hidden attribute: {tag}");
        assert!(html.contains(">Nothing left to do<") && html.contains(">All 1 done<"), "{html}");
    }

    #[test]
    fn with_nothing_finished_there_is_no_toggle_and_no_empty_list() {
        fn app() -> Element {
            rsx! { Queue { items: vec![QueueItem::new("Start", TaskState::Running)] } }
        }
        let html = render(app);
        assert!(!html.contains("<button") && !html.contains("aria-controls"), "{html}");
        assert_eq!(html.matches("<ul").count(), 1, "only the remaining list: {html}");
        assert!(html.contains(r#"Done<span class="queue-count">0</span>"#) && html.contains(">Nothing finished yet<"), "{html}");
    }

    /// The lengths the queue may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 2] = [
        "1px",  // the queue's border
        "44px", // the done section's toggle, a touch target
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_a_44px_toggle() {
        let css = section();
        crate::styles::assert_tokens_only(css, &OWN_LENGTHS);
        assert!(css.contains(".queue-toggle {") && css.contains("min-height: 44px"), "{css}");
        assert!(css.contains(".queue-list[hidden] { display: none; }"), "the folded list stays hidden: {css}");
    }

    #[test]
    fn the_running_arc_and_the_chevron_hold_still_for_reduced_motion() {
        let css = section();
        assert!(css.contains("animation: spinner-spin"), "{css}");
        let reduced = css.split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion rule");
        assert!(reduced.contains("animation: none") && reduced.contains("transition: none"), "{reduced}");
    }
}
