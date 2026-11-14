use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = "streaming-marker streaming-marker--caret";

pub const SNIPPET: &str = r#"Streaming { active: is_streaming(), "{reply}" }   // a blinking caret after the text while true
Streaming {
    active: true,
    style: StreamingMarker::Pulse,   // a pulsing dot instead of the caret
    label: "Writing",                // the polite status read while active; "Typing" by default
    "Three people agreed"
}   // the marker is aria-hidden; under reduced motion it stops blinking but stays shown"#;

pub fn demo() -> Element {
    rsx! { StreamingDemo {} }
}

/// A caret, a pulse, and a finished reply with no marker.
#[component]
fn StreamingDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "The marker is hidden from screen readers, with a polite status that says Typing. Under reduced motion it stops blinking but stays shown." }
            div { style: "display: grid; gap: var(--space-3); max-width: 40rem;",
                p { Streaming { active: true, "Three people agreed to ship on" } }
                p { Streaming { active: true, style: StreamingMarker::Pulse, label: "Writing", "Drafting the summary" } }
                p { Streaming { "This reply has finished, so the marker is gone." } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_streaming_markers_that_match_their_example() {
        let html = render_at("/elements/streaming");
        assert!(html.contains(r#"<span class="streaming-marker streaming-marker--caret" aria-hidden="true"></span>"#), "{html}");
        assert!(html.contains(r#"<span class="streaming-marker streaming-marker--pulse" aria-hidden="true"></span>"#), "{html}");
        assert!(html.contains(r#"<span class="sr-only" role="status" aria-live="polite">Typing</span>"#), "{html}");
        for text in ["Streaming {", "active", "StreamingMarker::Pulse", "label"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
