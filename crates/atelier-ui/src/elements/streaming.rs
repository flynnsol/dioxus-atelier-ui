use dioxus::prelude::*;

/// The shape of the marker that follows text still arriving.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StreamingMarker {
    /// A thin text cursor that blinks after the last character.
    #[default]
    Caret,
    /// A small dot that pulses after the last character.
    Pulse,
}

/// Text that is still arriving, such as a reply as it streams: `Streaming { active: true, "Three people" }`.
///
/// While `active`, the children are followed by a marker (a blinking caret or a pulsing dot) that is
/// hidden from screen readers, and a visually hidden polite status reads `label` ("Typing"). When it
/// turns false, both go and only the text stays. Colours come from tokens, so it follows the light
/// and dark themes; under reduced motion the marker stops blinking but stays visible.
#[component]
pub fn Streaming(
    #[props(default)] active: bool,
    #[props(default)] style: StreamingMarker,
    #[props(default = "Typing".to_string(), into)] label: String,
    children: Element,
) -> Element {
    let marker = match style {
        StreamingMarker::Caret => "streaming-marker streaming-marker--caret",
        StreamingMarker::Pulse => "streaming-marker streaming-marker--pulse",
    };
    rsx! {
        span { class: "streaming",
            {children}
            if active {
                span { class: marker, aria_hidden: "true" }
                span { class: "sr-only", role: "status", aria_live: "polite", "{label}" }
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
    fn active_text_is_followed_by_a_hidden_caret_and_a_polite_status() {
        fn app() -> Element {
            rsx! { Streaming { active: true, "Three people" } }
        }
        let html = render(app);
        assert_eq!(
            html,
            concat!(
                r#"<span class="streaming">Three people"#,
                r#"<span class="streaming-marker streaming-marker--caret" aria-hidden="true"></span>"#,
                r#"<span class="sr-only" role="status" aria-live="polite">Typing</span></span>"#,
            )
        );
    }

    #[test]
    fn a_pulse_marker_and_a_custom_label() {
        fn app() -> Element {
            rsx! { Streaming { active: true, style: StreamingMarker::Pulse, label: "Writing", "Hi" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<span class="streaming-marker streaming-marker--pulse" aria-hidden="true"></span>"#), "{html}");
        assert!(html.contains(">Writing</span>"), "{html}");
    }

    #[test]
    fn finished_text_drops_the_marker_and_the_status() {
        fn app() -> Element {
            rsx! { Streaming { "Done." } }
        }
        assert_eq!(render(app), r#"<span class="streaming">Done.</span>"#);
    }

    #[test]
    fn the_marker_is_drawn_from_tokens_and_holds_still_but_visible_for_reduced_motion() {
        let at = COMPONENTS_SRC.find("\n.streaming-marker {").expect(".streaming-marker rule");
        let rule = &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()];
        assert!(rule.contains("var(--color-accent)") && !rule.contains('#'), "{rule}");
        assert!(COMPONENTS_SRC.contains(".streaming-marker--caret {") && COMPONENTS_SRC.contains(".streaming-marker--pulse {"));
        assert!(COMPONENTS_SRC.contains("@keyframes streaming-blink") && COMPONENTS_SRC.contains("@keyframes streaming-pulse"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .any(|b| b.contains(".streaming-marker { animation: none; opacity: 1; }"));
        assert!(reduced, "a reduced-motion rule that stops the marker but keeps it shown");
    }
}
