use dioxus::prelude::*;

use super::input::non_empty;

/// One suggestion chip: a short prompt that sends in one click. A native `<button>`, so Enter and Space
/// press it; `onselect` receives `text`. 44px tall at least.
#[component]
pub fn Suggestion(
    #[props(into)] text: String,
    #[props(default)] disabled: bool,
    #[props(default)] onselect: EventHandler<String>,
) -> Element {
    rsx! {
        button {
            class: "suggestion",
            r#type: "button",
            disabled: if disabled { Some("true") } else { None },
            onclick: {
                let text = text.clone();
                move |_| onselect.call(text.clone())
            },
            "{text}"
        }
    }
}

/// A row of suggestion chips named by `label`, such as prompts under an empty chat. Clicking one calls
/// `onselect` with its text. The row wraps; `scroll` keeps it to one line that scrolls sideways instead.
/// Every chip is its own tab stop, as a set of plain buttons.
#[component]
pub fn Suggestions(
    #[props(into)] label: String,
    items: Vec<String>,
    #[props(default)] scroll: bool,
    #[props(default)] disabled: bool,
    #[props(default)] id: String,
    #[props(default)] onselect: EventHandler<String>,
) -> Element {
    let class = if scroll { "suggestions suggestions--scroll" } else { "suggestions" };
    rsx! {
        div { class, role: "group", aria_label: "{label}", id: non_empty(&id),
            for (i, item) in items.into_iter().enumerate() {
                Suggestion { key: "{i}", text: item, disabled, onselect }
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
    fn a_suggestion_is_a_non_submitting_button_showing_its_text() {
        fn app() -> Element {
            rsx! { Suggestion { text: "Summarise this" } }
        }
        fn off() -> Element {
            rsx! { Suggestion { text: "Later", disabled: true } }
        }
        let html = render(app);
        assert_eq!(html, r#"<button class="suggestion" type="button">Summarise this</button>"#);
        assert!(render(off).contains("disabled"), "{}", render(off));
    }

    #[test]
    fn suggestions_are_a_named_group_of_chips_that_wrap_or_scroll() {
        fn wrap() -> Element {
            rsx! { Suggestions { label: "Try asking", items: vec!["Plan a trip".into(), "Write a poem".into()] } }
        }
        fn scroll() -> Element {
            rsx! { Suggestions { label: "Prompts", id: "p", scroll: true, items: vec!["One".into()] } }
        }
        let html = render(wrap);
        assert!(html.starts_with(r#"<div class="suggestions" role="group" aria-label="Try asking">"#), "{html}");
        assert_eq!(html.matches(r#"<button class="suggestion" type="button">"#).count(), 2, "{html}");
        assert!(html.contains(">Plan a trip</button>") && html.contains(">Write a poem</button>"), "{html}");
        let html = render(scroll);
        assert!(html.starts_with(r#"<div class="suggestions suggestions--scroll" role="group" aria-label="Prompts" id="p">"#), "{html}");
    }

    #[test]
    fn suggestions_are_44px_chips_drawn_from_tokens_that_hold_still_for_reduced_motion() {
        let at = COMPONENTS_SRC.find("\n.suggestion {").expect(".suggestion rule");
        let chip = &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()];
        assert!(chip.contains("min-height: 44px"), "{chip}");
        assert!(chip.contains("var(--color-border)") && chip.contains("var(--color-surface)") && !chip.contains('#'), "{chip}");
        assert!(COMPONENTS_SRC.contains(".suggestions {") && COMPONENTS_SRC.contains(".suggestions--scroll {"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .any(|b| b.contains(".suggestion { transition: none; }"));
        assert!(reduced, "a reduced-motion rule for the chip");
    }
}
