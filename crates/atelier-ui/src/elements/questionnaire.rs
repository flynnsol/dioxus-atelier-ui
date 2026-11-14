use dioxus::prelude::*;

use super::select::SelectOption;

/// Whether a [`Question`] takes one answer or any number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QuestionKind {
    /// One choice, as a radio group.
    #[default]
    Single,
    /// Any number of choices, as a group of checkboxes.
    Multiple,
}

/// One step of a [`Questionnaire`]: a question, its options and, optionally, a free-text "Other" option, such as
/// `Question::single("language", "Which language?", options).with_other("Something else")`.
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    /// Names the question in its [`Answer`].
    pub id: String,
    /// The question, shown as the step's heading.
    pub title: String,
    /// An optional line under the heading (empty for none).
    pub description: String,
    /// One answer or any number.
    pub kind: QuestionKind,
    /// The choices, in the order they are shown.
    pub options: Vec<SelectOption>,
    /// The label of a last, free-text option ("Other"); `None` for no such option.
    pub other: Option<String>,
}

impl Question {
    /// A question with one answer, from `options`.
    pub fn single(id: impl Into<String>, title: impl Into<String>, options: Vec<SelectOption>) -> Self {
        Self { id: id.into(), title: title.into(), description: String::new(), kind: QuestionKind::Single, options, other: None }
    }

    /// A question with any number of answers, from `options`.
    pub fn multiple(id: impl Into<String>, title: impl Into<String>, options: Vec<SelectOption>) -> Self {
        Self { kind: QuestionKind::Multiple, ..Self::single(id, title, options) }
    }

    /// Adds a line under the heading.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
        self
    }

    /// Adds a last option, labelled `label`, that opens a text box for an answer of the reader's own.
    pub fn with_other(mut self, label: impl Into<String>) -> Self {
        self.other = Some(label.into());
        self
    }
}

/// The answer to one [`Question`], as [`Questionnaire`] hands it to `onsubmit`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    /// The [`Question::id`] it answers.
    pub question: String,
    /// The values of the chosen options (at most one for a single-choice question).
    pub choices: Vec<String>,
    /// The text written under "Other" while it is chosen, as typed; `None` while it is not.
    pub other: Option<String>,
}

impl Answer {
    /// An empty answer to `question`.
    pub fn for_question(question: &Question) -> Self {
        Self { question: question.id.clone(), ..Self::default() }
    }
}

/// The value the "Other" option carries in the radio group and checkbox ids. It starts with a colon, so it cannot
/// be confused with an option value written as a word.
pub(crate) const OTHER_VALUE: &str = ":other";

/// "Step 2 of 4", counting from one; a step past the end is the last, and there is always at least one step (the
/// review).
pub(crate) fn questionnaire_step_label(step: usize, total: usize) -> String {
    let total = total.max(1);
    format!("Step {} of {total}", step.min(total - 1) + 1)
}

/// Chooses `value` (or [`OTHER_VALUE`]) for a single-choice question: it replaces any other choice. Choosing
/// Other again keeps the text written for it.
pub(crate) fn choose_single(answer: &mut Answer, value: &str) {
    if value == OTHER_VALUE {
        answer.choices.clear();
        answer.other.get_or_insert_with(String::new);
    } else {
        answer.choices = vec![value.to_string()];
        answer.other = None;
    }
}

/// Ticks or clears `value` (or [`OTHER_VALUE`]) for a multiple-choice question.
pub(crate) fn toggle_choice(answer: &mut Answer, value: &str) {
    if value == OTHER_VALUE {
        answer.other = match answer.other {
            Some(_) => None,
            None => Some(String::new()),
        };
    } else if let Some(at) = answer.choices.iter().position(|c| c == value) {
        answer.choices.remove(at);
    } else {
        answer.choices.push(value.to_string());
    }
}

/// Why `answer` cannot go on yet: nothing chosen, or Other chosen with no text. `None` when it can.
pub(crate) fn answer_problem(question: &Question, answer: &Answer) -> Option<&'static str> {
    let chosen = answer.choices.iter().any(|c| question.options.iter().any(|o| &o.value == c));
    match &answer.other {
        Some(text) if text.trim().is_empty() => Some("Write your answer, or choose another option."),
        Some(_) => None,
        None if chosen => None,
        None => Some("Choose an answer to go on."),
    }
}

