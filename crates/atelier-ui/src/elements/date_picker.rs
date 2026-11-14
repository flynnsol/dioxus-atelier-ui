//! A date field: a text input that takes a typed `YYYY-MM-DD` date, and a button that opens a [`Calendar`] in a
//! [`Popover`] (a sheet at the bottom of a phone's screen).

use dioxus::prelude::*;

use super::calendar::{selectable, Calendar, CalendarLabels, CivilDate, Weekday};
use super::input::non_empty;
use super::popover::Popover;

/// Why typed text is not a date that can be chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateProblem {
    /// Not a real date written `YYYY-MM-DD`.
    Format,
    /// A real date, but before `min`, after `max` or one of the unavailable days.
    Unavailable,
}

/// What typed `text` means: `Ok(None)` when it is blank, `Ok(Some(date))` for a date that can be chosen, or the problem.
pub fn check_typed_date(text: &str, min: Option<CivilDate>, max: Option<CivilDate>, disabled: &[CivilDate]) -> Result<Option<CivilDate>, DateProblem> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let date = CivilDate::parse(text).ok_or(DateProblem::Format)?;
    if selectable(date, min, max, disabled) {
        Ok(Some(date))
    } else {
        Err(DateProblem::Unavailable)
    }
}

/// Focus the calendar's one tab stop (the chosen day, or today), a frame after the popover has focused its first
/// control (the previous month button), as the date picker dialog pattern asks.
pub(crate) fn focus_calendar_script(calendar: &str) -> String {
    format!(
        r#"requestAnimationFrame(() => requestAnimationFrame(() => document.getElementById('{}')?.querySelector('[role=gridcell][tabindex="0"]')?.focus()))"#,
        super::popover::js_str(calendar)
    )
}

/// A calendar icon for the button. Decorative: the button is named by its hidden text.
fn calendar_icon() -> Element {
    rsx! {
        svg { class: "date-picker-icon", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", "focusable": "false",
            rect { x: "3", y: "5", width: "18", height: "16", rx: "2" }
            path { d: "M3 10h18M8 3v4M16 3v4" }
        }
    }
}

