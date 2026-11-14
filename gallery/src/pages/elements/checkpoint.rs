use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<span class="checkpoint-label" id="checkpoint-demo-3-label">Plan agreed</span>"#;

pub const SNIPPET: &str = r#"let mut asking = use_signal(|| false);

MessageScroller { id: "chat", label: "Conversation",
    Message { role: MessageRole::User, "Plan the CSV import." }
    Checkpoint {
        label: "Plan agreed",
        timestamp: "10:42",              // shown as a <time>
        datetime: "2026-11-14T10:42",    // its datetime attribute
        current: false,                  // true: says "Current" and has no Restore button
        onrestore: move |_| asking.set(true),
    }
    // Ask first: Checkpoint has no confirmation of its own, so show a Confirmation from onrestore. When it goes,
    // move focus to the checkpoint (focusable by script) or back to its Restore button.
    if asking() {
        Confirmation { title: "Restore to Plan agreed?", ondecide: move |d| restore_and_refocus(d),
            "The messages after it are removed." }
    }
}"#;

/// The demo conversation: messages with checkpoints between them.
#[derive(Clone, Copy, PartialEq)]
enum Item {
    Msg(MessageRole, &'static str),
    Mark(&'static str, &'static str),
}

const ITEMS: [Item; 8] = [
    Item::Msg(MessageRole::User, "Plan the CSV import: read, validate, then write in batches."),
    Item::Mark("Started", "10:31"),
    Item::Msg(MessageRole::Assistant, "Three steps: a streaming reader, a schema check, and batched inserts of 500 rows."),
    Item::Mark("Plan agreed", "10:42"),
    Item::Msg(MessageRole::User, "Write the reader first."),
    Item::Msg(MessageRole::Assistant, "Done: src/import/reader.rs reads quoted fields and CRLF line endings."),
    Item::Mark("Reader written", "10:58"),
    Item::Msg(MessageRole::User, "Now the schema check."),
];

pub fn demo() -> Element {
    rsx! { CheckpointDemo {} }
}

/// A conversation with three checkpoints, the newest current. Restore asks with a Confirmation, then cuts the
/// conversation back to that checkpoint, which becomes the current one.
#[component]
fn CheckpointDemo() -> Element {
    let mut kept = use_signal(|| ITEMS.len());
    let mut asking = use_signal(|| None::<usize>);
    let mut status = use_signal(String::new);
    let shown = kept();
    let latest = ITEMS[..shown].iter().rposition(|i| matches!(i, Item::Mark(..)));
    rsx! {
        div { style: "display: grid; gap: var(--space-3); max-width: 40rem;",
            MessageScroller { id: "checkpoint-chat", label: "Conversation", max_height: "28rem",
                div { style: "display: grid; gap: var(--space-3);",
                    for (i, item) in ITEMS[..shown].iter().copied().enumerate() {
                        match item {
                            Item::Msg(role, text) => rsx! {
                                Message { key: "{i}", role, "{text}" }
                            },
                            Item::Mark(label, time) => rsx! {
                                div { key: "{i}", style: "display: grid; gap: var(--space-2);",
                                    Checkpoint {
                                        id: "checkpoint-demo-{i}",
                                        label,
                                        timestamp: time,
                                        datetime: "2026-11-14T{time}",
                                        current: latest == Some(i),
                                        onrestore: move |_| asking.set(Some(i)),
                                    }
                                    if asking() == Some(i) {
                                        Confirmation {
                                            id: "checkpoint-confirm",
                                            title: "Restore to {label}?",
                                            autofocus: true,
                                            ondecide: move |d: ConfirmationDecision| {
                                                asking.set(None);
                                                // The prompt goes, and its button with focus: put focus somewhere
                                                // stable, the restored checkpoint, or the Restore button on a denial.
                                                let target = if d == ConfirmationDecision::Approve {
                                                    kept.set(i + 1);
                                                    status.set(format!("Restored to {label}"));
                                                    format!("#checkpoint-demo-{i}")
                                                } else {
                                                    format!("#checkpoint-demo-{i} .checkpoint-restore")
                                                };
                                                document::eval(&format!("requestAnimationFrame(() => document.querySelector('{target}')?.focus())"));
                                            },
                                            "The messages after this checkpoint are removed."
                                        }
                                    }
                                }
                            },
                        }
                    }
                }
            }
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3);",
                Button {
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| {
                        kept.set(ITEMS.len());
                        asking.set(None);
                        status.set(String::new());
                    },
                    "Reset the conversation"
                }
                p { class: "muted", role: "status", style: "margin: 0;", "{status}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_past_checkpoints_and_the_current_one_in_a_conversation() {
        let html = render_at("/elements/checkpoint");
        assert!(html.contains(r#"id="checkpoint-chat" role="region""#), "{html}");
        assert_eq!(html.matches(r#"data-state="past""#).count(), 2, "{html}");
        assert!(html.contains(r#"<div class="checkpoint" id="checkpoint-demo-6" role="group" aria-labelledby="checkpoint-demo-6-label" tabindex="-1" data-state="current">"#), "{html}");
        assert!(html.contains(r#"aria-label="Restore Plan agreed">Restore</button>"#), "{html}");
        assert!(!html.contains(r#"id="checkpoint-confirm""#), "no prompt until Restore is pressed: {html}");
        for text in ["Checkpoint {", "label:", "timestamp:", "datetime:", "current:", "onrestore:", "Confirmation {"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
