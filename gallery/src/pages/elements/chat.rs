//! Chat: not a component but a whole conversation composed from the conversation components, so it is a
//! `Composition` entry in the registry (see `EntryKind`).

use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="chat-demo" role="region""#;

pub const SNIPPET: &str = r#"let mut draft = use_signal(String::new);
let mut turns = use_signal(Vec::<(String, String)>::new);   // (prompt, the reply so far)
let mut streaming = use_signal(|| false);                    // true while the newest reply arrives
let mut send = move |prompt: String| {
    turns.write().push((prompt, String::new()));
    draft.set(String::new());
    streaming.set(true);   // then append the reply's words as they arrive, and set it false at the end
};
MessageScroller { id: "chat", label: "Conversation with Atelier", max_height: "40rem",   // follows the newest text
    Message { time: "09:40",
        p { "The wasm build fails on CI. The log is attached." }
        Attachments { label: "Attached files", Attachment { name: "build.log", size: 18_432 } }
    }
    Message { role: MessageRole::Assistant, author: "Atelier", time: "09:41",
        Reasoning { "The log stops at the wasm step..." }   // closed and labelled Thought once done
        ToolCall { name: "read_file", state: ToolCallState::Done, input: "build.log", output: "error[E0463]: ..." }
        p {
            "The runner has no wasm32 target"
            InlineCitation { index: 1, title: "rustup: cross-compilation", href: "https://rust-lang.github.io/rustup/cross-compilation.html" }
            ". Add it before the build:"
        }
        CodeBlock { language: "Shell", code: "rustup target add wasm32-unknown-unknown" }
        Sources { items: vec![Source::new("rustup: cross-compilation", "https://rust-lang.github.io/rustup/cross-compilation.html")] }
    }
    for (i, (prompt, reply)) in turns().into_iter().enumerate() {
        Message { key: "you-{i}", "{prompt}" }
        Message { key: "reply-{i}", role: MessageRole::Assistant, author: "Atelier",
            p { Streaming { active: streaming() && i + 1 == turns().len(), "{reply}" } }   // a caret while it arrives
        }
    }
}
Suggestions { label: "Try asking", items: vec!["How do I add the target in CI?".into()], onselect: send }
PromptInput { id: "chat-prompt", label: "Message Atelier", value: draft(), onchange: move |t| draft.set(t), onsubmit: move |t| send(t) }"#;

/// The prompts offered under the conversation, each with its canned reply.
const REPLIES: [(&str, &str); 3] = [
    (
        "How do I add the target in CI?",
        "Add a step before the build that runs rustup target add wasm32-unknown-unknown. Most CI images cache the toolchain, so it only downloads once.",
    ),
    ("Will this slow the build down?", "Barely. The target is about thirty megabytes and is cached after the first run, so later builds skip the download."),
    ("Summarise the fix", "The runner lacked the wasm32 target. Installing it with rustup before the build fixes the failure."),
];

/// The reply to anything typed that is not one of the offered prompts.
const FALLBACK: &str = "This is a demo with a few canned replies, so try one of the suggestions under the conversation.";

/// The canned reply to `prompt`: its own for an offered prompt (case and outer spaces aside), else the fallback.
fn reply_to(prompt: &str) -> &'static str {
    REPLIES.iter().find(|(p, _)| p.eq_ignore_ascii_case(prompt.trim())).map_or(FALLBACK, |(_, r)| r)
}

/// How many words `text` has, so a reply knows when it has all arrived.
fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// The first `n` words of `text`, as they stand in it, for a reply that streams in a word at a time.
fn first_words(text: &str, n: usize) -> &str {
    if n == 0 {
        return "";
    }
    let mut seen = 0;
    let mut in_word = false;
    for (i, c) in text.char_indices() {
        if c.is_whitespace() {
            if in_word {
                seen += 1;
                if seen == n {
                    return &text[..i];
                }
            }
            in_word = false;
        } else {
            in_word = true;
        }
    }
    text
}

/// One exchange after the opening one: what was asked and how many words of the reply have arrived.
#[derive(Clone, PartialEq)]
struct Turn {
    prompt: String,
    reply: &'static str,
    shown: usize,
}

impl Turn {
    fn streaming(&self) -> bool {
        self.shown < word_count(self.reply)
    }
}

pub fn demo() -> Element {
    rsx! { ChatDemo {} }
}

