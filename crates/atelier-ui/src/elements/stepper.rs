use dioxus::prelude::*;

/// One step of a [`Stepper`]: a title, an optional description line, and whether the step may be skipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// What the step is, such as "Account".
    pub title: String,
    /// A second, quieter line under the title.
    pub description: Option<String>,
    /// Marked "Optional" under the title.
    pub optional: bool,
}

impl Step {
    /// A required step with no description.
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), description: None, optional: false }
    }

    /// Adds the description line.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Marks the step as one that may be skipped.
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }
}

/// Where a step stands against the current one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    /// Before the current step: finished.
    Done,
    /// The step the reader is on.
    Current,
    /// After the current step: not reached yet.
    Upcoming,
}

impl StepState {
    /// The word a screen reader hears after the title (and the `data-state` value).
    pub fn word(self) -> &'static str {
        match self {
            StepState::Done => "completed",
            StepState::Current => "current",
            StepState::Upcoming => "upcoming",
        }
    }

    /// The `data-state` value the styles read.
    fn name(self) -> &'static str {
        match self {
            StepState::Done => "done",
            StepState::Current => "current",
            StepState::Upcoming => "upcoming",
        }
    }
}

/// The state of step `index` when step `current` is the one in progress. A `current` past the last step makes every
/// step done.
pub fn step_state(index: usize, current: usize) -> StepState {
    match index.cmp(&current) {
        std::cmp::Ordering::Less => StepState::Done,
        std::cmp::Ordering::Equal => StepState::Current,
        std::cmp::Ordering::Greater => StepState::Upcoming,
    }
}

/// Whether a step is a button: only a done step, and only when the stepper has an `onselect`. The current step is
/// where the reader already is, and an upcoming one cannot be skipped to.
pub fn step_navigable(state: StepState, selectable: bool) -> bool {
    selectable && state == StepState::Done
}

/// How a [`Stepper`] lays out its steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepperOrientation {
    /// In a row from 48rem; stacked on a phone, so it never scrolls sideways.
    #[default]
    Horizontal,
    /// Always stacked, with the descriptions beside the line.
    Vertical,
}

