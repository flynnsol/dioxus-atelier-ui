use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="transcript" role="region""#;

pub const SNIPPET: &str = r#"MessageScroller {
    id: "chat",                  // required: the follow and jump scripts find the region by it
    label: "Conversation",       // names the region for a screen reader
    max_height: "30rem",         // 20rem by default
    jump_label: "Newest",        // "Jump to latest" by default; the button is a 44px target
    threshold: 48.0,             // pixels from the bottom that still count as the bottom; 32 by default
    for m in messages() { Message { key: "{m.id}", role: m.role, "{m.text}" } }
}   // pinned while text streams; scroll up to release; under reduced motion the jump is instant"#;

pub fn demo() -> Element {
    rsx! { MessageScrollerDemo {} }
}

/// A pinned transcript with a button that adds replies.
#[component]
fn MessageScrollerDemo() -> Element {
    let mut replies = use_signal(|| 8usize);
    rsx! {
        div {
            p { class: "muted", "Scroll up and a 44px Jump to latest button appears; under reduced motion the jump is instant. Add replies to watch it follow." }
            div { style: "display: grid; gap: var(--space-3); max-width: 40rem;",
                MessageScroller { id: "transcript", label: "Conversation", max_height: "16rem",
                    for i in 0..replies() {
                        Message { key: "{i}", role: if i % 2 == 0 { MessageRole::User } else { MessageRole::Assistant }, "Message {i + 1} in a long conversation." }
                    }
                }
                div { Button { variant: ButtonVariant::Secondary, onclick: move |_| replies += 1, "Add a reply" } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_message_scroller_that_matches_its_example() {
        let html = render_at("/elements/message-scroller");
        assert!(html.contains(r#"<div class="message-scroller" id="transcript-wrap">"#), "{html}");
        assert!(html.contains(r#"id="transcript" role="region" aria-label="Conversation" tabindex="0" data-pinned="true""#), "{html}");
        assert!(html.contains(r#"<button class="message-scroller-jump" type="button" aria-controls="transcript" hidden"#), "{html}");
        for text in ["MessageScroller {", "id:", "label:", "max_height", "jump_label", "threshold"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
