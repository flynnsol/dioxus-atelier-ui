use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="release-timeline""#;

pub const SNIPPET: &str = r#"let mut newest_first = use_signal(|| false);
Switch { label: "Newest first", checked: newest_first(), onchange: move |on| newest_first.set(on) }
Timeline {
    id: "release-timeline",
    label: "Release 2.0",
    reversed: newest_first(),                     // newest first; marks the list reversed
    events: vec![
        TimelineEvent::new("3 March", "Kickoff")
            .datetime("2026-03-03")              // the time element's datetime
            .description("Scope agreed with design and support.")
            .status(TimelineStatus::Done),       // a filled marker with a tick, a solid line on
        TimelineEvent::new("Today", "Public beta").status(TimelineStatus::Current),   // aria-current="step"
        TimelineEvent::new("June", "Launch").datetime("2026-06"),                     // upcoming: hollow and dashed
    ],
}"#;

pub fn demo() -> Element {
    rsx! { TimelineDemo {} }
}

/// A release plan: two steps done, the current one and two to come, with a switch that shows the newest first.
#[component]
fn TimelineDemo() -> Element {
    let mut newest_first = use_signal(|| false);
    rsx! {
        div { style: "display: grid; gap: var(--space-6); max-width: min(100%, 36rem);",
            p { class: "muted", "An ordered list of dated events. Done, current and upcoming differ in shape and fill as well as colour, each title starts with a hidden status word, and the current event is marked as the current step." }
            div { style: "justify-self: start;",
                Switch { id: "timeline-newest-first", label: "Newest first", checked: newest_first(), onchange: move |on| newest_first.set(on) }
            }
            Timeline {
                id: "release-timeline",
                label: "Release 2.0",
                reversed: newest_first(),
                events: vec![
                    TimelineEvent::new("3 March", "Kickoff").datetime("2026-03-03").description("Scope agreed with design, engineering and support.").status(TimelineStatus::Done),
                    TimelineEvent::new("14 April", "Design freeze").datetime("2026-04-14").description("Every component signed off in light and dark, in all seven palettes.").status(TimelineStatus::Done),
                    TimelineEvent::new("Today", "Public beta").description("Open to everyone on the waiting list; feedback goes to the beta channel.").status(TimelineStatus::Current),
                    TimelineEvent::new("2 June", "Release candidate").datetime("2026-06-02"),
                    TimelineEvent::new("June", "Launch").datetime("2026-06").description("Announcement, docs and the migration guide go out together."),
                ],
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_done_current_and_upcoming_events_that_match_their_example() {
        let html = render_at("/elements/timeline");
        assert!(html.contains(r#"<ol class="timeline" role="list" id="release-timeline" aria-label="Release 2.0">"#), "{html}");
        assert_eq!(html.matches("timeline-event--done").count(), 2, "{html}");
        assert_eq!(html.matches(r#"aria-current="step""#).count(), 1, "{html}");
        assert_eq!(html.matches("timeline-event--upcoming").count(), 2, "{html}");
        assert!(html.contains(r#"<time class="timeline-time" datetime="2026-03-03">3 March</time>"#), "{html}");
        for text in ["Timeline {", "TimelineEvent::new(", ".datetime(", ".description(", ".status(TimelineStatus::Done)", "TimelineStatus::Current", "reversed:", "label:", "Kickoff", "Launch"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
