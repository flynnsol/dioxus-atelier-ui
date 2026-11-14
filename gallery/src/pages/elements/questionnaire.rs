use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"aria-label="Project setup progress""#;

pub const SNIPPET: &str = r#"Questionnaire {
    label: "Project setup",   // names the form and its progress bar
    questions: vec![
        Question::single("language", "Which language is the project in?", vec![
            SelectOption::new("rust", "Rust"),
            SelectOption::new("ts", "TypeScript"),
        ])
        .with_other("Something else"),   // a last option with a text box of its own
        Question::multiple("checks", "Which checks should run?", vec![
            SelectOption::new("tests", "Tests"),
            SelectOption::new("lint", "Lint"),
        ])
        .description("Pick any number."),
    ],
    onsubmit: move |answers: Vec<Answer>| save(answers),   // one Answer per question, in order
}
// Next checks the step; the review lists each answer with an Edit button."#;

/// The demo's three questions.
pub(crate) fn questions() -> Vec<Question> {
    let options = |pairs: &[(&str, &str)]| pairs.iter().map(|(v, l)| SelectOption::new(*v, *l)).collect::<Vec<_>>();
    vec![
        Question::single("language", "Which language is the project in?", options(&[("rust", "Rust"), ("ts", "TypeScript"), ("python", "Python")]))
            .with_other("Something else"),
        Question::multiple("checks", "Which checks should run?", options(&[("tests", "Tests"), ("lint", "Lint"), ("format", "Format")]))
            .description("Pick any number.")
            .with_other("Other"),
        Question::single("licence", "Which licence?", options(&[("mit", "MIT"), ("apache", "Apache-2.0")])),
    ]
}

/// The answers as one line: `question=choice+choice` (and `other:text`), separated by semicolons.
pub(crate) fn sent_line(answers: &[Answer]) -> String {
    answers
        .iter()
        .map(|a| {
            let mut values = a.choices.clone();
            values.extend(a.other.iter().map(|t| format!("other:{t}")));   // already trimmed by the Questionnaire
            format!("{}={}", a.question, values.join("+"))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn demo() -> Element {
    rsx! { QuestionnaireDemo {} }
}

/// A project setup questionnaire; what it sends is shown under it.
#[component]
fn QuestionnaireDemo() -> Element {
    let mut sent = use_signal(String::new);
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: 36rem;",
            Questionnaire { id: "questionnaire-demo", label: "Project setup", questions: questions(), onsubmit: move |answers: Vec<Answer>| sent.set(sent_line(&answers)) }
            if !sent().is_empty() {
                p { id: "questionnaire-sent", style: "margin: 0; color: var(--color-text-muted); font-size: var(--text-small);", "Sent: {sent}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::render_at;

    #[test]
    fn the_sent_line_lists_each_answer_and_its_other_text() {
        let answers = vec![
            Answer { question: "language".into(), choices: vec![], other: Some("Zig".into()) },
            Answer { question: "checks".into(), choices: vec!["tests".into(), "lint".into()], other: None },
        ];
        assert_eq!(sent_line(&answers), "language=other:Zig; checks=tests+lint");
        assert_eq!(questions().len(), 3);
    }

    #[test]
    fn its_page_opens_on_the_first_question_like_its_example() {
        let html = render_at("/elements/questionnaire");
        assert!(html.contains(">Step 1 of 4<") && html.contains(">Which language is the project in?</h2>"), "{html}");
        for text in ["Questionnaire {", "Question::single", "Question::multiple", ".with_other(", ".description(", "onsubmit:", "Vec<Answer>"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