/// Numbered steps with done, current and upcoming states, such as
/// `Stepper { steps: vec![Step::new("Account"), Step::new("Billing")], current: 1 }`.
///
/// An `ol` named by `label` (default "Progress"); the current step's item has `aria-current="step"`. The state is
/// never colour alone: each title is followed by a visually hidden "completed", "current" or "upcoming", and the
/// marker is a check mark (done), a filled number (current) or a hollow number (upcoming). Lines join the markers.
/// With `onselect`, done steps become 44px buttons that call it with their index, to go back; the current and
/// upcoming steps are never buttons, so a reader cannot skip ahead. A horizontal stepper is a row from 48rem and
/// stacks on a phone; a vertical one always stacks.
#[component]
pub fn Stepper(
    steps: Vec<Step>,
    current: usize,
    #[props(default)] onselect: Option<EventHandler<usize>>,
    #[props(default)] orientation: StepperOrientation,
    #[props(into, default = "Progress".to_string())] label: String,
) -> Element {
    let class = match orientation {
        StepperOrientation::Horizontal => "stepper stepper--horizontal",
        StepperOrientation::Vertical => "stepper stepper--vertical",
    };
    rsx! {
        ol { class, aria_label: "{label}",
            for (i, step) in steps.into_iter().enumerate() {
                {
                    let state = step_state(i, current);
                    let body = rsx! {
                        span { class: "stepper-marker", aria_hidden: "true",
                            if state == StepState::Done { "✓" } else { "{i + 1}" }
                        }
                        span { class: "stepper-text",
                            span { class: "stepper-title", "{step.title}" }
                            span { class: "sr-only", ", {state.word()}" }
                            if step.optional {
                                span { class: "stepper-optional", "Optional" }
                            }
                            if let Some(text) = step.description.clone() {
                                span { class: "stepper-description", "{text}" }
                            }
                        }
                    };
                    rsx! {
                        li {
                            key: "{i}",
                            class: "stepper-step",
                            "data-state": state.name(),
                            aria_current: if state == StepState::Current { Some("step") } else { None },
                            if let Some(handler) = onselect.filter(|_| step_navigable(state, true)) {
                                button { r#type: "button", class: "stepper-target", onclick: move |_| handler.call(i), {body} }
                            } else {
                                div { class: "stepper-target", {body} }
                            }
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
    use crate::styles::css;

    #[test]
    fn a_step_is_done_before_the_current_one_and_upcoming_after_it() {
        assert_eq!(step_state(0, 2), StepState::Done);
        assert_eq!(step_state(1, 2), StepState::Done);
        assert_eq!(step_state(2, 2), StepState::Current);
        assert_eq!(step_state(3, 2), StepState::Upcoming);
        assert_eq!(step_state(0, 0), StepState::Current, "the first step at the start");
        assert_eq!(step_state(4, 5), StepState::Done, "a current past the end finishes every step");
        assert_eq!(step_state(usize::MAX, 0), StepState::Upcoming);
        assert_eq!([StepState::Done, StepState::Current, StepState::Upcoming].map(StepState::word), ["completed", "current", "upcoming"]);
    }

    #[test]
    fn only_done_steps_are_navigable_and_only_with_onselect() {
        assert!(step_navigable(StepState::Done, true));
        assert!(!step_navigable(StepState::Done, false));
        assert!(!step_navigable(StepState::Current, true));
        assert!(!step_navigable(StepState::Upcoming, true));
    }

    #[test]
    fn steps_build_with_a_description_and_an_optional_mark() {
        let s = Step::new("Billing").description("Card or invoice").optional();
        assert_eq!(s, Step { title: "Billing".into(), description: Some("Card or invoice".into()), optional: true });
        assert_eq!(Step::new("A"), Step { title: "A".into(), description: None, optional: false });
    }

    fn three() -> Vec<Step> {
        vec![Step::new("Account"), Step::new("Billing").description("Card or invoice").optional(), Step::new("Review")]
    }

    #[test]
    fn it_renders_a_named_list_with_the_state_as_text_and_the_marker_shape() {
        fn app() -> Element {
            rsx! { Stepper { steps: three(), current: 1, label: "Checkout" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<ol class="stepper stepper--horizontal" aria-label="Checkout">"#), "{html}");
        assert_eq!(html.matches(r#"aria-current="step""#).count(), 1, "{html}");
        assert!(html.contains(r#"<li class="stepper-step" data-state="current" aria-current="step">"#), "{html}");
        assert!(html.contains(r#"<li class="stepper-step" data-state="done">"#), "{html}");
        assert!(html.contains(r#"<li class="stepper-step" data-state="upcoming">"#), "{html}");
        // The marker: a check mark when done, the number otherwise; hidden, since the text says it all.
        assert!(html.contains(r#"<span class="stepper-marker" aria-hidden="true">✓</span>"#), "{html}");
        assert!(html.contains(r#"<span class="stepper-marker" aria-hidden="true">2</span>"#), "{html}");
        assert!(html.contains(r#"<span class="stepper-marker" aria-hidden="true">3</span>"#), "{html}");
        for word in ["completed", "current", "upcoming"] {
            assert!(html.contains(&format!(r#"<span class="sr-only">, {word}</span>"#)), "{word}: {html}");
        }
        assert!(html.contains(r#"<span class="stepper-title">Billing</span>"#), "{html}");
        assert!(html.contains(r#"<span class="stepper-optional">Optional</span>"#), "{html}");
        assert!(html.contains(r#"<span class="stepper-description">Card or invoice</span>"#), "{html}");
        assert!(!html.contains("<button"), "no buttons without onselect: {html}");
    }

    #[test]
    fn with_onselect_only_done_steps_are_buttons() {
        fn app() -> Element {
            rsx! { Stepper { steps: three(), current: 2, orientation: StepperOrientation::Vertical, onselect: move |_| {} } }
        }
        let html = render(app);
        assert!(html.contains(r#"<ol class="stepper stepper--vertical" aria-label="Progress">"#), "{html}");
        assert_eq!(html.matches("<button").count(), 2, "the two done steps: {html}");
        assert!(html.contains(r#"<button type="button" class="stepper-target">"#), "{html}");
        let current = html.split(r#"aria-current="step">"#).nth(1).unwrap();
        assert!(current.starts_with(r#"<div class="stepper-target">"#), "the current step is not a button: {current}");
    }

    #[test]
    fn it_is_drawn_from_tokens_stacks_on_a_phone_and_holds_still() {
        css::assert_tokens_only("Stepper", &OWN_LENGTHS);
        let s = css::section("Stepper");
        assert!(s.contains("@media (min-width: 48rem)"), "a row from 48rem only: {s}");
        assert!(s.contains("min-height: 44px"), "44px buttons: {s}");
        assert!(s.contains(r#".stepper-step[data-state="current"] .stepper-marker"#) && s.contains(r#".stepper-step[data-state="upcoming"] .stepper-marker"#), "{s}");
        assert!(s.contains(".stepper-target:focus-visible"), "{s}");
    }

    /// The lengths the stepper writes itself, each with its reason.
    const OWN_LENGTHS: [&str; 5] = [
        "100%", // the step's target fills its row on a phone, and never outgrows its column in a row
        "1px",  // half the joining line, to centre it under the marker
        "2px",  // the marker's ring, the joining line and the focus ring
        "44px", // the touch target of a done step's button
        "48rem", // from here a horizontal stepper is a row
    ];
}
