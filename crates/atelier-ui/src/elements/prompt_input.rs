//! A message box for a chat: it grows with its text, sends on Enter and breaks a line on Shift+Enter.

use dioxus::prelude::*;

use super::input::non_empty;

/// Whether a key press in the box sends the message: Enter alone does; Shift+Enter makes a new line, and
/// Enter that confirms an input-method composition (Japanese, Chinese, Korean...) only picks the word.
/// Some browsers report such a key as "Process" rather than flagging the composition, so it never sends.
pub fn prompt_sends_on(key: &str, shift: bool, composing: bool) -> bool {
    key == "Enter" && !shift && !composing
}

/// Whether `text` is worth sending: anything but empty or whitespace-only text.
pub fn prompt_can_send(text: &str) -> bool {
    !text.trim().is_empty()
}

/// How many rows the box shows for `text`: one per line, at least one and at most `max_rows` (it scrolls
/// past that). A `max_rows` of zero is treated as one.
pub fn prompt_rows(text: &str, max_rows: usize) -> usize {
    (text.matches('\n').count() + 1).clamp(1, max_rows.max(1))
}

fn js_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

/// A chat message box, such as `PromptInput { id: "prompt", value: draft(), onchange: move |t| draft.set(t),
/// onsubmit: move |t| send(t) }`.
///
/// Controlled: `value` is the draft and `onchange` receives every edit; `onsubmit` receives the trimmed
/// text when Enter is pressed or the send button is clicked (clear `value` there). Shift+Enter adds a line,
/// Enter while an input method is composing only confirms the word, and empty or whitespace-only text is
/// never sent (the button is disabled). The box grows one row per line up to `max_rows`, then scrolls.
/// The textarea is named by `label` and advertises `aria-keyshortcuts="Enter"`; the icon button is named by
/// `send_label`, is a 44px target and hands focus back to the box after sending. Drawn from tokens, so it
/// follows the light and dark themes; its transitions are stilled for reduced motion.
#[component]
pub fn PromptInput(
    #[props(into)] id: String,
    #[props(default, into)] value: String,
    #[props(default, into)] placeholder: String,
    #[props(default = "Message".to_string(), into)] label: String,
    #[props(default = "Send".to_string(), into)] send_label: String,
    #[props(default)] disabled: bool,
    /// The tallest the box grows, in rows, before it scrolls.
    #[props(default = 6)]
    max_rows: usize,
    #[props(default)] onchange: EventHandler<String>,
    #[props(default)] onsubmit: EventHandler<String>,
) -> Element {
    let can_send = !disabled && prompt_can_send(&value);
    let rows = prompt_rows(&value, max_rows);
    let max_rows = max_rows.max(1);
    let send = {
        let value = value.clone();
        move || {
            if can_send {
                onsubmit.call(value.trim().to_string());
            }
        }
    };
    let on_key = send.clone();
    let on_click = send;
    rsx! {
        div { class: "prompt-input", id: "{id}-wrap",
            textarea {
                class: "prompt-input-field",
                id: "{id}",
                rows: "{rows}",
                style: "--prompt-max-rows: {max_rows}",
                aria_label: "{label}",
                aria_keyshortcuts: "Enter",
                // A property, so a parent that clears `value` after a send clears the box even once the user has typed.
                value: "{value}",
                placeholder: non_empty(&placeholder),
                disabled: if disabled { Some("true") } else { None },
                oninput: move |e: FormEvent| onchange.call(e.value()),
                onkeydown: move |e: KeyboardEvent| {
                    if prompt_sends_on(&e.key().to_string(), e.modifiers().shift(), e.is_composing()) {
                        e.prevent_default();
                        on_key();
                    }
                },
                "{value}"
            }
            button {
                class: "prompt-input-send",
                r#type: "button",
                aria_label: "{send_label}",
                disabled: if can_send { None } else { Some("true") },
                onclick: {
                    let id = id.clone();
                    move |_| {
                        on_click();
                        document::eval(&format!("const el = document.getElementById('{}'); if (el) el.focus();", js_str(&id)));
                    }
                },
                svg { view_box: "0 0 24 24", width: "20", height: "20", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", "focusable": "false",
                    path { d: "M12 19V5M5 12l7-7 7 7" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn enter_sends_but_shift_enter_and_composition_do_not() {
        assert!(prompt_sends_on("Enter", false, false));
        assert!(!prompt_sends_on("Enter", true, false), "Shift+Enter makes a new line");
        assert!(!prompt_sends_on("Enter", false, true), "Enter during IME composition picks the word");
        assert!(!prompt_sends_on("Process", false, false), "a key the input method is handling");
        assert!(!prompt_sends_on("a", false, false));
    }

    #[test]
    fn empty_or_blank_text_is_not_sent() {
        assert!(prompt_can_send("Hi"));
        assert!(prompt_can_send("  hi  "));
        for blank in ["", " ", "\n\n", "\t \n"] {
            assert!(!prompt_can_send(blank), "{blank:?}");
        }
    }

    #[test]
    fn the_box_grows_one_row_per_line_up_to_the_cap() {
        assert_eq!(prompt_rows("", 6), 1);
        assert_eq!(prompt_rows("one line", 6), 1);
        assert_eq!(prompt_rows("a\nb\nc", 6), 3);
        assert_eq!(prompt_rows("a\n", 6), 2, "a trailing newline opens a new row");
        assert_eq!(prompt_rows("1\n2\n3\n4\n5\n6\n7\n8", 6), 6);
        assert_eq!(prompt_rows("a\nb", 0), 1);
    }

    #[test]
    fn it_renders_a_labelled_box_and_a_send_button() {
        fn app() -> Element {
            rsx! { PromptInput { id: "chat", value: "a\nb", placeholder: "Ask anything" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="prompt-input" id="chat-wrap">"#), "{html}");
        assert!(html.contains(r#"<textarea class="prompt-input-field" id="chat" rows="2""#), "{html}");
        assert!(html.contains(r#"aria-label="Message""#) && html.contains(r#"placeholder="Ask anything""#), "{html}");
        assert!(html.contains(r#"aria-keyshortcuts="Enter""#), "{html}");
        assert!(html.contains(">a\nb</textarea>"), "{html}");
        assert!(html.contains(r#"<button class="prompt-input-send" type="button" aria-label="Send""#), "{html}");
        assert!(html.contains(r#"aria-hidden="true""#), "the icon is decorative: {html}");
        assert!(!html.contains("disabled"), "{html}");
    }

    #[test]
    fn the_button_is_disabled_for_blank_text_and_everything_when_disabled() {
        fn blank() -> Element {
            rsx! { PromptInput { id: "c", value: "   ", label: "Reply", send_label: "Post" } }
        }
        let html = render(blank);
        assert!(html.contains(r#"aria-label="Reply""#) && html.contains(r#"aria-label="Post""#), "{html}");
        assert_eq!(html.matches("disabled=").count(), 1, "only the button: {html}");
        fn off() -> Element {
            rsx! { PromptInput { id: "c", value: "hi", disabled: true } }
        }
        assert_eq!(render(off).matches("disabled=").count(), 2);
    }

    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn it_is_drawn_from_tokens_with_a_44px_send_button() {
        let send = declarations(".prompt-input-send");
        assert!(send.contains("min-height: 44px") && send.contains("min-width: 44px"), "{send}");
        assert!(send.contains("var(--color-accent)") && send.contains("var(--color-accent-contrast)"), "{send}");
        let wrap = declarations(".prompt-input");
        assert!(wrap.contains("var(--color-border)") && wrap.contains("var(--color-surface)"), "{wrap}");
        assert!(declarations(".prompt-input:focus-within").contains("var(--color-accent-text)"));
        assert!(declarations(".prompt-input-field").contains("max-height"));
        for rule in [".prompt-input", ".prompt-input-field", ".prompt-input-send", ".prompt-input:focus-within"] {
            assert!(!declarations(rule).contains('#'), "{rule} must use tokens only");
        }
        assert_eq!(COMPONENTS_SRC.matches('{').count(), COMPONENTS_SRC.matches('}').count(), "unbalanced braces");
    }

    #[test]
    fn it_stops_animating_for_reduced_motion() {
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|s| &s[..s.find('}').unwrap()])
            .find(|s| s.contains(".prompt-input"))
            .expect("a reduced-motion rule for the prompt input");
        assert!(reduced.contains("transition: none"), "{reduced}");
    }
}
