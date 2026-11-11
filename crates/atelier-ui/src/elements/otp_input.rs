//! A one-time-code input: one box per character, with auto-advance, paste and backspace handling.

use dioxus::prelude::*;

use super::input::non_empty;

/// The code after `typed` lands in box `index`, and the box to focus next.
///
/// Characters outside the alphabet (digits, or digits and letters when not `numeric`) are dropped and
/// letters are upper-cased. The code stays contiguous, so typing in a box past the first empty one writes
/// into that empty one. Several characters (a paste, or an autofilled code) spread across the boxes and
/// anything past `length` is cut. When a box held one character and gained a second, the new one wins.
pub fn otp_type(code: &str, index: usize, typed: &str, length: usize, numeric: bool) -> (String, usize) {
    let mut chars: Vec<char> = code.chars().take(length).collect();
    let mut typed: Vec<char> = typed
        .chars()
        .filter(|c| if numeric { c.is_ascii_digit() } else { c.is_ascii_alphanumeric() })
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let start = index.min(chars.len());
    if let (2, Some(&old)) = (typed.len(), chars.get(index)) {
        if let Some(at) = typed.iter().position(|&c| c == old) {
            typed.remove(at);
        }
    }
    if typed.is_empty() {
        return (chars.into_iter().collect(), start.min(length.saturating_sub(1)));
    }
    let mut at = start;
    for c in typed.into_iter().take(length.saturating_sub(start)) {
        if at < chars.len() {
            chars[at] = c;
        } else {
            chars.push(c);
        }
        at += 1;
    }
    (chars.into_iter().collect(), at.min(length.saturating_sub(1)))
}

/// The code after Backspace in box `index`, and the box to focus next: a filled box is cleared in place
/// (later characters close the gap); an empty box clears the one before and moves to it.
pub fn otp_backspace(code: &str, index: usize) -> (String, usize) {
    let mut chars: Vec<char> = code.chars().collect();
    if index < chars.len() {
        chars.remove(index);
        (chars.into_iter().collect(), index)
    } else if let Some(last) = chars.len().checked_sub(1) {
        chars.pop();
        (chars.into_iter().collect(), last)
    } else {
        (String::new(), 0)
    }
}

/// The box to focus after a navigation key, or `None` for any other key. End goes to the first empty box.
pub fn otp_move(key: &str, index: usize, filled: usize, length: usize) -> Option<usize> {
    let last = length.saturating_sub(1);
    match key {
        "ArrowLeft" => Some(index.saturating_sub(1)),
        "ArrowRight" => Some((index + 1).min(last)),
        "Home" => Some(0),
        "End" => Some(filled.min(last)),
        _ => None,
    }
}

fn js_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

/// Focus box `id` and select its character, so the next key or paste replaces it. With `reset`, the box
/// is first put back to that text (the DOM keeps refused input when the value did not change).
fn focus_cell(id: &str, reset: Option<String>) {
    let reset = reset.map(|v| format!("el.value = '{}';", js_str(&v))).unwrap_or_default();
    document::eval(&format!("const el = document.getElementById('{}'); if (el) {{ {reset} el.focus(); el.select(); }}", js_str(id)));
}

