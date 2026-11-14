use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<textarea class="prompt-input-field" id="prompt""#;

pub const SNIPPET: &str = r#"let mut draft = use_signal(String::new);
PromptInput {
    id: "prompt",
    label: "Message the assistant",   // names the box; the button is named by send_label ("Send")
    placeholder: "Ask anything",
    value: draft(),
    onchange: move |t| draft.set(t),
    onsubmit: move |t: String| { send(t); draft.set(String::new()); },   // trimmed; never blank
    max_rows: 6,   // grows one row per line, then scrolls
}   // Enter sends, Shift+Enter adds a line, Enter while composing (IME) only confirms the word"#;

pub fn demo() -> Element {
    rsx! { PromptInputDemo {} }
}

/// A prompt input that adds what you send above it.
#[component]
fn PromptInputDemo() -> Element {
    let mut draft = use_signal(String::new);
    let mut sent = use_signal(Vec::<String>::new);
    rsx! {
        div {
            p { class: "muted", "Enter while an input method is composing only confirms the word. Blank text is never sent; the send button is a 44px target." }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
                for (i, text) in sent().into_iter().enumerate() {
                    Message { key: "{i}", "{text}" }
                }
                PromptInput {
                    id: "prompt",
                    label: "Message the assistant",
                    placeholder: "Ask anything",
                    value: draft(),
                    onchange: move |t| draft.set(t),
                    onsubmit: move |t: String| { sent.write().push(t); draft.set(String::new()); },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_prompt_input_that_matches_its_example() {
        let html = render_at("/elements/prompt-input");
        assert!(html.contains(r#"<div class="prompt-input" id="prompt-wrap">"#), "{html}");
        assert!(html.contains(r#"<textarea class="prompt-input-field" id="prompt" rows="1""#), "{html}");
        assert!(html.contains(r#"aria-label="Message the assistant""#), "{html}");
        for text in ["PromptInput {", "onchange", "onsubmit", "max_rows", "placeholder"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
