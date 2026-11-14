use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<article class="message message--user" aria-label="You">"#;

pub const SNIPPET: &str = r#"Message { time: "09:41", "Can you summarise this thread?" }   // MessageRole::User is the default; read as "You"
Message { role: MessageRole::Assistant, "Of course." }   // with no author it is read as "Assistant"
Message { role: MessageRole::System, time: "09:42", "Model switched to Atelier Large." }   // a centred note, role="note"
Message {
    role: MessageRole::Assistant,
    author: "Atelier",   // names the article and shows above the text
    avatar: "",          // a picture src, or "" for initials; hidden from screen readers
    time: "09:41", datetime: "2026-11-11T09:41",
    actions_label: "Reply actions",   // names the group; "Message actions" by default
    actions: rsx! { Button { "Copy" } Button { "Retry" } Button { "Share" } },   // 44px each, after the text
    "Three people agreed to ship on Friday."
}"#;

pub fn demo() -> Element {
    rsx! { MessageDemo {} }
}

/// The three roles, then a reply with every part: author, avatar, time and actions.
#[component]
fn MessageDemo() -> Element {
    let mut done = use_signal(|| None::<&'static str>);
    rsx! {
        div {
            p { class: "muted", "Yours sit at the end and replies at the start. Each is an article named by its author, or by You and Assistant when there is none. A system turn is a centred note about the conversation itself." }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
                Message { "Can you summarise this thread?" }
                Message { role: MessageRole::Assistant, "Of course. Give me a moment to read it." }
                Message { role: MessageRole::System, time: "09:42", datetime: "2026-11-11T09:42", "Model switched to Atelier Large." }
            }
            h2 { class: "element-subtitle", "Every part" }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
                Message { time: "09:40", datetime: "2026-11-11T09:40", "Who agreed to ship on Friday?" }
                Message { role: MessageRole::Assistant, author: "Atelier", avatar: "", time: "09:41", datetime: "2026-11-11T09:41",
                    actions_label: "Reply actions",
                    actions: rsx! {
                        for action in ["Copy", "Retry", "Share"] {
                            Button { key: "{action}", variant: ButtonVariant::Ghost, size: ButtonSize::Small, onclick: move |_| done.set(Some(action)), "{action}" }
                        }
                    },
                    "Three people agreed to ship on Friday; one asked for more tests first."
                }
                p { class: "field-hint", role: "status",
                    if let Some(action) = done() { "Pressed {action}." } else { "The actions are a named group of 44px buttons." }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_every_role_and_a_full_message_with_actions() {
        let demo = demo_html("message");
        assert!(demo.contains(r#"<article class="message message--user" aria-label="You">"#), "{demo}");
        assert!(demo.contains(r#"<article class="message message--assistant" aria-label="Atelier">"#), "{demo}");
        assert!(demo.contains(r#"<time class="message-time" datetime="2026-11-11T09:41">09:41</time>"#), "{demo}");
        assert!(demo.contains(r#"<div class="message message--system" role="note" aria-label="System"><div class="bubble bubble--system">Model switched to Atelier Large.</div>"#), "{demo}");
        assert!(demo.contains(r#"<span class="message-avatar" aria-hidden="true">"#), "{demo}");
        assert!(demo.contains(r#"class="message-actions" role="group" aria-label="Reply actions""#), "{demo}");
        for action in ["Copy", "Retry", "Share"] {
            assert!(demo.contains(&format!(">{action}</button>")), "no {action}: {demo}");
        }
        for text in ["Message {", "MessageRole::Assistant", "MessageRole::System", "actions: rsx!", "actions_label", "avatar", "datetime"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