/// The answer in words for the review: the chosen labels in the options' order, then "Other: …"; "No answer" for
/// none. A value that is no longer an option is left out.
pub(crate) fn answer_summary(question: &Question, answer: &Answer) -> String {
    let mut parts: Vec<String> =
        question.options.iter().filter(|o| answer.choices.contains(&o.value)).map(|o| o.label.clone()).collect();
    if let Some(text) = answer.other.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        parts.push(format!("{}: {text}", question.other.as_deref().unwrap_or("Other")));
    }
    if parts.is_empty() { "No answer".to_string() } else { parts.join(", ") }
}

/// The step's heading at `level` (clamped to 2..=6): a focus target (`tabindex="-1"`) described by the step label.
fn step_heading(level: u8, id: String, step_id: String, text: String) -> Element {
    let class = "questionnaire-title";
    match level.clamp(2, 6) {
        2 => rsx! { h2 { id, class, tabindex: "-1", aria_describedby: step_id, "{text}" } },
        3 => rsx! { h3 { id, class, tabindex: "-1", aria_describedby: step_id, "{text}" } },
        4 => rsx! { h4 { id, class, tabindex: "-1", aria_describedby: step_id, "{text}" } },
        5 => rsx! { h5 { id, class, tabindex: "-1", aria_describedby: step_id, "{text}" } },
        _ => rsx! { h6 { id, class, tabindex: "-1", aria_describedby: step_id, "{text}" } },
    }
}

/// Moves focus to the element with `id` once the new step is drawn.
fn focus_later(id: &str) {
    document::eval(&format!(
        "requestAnimationFrame(() => {{ const el = document.getElementById({id:?}); if (el) el.focus(); }})"
    ));
}

