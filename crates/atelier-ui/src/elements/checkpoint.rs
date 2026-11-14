//! A marker in a conversation that the reader can return to.

use dioxus::prelude::*;

use super::input::non_empty;

/// The checkpoint's `data-state`: `current` for the point the conversation is at, else `past`.
pub(crate) fn checkpoint_state(current: bool) -> &'static str {
    if current { "current" } else { "past" }
}

/// The restore button's accessible name: its visible text first, then which checkpoint ("Restore Before the
/// refactor"), so a reader moving between buttons knows where each goes back to.
pub(crate) fn restore_name(button: &str, label: &str) -> String {
    if label.is_empty() { button.to_string() } else { format!("{button} {label}") }
}

/// A point in a conversation that can be returned to, such as `Checkpoint { label: "Before the refactor",
/// timestamp: "10:42", onrestore: move |_| ask_to_restore() }`, placed between the messages (it works inside a
/// [`MessageScroller`](super::MessageScroller)).
///
/// A horizontal rule with the `label` and, when given, a `<time>` (`timestamp` as shown, `datetime` for machines) in
/// the middle. It has an action, so it is a labelled group (`role="group"` named by the label), not a separator. A
/// past checkpoint (`current: false`, the default) has a 44px Restore button (`restore_label`; its accessible name
/// adds the label, "Restore Before the refactor") that calls `onrestore`; Enter and Space press it, as any button.
/// The current one says "Current" in words and has no button. To ask before restoring, show a
/// [`Confirmation`](super::Confirmation) from `onrestore`; the checkpoint does not build one in. The group takes
/// `tabindex="-1"`: it is no tab stop, but after a restore (when the button that was pressed, or the confirmation, is
/// gone) move focus to it (`id`) so the keyboard is not left on the page's top. Colours come from tokens.
#[component]
pub fn Checkpoint(
    #[props(into)] label: String,
    #[props(into, default)] timestamp: String,
    #[props(into, default)] datetime: String,
    #[props(default)] current: bool,
    #[props(into, default = "Restore".to_string())] restore_label: String,
    #[props(into, default = "Current".to_string())] current_label: String,
    #[props(default)] disabled: bool,
    #[props(default)] id: String,
    #[props(default)] onrestore: EventHandler<()>,
) -> Element {
    let base = if id.is_empty() { format!("checkpoint-{}", dioxus::core::current_scope_id().0) } else { id };
    let name = restore_name(&restore_label, &label);
    rsx! {
        // tabindex -1: not a tab stop, but focus can be moved here, as after a restore removes the button pressed.
        div { class: "checkpoint", id: "{base}", role: "group", aria_labelledby: "{base}-label", tabindex: "-1", "data-state": checkpoint_state(current),
            span { class: "checkpoint-rule", aria_hidden: "true" }
            span { class: "checkpoint-body",
                span { class: "checkpoint-label", id: "{base}-label", "{label}" }
                if !timestamp.is_empty() {
                    time { class: "checkpoint-time", datetime: non_empty(&datetime), "{timestamp}" }
                }
                if current {
                    span { class: "checkpoint-current", "{current_label}" }
                } else {
                    button {
                        class: "checkpoint-restore",
                        r#type: "button",
                        aria_label: "{name}",
                        disabled: if disabled { Some("true") } else { None },
                        onclick: move |_| onrestore.call(()),
                        "{restore_label}"
                    }
                }
            }
            span { class: "checkpoint-rule", aria_hidden: "true" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn the_state_and_the_button_name_read_in_words() {
        assert_eq!(checkpoint_state(true), "current");
        assert_eq!(checkpoint_state(false), "past");
        assert_eq!(restore_name("Restore", "Before the refactor"), "Restore Before the refactor");
        assert_eq!(restore_name("Restore", ""), "Restore");
    }

    #[test]
    fn a_past_checkpoint_is_a_labelled_group_with_a_rule_its_time_and_a_restore_button() {
        fn app() -> Element {
            rsx! { Checkpoint { id: "c", label: "Before the refactor", timestamp: "10:42", datetime: "2026-11-14T10:42" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<div class="checkpoint" id="c" role="group" aria-labelledby="c-label" tabindex="-1" data-state="past">"#), "{html}");
        assert!(!html.contains("separator"), "it has an action, so it is no separator: {html}");
        assert_eq!(html.matches(r#"<span class="checkpoint-rule" aria-hidden="true"></span>"#).count(), 2, "{html}");
        assert!(html.contains(r#"<span class="checkpoint-body"><span class="checkpoint-label" id="c-label">Before the refactor</span>"#), "{html}");
        assert!(html.contains(r#"<time class="checkpoint-time" datetime="2026-11-14T10:42">10:42</time>"#), "{html}");
        assert!(html.contains(r#"<button class="checkpoint-restore" type="button" aria-label="Restore Before the refactor">Restore</button>"#), "{html}");
        assert!(!html.contains("checkpoint-current"), "{html}");
    }

    #[test]
    fn the_current_checkpoint_says_so_in_words_and_has_no_button() {
        fn app() -> Element {
            rsx! { Checkpoint { id: "n", label: "Now", current: true } }
        }
        let html = render(app);
        assert!(html.contains(r#"data-state="current""#), "{html}");
        assert!(html.contains(r#"<span class="checkpoint-current">Current</span>"#), "{html}");
        assert!(!html.contains("<button") && !html.contains("<time"), "{html}");
    }

    #[test]
    fn a_disabled_restore_stays_named_but_cannot_be_pressed() {
        fn app() -> Element {
            rsx! { Checkpoint { id: "d", label: "Start", restore_label: "Go back", disabled: true } }
        }
        let html = render(app);
        assert!(html.contains(r#"aria-label="Go back Start" disabled="true">Go back</button>"#), "{html}");
    }

    /// The lengths the checkpoint may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 3] = [
        "1px",  // the rule and the button's border
        "2px",  // the focus ring, as wide as the page's own
        "44px", // the restore button, a touch target
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_a_44px_button_and_the_current_one_marked_beyond_colour() {
        crate::styles::css::assert_tokens_only("Checkpoint", &OWN_LENGTHS);
        let css = crate::styles::css_section("Checkpoint");
        assert!(css.contains("min-height: 44px"), "{css}");
        assert!(crate::styles::css::rule(css, ".checkpoint:focus-visible").contains("outline"), "focus moved to it shows: {css}");
        let current = crate::styles::css::rule(css, r#".checkpoint[data-state="current"] .checkpoint-rule"#);
        assert!(current.contains("border-top-style: solid"), "the current rule is solid, past ones dashed: {current}");
        assert!(crate::styles::css::rule(css, ".checkpoint-rule").contains("dashed"), "{css}");
        assert!(crate::styles::css::rule(css, ".checkpoint-body").contains("flex-wrap: wrap"), "the middle wraps on a phone, between its rules: {css}");
    }
}
