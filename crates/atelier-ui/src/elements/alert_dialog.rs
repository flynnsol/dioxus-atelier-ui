//! AlertDialog: an interrupting confirm on the native `<dialog>`, built on Modal's shared helpers
//! (`use_native_dialog`), so the top layer, the focus trap, the Tab wrap and returning focus to the opener are
//! the same as Modal's. It needs an answer: the backdrop does not dismiss it.

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::widgets::use_native_dialog;

/// What the reader did in an open alert dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Press {
    Escape,
    Cancel,
    Action,
}

/// Whether a press confirms (`true`) or cancels (`false`). Escape is the safe answer. A press on the backdrop is
/// not a press here at all: the dialog has no click handler, so it cannot be dismissed (or confirmed) by accident.
pub(crate) fn answer(press: Press) -> bool {
    match press {
        Press::Action => true,
        Press::Escape | Press::Cancel => false,
    }
}

/// A confirm dialog that needs a choice, such as
/// `AlertDialog { open, title: "Delete this project?", description: "…", action_label: "Delete", destructive: true, oncancel, onaction }`.
///
/// It is a `role="alertdialog"` named by its title and described by `description`. Focus starts on the safe
/// action, the cancel button (`cancel_label`, "Cancel" by default); Escape cancels too, and a press on the
/// backdrop does nothing. `destructive` draws the action in the danger colour. `open` is the single source of
/// truth: `oncancel` and `onaction` are called, and the owner closes it. Tab wraps inside it and focus goes
/// back to the opener when it closes. Colours come from tokens; for reduced motion it appears without the fade.
#[component]
pub fn AlertDialog(
    open: bool,
    #[props(into)] title: String,
    #[props(into)] description: String,
    #[props(into)] action_label: String,
    #[props(default = "Cancel".to_string(), into)] cancel_label: String,
    #[props(default)] destructive: bool,
    #[props(default)] oncancel: EventHandler<()>,
    #[props(default)] onaction: EventHandler<()>,
    #[props(default)] id: String,
    #[props(default)] children: Element,
) -> Element {
    let base = if id.is_empty() { format!("alert-dialog-{}", current_scope_id().0) } else { id };
    // A close the browser made on its own (while `open` is still true) is the safe answer.
    let dialog = use_native_dialog(open, oncancel);
    let respond = move |press: Press| if answer(press) { onaction.call(()) } else { oncancel.call(()) };
    let action_class = if destructive { "btn alert-dialog-action alert-dialog-action--danger" } else { "btn btn--primary alert-dialog-action" };
    rsx! {
        dialog {
            class: "alert-dialog",
            id: "{base}",
            role: "alertdialog",
            aria_modal: "true",
            aria_labelledby: "{base}-title",
            aria_describedby: "{base}-description",
            onmounted: move |e| dialog.mounted(&e),
            onkeydown: move |e: KeyboardEvent| dialog.trap_tab(&e),
            // Escape: keep `open` in charge and let the owner close it.
            oncancel: move |e| {
                e.prevent_default();
                respond(Press::Escape);
            },
            h2 { class: "alert-dialog-title", id: "{base}-title", "{title}" }
            p { class: "alert-dialog-description", id: "{base}-description", "{description}" }
            {children}
            div { class: "alert-dialog-actions",
                // The safe answer takes focus first (showModal focuses the autofocus control).
                button {
                    class: "btn alert-dialog-cancel",
                    r#type: "button",
                    autofocus: true,
                    onclick: move |_| respond(Press::Cancel),
                    "{cancel_label}"
                }
                button { class: action_class, r#type: "button", onclick: move |_| respond(Press::Action), "{action_label}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    fn section() -> &'static str {
        let start = COMPONENTS_SRC.find("/* AlertDialog").expect("AlertDialog section");
        let end = start + COMPONENTS_SRC[start..].find("/* end AlertDialog */").expect("end of AlertDialog");
        &COMPONENTS_SRC[start..end]
    }

    fn declarations(selector: &str) -> &'static str {
        let css = section();
        let at = css.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        &css[at..at + css[at..].find('}').unwrap()]
    }

    #[test]
    fn escape_and_cancel_say_no_and_only_the_action_says_yes() {
        assert!(answer(Press::Action));
        assert!(!answer(Press::Cancel));
        assert!(!answer(Press::Escape), "Escape is the safe answer");
    }

    #[test]
    fn it_is_a_closed_alertdialog_named_and_described_with_focus_on_the_safe_action() {
        fn app() -> Element {
            rsx! {
                AlertDialog {
                    open: false,
                    id: "del",
                    title: "Delete this project?",
                    description: "This cannot be undone.",
                    action_label: "Delete",
                    destructive: true,
                }
            }
        }
        let html = render(app);
        assert!(
            html.starts_with(r#"<dialog class="alert-dialog" id="del" role="alertdialog" aria-modal="true" aria-labelledby="del-title" aria-describedby="del-description">"#),
            "{html}"
        );
        assert!(html.contains(r#"<h2 class="alert-dialog-title" id="del-title">Delete this project?</h2>"#), "{html}");
        assert!(html.contains(r#"<p class="alert-dialog-description" id="del-description">This cannot be undone.</p>"#), "{html}");
        assert!(html.contains(r#"<button class="btn alert-dialog-cancel" type="button" autofocus=true>Cancel</button>"#), "{html}");
        assert!(html.contains(r#"<button class="btn alert-dialog-action alert-dialog-action--danger" type="button">Delete</button>"#), "{html}");
        assert!(html.find("alert-dialog-cancel").unwrap() < html.find("btn alert-dialog-action").unwrap(), "cancel comes first");
        assert!(!html.contains(" open"), "showModal() opens it after mount: {html}");
    }

    #[test]
    fn a_plain_action_is_primary_the_cancel_label_can_change_and_ids_are_made_when_missing() {
        fn app() -> Element {
            rsx! {
                AlertDialog { open: true, title: "Sign out?", description: "You can sign back in.", action_label: "Sign out", cancel_label: "Stay", p { "Extra" } }
                AlertDialog { open: false, title: "B", description: "b", action_label: "Go" }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<button class="btn btn--primary alert-dialog-action" type="button">Sign out</button>"#), "{html}");
        assert!(html.contains(">Stay</button>") && html.contains("<p>Extra</p>"), "{html}");
        assert!(!html.contains("alert-dialog-action--danger") && !html.contains(" open"), "{html}");
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "duplicate ids: {ids:?}");
        assert!(ids.iter().all(|id| id.starts_with("alert-dialog-")), "{ids:?}");
    }

    /// The lengths the dialog may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 4] = [
        "1px",   // the border
        "44px",  // touch targets (named in the comment: .btn sets them)
        "28rem", // the widest dialog: a short question and two buttons
        "48rem", // the breakpoint where the buttons sit in a row (a media query cannot read a custom property)
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_44px_buttons_and_a_danger_action() {
        let css = section();
        assert!(!css.contains('#') && !css.contains("rgb(") && !css.contains("hsl("), "raw colour in {css}");
        for word in css.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
            let is_length = word.starts_with(|c: char| c.is_ascii_digit() || c == '.') && ["px", "em"].iter().any(|u| word.ends_with(u));
            assert!(!is_length || OWN_LENGTHS.contains(&word), "raw length {word} in the AlertDialog CSS");
        }
        for (property, token) in [("border-radius:", "var(--radius-"), ("font-size:", "var(--text-")] {
            for (at, _) in css.match_indices(property) {
                assert!(css[at..css[at..].find(';').unwrap() + at].contains(token), "{}", &css[at..at + 40]);
            }
        }
        let dialog = declarations(".alert-dialog");
        assert!(dialog.contains("var(--color-bg)") && dialog.contains("var(--color-text)") && dialog.contains("1px solid var(--color-border)"), "{dialog}");
        // --color-danger is 4.5:1 on --color-bg in both themes (styles.rs), so the page colour on a danger fill is too.
        let danger = declarations(".alert-dialog-action--danger");
        assert!(danger.contains("background: var(--color-danger)") && danger.contains("color: var(--color-bg)"), "{danger}");
        // .btn (tokens.css) gives every button its 44px; on a phone each button spans the dialog.
        assert!(declarations(".alert-dialog-actions").contains("display: grid"), "phone first, stacked");
        assert!(css.contains("@media (min-width: 48rem) {\n  .alert-dialog-actions { display: flex; justify-content: flex-end; }"), "{css}");
        assert!(css.contains("html:has(dialog.alert-dialog[open]) { overflow: hidden; scrollbar-gutter: stable; }"), "the page does not scroll behind it");
    }

    #[test]
    fn it_appears_without_the_fade_and_scale_for_reduced_motion() {
        let reduced = section().split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion block");
        let reduced = &reduced[..reduced.find("\n}").unwrap()];
        assert!(reduced.contains(".alert-dialog, .alert-dialog::backdrop { transition: none; transform: none; }"), "{reduced}");
    }
}
