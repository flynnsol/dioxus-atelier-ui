use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="confirmation-title">Run this command?</h2>"#;

pub const SNIPPET: &str = r#"Confirmation {
    title: "Run this command?",   // names the group
    heading_level: Some(2),        // and shows it as an h2; a p when left out
    allow_always: true,            // adds "Always allow" between Deny and Approve
    // default_action: Some(ConfirmationDecision::Deny),   // what Enter on the group does; nothing by default
    // destructive: true,   // Approve in the danger colour, and no button filled unless there is a default
    ondecide: move |d: ConfirmationDecision| reply(d),   // once; the buttons then do nothing
    p { "The agent wants to run this in the project folder:" }
    pre { code { "cargo clean && cargo build --release" } }
}
// Deny comes first from the keyboard and Escape denies; the decision is announced once."#;

/// What the demo says the agent was told.
pub(crate) fn told(decision: Option<ConfirmationDecision>) -> &'static str {
    match decision {
        None => "The agent is waiting.",
        Some(ConfirmationDecision::Approve) => "The agent may run it this once.",
        Some(ConfirmationDecision::AlwaysAllow) => "The agent may run commands like it from now on.",
        Some(ConfirmationDecision::Deny) => "The agent will not run it.",
    }
}

pub fn demo() -> Element {
    rsx! { ConfirmationDemo {} }
}

/// A command waiting for approval, and a button that asks again.
#[component]
fn ConfirmationDemo() -> Element {
    let mut decision = use_signal(|| None::<ConfirmationDecision>);
    let mut round = use_signal(|| 0u32);
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: 36rem;",
            // Keyed by the round, so "Ask again" draws a new, undecided prompt.
            for r in std::iter::once(round()) {
                div { key: "{r}", id: "confirmation-demo",
                    Confirmation {
                        title: "Run this command?",
                        heading_level: 2,
                        allow_always: true,
                        ondecide: move |d| decision.set(Some(d)),
                        p { "The agent wants to run this in the project folder:" }
                        pre { code { "cargo clean && cargo build --release" } }
                    }
                }
            }
            div { class: "element-row",
                p { id: "confirmation-told", style: "margin: 0; color: var(--color-text-muted); font-size: var(--text-small);", "{told(decision())}" }
                Button { id: "confirmation-again", size: ButtonSize::Small, variant: ButtonVariant::Ghost, disabled: decision().is_none(),
                    onclick: move |_| {
                        decision.set(None);
                        round += 1;
                    },
                    "Ask again"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::render_at;

    #[test]
    fn the_demo_says_what_the_agent_was_told() {
        assert_eq!(told(None), "The agent is waiting.");
        assert_eq!(told(Some(ConfirmationDecision::Deny)), "The agent will not run it.");
    }

    #[test]
    fn its_page_shows_a_pending_command_like_its_example() {
        let html = render_at("/elements/confirmation");
        assert!(html.contains(r#"data-state="pending""#) && html.contains(">Always allow<") && html.contains("cargo clean"), "{html}");
        for text in ["Confirmation {", "title:", "allow_always: true", "default_action:", "ondecide:", "ConfirmationDecision"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
