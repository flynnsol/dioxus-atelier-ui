use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="visit-calendar""#;

pub const SNIPPET: &str = r#"let today = CivilDate::today();
let mut visit = use_signal(|| Some(today));
// Sundays from tomorrow are closed: they show struck through and cannot be chosen (today stays open).
let sundays = (1..=90).map(|i| today.add_days(i)).filter(|d| d.weekday() == Weekday::Sunday).collect();
Calendar {
    id: "visit-calendar",
    value: visit(),
    onchange: move |day| visit.set(Some(day)),   // Enter, Space or a click chooses
    min: Some(today),                // the arrows and PageUp/PageDown stop at min and max
    max: Some(today.add_days(90)),
    disabled_dates: sundays,
    week_start: Weekday::Monday,     // the default; Weekday::Sunday for a US calendar
    labels: CalendarLabels::default(),   // English; replace the words for another language
}
p { "Visit on " {visit().map(|d| d.to_string()).unwrap_or_default()} }"#;

pub fn demo() -> Element {
    rsx! { CalendarDemo {} }
}

/// A booking calendar from today for ninety days, closed on Sundays.
#[component]
fn CalendarDemo() -> Element {
    let today = CivilDate::today();
    let mut visit = use_signal(|| Some(today));
    let sundays: Vec<CivilDate> = (1..=90).map(|i| today.add_days(i)).filter(|d| d.weekday() == Weekday::Sunday).collect();
    rsx! {
        div { style: "display: grid; gap: var(--space-4); justify-items: start;",
            p { class: "muted", "Tab reaches the chosen day. The arrows move by a day or a week, PageUp and PageDown by a month (Shift for a year), Home and End to the ends of the week." }
            Calendar {
                id: "visit-calendar",
                value: visit(),
                onchange: move |day| visit.set(Some(day)),
                min: Some(today),
                max: Some(today.add_days(90)),
                disabled_dates: sundays,
                week_start: Weekday::Monday,
                labels: CalendarLabels::default(),
            }
            p { id: "visit-chosen", "Visit on " {visit().map(|d| d.to_string()).unwrap_or_default()} }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;
    use atelier_ui::prelude::CivilDate;

    #[test]
    fn its_page_demonstrates_a_bounded_calendar_that_matches_its_example() {
        let html = render_at("/elements/calendar");
        let today = CivilDate::today();
        assert!(html.contains(r#"id="visit-calendar" role="group" aria-labelledby="visit-calendar-title""#), "{html}");
        assert!(html.contains(r#"role="grid" aria-labelledby="visit-calendar-title""#), "{html}");
        let chosen = format!(r#"id="visit-calendar-{today}" role="gridcell" tabindex="0" aria-selected="true" aria-current="date""#);
        assert!(html.contains(&chosen), "today is chosen and the tab stop: {html}");
        assert!(html.contains(r#"id="visit-calendar-previous" type="button" aria-label="Previous month" aria-disabled="true""#), "nothing before today: {html}");
        assert!(html.contains(&format!("Visit on {today}")), "{html}");
        for text in ["Calendar {", "value:", "onchange:", "min:", "max:", "disabled_dates:", "week_start:", "labels:", "visit-calendar"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