/// A one-time-code input, such as `OtpInput { id: "code", value: code(), onchange: move |c| code.set(c) }`.
///
/// Controlled: `value` is the code typed so far and `onchange` receives every new code; `oncomplete`
/// fires once all `length` boxes are full. It is a `role="group"` named by `label`, with one input per
/// character named "Digit 2 of 6" (or "Character" when `numeric` is false). Typing fills a box and moves
/// on; Backspace clears a box or steps back; the arrow keys, Home and End move between boxes; a pasted or
/// autofilled code spreads across every box. The first box carries `autocomplete="one-time-code"` and
/// numeric codes open the number pad. With `name`, a hidden input submits the code with a form. Each box
/// is a 44px target drawn from tokens, so it follows the light and dark themes; its focus change is
/// stilled for reduced motion. Give `id` so a `<label for>` can point at `{id}-0`.
#[component]
pub fn OtpInput(
    #[props(into)] id: String,
    #[props(default, into)] value: String,
    #[props(default = 6)] length: usize,
    /// Digits only; when false, letters are allowed too (and upper-cased).
    #[props(default = true)]
    numeric: bool,
    #[props(default = "One-time code".to_string(), into)] label: String,
    #[props(default)] name: String,
    #[props(default)] disabled: bool,
    #[props(default)] invalid: bool,
    #[props(default)] describedby: String,
    #[props(default)] onchange: EventHandler<String>,
    #[props(default)] oncomplete: EventHandler<String>,
) -> Element {
    let chars: Vec<char> = value.chars().take(length).collect();
    let filled = chars.len();
    let kind = if numeric { "Digit" } else { "Character" };
    let commit = move |old: String, code: String, next: usize, id: String, reset: Option<String>| {
        if code != old {
            onchange.call(code.clone());
            if code.chars().count() == length {
                oncomplete.call(code);
            }
        }
        focus_cell(&format!("{id}-{next}"), reset);
    };
    rsx! {
        div { class: "otp", role: "group", aria_label: "{label}", id: "{id}",
            for i in 0..length {
                input {
                    key: "{i}",
                    class: "otp-cell",
                    id: "{id}-{i}",
                    r#type: "text",
                    inputmode: if numeric { "numeric" } else { "text" },
                    autocomplete: if i == 0 { "one-time-code" } else { "off" },
                    autocapitalize: if numeric { None } else { Some("characters") },
                    spellcheck: "false",
                    aria_label: "{kind} {i + 1} of {length}",
                    aria_describedby: non_empty(&describedby),
                    aria_invalid: if invalid { Some("true") } else { None },
                    disabled: if disabled { Some("true") } else { None },
                    value: "{chars.get(i).map(|c| c.to_string()).unwrap_or_default()}",
                    onfocus: {
                        let id = id.clone();
                        move |_| focus_cell(&format!("{id}-{i}"), None)
                    },
                    oninput: {
                        let (id, value) = (id.clone(), value.clone());
                        move |e: FormEvent| {
                            let (code, next) = otp_type(&value, i, &e.value(), length, numeric);
                            let reset = (code == value).then(|| code.chars().nth(i).map(String::from).unwrap_or_default());
                            commit(value.clone(), code, next, id.clone(), reset);
                        }
                    },
                    onkeydown: {
                        let (id, value) = (id.clone(), value.clone());
                        move |e: KeyboardEvent| {
                            let key = e.key().to_string();
                            if key == "Backspace" {
                                e.prevent_default();
                                let (code, next) = otp_backspace(&value, i);
                                commit(value.clone(), code, next, id.clone(), None);
                            } else if let Some(next) = otp_move(&key, i, filled, length) {
                                e.prevent_default();
                                focus_cell(&format!("{id}-{next}"), None);
                            }
                        }
                    },
                }
            }
            if !name.is_empty() {
                input { r#type: "hidden", name: "{name}", value: "{value}" }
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
    fn typing_fills_a_box_and_advances() {
        assert_eq!(otp_type("", 0, "4", 6, true), ("4".into(), 1));
        assert_eq!(otp_type("12", 2, "3", 6, true), ("123".into(), 3));
        // Typing over a filled box replaces it; a click on a far empty box writes at the first gap.
        assert_eq!(otp_type("123", 1, "9", 6, true), ("193".into(), 2));
        assert_eq!(otp_type("1", 4, "2", 6, true), ("12".into(), 2));
        // The last box keeps focus once the code is full.
        assert_eq!(otp_type("12345", 5, "6", 6, true), ("123456".into(), 5));
        // A box that held "3" and gained "7" beside it keeps only the new character.
        assert_eq!(otp_type("123", 2, "37", 6, true), ("127".into(), 3));
        assert_eq!(otp_type("123", 2, "73", 6, true), ("127".into(), 3));
    }

    #[test]
    fn a_pasted_code_spreads_across_the_boxes_and_junk_is_dropped() {
        assert_eq!(otp_type("", 0, "123456", 6, true), ("123456".into(), 5));
        assert_eq!(otp_type("", 0, " 123-456 ", 6, true), ("123456".into(), 5));
        assert_eq!(otp_type("", 0, "12345678", 6, true), ("123456".into(), 5), "extra characters are cut");
        assert_eq!(otp_type("12", 2, "34", 6, true), ("1234".into(), 4));
        assert_eq!(otp_type("1", 1, "a", 6, true), ("1".into(), 1), "letters are refused in a numeric code");
        assert_eq!(otp_type("", 0, "ab-12", 4, false), ("AB12".into(), 3), "letters are upper-cased");
    }

    #[test]
    fn backspace_clears_the_box_or_steps_back() {
        assert_eq!(otp_backspace("123", 2), ("12".into(), 2), "a filled box is cleared in place");
        assert_eq!(otp_backspace("123", 3), ("12".into(), 2), "an empty box clears the one before");
        assert_eq!(otp_backspace("123", 1), ("13".into(), 1));
        assert_eq!(otp_backspace("", 0), ("".into(), 0));
    }

    #[test]
    fn arrows_and_home_end_move_between_boxes() {
        assert_eq!(otp_move("ArrowLeft", 2, 3, 6), Some(1));
        assert_eq!(otp_move("ArrowLeft", 0, 3, 6), Some(0));
        assert_eq!(otp_move("ArrowRight", 2, 3, 6), Some(3));
        assert_eq!(otp_move("ArrowRight", 5, 6, 6), Some(5));
        assert_eq!(otp_move("Home", 4, 3, 6), Some(0));
        assert_eq!(otp_move("End", 0, 3, 6), Some(3), "End goes to the first empty box");
        assert_eq!(otp_move("End", 0, 6, 6), Some(5));
        assert_eq!(otp_move("Tab", 0, 3, 6), None);
    }

    #[test]
    fn it_renders_a_named_group_of_labelled_boxes() {
        fn app() -> Element {
            rsx! { OtpInput { id: "code", value: "12" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="otp" role="group" aria-label="One-time code" id="code">"#), "{html}");
        assert_eq!(html.matches("<input").count(), 6, "{html}");
        assert!(html.contains(r#"id="code-0""#) && html.contains(r#"id="code-5""#), "{html}");
        assert!(html.contains(r#"aria-label="Digit 1 of 6""#) && html.contains(r#"aria-label="Digit 6 of 6""#), "{html}");
        assert!(html.contains(r#"value="1""#) && html.contains(r#"value="2""#), "{html}");
        assert_eq!(html.matches(r#"inputmode="numeric""#).count(), 6, "{html}");
        // Only the first box offers the code from a text message, so it fills every box at once.
        assert_eq!(html.matches(r#"autocomplete="one-time-code""#).count(), 1, "{html}");
        assert!(!html.contains("disabled") && !html.contains("aria-invalid"), "{html}");
    }

    #[test]
    fn letters_disabled_invalid_and_a_form_name_are_written_when_asked() {
        fn app() -> Element {
            rsx! { OtpInput { id: "c", length: 4, numeric: false, label: "Recovery code", disabled: true, invalid: true, name: "otp", value: "AB" } }
        }
        let html = render(app);
        assert!(html.contains(r#"aria-label="Recovery code""#), "{html}");
        assert_eq!(html.matches("<input").count(), 5, "four boxes and a hidden field: {html}");
        assert!(html.contains(r#"aria-label="Character 4 of 4""#), "{html}");
        assert!(html.contains(r#"inputmode="text""#), "{html}");
        assert_eq!(html.matches(r#"aria-invalid="true""#).count(), 4, "{html}");
        assert_eq!(html.matches("disabled=").count(), 4, "{html}");
        assert!(html.contains(r#"type="hidden" name="otp" value="AB""#), "{html}");
    }

    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn each_box_is_a_44px_target_drawn_from_tokens() {
        let cell = declarations(".otp-cell");
        assert!(cell.contains("min-height: 44px") && cell.contains("min-width: 44px"), "{cell}");
        assert!(cell.contains("var(--color-border)") && cell.contains("var(--color-surface)"), "{cell}");
        assert!(declarations(".otp-cell:focus-visible").contains("var(--color-accent-text)"));
        assert!(declarations(r#".otp-cell[aria-invalid="true"]"#).contains("var(--color-danger)"));
        for rule in [".otp", ".otp-cell", ".otp-cell:focus-visible"] {
            assert!(!declarations(rule).contains('#'), "{rule} must use tokens only");
        }
        assert_eq!(COMPONENTS_SRC.matches('{').count(), COMPONENTS_SRC.matches('}').count(), "unbalanced braces");
    }

    #[test]
    fn the_boxes_stop_animating_for_reduced_motion() {
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|s| &s[..s.find('}').unwrap()])
            .find(|s| s.contains(".otp-cell"))
            .expect("a reduced-motion rule for the boxes");
        assert!(reduced.contains("transition: none"), "{reduced}");
    }
}