/// A date field, such as `DatePicker { id: "start", value: day(), onchange: move |d| day.set(d) }`: a text input
/// that takes a date typed as `YYYY-MM-DD` and a 44px button that opens a [`Calendar`] in a [`Popover`].
///
/// Give it an `id` and point a label's `for` at it (the input takes the id), and pass `describedby` and `invalid`
/// as for an [`Input`](super::Input), so it sits in a form like any field. Controlled: `onchange` receives the new
/// date, or `None` when the text is cleared. Typing a whole available date sends it at once; when the text is left
/// (or Enter is pressed) as something that is not a date, or not an available one, the input is marked invalid and
/// `format_error` or `unavailable_error` is announced in a polite live region (`{id}-format`).
///
/// The button opens a dialog named by `button_label` with the calendar's chosen day (or today) focused; Alt+ArrowDown
/// in the input opens it too. Choosing a day fills in the text, closes the dialog and puts focus back on the button,
/// as Escape does. Beside the field from 48rem; on a phone the dialog is a sheet at the bottom of the screen (at the
/// top when the field is low on it), like every [`Popover`]. `min`, `max`, `disabled_dates`, `week_start`, `today`
/// and `labels` go to the calendar and also bound what may be typed.
#[component]
pub fn DatePicker(
    #[props(default)] value: Option<CivilDate>,
    #[props(default)] onchange: EventHandler<Option<CivilDate>>,
    #[props(default)] id: String,
    #[props(default)] name: String,
    #[props(default)] describedby: String,
    #[props(default)] invalid: bool,
    #[props(default)] required: bool,
    #[props(default)] disabled: bool,
    #[props(default)] min: Option<CivilDate>,
    #[props(default)] max: Option<CivilDate>,
    #[props(default)] disabled_dates: Vec<CivilDate>,
    #[props(default)] week_start: Weekday,
    #[props(default)] today: Option<CivilDate>,
    #[props(default)] labels: CalendarLabels,
    #[props(default = "Choose date".to_string(), into)] button_label: String,
    #[props(default = "Enter a date as YYYY-MM-DD.".to_string(), into)] format_error: String,
    #[props(default = "That date is not available.".to_string(), into)] unavailable_error: String,
) -> Element {
    let base = if id.is_empty() { format!("date-picker-{}", dioxus::core::current_scope_id().0) } else { id };
    let mut text = use_signal(|| value.map(|d| d.to_string()).unwrap_or_default());
    let mut problem = use_signal(|| None::<DateProblem>);
    let mut open = use_signal(|| false);
    // Counts the openings: the calendar is keyed on it, so each opening starts afresh on the chosen day (or today)
    // rather than on the month it was left at.
    let mut opens = use_signal(|| 0u32);
    let mut set_open = move |o: bool| {
        if o && !*open.peek() {
            opens += 1;
        }
        open.set(o);
    };
    // A new value from the owner (or the calendar) rewrites the text, unless the text already says it.
    use_effect(use_reactive!(|value| {
        if CivilDate::parse(&text.peek()) != value {
            text.set(value.map(|d| d.to_string()).unwrap_or_default());
            problem.set(None);
        }
    }));
    let calendar_id = format!("{base}-calendar");
    let focus_id = calendar_id.clone();
    use_effect(move || {
        if open() {
            document::eval(&focus_calendar_script(&focus_id));
        }
    });
    let off = disabled_dates.clone();
    let check = move |t: &str| check_typed_date(t, min, max, &off);
    let mut commit = {
        let check = check.clone();
        // Whether the text is now marked as a problem.
        move || {
            let found = check(&text.peek()).err();
            problem.set(found);
            found.is_some()
        }
    };
    let error_id = format!("{base}-format");
    let described: Vec<&str> = [describedby.as_str(), if problem().is_some() { error_id.as_str() } else { "" }].into_iter().filter(|s| !s.is_empty()).collect();
    let message = match problem() {
        Some(DateProblem::Format) => format_error.clone(),
        Some(DateProblem::Unavailable) => unavailable_error.clone(),
        None => String::new(),
    };
    rsx! {
        div { class: "date-picker",
            div { class: "date-picker-row",
                input {
                    class: "input date-picker-input",
                    id: "{base}",
                    name: non_empty(&name),
                    r#type: "text",
                    inputmode: "numeric",
                    placeholder: "YYYY-MM-DD",
                    autocomplete: "off",
                    value: "{text}",
                    required: required.then_some("true"),
                    disabled: disabled.then_some("true"),
                    aria_invalid: (invalid || problem().is_some()).then_some("true"),
                    aria_describedby: non_empty(&described.join(" ")),
                    oninput: move |e: FormEvent| {
                        let typed = e.value();
                        text.set(typed.clone());
                        problem.set(None);
                        if let Ok(date) = check(&typed) {
                            if date != value {
                                onchange.call(date);
                            }
                        }
                    },
                    onchange: {
                        let mut commit = commit.clone();
                        move |_| {
                            commit();
                        }
                    },
                    onkeydown: move |e: KeyboardEvent| {
                        let key = e.key().to_string();
                        if key == "Enter" {
                            // A date that is not one does not submit the form around the field.
                            if commit() {
                                e.prevent_default();
                            }
                        } else if key == "ArrowDown" && e.modifiers().alt() {
                            e.prevent_default();
                            set_open(true);
                        }
                    },
                }
                if disabled {
                    button { class: "popover-trigger", id: "{base}-button", r#type: "button", disabled: "true",
                        {calendar_icon()}
                        span { class: "sr-only", "{button_label}" }
                    }
                } else {
                    Popover {
                        id: "{base}-popover",
                        label: button_label.clone(),
                        open: Some(open()),
                        onopenchange: set_open,
                        trigger: rsx! {
                            {calendar_icon()}
                            span { class: "sr-only", "{button_label}" }
                        },
                        Calendar {
                            key: "{opens}",
                            id: calendar_id.clone(),
                            value,
                            onchange: move |d: CivilDate| {
                                text.set(d.to_string());
                                problem.set(None);
                                onchange.call(Some(d));
                                open.set(false);
                            },
                            week_start,
                            min,
                            max,
                            disabled_dates: disabled_dates.clone(),
                            today,
                            labels: labels.clone(),
                        }
                    }
                }
            }
            p { class: "field-error", id: "{error_id}", aria_live: "polite",
                if problem().is_some() {
                    span { aria_hidden: "true", "!" }
                    span { "{message}" }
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

    fn d(y: i32, m: u8, day: u8) -> CivilDate {
        CivilDate::new(y, m, day).unwrap()
    }

    #[test]
    fn typed_text_is_blank_a_date_or_a_problem() {
        let (lo, hi, off) = (Some(d(2026, 11, 1)), Some(d(2026, 12, 31)), [d(2026, 11, 20)]);
        let check = |text: &str| check_typed_date(text, lo, hi, &off);
        assert_eq!(check(""), Ok(None));
        assert_eq!(check("   "), Ok(None));
        assert_eq!(check("2026-11-13"), Ok(Some(d(2026, 11, 13))));
        assert_eq!(check(" 2026-12-31 "), Ok(Some(d(2026, 12, 31))));
        for bad in ["2026-11", "13/11/2026", "2026-02-30", "2026-1-5", "tomorrow"] {
            assert_eq!(check(bad), Err(DateProblem::Format), "{bad:?}");
        }
        for unavailable in ["2026-10-31", "2027-01-01", "2026-11-20"] {
            assert_eq!(check(unavailable), Err(DateProblem::Unavailable), "{unavailable:?}");
        }
        assert_eq!(check_typed_date("1900-01-01", None, None, &[]), Ok(Some(d(1900, 1, 1))));
    }

    fn picker() -> Element {
        rsx! {
            DatePicker { id: "trip", name: "trip", describedby: "trip-hint", value: CivilDate::new(2026, 11, 13), today: CivilDate::new(2026, 11, 2) }
        }
    }

    /// The opening tag of the element with `id` in `html`.
    fn tag<'a>(html: &'a str, id: &str) -> &'a str {
        let at = html.find(&format!(r#"id="{id}""#)).unwrap_or_else(|| panic!("no {id}: {html}"));
        let start = html[..at].rfind('<').unwrap();
        &html[start..at + html[at..].find('>').unwrap() + 1]
    }

    #[test]
    fn it_is_a_text_input_for_a_label_with_the_date_typed_out() {
        let html = render(picker);
        let input = tag(&html, "trip");
        assert!(input.starts_with(r#"<input class="input date-picker-input""#), "{input}");
        for attr in [r#"name="trip""#, r#"type="text""#, r#"inputmode="numeric""#, r#"placeholder="YYYY-MM-DD""#, r#"autocomplete="off""#, r#"value="2026-11-13""#, r#"aria-describedby="trip-hint""#] {
            assert!(input.contains(attr), "{attr} in {input}");
        }
        assert!(!input.contains("aria-invalid") && !input.contains("disabled") && !input.contains("required"), "{input}");
        assert!(html.contains(r#"id="trip-format" aria-live="polite"></p>"#), "an empty live region for the format error: {html}");
    }

    #[test]
    fn its_button_opens_a_named_dialog_holding_the_calendar() {
        let html = render(picker);
        let trigger = tag(&html, "trip-popover-trigger");
        assert!(trigger.contains(r#"aria-haspopup="dialog""#) && trigger.contains(r#"aria-expanded="false""#), "{trigger}");
        assert!(html.contains(r#"<span class="sr-only">Choose date</span>"#), "the button is named: {html}");
        assert!(tag(&html, "trip-popover-panel").contains(r#"role="dialog" aria-label="Choose date""#), "{html}");
        let cal = tag(&html, "trip-calendar");
        assert!(cal.contains(r#"class="calendar""#), "{cal}");
        assert!(tag(&html, "trip-calendar-2026-11-13").contains(r#"aria-selected="true""#), "{html}");
        assert!(tag(&html, "trip-calendar-2026-11-02").contains(r#"aria-current="date""#), "{html}");
    }

    #[test]
    fn invalid_required_and_disabled_reach_the_input_and_disabled_has_no_popover() {
        fn app() -> Element {
            rsx! { DatePicker { id: "x", invalid: true, required: true, disabled: true } }
        }
        let html = render(app);
        let input = tag(&html, "x");
        assert!(input.contains(r#"aria-invalid="true""#) && input.contains("required") && input.contains("disabled"), "{input}");
        assert!(!input.contains("value=\"2"), "no value, no text: {input}");
        assert!(!html.contains(r#"role="dialog""#) && !html.contains("calendar-day"), "{html}");
        assert!(tag(&html, "x-button").contains("disabled"), "{html}");
    }

    #[test]
    fn its_focus_script_finds_the_calendar_tab_stop_after_the_popover_has_focused_its_first_control() {
        let script = focus_calendar_script("a'b");
        assert!(script.contains(r#"getElementById('a\'b')?.querySelector('[role=gridcell][tabindex="0"]')?.focus()"#), "{script}");
        assert_eq!(script.matches("requestAnimationFrame").count(), 2, "a frame after the popover's own: {script}");
    }

    #[test]
    fn it_is_drawn_from_tokens_and_shrinks_on_a_phone() {
        // 1px: borders; 44px: touch targets; 48rem: the breakpoint where the popover opens beside its trigger (a media
        // query cannot read a token); 100%: never wider than its container.
        css::assert_tokens_only("DatePicker", &["1px", "44px", "48rem", "100%"]);
        let css = css::section("DatePicker");
        assert!(css::rule(css, ".date-picker-input").contains("min-width: 0"), "the input gives way: {css}");
        assert!(css.contains("inset-inline-end: 0"), "from 48rem the calendar lines up with the button's end: {css}");
    }
}