/// A conversation about a failing build: the person's question with the log attached, then a reply that thought,
/// read the log with a tool, cites a source and gives the fix as code. A suggestion or the prompt box asks more, and
/// each new reply streams in a word at a time, followed by the caret.
#[component]
fn ChatDemo() -> Element {
    let mut turns = use_signal(Vec::<Turn>::new);
    let mut draft = use_signal(String::new);
    // Bumped by each send, so a reply's words stop arriving once a newer prompt is sent.
    let mut run = use_signal(|| 0usize);
    let send = move |prompt: String| {
        let mut list = turns.write();
        // A new prompt finishes the reply still arriving at once.
        if let Some(last) = list.last_mut() {
            last.shown = word_count(last.reply);
        }
        list.push(Turn { reply: reply_to(&prompt), prompt, shown: 0 });
        drop(list);
        draft.set(String::new());
        run += 1;
        let this = *run.peek();
        spawn(async move {
            loop {
                let ticked = document::eval("await new Promise((r) => setTimeout(r, 50)); dioxus.send(true);").recv::<bool>().await.is_ok();
                if *run.peek() != this {
                    break;
                }
                let mut list = turns.write();
                let Some(last) = list.last_mut() else { break };
                // No timer (the script failed or the page is going away): show the whole reply and stop, rather than
                // spin through the words with no wait.
                if !ticked {
                    last.shown = word_count(last.reply);
                    break;
                }
                last.shown += 1;
                if !last.streaming() {
                    break;
                }
            }
        });
    };
    let cross = "https://rust-lang.github.io/rustup/cross-compilation.html";
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: 44rem;",
            p { class: "muted", style: "margin: 0;", "A fake conversation built only from the conversation components. Ask with a suggestion or the box below and the reply streams in." }
            MessageScroller { id: "chat-demo", label: "Conversation with Atelier", max_height: "40rem",
                Message { time: "09:40", datetime: "2026-11-14T09:40",
                    p { "The wasm build fails on CI. The log is attached." }
                    Attachments { label: "Attached files", Attachment { name: "build.log", size: 18_432 } }
                }
                Message { role: MessageRole::Assistant, author: "Atelier", time: "09:41", datetime: "2026-11-14T09:41",
                    div { style: "display: grid; gap: var(--space-3);",
                        Reasoning { "The log stops at the wasm step with a missing core crate, so the target is probably not installed on the runner." }
                        ToolCall { name: "read_file", state: ToolCallState::Done, input: "build.log", output: "error[E0463]: can't find crate for `core`\n  = note: the wasm32-unknown-unknown target may not be installed" }
                        p { style: "margin: 0;",
                            "The runner has no wasm32 "
                            span { style: "white-space: nowrap;",
                                "target"
                                InlineCitation { index: 1, title: "rustup: cross-compilation", href: cross, id: "chat-demo-cite-1" }
                                "."
                            }
                            " Add it before the build:"
                        }
                        CodeBlock { language: "Shell", code: "rustup target add wasm32-unknown-unknown", id: "chat-demo-code" }
                        Sources { id: "chat-demo-sources", items: vec![Source::new("rustup: cross-compilation", cross), Source::new("Dioxus: building for the web", "https://dioxuslabs.com/learn")] }
                    }
                }
                for (i, turn) in turns().into_iter().enumerate() {
                    ChatTurn { key: "{i}", turn }
                }
            }
            Suggestions { label: "Try asking", id: "chat-demo-suggestions", items: REPLIES.map(|(p, _)| p.to_string()).to_vec(), onselect: send }
            PromptInput {
                id: "chat-demo-prompt",
                label: "Message Atelier",
                placeholder: "Ask about the build",
                value: draft(),
                onchange: move |t| draft.set(t),
                onsubmit: send,
            }
        }
    }
}

/// A later exchange: the prompt, then the reply so far with the caret while it arrives.
#[component]
fn ChatTurn(turn: Turn) -> Element {
    rsx! {
        Message { "{turn.prompt}" }
        Message { role: MessageRole::Assistant, author: "Atelier",
            p { Streaming { active: turn.streaming(), "{first_words(turn.reply, turn.shown)}" } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::elements::demo_html;

    #[test]
    fn an_offered_prompt_gets_its_own_reply_and_anything_else_the_fallback() {
        for (prompt, reply) in REPLIES {
            assert_eq!(reply_to(prompt), reply);
        }
        assert_eq!(reply_to("  summarise THE fix "), REPLIES[2].1);
        assert_eq!(reply_to("Hello"), FALLBACK);
    }

    #[test]
    fn a_reply_arrives_a_word_at_a_time_as_written() {
        assert_eq!(word_count("Add  a step\nnow."), 4);
        assert_eq!(first_words("Add  a step\nnow.", 0), "");
        assert_eq!(first_words("Add  a step\nnow.", 1), "Add");
        assert_eq!(first_words("Add  a step\nnow.", 3), "Add  a step");
        assert_eq!(first_words("Add  a step\nnow.", 4), "Add  a step\nnow.");
        assert_eq!(first_words("Add a step", 9), "Add a step");
        assert_eq!(first_words("Café au lait", 1), "Café", "cut at a character boundary");
        let turn = Turn { prompt: "Hi".into(), reply: FALLBACK, shown: word_count(FALLBACK) };
        assert!(!turn.streaming());
        assert!(Turn { shown: 0, ..turn }.streaming());
    }

    #[test]
    fn the_demo_composes_every_conversation_component() {
        let demo = demo_html("chat");
        for part in [
            r#"id="chat-demo" role="region" aria-label="Conversation with Atelier""#,
            r#"<article class="message message--user" aria-label="You">"#,
            r#"<article class="message message--assistant" aria-label="Atelier">"#,
            r#"class="attachments" role="list" aria-label="Attached files""#,
            r#"class="tool-call tool-call--done"#,
            r#"class="citation" id="chat-demo-cite-1""#,
            r#"id="chat-demo-sources""#,
            r#"id="chat-demo-prompt""#,
            r#"role="group" aria-label="Try asking" id="chat-demo-suggestions""#,
            "reasoning",
            "code-block",
        ] {
            assert!(demo.contains(part), "the demo has no {part}: {demo}");
        }
        for (prompt, _) in REPLIES {
            assert!(demo.contains(&format!(">{prompt}</button>")), "{prompt}: {demo}");
        }
        assert!(SNIPPET.contains("Streaming {") && SNIPPET.contains("let mut turns") && SNIPPET.contains("let mut draft"));
    }
}
