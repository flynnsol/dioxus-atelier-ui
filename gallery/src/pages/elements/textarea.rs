use super::FORM_GRID;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="message-count""#;

pub const SNIPPET: &str = r#"const LIMIT: usize = 280;   // the page enforces it: Textarea has no limit of its own
let mut message = use_signal(String::new);
let mut summary = use_signal(String::new);
let count = message().chars().count();
let over = count > LIMIT;
// Spoken only at 20 left and at none left, not on every keystroke; past the limit the error speaks.
let notice = match LIMIT.checked_sub(count) { Some(0) => "No characters left.", Some(1..=20) => "20 characters or fewer left.", _ => "" };
label { r#for: "message", "Message" }
Textarea {
    id: "message",
    rows: 6,                             // the starting height; the reader can drag it taller
    placeholder: "What would you like to tell us?",
    value: message(),
    invalid: over,
    describedby: if over { "message-count message-error" } else { "message-count" },   // read on focus
    oninput: move |v: String| message.set(v),
}
p { id: "message-count", "{count} of {LIMIT} characters" }   // no aria-live: it changes on every key
Button { disabled: count == 0, onclick: move |_| message.set(String::new()), "Clear" }   // clears the box, typed or not
span { class: "sr-only", aria_live: "polite", "{notice}" }
p { id: "message-error", aria_live: "polite", if over { "Keep it to {LIMIT} characters." } }
label { r#for: "summary", "Summary" }   // 4 rows by default, and a 7rem floor: fewer rows look the same
Textarea { id: "summary", value: summary(), oninput: move |v: String| summary.set(v) }
Textarea { id: "archived", value: "Closed in March.", disabled: true }
Textarea { id: "steps", invalid: true, describedby: "steps-error" }   // aria-invalid
p { id: "steps-error", "Add the steps that lead to the bug." }"#;

pub fn demo() -> Element {
    rsx! { TextareaDemo {} }
}

/// The Textarea demo's character limit, which the page (not the Textarea) enforces.
const MESSAGE_LIMIT: usize = 280;

/// What the hidden live region says about the limit: only at 20 left and at none left, so it does not speak on
/// every keystroke. Past the limit the error message speaks instead.
fn limit_notice(count: usize) -> &'static str {
    match MESSAGE_LIMIT.checked_sub(count) {
        Some(0) => "No characters left.",
        Some(1..=20) => "20 characters or fewer left.",
        _ => "",
    }
}

/// Textarea on its own: a starting height from `rows`, a character limit the page keeps, and its states.
#[component]
fn TextareaDemo() -> Element {
    let mut message = use_signal(String::new);
    let mut summary = use_signal(String::new);
    let count = message().chars().count();
    let over = count > MESSAGE_LIMIT;
    let described = if over { "message-count message-error" } else { "message-count" };
    rsx! {
        div { style: "display: grid; gap: var(--space-6); max-width: 36rem;",
            p { class: "muted", "Rows set the starting height and the reader can drag it taller. The page keeps the count, says when 20 or no characters are left, and marks the message invalid past the limit." }
            div { class: "field",
                label { class: "field-label", r#for: "message", "Message" }
                Textarea {
                    id: "message",
                    rows: 6,
                    placeholder: "What would you like to tell us?",
                    value: message(),
                    invalid: over,
                    describedby: described,
                    oninput: move |v: String| message.set(v),
                }
                p { class: "field-hint", id: "message-count", "{count} of {MESSAGE_LIMIT} characters" }
                div { Button { id: "message-clear", disabled: count == 0, onclick: move |_| message.set(String::new()), "Clear" } }
                span { class: "sr-only", id: "message-limit", aria_live: "polite", "{limit_notice(count)}" }
                p { class: "field-error", id: "message-error", aria_live: "polite",
                    if over {
                        span { aria_hidden: "true", "!" }
                        span { "Keep it to {MESSAGE_LIMIT} characters." }
                    }
                }
            }
            div { style: FORM_GRID,
                div { class: "field",
                    label { class: "field-label", r#for: "summary", "Summary" }
                    Textarea { id: "summary", value: summary(), oninput: move |v: String| summary.set(v) }
                }
                div { class: "field",
                    label { class: "field-label", r#for: "archived", "Disabled" }
                    Textarea { id: "archived", value: "Closed in March.", disabled: true }
                }
                div { class: "field",
                    label { class: "field-label", r#for: "steps", "Invalid" }
                    Textarea { id: "steps", invalid: true, describedby: "steps-error" }
                    p { class: "field-hint", id: "steps-error", "Add the steps that lead to the bug." }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn the_textarea_page_shows_rows_a_count_and_states_and_matches_its_example() {
        let demo = demo_html("textarea");
        assert!(demo.contains(r#"<label class="field-label" for="message">"#) && demo.contains(r#"rows="6""#), "{demo}");
        assert_eq!(demo.matches(r#"rows="4""#).count(), 3, "the default height: {demo}");
        // The count changes on every key, so it is only described-by (read on focus), never live.
        assert!(demo.contains(r#"<p class="field-hint" id="message-count">0 of 280 characters</p>"#), "{demo}");
        assert!(demo.contains(r#"<span class="sr-only" id="message-limit" aria-live="polite"></span>"#), "{demo}");
        assert!(demo.contains(r#"<p class="field-error" id="message-error" aria-live="polite">"#), "{demo}");
        assert_eq!(super::limit_notice(259), "");
        assert_eq!(super::limit_notice(260), "20 characters or fewer left.");
        assert_eq!(super::limit_notice(279), "20 characters or fewer left.", "the same text is not spoken again");
        assert_eq!(super::limit_notice(280), "No characters left.");
        assert_eq!(super::limit_notice(281), "", "past the limit the error speaks");
        assert!(demo.contains(r#"disabled="true""#) && demo.contains(r#"aria-invalid="true""#), "{demo}");
        assert!(!demo.contains(r#"role="combobox""#) && !demo.contains("<form"), "{demo}");
        assert!(!super::SNIPPET.contains(r#"p { id: "message-count", aria_live"#));
        for text in ["Textarea {", "4 rows by default", "rows: 6", "chars().count()", "disabled: true", "invalid: over", "Keep it to {LIMIT} characters.", "class: \"sr-only\"", "use_signal"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
