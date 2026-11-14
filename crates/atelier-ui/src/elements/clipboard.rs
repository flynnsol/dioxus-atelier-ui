//! The one copy-to-clipboard pattern the copy buttons share (CodeBlock, Terminal, StackTrace): the text goes to
//! `navigator.clipboard` through `eval`, the button reads "Copied" (or "Copy failed") for two seconds, and a polite
//! live region says so.

use dioxus::prelude::*;

/// Writes the text it is sent to the clipboard, reports whether that worked, then (2s later) that the
/// confirmation can go.
const COPY_SCRIPT: &str = r#"const text = await dioxus.recv();
try { await navigator.clipboard.writeText(text); dioxus.send(true); } catch (e) { dioxus.send(false); }
await new Promise((r) => setTimeout(r, 2000));
dioxus.send(true);"#;

/// The copy button's text, the live announcement and the button's `data-state` for a copy result (`None` before
/// any copy, and again two seconds after one).
pub(crate) fn copy_texts(result: Option<bool>) -> (&'static str, &'static str, &'static str) {
    match result {
        None => ("Copy", "", "idle"),
        Some(true) => ("Copied", "Copied to the clipboard", "copied"),
        Some(false) => ("Copy failed", "Could not copy. Select the text and copy it by hand.", "failed"),
    }
}

/// The last copy's result (see [`copy_texts`]) and a callback that copies its text.
pub(crate) fn use_copy() -> (Signal<Option<bool>>, Callback<String>) {
    let mut result = use_signal(|| None::<bool>);
    let copy = use_callback(move |text: String| {
        spawn(async move {
            let mut eval = document::eval(COPY_SCRIPT);
            let _ = eval.send(text);
            if let Ok(ok) = eval.recv::<bool>().await {
                result.set(Some(ok));
            }
            let _ = eval.recv::<bool>().await;
            result.set(None);
        });
    });
    (result, copy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_result_has_its_button_text_announcement_and_state() {
        assert_eq!(copy_texts(None), ("Copy", "", "idle"));
        assert_eq!(copy_texts(Some(true)), ("Copied", "Copied to the clipboard", "copied"));
        let (text, said, state) = copy_texts(Some(false));
        assert_eq!((text, state), ("Copy failed", "failed"));
        assert!(said.contains("by hand"), "{said}");
    }
}
