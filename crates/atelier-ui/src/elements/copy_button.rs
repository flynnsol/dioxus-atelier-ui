use dioxus::prelude::*;

use super::button::{button_class, ButtonSize, ButtonVariant};
use super::clipboard::{copy_texts, use_copy_reporting};
use super::input::non_empty;

/// What a failed copy says, on the button's live region: how to get the text anyway.
pub const COPY_FAILED: &str = "Copy failed: select the text";

/// The copy button's visible text (its name too when `icon_only`), its polite announcement and its `data-state`
/// (`idle`, `copied` or `failed`) for a copy result: `None` before any copy and again two seconds after one, then
/// whether the last copy worked. The announcement is empty until a copy, so a screen reader hears it once per copy.
pub fn copy_button_texts<'a>(result: Option<bool>, label: &'a str, copied_label: &'a str) -> (&'a str, &'a str, &'static str) {
    let state = copy_texts(result).2;
    match result {
        None => (label, "", state),
        Some(true) => (copied_label, copied_label, state),
        Some(false) => ("Copy failed", COPY_FAILED, state),
    }
}

/// The button's icon for a state: two sheets to copy, a tick once copied, a cross when the copy failed. Drawn with
/// `currentColor`, so the state is told by the icon's shape and the words as well as by colour.
fn icon(state: &str) -> Element {
    let shape = match state {
        "copied" => rsx! { path { d: "M5 12.5l4.5 4.5L19 7.5" } },
        "failed" => rsx! { path { d: "M7 7l10 10M17 7L7 17" } },
        _ => rsx! {
            rect { x: "9", y: "9", width: "11", height: "11", rx: "2" }
            path { d: "M5 15V5.5A1.5 1.5 0 0 1 6.5 4H15" }
        },
    };
    rsx! {
        svg { class: "copy-button-icon", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", "focusable": "false",
            {shape}
        }
    }
}

