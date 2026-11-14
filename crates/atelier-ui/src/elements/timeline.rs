//! A vertical list of dated events joined by a line, each done, current or upcoming.

use dioxus::prelude::*;

/// Where an event of a [`Timeline`] stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimelineStatus {
    /// It has happened: a filled marker with a tick, and a solid line to the newer event beside it.
    Done,
    /// It is happening now: a ringed marker with a dot and a halo, and `aria-current="step"`.
    Current,
    /// It is still to come: a hollow dashed marker and a dashed line.
    #[default]
    Upcoming,
}

impl TimelineStatus {
    fn class(self) -> &'static str {
        match self {
            TimelineStatus::Done => "timeline-event timeline-event--done",
            TimelineStatus::Current => "timeline-event timeline-event--current",
            TimelineStatus::Upcoming => "timeline-event timeline-event--upcoming",
        }
    }

    /// The word read before the event's title, since the marker is decorative: `Done`, `Current` or `Upcoming`.
    pub fn word(self) -> &'static str {
        match self {
            TimelineStatus::Done => "Done",
            TimelineStatus::Current => "Current",
            TimelineStatus::Upcoming => "Upcoming",
        }
    }
}

/// One event of a [`Timeline`], such as `TimelineEvent::new("3 March", "Kickoff").datetime("2026-03-03").status(TimelineStatus::Done)`.
#[derive(Clone, PartialEq)]
pub struct TimelineEvent {
    /// When it happened, as shown, such as `3 March` or `Yesterday`.
    pub time: String,
    /// The same moment in machine-readable form for the `time` element's `datetime`, such as `2026-03-03`.
    pub datetime: Option<String>,
    /// What happened.
    pub title: String,
    /// A line or two more, if any.
    pub description: String,
    /// Done, current or upcoming.
    pub status: TimelineStatus,
    /// A decorative icon drawn in the marker in place of its tick, dot or nothing.
    pub icon: Option<Element>,
}

impl TimelineEvent {
    /// An upcoming event at `time` called `title`.
    pub fn new(time: impl Into<String>, title: impl Into<String>) -> Self {
        Self { time: time.into(), datetime: None, title: title.into(), description: String::new(), status: TimelineStatus::Upcoming, icon: None }
    }
    /// Sets the machine-readable `datetime`, such as `2026-03-03` or `2026-03-03T09:30`.
    pub fn datetime(self, datetime: impl Into<String>) -> Self {
        Self { datetime: Some(datetime.into()), ..self }
    }
    /// Adds a line or two under the title.
    pub fn description(self, description: impl Into<String>) -> Self {
        Self { description: description.into(), ..self }
    }
    /// Sets where the event stands.
    pub fn status(self, status: TimelineStatus) -> Self {
        Self { status, ..self }
    }
    /// Draws a decorative icon in the marker.
    pub fn icon(self, icon: Element) -> Self {
        Self { icon: Some(icon), ..self }
    }
}

/// The order a timeline of `len` events shows them in, as indexes into its list: as given, or last first when
/// `reversed`.
pub fn timeline_order(len: usize, reversed: bool) -> Vec<usize> {
    if reversed { (0..len).rev().collect() } else { (0..len).collect() }
}

/// For each event in the order shown (see [`timeline_order`]), whether the line under it to the next one shown is
/// solid. `statuses` are oldest first. A line joins two neighbouring events and is solid when the older of them is
/// done (that stretch has been travelled): oldest first that is the event above the line, newest first the one below
/// it. The last event shown has no line (`false`).
pub fn timeline_lines(statuses: &[TimelineStatus], reversed: bool) -> Vec<bool> {
    let order = timeline_order(statuses.len(), reversed);
    (0..order.len())
        .map(|p| order.get(p + 1).is_some_and(|&next| statuses[order[p].min(next)] == TimelineStatus::Done))
        .collect()
}

/// The marker's own glyph when the event has no icon: a tick when done, a dot when current, nothing when upcoming.
fn default_marker(status: TimelineStatus) -> Element {
    match status {
        TimelineStatus::Done => rsx! {
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "3", stroke_linecap: "round", stroke_linejoin: "round", "focusable": "false",
                path { d: "M5 12.5l4.5 4.5L19 7.5" }
            }
        },
        TimelineStatus::Current => rsx! {
            svg { view_box: "0 0 24 24", fill: "currentColor", "focusable": "false",
                circle { cx: "12", cy: "12", r: "6" }
            }
        },
        TimelineStatus::Upcoming => rsx! {},
    }
}

