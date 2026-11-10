use dioxus::prelude::*;

/// A key cap for a keyboard shortcut, such as `Kbd { "K" }`. For a combination, put caps side by side:
/// `Kbd { "Ctrl" } "+" Kbd { "K" }`. For a symbol a screen reader may not say well, give `label` the
/// key's name (`Kbd { label: "Command", "⌘" }`): the symbol is shown and the name is read out instead.
#[component]
pub fn Kbd(#[props(into)] label: Option<String>, children: Element) -> Element {
    rsx! {
        kbd { class: "kbd",
            if let Some(label) = label {
                span { aria_hidden: "true", {children} }
                span { class: "sr-only", "{label}" }
            } else {
                {children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    fn kbd_rule() -> String {
        let at = COMPONENTS_SRC.find(".kbd {").expect(".kbd rule missing");
        COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()].to_string()
    }

    #[test]
    fn renders_its_key_in_a_kbd_element() {
        fn app() -> Element {
            rsx! { Kbd { "K" } }
        }
        assert_eq!(render(app), r#"<kbd class="kbd">K</kbd>"#);
    }

    #[test]
    fn a_label_is_read_out_in_place_of_the_symbol() {
        fn app() -> Element {
            rsx! { Kbd { label: "Command", "⌘" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<span aria-hidden="true">⌘</span>"#), "{html}");
        assert!(html.contains(r#"<span class="sr-only">Command</span>"#), "{html}");
    }

    #[test]
    fn the_cap_names_itself_through_its_text_not_aria_attributes() {
        // <kbd> has no role; ARIA prohibits naming a generic element with aria-label, so no aria on the cap itself.
        fn app() -> Element {
            rsx! { Kbd { label: "Command", "⌘" } }
        }
        let html = render(app);
        let open = &html[..html.find('>').unwrap()];
        assert!(!open.contains("aria-") && !open.contains("role="), "{open}");
    }

    #[test]
    fn the_cap_is_drawn_from_tokens_and_never_moves() {
        let rule = kbd_rule();
        for needle in ["var(--color-surface)", "var(--color-text)", "var(--color-border)", "white-space: nowrap"] {
            assert!(rule.contains(needle), "{needle} in {rule}");
        }
        // Static, so there is nothing for reduced motion to switch off.
        assert!(!rule.contains("transition") && !rule.contains("animation"), "{rule}");
        // Not interactive: it needs no 44px target, and must not stretch the line of text it sits in.
        assert!(!rule.contains("min-height"), "{rule}");
    }
}
