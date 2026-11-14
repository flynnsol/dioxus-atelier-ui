use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"role="alertdialog""#;

pub const SNIPPET: &str = r#"let mut confirming = use_signal(|| false);
Button { onclick: move |_| confirming.set(true), "Delete project" }
AlertDialog {
    open: confirming(),                     // the single source of truth
    title: "Delete this project?",          // names the alertdialog
    description: "Atlas and its 12 files are deleted for good.",
    action_label: "Delete project",
    cancel_label: "Keep project",           // focused first: the safe answer
    destructive: true,                      // the action in the danger colour
    oncancel: move |_| confirming.set(false),   // the cancel button or Escape; the backdrop does nothing
    onaction: move |_| { delete(); confirming.set(false); },
}"#;

pub fn demo() -> Element {
    rsx! { AlertDialogDemo {} }
}

/// A destructive confirm and a plain one, with the last answer read out.
#[component]
fn AlertDialogDemo() -> Element {
    let mut asking = use_signal(|| None::<&'static str>);
    let mut outcome = use_signal(String::new);
    let mut answer = move |text: &str| {
        outcome.set(text.to_string());
        asking.set(None);
    };
    rsx! {
        div {
            p { class: "muted", "It interrupts until it is answered. Focus starts on the safe answer, Escape cancels, and a press outside does nothing." }
            div { style: "display: flex; flex-wrap: wrap; gap: var(--space-3); padding-block: var(--space-4);",
                Button { id: "delete-project", onclick: move |_| asking.set(Some("delete")), "Delete project" }
                Button { id: "sign-out", onclick: move |_| asking.set(Some("sign-out")), "Sign out" }
            }
            p { class: "muted", id: "alert-dialog-outcome", role: "status",
                if outcome().is_empty() { "No answer yet." } else { "{outcome}" }
            }
            AlertDialog {
                open: asking() == Some("delete"),
                id: "delete-dialog",
                title: "Delete this project?",
                description: "Atlas and its 12 files are deleted for good. This cannot be undone.",
                action_label: "Delete project",
                cancel_label: "Keep project",
                destructive: true,
                oncancel: move |_| answer("Kept the project."),
                onaction: move |_| answer("Deleted the project."),
            }
            AlertDialog {
                open: asking() == Some("sign-out"),
                id: "sign-out-dialog",
                title: "Sign out on this device?",
                description: "Your drafts stay saved, and you can sign back in at any time.",
                action_label: "Sign out",
                oncancel: move |_| answer("Stayed signed in."),
                onaction: move |_| answer("Signed out."),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_a_destructive_and_a_plain_confirm_that_match_their_example() {
        let demo = demo_html("alert-dialog");
        assert_eq!(demo.matches(r#"role="alertdialog""#).count(), 2, "{demo}");
        assert!(demo.contains(r#"id="delete-dialog""#) && demo.contains("alert-dialog-action--danger"), "{demo}");
        assert!(demo.contains(r#"id="sign-out-dialog""#) && demo.contains("btn btn--primary alert-dialog-action"), "{demo}");
        assert!(demo.contains(r#"id="delete-project""#) && demo.contains(r#"id="sign-out""#), "{demo}");
        assert!(!demo.contains("<dialog open"), "closed on first render: {demo}");
        for text in ["AlertDialog {", "title:", "description:", "action_label:", "cancel_label:", "destructive: true", "oncancel", "onaction"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