/// A button that copies `text` and confirms it, such as `CopyButton { text: "npm i atelier" }`, usable anywhere.
///
/// A native `<button>` (Enter and Space press it), 44px tall at every `size`, in any [`ButtonVariant`]. It copies
/// through `navigator.clipboard`, falling back to a hidden textarea and `execCommand` where that is missing. After a
/// copy the icon becomes a tick and the words `copied_label` ("Copied" by default) for two seconds, and a polite
/// live region (`role="status"`) says `copied_label` once; a later click starts the two seconds again. If the copy
/// fails the button reads "Copy failed" and the region says "Copy failed: select the text". `onresult` hears each
/// copy's result (`true` when it worked). `icon_only` shows just the icon in a 44px square, named by the same words
/// (`aria-label`). The words are `label` ("Copy") otherwise. Colours come from tokens; it holds still for reduced
/// motion.
#[component]
pub fn CopyButton(
    /// The text to copy.
    #[props(into)]
    text: String,
    /// The button's words before a copy.
    #[props(into, default = "Copy".to_string())]
    label: String,
    /// The button's words, and the announcement, after a copy worked.
    #[props(into, default = "Copied".to_string())]
    copied_label: String,
    /// Called with each copy's result: `true` when the text reached the clipboard.
    #[props(default)]
    onresult: Option<EventHandler<bool>>,
    /// The button's weight, as for [`Button`](super::Button).
    #[props(default)]
    variant: ButtonVariant,
    /// The button's padding and text size; the target stays 44px.
    #[props(default)]
    size: ButtonSize,
    /// Only the icon, in a 44px square, with the words as its `aria-label`.
    #[props(default)]
    icon_only: bool,
    /// The button's `id`.
    #[props(default)]
    id: String,
) -> Element {
    let (result, copy) = use_copy_reporting(onresult);
    let (words, said, state) = copy_button_texts(result(), &label, &copied_label);
    let class = button_class(variant, size, if icon_only { "copy-button-btn copy-button-btn--icon" } else { "copy-button-btn" });
    rsx! {
        span { class: "copy-button",
            button {
                id: non_empty(&id),
                class: "{class}",
                r#type: "button",
                aria_label: if icon_only { Some(words.to_string()) } else { None },
                "data-state": state,
                onclick: move |_| copy.call(text.clone()),
                {icon(state)}
                if !icon_only {
                    span { class: "copy-button-label", "{words}" }
                }
            }
            span { class: "sr-only", role: "status", "{said}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn each_result_has_its_words_announcement_and_state() {
        assert_eq!(copy_button_texts(None, "Copy link", "Link copied"), ("Copy link", "", "idle"));
        assert_eq!(copy_button_texts(Some(true), "Copy link", "Link copied"), ("Link copied", "Link copied", "copied"));
        assert_eq!(copy_button_texts(Some(false), "Copy link", "Link copied"), ("Copy failed", "Copy failed: select the text", "failed"));
        assert_eq!(copy_button_texts(Some(true), "", ""), ("", "", "copied"), "empty words stay empty");
    }

    #[test]
    fn it_renders_a_native_button_with_an_icon_its_words_and_an_empty_polite_status() {
        fn app() -> Element {
            rsx! { CopyButton { id: "c", text: "npm i atelier" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<span class="copy-button"><button id="c" class="btn copy-button-btn" type="button" data-state="idle">"#), "{html}");
        assert!(html.contains(r#"<svg class="copy-button-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor""#), "{html}");
        assert!(html.contains(r#"aria-hidden="true" focusable="false"><rect"#), "the icon is decorative: {html}");
        assert!(html.contains(r#"<span class="copy-button-label">Copy</span></button>"#), "{html}");
        assert!(html.ends_with(r#"<span class="sr-only" role="status"></span></span>"#), "silent until a copy: {html}");
        assert!(!html.contains("aria-label") && !html.contains("npm i atelier"), "the words name it; the text is not shown: {html}");
    }

    #[test]
    fn icon_only_is_a_named_square_in_any_variant_and_size() {
        fn app() -> Element {
            rsx! { CopyButton { text: "x", label: "Copy API key", icon_only: true, variant: ButtonVariant::Ghost, size: ButtonSize::Small } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="btn btn--ghost btn--sm copy-button-btn copy-button-btn--icon" type="button" aria-label="Copy API key""#), "{html}");
        assert!(!html.contains("copy-button-label") && !html.contains(" id="), "{html}");
    }

    /// The lengths the copy button may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 2] = [
        "44px", // the icon-only square, a touch target
        "100%", // never wider than what holds it, so long words wrap on a phone
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_a_44px_square_and_holds_still_for_reduced_motion() {
        crate::styles::css::assert_tokens_only("CopyButton", &OWN_LENGTHS);
        let css = crate::styles::css::section("CopyButton");
        let square = crate::styles::css::rule(css, ".copy-button-btn--icon");
        assert!(square.contains("width: 44px") && square.contains("padding: 0"), "{square}");
        assert!(crate::styles::css::rule(css, ".copy-button-icon").contains("flex: none"), "{css}");
        assert!(css.contains(r#".copy-button-btn[data-state="copied"]"#) && css.contains(r#".copy-button-btn[data-state="failed"]"#), "{css}");
        assert!(css.contains("var(--color-accent-text)") && css.contains("var(--color-danger)"), "{css}");
        let reduced = css.split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion block");
        assert!(reduced.contains(".copy-button-icon") && reduced.contains("animation: none"), "{reduced}");
        // Every size stays a 44px target: the base .btn sets it and the small size only changes padding and type.
        assert!(crate::styles::css::rule(crate::styles::TOKENS_SRC, ".btn").contains("min-height: 44px"));
        assert!(!crate::styles::css::rule(crate::styles::COMPONENTS_SRC, ".btn--sm").contains("min-height"));
    }
}
