use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<span class="copy-button">"#;

pub const SNIPPET: &str = r#"CopyButton { text: "https://atelier.example/invite/7f3k" }   // reads Copy, then Copied for two seconds

CopyButton {
    text: invite_link,
    label: "Copy link",
    copied_label: "Link copied",          // the words, and what a screen reader hears once
    variant: ButtonVariant::Primary,
    onresult: move |ok: bool| if ok { copies += 1 },
}

// Just the icon in a 44px square, named "Copy API key"; any ButtonVariant and ButtonSize.
CopyButton { text: api_key, label: "Copy API key", icon_only: true, variant: ButtonVariant::Ghost }
// A failed copy reads Copy failed and says "Copy failed: select the text"."#;

/// The demo's invite link and key.
const LINK: &str = "https://atelier.example/invite/7f3k";
const KEY: &str = "sk_test_4eC39HqLyjWDarjtT1zdp7dc";

pub fn demo() -> Element {
    rsx! { CopyButtonDemo {} }
}

/// An invite link with a primary copy button that counts its copies, an API key with an icon-only one, and a small
/// install command.
#[component]
fn CopyButtonDemo() -> Element {
    let mut copies = use_signal(|| 0u32);
    let row = "display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3);";
    let value = "min-width: 0; overflow-wrap: anywhere; font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-size: var(--text-small);";
    rsx! {
        div { style: "display: grid; gap: var(--space-6); max-width: 40rem;",
            div { style: "{row}",
                span { style: "{value}", "{LINK}" }
                CopyButton {
                    id: "copy-button-demo",
                    text: LINK,
                    label: "Copy link",
                    copied_label: "Link copied",
                    variant: ButtonVariant::Primary,
                    onresult: move |ok: bool| {
                        if ok {
                            copies += 1;
                        }
                    },
                }
            }
            div { style: "{row}",
                span { style: "{value}", "{KEY}" }
                CopyButton { id: "copy-button-icon-demo", text: KEY, label: "Copy API key", icon_only: true, variant: ButtonVariant::Ghost }
                CopyButton { id: "copy-button-small-demo", text: "cargo add atelier-ui", label: "Copy install command", size: ButtonSize::Small }
            }
            p { class: "muted", id: "copy-button-count", style: "margin: 0;", "Links copied: {copies}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_a_primary_an_icon_only_and_a_small_copy_button_like_its_example() {
        let html = render_at("/elements/copy-button");
        assert_eq!(html.matches(super::MARKER).count(), 3, "{html}");
        assert!(html.contains(r#"<button id="copy-button-demo" class="btn btn--primary copy-button-btn" type="button" data-state="idle">"#), "{html}");
        assert!(html.contains(r#"aria-label="Copy API key""#) && html.contains(">Copy install command</span>"), "{html}");
        assert!(html.contains(r#"<span class="sr-only" role="status"></span>"#), "{html}");
        for text in ["CopyButton {", "text:", "label:", "copied_label:", "variant:", "onresult:", "icon_only: true"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