/// A vertical timeline, such as `Timeline { label: "Release", events: vec![TimelineEvent::new("3 March", "Kickoff")] }`.
///
/// An `ol` (named by `label` when given) of events, each a decorative marker, a `time` element (with its `datetime`
/// when given), the title and an optional description, joined by a line down the start edge. Status shows in shape
/// and fill, not colour alone: done is a filled marker with a tick, current a ringed marker with a dot and a halo,
/// upcoming a hollow dashed marker. A line is solid where the older of the two events it joins is done and dashed
/// otherwise (see [`timeline_lines`]), whichever way the list runs. Each title also starts with a hidden status word,
/// and the current event has `aria-current="step"`. `reversed` shows the newest first (and marks the list
/// `reversed`). One column at every width; titles wrap rather than widening the page. Tokens only; nothing moves.
#[component]
pub fn Timeline(
    /// The events, oldest first.
    events: Vec<TimelineEvent>,
    /// Shows the events newest first.
    #[props(default)]
    reversed: bool,
    /// The list's accessible name, if it needs one.
    #[props(default, into)]
    label: Option<String>,
    /// The list's id.
    #[props(default, into)]
    id: Option<String>,
) -> Element {
    let order = timeline_order(events.len(), reversed);
    let lines = timeline_lines(&events.iter().map(|e| e.status).collect::<Vec<_>>(), reversed);
    rsx! {
        ol { class: "timeline", role: "list", id, aria_label: label, reversed: reversed.then_some(true),
            for (i, solid) in order.into_iter().zip(lines) {
                {
                    let event = events[i].clone();
                    let class = if solid { format!("{} timeline-event--line-solid", event.status.class()) } else { event.status.class().to_string() };
                    rsx! {
                        li { key: "{i}", class, aria_current: (event.status == TimelineStatus::Current).then_some("step"),
                            span { class: "timeline-marker", "aria-hidden": "true",
                                match event.icon {
                                    Some(icon) => icon,
                                    None => default_marker(event.status),
                                }
                            }
                            div { class: "timeline-body",
                                time { class: "timeline-time", datetime: event.datetime, "{event.time}" }
                                p { class: "timeline-title",
                                    span { class: "sr-only", "{event.status.word()}: " }
                                    "{event.title}"
                                }
                                if !event.description.is_empty() {
                                    p { class: "timeline-description", "{event.description}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::css;

    #[test]
    fn the_order_is_as_given_or_last_first() {
        assert_eq!(timeline_order(3, false), [0, 1, 2]);
        assert_eq!(timeline_order(3, true), [2, 1, 0]);
        assert!(timeline_order(0, true).is_empty());
        assert_eq!(timeline_order(1, true), [0]);
    }

    #[test]
    fn a_line_is_solid_when_the_older_event_it_joins_is_done_in_either_order() {
        use TimelineStatus::*;
        let statuses = [Done, Done, Current, Upcoming];
        // Oldest first: the line under each event leads on from it, so it follows that event.
        assert_eq!(timeline_lines(&statuses, false), [true, true, false, false]);
        // Newest first: the line under each event leads back to the older one below it, so it follows that one.
        assert_eq!(timeline_lines(&statuses, true), [false, true, true, false], "the same two stretches as oldest first");
        assert_eq!(timeline_lines(&[Done, Upcoming], false), [true, false]);
        assert_eq!(timeline_lines(&[Done, Upcoming], true), [true, false], "shown Upcoming then Done: the line between leads back to Done");
        assert!(timeline_lines(&[], true).is_empty());
        assert_eq!(timeline_lines(&[Done], false), [false], "the last event has no line");
    }

    #[test]
    fn reversed_mixed_statuses_put_the_solid_lines_between_the_done_events() {
        fn app() -> Element {
            rsx! {
                Timeline { reversed: true,
                    events: vec![
                        TimelineEvent::new("1", "Kickoff").status(TimelineStatus::Done),
                        TimelineEvent::new("2", "Freeze").status(TimelineStatus::Done),
                        TimelineEvent::new("3", "Beta").status(TimelineStatus::Current),
                        TimelineEvent::new("4", "Launch"),
                    ],
                }
            }
        }
        let html = render(app);
        let classes: Vec<&str> = html.match_indices(r#"<li class=""#).map(|(i, _)| html[i + 11..].split('"').next().unwrap()).collect();
        assert_eq!(
            classes,
            [
                "timeline-event timeline-event--upcoming",
                "timeline-event timeline-event--current timeline-event--line-solid",
                "timeline-event timeline-event--done timeline-event--line-solid",
                "timeline-event timeline-event--done",
            ],
            "Launch to Beta is still to travel; Beta back to Freeze and Freeze back to Kickoff are done: {html}"
        );
    }

    #[test]
    fn statuses_have_words_and_events_build_up() {
        assert_eq!([TimelineStatus::Done, TimelineStatus::Current, TimelineStatus::Upcoming].map(TimelineStatus::word), ["Done", "Current", "Upcoming"]);
        let event = TimelineEvent::new("3 March", "Kickoff").datetime("2026-03-03").description("All hands").status(TimelineStatus::Done);
        assert_eq!((event.time.as_str(), event.datetime.as_deref(), event.title.as_str(), event.description.as_str()), ("3 March", Some("2026-03-03"), "Kickoff", "All hands"));
        assert_eq!(event.status, TimelineStatus::Done);
        assert_eq!(TimelineEvent::new("a", "b").status, TimelineStatus::Upcoming);
    }

    #[test]
    fn a_timeline_is_an_ordered_list_of_dated_events_with_the_current_one_marked() {
        fn app() -> Element {
            rsx! {
                Timeline { id: "launch", label: "Launch",
                    events: vec![
                        TimelineEvent::new("3 March", "Kickoff").datetime("2026-03-03").description("All hands.").status(TimelineStatus::Done),
                        TimelineEvent::new("Today", "Beta").status(TimelineStatus::Current),
                        TimelineEvent::new("June", "Launch").datetime("2026-06").icon(rsx! { svg { class: "rocket" } }),
                    ],
                }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<ol class="timeline" role="list" id="launch" aria-label="Launch"><li class="timeline-event timeline-event--done timeline-event--line-solid"><span class="timeline-marker" aria-hidden="true"><svg"#), "{html}");
        assert!(html.contains(r#"<div class="timeline-body"><time class="timeline-time" datetime="2026-03-03">3 March</time><p class="timeline-title"><span class="sr-only">Done: </span>Kickoff</p><p class="timeline-description">All hands.</p></div></li>"#), "{html}");
        assert!(html.contains(r#"<li class="timeline-event timeline-event--current" aria-current="step"><span class="timeline-marker" aria-hidden="true"><svg"#), "{html}");
        assert!(html.contains(r#"<time class="timeline-time">Today</time><p class="timeline-title"><span class="sr-only">Current: </span>Beta</p></div>"#), "no datetime, no description: {html}");
        assert!(html.contains(r#"<li class="timeline-event timeline-event--upcoming"><span class="timeline-marker" aria-hidden="true"><svg class="rocket"></svg></span>"#), "the icon replaces the glyph: {html}");
        assert_eq!(html.matches("aria-current").count(), 1, "{html}");
        assert!(!html.contains("reversed"), "{html}");
    }

    #[test]
    fn reversed_shows_the_newest_first_and_says_so() {
        fn app() -> Element {
            rsx! {
                Timeline { reversed: true,
                    events: vec![TimelineEvent::new("1", "First"), TimelineEvent::new("2", "Second"), TimelineEvent::new("3", "Third")],
                }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<ol class="timeline" role="list" reversed=true>"#), "{html}");
        let (first, second, third) = (html.find("First").unwrap(), html.find("Second").unwrap(), html.find("Third").unwrap());
        assert!(third < second && second < first, "{html}");
        assert!(html.contains(r#"<span class="timeline-marker" aria-hidden="true"></span>"#), "an upcoming marker is empty: {html}");
    }

    fn rule(selector: &str) -> &'static str {
        css::rule(css::section("Timeline"), selector)
    }

    #[test]
    fn it_is_drawn_from_tokens_and_tells_statuses_apart_by_shape_and_fill() {
        // 1px: centres the 2px line on the marker; 2px: the line and the marker's ring, heavy enough to see; 25%: how much
        // accent tints the current marker's halo.
        css::assert_tokens_only("Timeline", &["1px", "2px", "25%"]);
        assert!(rule(".timeline-event--done .timeline-marker").contains("background: var(--color-accent)"), "done is filled");
        assert!(rule(".timeline-event--current .timeline-marker").contains("box-shadow"), "current has a halo");
        assert!(rule(".timeline-event--upcoming .timeline-marker").contains("border-style: dashed"), "upcoming is hollow and dashed");
        assert!(rule(".timeline-event:not(:last-child)::before").contains("border-inline-start: 2px dashed"), "a line is dashed unless the stretch has been travelled");
        assert!(rule(".timeline-event--line-solid:not(:last-child)::before").contains("border-inline-start-style: solid"), "solid where the older event of the two is done");
        assert!(rule(".timeline-title").contains("overflow-wrap: anywhere") && rule(".timeline-description").contains("overflow-wrap: anywhere"));
        assert!(!css::section("Timeline").contains("transition"), "nothing moves");
    }
}