/// Multi-step questions with a review, such as `Questionnaire { label: "Project setup", questions: vec![
/// Question::single("language", "Which language?", options).with_other("Something else")], onsubmit: move |answers|
/// save(answers) }`.
///
/// A form named by `label`, one question per step, then a review step. Each step shows "Step 2 of 4" and a
/// [`Progress`](super::Progress) bar, the question as a heading (`heading_level`, 2 by default, clamped to 2..=6) and
/// its choices: a [`RadioGroup`](super::RadioGroup) for [`QuestionKind::Single`], a named group of
/// [`Checkbox`](super::Checkbox)es for [`QuestionKind::Multiple`]. With [`Question::with_other`] a last "Other"
/// option opens a [`Field`](super::Field) for a written answer, and Enter there goes on. Next (the form's submit
/// button) checks the step: with nothing chosen, or Other chosen and left blank, it stays and says why in a polite
/// live region. Back returns a step. The review lists each question with its answer and an Edit button that returns
/// to it; after an edit, Next goes straight back to the review. Submit hands every [`Answer`] to `onsubmit`, in
/// question order, and the form then says it was sent (`done_text`, a status that takes focus). On every step change
/// focus moves to the new heading, so a screen reader reads the question and its step. The answers are held inside
/// the component, one per question as the questions were when it first rendered. Every button is 44px; colours come from tokens; the progress bar holds still for reduced motion.
#[component]
pub fn Questionnaire(
    questions: Vec<Question>,
    #[props(into, default = "Questions".to_string())] label: String,
    #[props(default = 2)] heading_level: u8,
    #[props(into, default = "Review your answers".to_string())] review_title: String,
    #[props(into, default = "Submit".to_string())] submit_label: String,
    #[props(into, default = "Your answers were sent.".to_string())] done_text: String,
    #[props(default)] id: String,
    #[props(default)] onsubmit: EventHandler<Vec<Answer>>,
) -> Element {
    let base = if id.is_empty() { format!("questionnaire-{}", dioxus::core::current_scope_id().0) } else { id };
    let mut answers = use_signal(|| questions.iter().map(Answer::for_question).collect::<Vec<_>>());
    let mut step = use_signal(|| 0usize);
    let mut editing = use_signal(|| false);
    let mut problem = use_signal(|| None::<&'static str>);
    let mut sent = use_signal(|| false);
    let count = questions.len();
    let total = count + 1;
    let at = step().min(count);
    let step_id = format!("{base}-step");
    let heading_id = format!("{base}-heading");
    let done_id = format!("{base}-done");
    let step_label = questionnaire_step_label(at, total);
    let question = questions.get(at).cloned();
    let answer = answers.read().get(at).cloned().unwrap_or_default();
    let next_label = if editing() { "Back to the review" } else { "Next" };
    let submit = {
        let questions = questions.clone();
        let heading_id = heading_id.clone();
        let done_id = done_id.clone();
        move |e: FormEvent| {
            e.prevent_default();
            let at = step().min(count);
            if at == count {
                if !sent() {
                    onsubmit.call(answers());
                    sent.set(true);
                    focus_later(&done_id);
                }
                return;
            }
            let found = questions.get(at).zip(answers.read().get(at)).and_then(|(q, a)| answer_problem(q, a));
            problem.set(found);
            if found.is_none() {
                step.set(if editing() { count } else { at + 1 });
                editing.set(false);
                focus_later(&heading_id);
            }
        }
    };
    rsx! {
        form { class: "questionnaire", id: "{base}", aria_label: "{label}", novalidate: true, onsubmit: submit,
            div { class: "questionnaire-head",
                p { class: "questionnaire-step", id: "{step_id}", "{step_label}" }
                super::Progress { value: (at + 1) as f64, max: total as f64, label: format!("{label} progress") }
            }
            match question {
                Some(q) => rsx! {
                    {step_heading(heading_level, heading_id.clone(), step_id.clone(), q.title.clone())}
                    if !q.description.is_empty() {
                        p { class: "questionnaire-description", "{q.description}" }
                    }
                    QuestionStep { base: base.clone(), heading_id: heading_id.clone(), question: q, answer, onchange: move |a: Answer| {
                        if let Some(slot) = answers.write().get_mut(at) {
                            *slot = a;
                        }
                        problem.set(None);
                    } }
                },
                None => rsx! {
                    {step_heading(heading_level, heading_id.clone(), step_id.clone(), review_title.clone())}
                    dl { class: "questionnaire-review",
                        for (i, q) in questions.iter().enumerate() {
                            div { key: "{q.id}", class: "questionnaire-review-row",
                                dt { "{q.title}" }
                                dd {
                                    span { "{answers.read().get(i).map(|a| answer_summary(q, a)).unwrap_or_default()}" }
                                    if !sent() {
                                        button {
                                            class: "questionnaire-edit",
                                            r#type: "button",
                                            aria_label: "Edit: {q.title}",
                                            onclick: {
                                                let heading_id = heading_id.clone();
                                                move |_| {
                                                    step.set(i);
                                                    editing.set(true);
                                                    focus_later(&heading_id);
                                                }
                                            },
                                            "Edit"
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
            }
            p { class: "questionnaire-error", aria_live: "polite", {problem().unwrap_or_default()} }
            if sent() {
                p { class: "questionnaire-done", id: "{done_id}", role: "status", tabindex: "-1", "{done_text}" }
            } else {
                div { class: "questionnaire-actions",
                    if at > 0 {
                        super::Button { onclick: {
                            let heading_id = heading_id.clone();
                            move |_| {
                                step.set(at - 1);
                                problem.set(None);
                                focus_later(&heading_id);
                            }
                        }, "Back" }
                    }
                    super::Button { variant: super::ButtonVariant::Primary, submit: true,
                        if at == count { "{submit_label}" } else { "{next_label}" }
                    }
                }
            }
        }
    }
}

/// The choices of one question: a radio group or a group of checkboxes, and the Other text box while Other is chosen.
#[component]
fn QuestionStep(base: String, heading_id: String, question: Question, answer: Answer, onchange: EventHandler<Answer>) -> Element {
    let other_chosen = answer.other.is_some();
    let other_text = answer.other.clone().unwrap_or_default();
    let mut options = question.options.clone();
    if let Some(other) = &question.other {
        options.push(SelectOption::new(OTHER_VALUE, other.clone()));
    }
    let field_label = question.other.clone().map(|o| format!("{o}: your answer")).unwrap_or_default();
    rsx! {
        match question.kind {
            QuestionKind::Single => rsx! {
                super::RadioGroup {
                    label: question.title.clone(),
                    options,
                    value: if other_chosen { OTHER_VALUE.to_string() } else { answer.choices.first().cloned().unwrap_or_default() },
                    onchange: {
                        let answer = answer.clone();
                        move |v: String| {
                            let mut a = answer.clone();
                            choose_single(&mut a, &v);
                            onchange.call(a);
                        }
                    },
                }
            },
            QuestionKind::Multiple => rsx! {
                div { class: "questionnaire-choices", role: "group", aria_labelledby: "{heading_id}",
                    for option in options {
                        super::Checkbox {
                            key: "{option.value}",
                            label: option.label.clone(),
                            checked: if option.value == OTHER_VALUE { other_chosen } else { answer.choices.contains(&option.value) },
                            onchange: {
                                let answer = answer.clone();
                                let value = option.value.clone();
                                move |_| {
                                    let mut a = answer.clone();
                                    toggle_choice(&mut a, &value);
                                    onchange.call(a);
                                }
                            },
                        }
                    }
                }
            },
        }
        if other_chosen {
            div { class: "questionnaire-other",
                super::Field {
                    label: field_label,
                    id: format!("{base}-other"),
                    value: other_text,
                    oninput: {
                        let answer = answer.clone();
                        move |text: String| {
                            let mut a = answer.clone();
                            a.other = Some(text);
                            onchange.call(a);
                        }
                    },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    fn opts(pairs: &[(&str, &str)]) -> Vec<SelectOption> {
        pairs.iter().map(|(v, l)| SelectOption::new(*v, *l)).collect()
    }

    fn language() -> Question {
        Question::single("language", "Which language?", opts(&[("rust", "Rust"), ("ts", "TypeScript")])).with_other("Something else")
    }

    fn features() -> Question {
        Question::multiple("features", "Which features?", opts(&[("tests", "Tests"), ("ci", "CI"), ("docs", "Docs")]))
            .description("Pick any number.")
            .with_other("Other")
    }

    #[test]
    fn the_step_label_counts_from_one_and_stays_in_range() {
        assert_eq!(questionnaire_step_label(0, 4), "Step 1 of 4");
        assert_eq!(questionnaire_step_label(3, 4), "Step 4 of 4");
        assert_eq!(questionnaire_step_label(9, 4), "Step 4 of 4", "past the end is the last step");
        assert_eq!(questionnaire_step_label(0, 0), "Step 1 of 1", "there is always the review");
    }

    #[test]
    fn a_single_choice_replaces_the_last_and_other_clears_the_options() {
        let mut a = Answer::for_question(&language());
        assert_eq!(a, Answer { question: "language".into(), choices: vec![], other: None });
        choose_single(&mut a, "rust");
        choose_single(&mut a, "ts");
        assert_eq!((a.choices.clone(), a.other.clone()), (vec!["ts".to_string()], None));
        choose_single(&mut a, OTHER_VALUE);
        assert_eq!((a.choices.clone(), a.other.clone()), (vec![], Some(String::new())));
        a.other = Some("Zig".into());
        choose_single(&mut a, OTHER_VALUE);
        assert_eq!(a.other.as_deref(), Some("Zig"), "choosing Other again keeps its text");
        choose_single(&mut a, "rust");
        assert_eq!((a.choices.clone(), a.other.clone()), (vec!["rust".to_string()], None));
    }

    #[test]
    fn a_multiple_choice_toggles_each_option_and_other_on_its_own() {
        let mut a = Answer::for_question(&features());
        toggle_choice(&mut a, "ci");
        toggle_choice(&mut a, "tests");
        toggle_choice(&mut a, OTHER_VALUE);
        assert_eq!((a.choices.clone(), a.other.clone()), (vec!["ci".to_string(), "tests".to_string()], Some(String::new())));
        toggle_choice(&mut a, "ci");
        toggle_choice(&mut a, OTHER_VALUE);
        assert_eq!((a.choices.clone(), a.other.clone()), (vec!["tests".to_string()], None));
    }

    #[test]
    fn an_answer_needs_a_choice_and_other_needs_its_text() {
        let q = language();
        let mut a = Answer::for_question(&q);
        assert_eq!(answer_problem(&q, &a), Some("Choose an answer to go on."));
        choose_single(&mut a, OTHER_VALUE);
        assert_eq!(answer_problem(&q, &a), Some("Write your answer, or choose another option."));
        a.other = Some("   ".into());
        assert!(answer_problem(&q, &a).is_some(), "blank text is no answer");
        a.other = Some("Zig".into());
        assert_eq!(answer_problem(&q, &a), None);
        choose_single(&mut a, "rust");
        assert_eq!(answer_problem(&q, &a), None);
    }

    #[test]
    fn the_summary_lists_labels_in_option_order_then_other() {
        let q = features();
        let mut a = Answer::for_question(&q);
        assert_eq!(answer_summary(&q, &a), "No answer");
        toggle_choice(&mut a, "docs");
        toggle_choice(&mut a, "tests");
        assert_eq!(answer_summary(&q, &a), "Tests, Docs");
        a.other = Some("  Benchmarks ".into());
        assert_eq!(answer_summary(&q, &a), "Tests, Docs, Other: Benchmarks");
        a.choices.push("gone".into());
        assert_eq!(answer_summary(&q, &a), "Tests, Docs, Other: Benchmarks", "a value that is no option is left out");
    }

    fn app() -> Element {
        rsx! { Questionnaire { id: "q", label: "Project setup", questions: vec![language(), features()] } }
    }

    #[test]
    fn the_first_step_shows_its_progress_heading_and_radio_group() {
        let html = render(app);
        assert!(html.contains(r#"<form class="questionnaire" id="q" aria-label="Project setup" novalidate"#), "{html}");
        assert!(html.contains(r#"<p class="questionnaire-step" id="q-step">Step 1 of 3</p>"#), "{html}");
        assert!(html.contains(r#"role="progressbar" aria-label="Project setup progress" aria-valuemin="0" aria-valuemax="3" aria-valuenow="1""#), "{html}");
        assert!(html.contains(r#"<h2 id="q-heading" class="questionnaire-title" tabindex="-1" aria-describedby="q-step">Which language?</h2>"#), "{html}");
        assert!(html.contains(r#"role="radiogroup" aria-label="Which language?""#), "{html}");
        assert_eq!(html.matches(r#"role="radio""#).count(), 3, "two options and Other: {html}");
        assert!(html.contains(">Something else<"), "{html}");
        assert!(!html.contains(r#"class="field""#), "the Other text box shows only once Other is chosen: {html}");
        assert!(html.contains(r#"<p class="questionnaire-error" aria-live="polite"></p>"#), "{html}");
        assert!(!html.contains(">Back<"), "nothing to go back to: {html}");
        assert!(html.contains(r#"type="submit""#) && html.contains(">Next<"), "Next is the form's submit, so Enter in Other goes on: {html}");
    }

    #[test]
    fn a_heading_level_is_clamped_to_h2_through_h6() {
        fn deep() -> Element {
            rsx! { Questionnaire { heading_level: 9, questions: vec![language()] } }
        }
        let html = render(deep);
        assert!(html.contains("<h6 id=") && html.contains(r#"aria-label="Questions""#), "{html}");
    }

    #[test]
    fn with_no_questions_it_opens_on_the_review() {
        fn empty() -> Element {
            rsx! { Questionnaire { questions: vec![] } }
        }
        let html = render(empty);
        assert!(html.contains(">Step 1 of 1<") && html.contains(">Review your answers</h2>") && html.contains(">Submit<"), "{html}");
    }

    /// The lengths the questionnaire may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 3] = [
        "1px",  // the card's border
        "2px",  // the heading's focus ring, as wide as the page's own
        "44px", // the Edit buttons, touch targets
    ];

    #[test]
    fn it_is_drawn_from_tokens_phone_first_with_44px_targets() {
        let css = crate::styles::css_section("Questionnaire");
        crate::styles::assert_tokens_only(css, &OWN_LENGTHS);
        assert!(css.contains("min-height: 44px"), "{css}");
        assert!(css.contains(".questionnaire-title:focus-visible"), "the heading takes focus on a step change: {css}");
        let reduced = css.split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion rule");
        assert!(reduced.contains("transition: none"), "{reduced}");
    }
}
