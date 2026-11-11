use dioxus::prelude::*;

use super::input::non_empty;

/// Writes the text it is sent to the clipboard, reports whether that worked, then (2s later) that the
/// confirmation can go.
const COPY_SCRIPT: &str = r#"const text = await dioxus.recv();
try { await navigator.clipboard.writeText(text); dioxus.send(true); } catch (e) { dioxus.send(false); }
await new Promise((r) => setTimeout(r, 2000));
dioxus.send(true);"#;

/// The copy button's text and the live announcement for a copy result (`None` before any copy).
fn copy_texts(result: Option<bool>) -> (&'static str, &'static str, &'static str) {
    match result {
        None => ("Copy", "", "idle"),
        Some(true) => ("Copied", "Copied to the clipboard", "copied"),
        Some(false) => ("Copy failed", "Could not copy. Select the code and copy it by hand.", "failed"),
    }
}

/// A block of code with a language label and a copy button, such as `CodeBlock { language: "Rust", code: "..." }`.
///
/// The button is a native `<button>` (Enter and Space press it, 44px tall); after a copy it reads "Copied"
/// for two seconds and a polite live region announces it, or says how to copy by hand if the browser
/// refused. The code is a `role="region"` tab stop named by `label` (by default "{language} code"), so a
/// keyboard user can scroll a long line. Colours come from tokens, so it follows the light and dark themes.
#[component]
pub fn CodeBlock(
    #[props(into)] code: String,
    #[props(default, into)] language: String,
    #[props(default, into)] label: String,
    #[props(default)] id: String,
) -> Element {
    let mut result = use_signal(|| None::<bool>);
    let label = match (label.is_empty(), language.is_empty()) {
        (false, _) => label,
        (true, false) => format!("{language} code"),
        (true, true) => "Code".to_string(),
    };
    let (button_text, announcement, state) = copy_texts(result());
    let copy = {
        let code = code.clone();
        move |_| {
            let code = code.clone();
            spawn(async move {
                let mut eval = document::eval(COPY_SCRIPT);
                let _ = eval.send(code);
                if let Ok(ok) = eval.recv::<bool>().await {
                    result.set(Some(ok));
                }
                let _ = eval.recv::<bool>().await;
                result.set(None);
            });
        }
    };
    rsx! {
        div { class: "code-block", id: non_empty(&id),
            div { class: "code-block-header",
                if !language.is_empty() {
                    span { class: "code-block-language", "{language}" }
                }
                button { class: "code-block-copy", r#type: "button", aria_label: "{button_text} {label}", "data-state": state, onclick: copy,
                    "{button_text}"
                }
            }
            pre { class: "code-block-pre", role: "region", aria_label: "{label}", tabindex: "0",
                code { "{code}" }
            }
            p { class: "sr-only", aria_live: "polite", "{announcement}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    fn rule(selector: &str) -> &'static str {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("no {selector} rule"));
        &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()]
    }

    #[test]
    fn it_shows_the_language_a_copy_button_and_the_code_in_a_named_region() {
        fn app() -> Element {
            rsx! { CodeBlock { language: "Rust", code: "let a = 1 < 2;" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="code-block">"#), "{html}");
        assert!(html.contains(r#"<span class="code-block-language">Rust</span>"#), "{html}");
        assert!(html.contains(r#"<button class="code-block-copy" type="button" aria-label="Copy Rust code" data-state="idle">Copy</button>"#), "{html}");
        assert!(html.contains(r#"<pre class="code-block-pre" role="region" aria-label="Rust code" tabindex="0"><code>let a = 1 &#60; 2;</code></pre>"#), "{html}");
    }

    #[test]
    fn it_announces_the_copy_politely_and_names_itself_without_a_language() {
        fn app() -> Element {
            rsx! { CodeBlock { code: "cargo add atelier-ui", label: "Install command", id: "install" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<p class="sr-only" aria-live="polite"></p>"#), "{html}");
        assert!(!html.contains("code-block-language") && html.contains(r#"id="install""#), "{html}");
        assert!(html.contains(r#"aria-label="Copy Install command""#) && html.contains(r#"aria-label="Install command""#), "{html}");
        assert_eq!(copy_texts(Some(true)).0, "Copied");
        assert!(copy_texts(Some(false)).1.contains("by hand"));
    }

    #[test]
    fn it_is_drawn_from_tokens_with_44px_targets_and_focus_rings() {
        for sel in [".code-block", ".code-block-header", ".code-block-copy", ".code-block-pre"] {
            assert!(!rule(sel).contains('#'), "{sel} uses a literal colour");
        }
        assert!(rule(".code-block").contains("var(--color-surface-alt)"));
        let copy = rule(".code-block-copy");
        assert!(copy.contains("min-height: 44px") && copy.contains("min-width: 44px"), "{copy}");
        for sel in [".code-block-copy:focus-visible", ".code-block-pre:focus-visible"] {
            assert!(rule(sel).contains("outline: 2px solid var(--color-accent-text)"), "{sel}");
        }
        assert!(rule(r#".code-block-copy[data-state="copied"]"#).contains("var(--color-accent-text)"));
    }

    #[test]
    fn its_confirmation_does_not_fade_for_reduced_motion() {
        assert!(rule(".code-block-copy").contains("transition:"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .any(|b| b.contains(".code-block-copy { transition: none; }"));
        assert!(reduced, "a reduced-motion rule for the copy button");
    }
}
