use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="trip-departure""#;

pub const SNIPPET: &str = r#"let today = CivilDate::today();
let mut departure = use_signal(|| None::<CivilDate>);
div { class: "field",
    label { class: "field-label", r#for: "trip-departure", "Departure" }
    DatePicker {
        id: "trip-departure",            // the input's id, for the label
        describedby: "trip-departure-hint",
        value: departure(),
        onchange: move |day: Option<CivilDate>| departure.set(day),   // None when the text is cleared
        min: Some(today),                // typed dates outside min and max are refused too
        max: Some(today.add_months(12)),
        button_label: "Choose departure date",   // names the button and the calendar dialog
    }
    p { class: "field-hint", id: "trip-departure-hint", "Type it as YYYY-MM-DD, or pick it from the calendar." }
}
p { "Leaving " {departure().map(|d| d.to_string()).unwrap_or("on a day to be chosen".into())} }"#;

pub fn demo() -> Element {
    rsx! { DatePickerDemo {} }
}

/// A departure date from today to a year on, typed or picked.
#[component]
fn DatePickerDemo() -> Element {
    let today = CivilDate::today();
    let mut departure = use_signal(|| None::<CivilDate>);
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: min(100%, 24rem);",
            p { class: "muted", "Type a date, or open the calendar: it focuses the chosen day (or today), and choosing a day or pressing Escape puts focus back on the button. On a phone the calendar is a sheet." }
            div { class: "field",
                label { class: "field-label", r#for: "trip-departure", "Departure" }
                DatePicker {
                    id: "trip-departure",
                    describedby: "trip-departure-hint",
                    value: departure(),
                    onchange: move |day: Option<CivilDate>| departure.set(day),
                    min: Some(today),
                    max: Some(today.add_months(12)),
                    button_label: "Choose departure date",
                }
                p { class: "field-hint", id: "trip-departure-hint", "Type it as YYYY-MM-DD, or pick it from the calendar." }
            }
            p { id: "trip-departure-chosen", "Leaving " {departure().map(|d| d.to_string()).unwrap_or("on a day to be chosen".into())} }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_labelled_date_field_that_matches_its_example() {
        let html = render_at("/elements/date-picker");
        assert!(html.contains(r#"<label class="field-label" for="trip-departure">Departure</label>"#), "{html}");
        assert!(html.contains(r#"<input class="input date-picker-input" id="trip-departure""#), "{html}");
        assert!(html.contains(r#"aria-describedby="trip-departure-hint""#), "{html}");
        assert!(html.contains(r#"role="dialog" aria-label="Choose departure date""#), "{html}");
        assert!(html.contains(r#"id="trip-departure-calendar""#), "{html}");
        assert!(html.contains("Leaving on a day to be chosen"), "{html}");
        for text in ["DatePicker {", "id: \"trip-departure\"", "describedby:", "value:", "onchange:", "min:", "max:", "button_label:", "field-hint"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
