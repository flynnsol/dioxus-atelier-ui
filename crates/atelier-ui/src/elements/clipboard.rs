//! The one copy-to-clipboard pattern the copy buttons share (CodeBlock, Terminal, StackTrace, CopyButton): the text goes to
//! `navigator.clipboard` through `eval`, the button reads "Copied" (or "Copy failed") for two seconds, and a polite
//! live region says so.

use dioxus::prelude::*;

/// Writes the text it is sent to the clipboard and reports whether that worked, then (2s later) that the
/// confirmation can go. Where `navigator.clipboard` is missing or refuses (a page served over plain http, say), it
/// falls back to selecting the text in a hidden textarea and `document.execCommand('copy')`.
///
/// Dioxus desktop runs the same script in its webview, so this is the clipboard path there as well, with no native
/// clipboard crate. A desktop eval has the webview's transient user activation only while it runs on from a message,
/// so the text is written as soon as it arrives, with nothing awaited first.
const COPY_SCRIPT: &str = r#"const text = await dioxus.recv();
const fallback = () => {
  const area = document.createElement('textarea');
  area.value = text; area.setAttribute('readonly', ''); area.style.position = 'fixed'; area.style.opacity = '0';
  document.body.appendChild(area); area.select();
  let ok = false; try { ok = document.execCommand('copy'); } catch (e) {}
  area.remove(); return ok;
};
let ok = false;
try { await navigator.clipboard.writeText(text); ok = true; } catch (e) { ok = fallback(); }
dioxus.send(ok);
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

/// Whether a copy's two-second reset still applies: only the latest copy's does, so a second click is not cut short
/// by the first one's timer.
pub(crate) fn copy_reset_applies(generation: u64, latest: u64) -> bool {
    generation == latest
}

/// The last copy's result (see [`copy_texts`]) and a callback that copies its text. When the script cannot run or
/// answer (no `eval`), the copy reports failure.
pub(crate) fn use_copy() -> (Signal<Option<bool>>, Callback<String>) {
    use_copy_reporting(None)
}

/// [`use_copy`], also telling `report` each copy's result (`true` when it worked), the latest click's or not.
pub(crate) fn use_copy_reporting(report: Option<EventHandler<bool>>) -> (Signal<Option<bool>>, Callback<String>) {
    let mut result = use_signal(|| None::<bool>);
    let mut latest = use_signal(|| 0u64);
    let copy = use_callback(move |text: String| {
        let generation = *latest.peek() + 1;
        latest.set(generation);
        spawn(async move {
            let mut eval = document::eval(COPY_SCRIPT);
            let sent = eval.send(text).is_ok();
            let ok = match eval.recv::<bool>().await {
                Ok(ok) => sent && ok,
                Err(_) => false,
            };
            if let Some(report) = report {
                report.call(ok);
            }
            if copy_reset_applies(generation, *latest.peek()) {
                result.set(Some(ok));
            }
            let _ = eval.recv::<bool>().await;
            if copy_reset_applies(generation, *latest.peek()) {
                result.set(None);
            }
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

    #[test]
    fn only_the_latest_copy_resets_the_confirmation() {
        assert!(copy_reset_applies(3, 3));
        assert!(!copy_reset_applies(2, 3), "an earlier click's timer leaves a later click's Copied alone");
    }

    #[test]
    fn the_script_falls_back_to_a_textarea_and_reports_failure() {
        assert!(COPY_SCRIPT.contains("navigator.clipboard.writeText(text)") && COPY_SCRIPT.contains("execCommand('copy')"));
        assert!(COPY_SCRIPT.contains("dioxus.send(ok)"));
    }

    #[test]
    fn the_clipboard_is_written_as_soon_as_the_text_arrives() {
        // On desktop the eval's user activation lasts only while the script runs on from a message, so nothing may
        // be awaited, and no timer may run, between the text arriving and the write.
        let after_text = COPY_SCRIPT.split_once("await dioxus.recv();").expect("the text arrives first").1;
        let before_write = after_text.split_once("navigator.clipboard.writeText(text)").expect("then it is written").0;
        assert_eq!(before_write.matches("await").count(), 1, "only the write's own await: {before_write}");
        assert!(before_write.trim_end().ends_with("try { await"), "{before_write}");
        assert!(!before_write.contains("setTimeout") && !before_write.contains("requestAnimationFrame"), "{before_write}");
    }
}
