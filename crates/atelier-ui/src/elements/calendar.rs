//! A month grid that picks one date, with the keyboard of the WAI-ARIA date grid, and the small civil-date type it
//! counts with (no date crate: proleptic Gregorian dates, no time zones).

use dioxus::prelude::*;

/// A day of the week. `Sunday` is 0 and `Saturday` 6, as in JavaScript's `Date.getDay()`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Weekday {
    Sunday,
    #[default]
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

/// A calendar date in the proleptic Gregorian calendar. Always valid: build one with [`CivilDate::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDate {
    year: i32,
    month: u8,
    day: u8,
}

impl Weekday {
    /// Sunday first, as the weekday names in [`CalendarLabels`] are.
    pub const ALL: [Weekday; 7] = [Self::Sunday, Self::Monday, Self::Tuesday, Self::Wednesday, Self::Thursday, Self::Friday, Self::Saturday];

    /// 0 for Sunday to 6 for Saturday.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Whether `year` has a 29 February.
pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// The number of days in `month` (1 to 12) of `year`; 0 for a month out of range.
pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

impl CivilDate {
    /// The first date there is: 0000-01-01. Dates keep to four-digit years, so they print as `YYYY-MM-DD` and
    /// [`parse`](Self::parse) back.
    pub const MIN: Self = Self { year: 0, month: 1, day: 1 };
    /// The last date there is: 9999-12-31. Adding days or months past it stops there.
    pub const MAX: Self = Self { year: 9999, month: 12, day: 31 };

    /// The date, or `None` when the month or the day does not exist, or the year is not 0 to 9999.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        ((0..=9999).contains(&year) && day >= 1 && day <= days_in_month(year, month)).then_some(Self { year, month, day })
    }

    /// Days since 1970-01-01 (H. Hinnant's `days_from_civil`).
    fn to_days(self) -> i64 {
        let (m, d) = (self.month as i64, self.day as i64);
        let y = self.year as i64 - (m <= 2) as i64;
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The date `days` after 1970-01-01 (H. Hinnant's `civil_from_days`).
    fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = (yoe + era * 400 + (month <= 2) as i64) as i32;
        Self { year, month, day }
    }
    pub fn year(self) -> i32 {
        self.year
    }
    pub fn month(self) -> u8 {
        self.month
    }
    pub fn day(self) -> u8 {
        self.day
    }
    pub fn weekday(self) -> Weekday {
        // 1970-01-01 was a Thursday.
        Weekday::ALL[(self.to_days() + 4).rem_euclid(7) as usize]
    }
    /// `days` later (earlier when negative), kept between [`MIN`](Self::MIN) and [`MAX`](Self::MAX).
    pub fn add_days(self, days: i64) -> Self {
        Self::from_days(self.to_days().saturating_add(days).clamp(Self::MIN.to_days(), Self::MAX.to_days()))
    }
    /// `months` later (earlier when negative), on the same day, or the month's last day when it is shorter; kept
    /// between [`MIN`](Self::MIN) and [`MAX`](Self::MAX).
    pub fn add_months(self, months: i32) -> Self {
        let index = self.year as i64 * 12 + self.month as i64 - 1 + months as i64;
        if index < 0 {
            return Self::MIN;
        }
        if index > 9999 * 12 + 11 {
            return Self::MAX;
        }
        let (year, month) = (index.div_euclid(12) as i32, (index.rem_euclid(12) + 1) as u8);
        Self { year, month, day: self.day.min(days_in_month(year, month)) }
    }
    /// The first day of its month.
    pub fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }
    /// The last day of its month.
    pub fn last_of_month(self) -> Self {
        Self { day: days_in_month(self.year, self.month), ..self }
    }
    /// Parse `YYYY-MM-DD` (ISO 8601, four digits, two and two), or `None`.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.trim().split('-');
        let mut part = |len: usize| parts.next().filter(|p| p.len() == len && p.bytes().all(|b| b.is_ascii_digit()));
        let (year, month, day) = (part(4)?.parse().ok()?, part(2)?.parse().ok()?, part(2)?.parse().ok()?);
        if parts.next().is_some() {
            return None;
        }
        Self::new(year, month, day)
    }
    /// Today's date where the code runs: the browser's local date in wasm, the UTC date elsewhere.
    ///
    /// On a server (server rendering, then hydrating in the browser) the two can differ for the hours either side of
    /// midnight where the reader is, so a [`Calendar`] would mark one day on the server and another in the browser. In
    /// such an app pass `today` explicitly from one source, such as the date the browser reports, rather than relying
    /// on this default.
    pub fn today() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            let now = clock::Date::new();
            Self::new(now.get_full_year() as i32, now.get_month() as u8 + 1, now.get_date() as u8).unwrap_or(Self::EPOCH)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            Self::from_days((secs / 86_400) as i64)
        }
    }

    /// 1970-01-01.
    pub const EPOCH: Self = Self { year: 1970, month: 1, day: 1 };
}

/// The webview's local date as `[year, month, day]`, for a Calendar off wasm (desktop).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
const LOCAL_DATE_JS: &str = "const d = new Date(); return [d.getFullYear(), d.getMonth() + 1, d.getDate()];";

/// [`LOCAL_DATE_JS`] once the webview's next local midnight has passed (`Date` arithmetic, so DST days are right).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
const NEXT_LOCAL_DATE_JS: &str = "const n = new Date(); await new Promise((r) => setTimeout(r, new Date(n.getFullYear(), n.getMonth(), \
     n.getDate() + 1) - n)); const d = new Date(); return [d.getFullYear(), d.getMonth() + 1, d.getDate()];";

/// The date [`LOCAL_DATE_JS`] reports, if it is one.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn local_date([year, month, day]: [i32; 3]) -> Option<CivilDate> {
    CivilDate::new(year, u8::try_from(month).ok()?, u8::try_from(day).ok()?)
}

/// `given`, or the clock's date. Natively that is the UTC date, so in a webview (desktop) the Calendar asks the
/// webview for the reader's local date, and again after each local midnight (effects never run on a server).
fn use_today(given: Option<CivilDate>) -> CivilDate {
    let local = use_signal(|| None::<CivilDate>);
    #[cfg(not(target_arch = "wasm32"))]
    use_effect(move || {
        let mut local = local;
        if given.is_none() {
            spawn(async move {
                let mut script = LOCAL_DATE_JS;
                while let Ok(answer) = document::eval(script).join::<[i32; 3]>().await {
                    if let Some(day) = local_date(answer).filter(|day| *local.peek() != Some(*day)) {
                        local.set(Some(day));
                    }
                    script = NEXT_LOCAL_DATE_JS;
                }
            });
        }
    });
    given.or(local()).unwrap_or_else(CivilDate::today)
}

/// Where the focused day goes when today changes from `last_today` to `today` (on desktop, when the webview's local
/// date arrives and at each local midnight): to today, kept within `min` and `max`, but only with no `value` and
/// while the focus is still where `last_today` put it. `None` leaves the focus alone.
pub(crate) fn reseed_focus(
    value: Option<CivilDate>,
    focus: CivilDate,
    last_today: CivilDate,
    today: CivilDate,
    min: Option<CivilDate>,
    max: Option<CivilDate>,
) -> Option<CivilDate> {
    let next = clamp_date(today, min, max);
    (value.is_none() && today != last_today && focus == clamp_date(last_today, min, max) && next != focus).then_some(next)
}

/// The browser's clock, for [`CivilDate::today`], through the global `Date` (no js-sys dependency).
#[cfg(target_arch = "wasm32")]
mod clock {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        pub type Date;
        #[wasm_bindgen(constructor)]
        pub fn new() -> Date;
        #[wasm_bindgen(method, js_name = getFullYear)]
        pub fn get_full_year(this: &Date) -> f64;
        #[wasm_bindgen(method, js_name = getMonth)]
        pub fn get_month(this: &Date) -> f64;
        #[wasm_bindgen(method, js_name = getDate)]
        pub fn get_date(this: &Date) -> f64;
    }
}

impl std::fmt::Display for CivilDate {
    /// `YYYY-MM-DD`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// The days of the month of `year` and `month` in whole weeks starting on `week_start`: `None` for the blank cells
/// before the first and after the last. Its length is a multiple of 7 (28 to 42).
pub fn month_grid(year: i32, month: u8, week_start: Weekday) -> Vec<Option<CivilDate>> {
    let Some(first) = CivilDate::new(year, month, 1) else { return Vec::new() };
    let lead = (first.weekday().index() + 7 - week_start.index()) % 7;
    let mut cells = vec![None; lead];
    cells.extend((0..days_in_month(year, month) as i64).map(|i| Some(first.add_days(i))));
    cells.resize(cells.len().div_ceil(7) * 7, None);
    cells
}

/// Where a key moves the focused day in a date grid (WAI-ARIA APG): the arrows by a day or a week, PageUp and
/// PageDown by a month (with Shift, a year), Home and End to the first and last day of the week. `None` for any
/// other key, and for any key held with Alt, Ctrl or Meta (Alt+ArrowLeft is the browser's Back) or with Shift but on
/// PageUp and PageDown: those are left to the browser.
pub fn calendar_move(date: CivilDate, key: &str, modifiers: Modifiers, week_start: Weekday) -> Option<CivilDate> {
    let shift = modifiers.contains(Modifiers::SHIFT);
    if modifiers.intersects(Modifiers::ALT | Modifiers::CONTROL | Modifiers::META) || (shift && !key.starts_with("Page")) {
        return None;
    }
    let into_week = ((date.weekday().index() + 7 - week_start.index()) % 7) as i64;
    let years = if shift { 12 } else { 1 };
    Some(match key {
        "ArrowRight" => date.add_days(1),
        "ArrowLeft" => date.add_days(-1),
        "ArrowDown" => date.add_days(7),
        "ArrowUp" => date.add_days(-7),
        "PageDown" => date.add_months(years),
        "PageUp" => date.add_months(-years),
        "Home" => date.add_days(-into_week),
        "End" => date.add_days(6 - into_week),
        _ => return None,
    })
}

/// Whether `key` chooses the focused day: Enter or Space with no modifier.
pub(crate) fn chooses(key: &str, modifiers: Modifiers) -> bool {
    matches!(key, "Enter" | " ") && modifiers.is_empty()
}

/// `date` kept between `min` and `max`, either of which may be open.
pub(crate) fn clamp_date(date: CivilDate, min: Option<CivilDate>, max: Option<CivilDate>) -> CivilDate {
    let date = min.map_or(date, |m| date.max(m));
    max.map_or(date, |m| date.min(m))
}

/// Whether `date` can be chosen: inside `min` and `max` and not one of `disabled`.
pub(crate) fn selectable(date: CivilDate, min: Option<CivilDate>, max: Option<CivilDate>, disabled: &[CivilDate]) -> bool {
    clamp_date(date, min, max) == date && !disabled.contains(&date)
}

/// The words a [`Calendar`] shows and reads out. English by default; replace them for another language.
#[derive(Clone, Debug, PartialEq)]
pub struct CalendarLabels {
    /// January first.
    pub months: [&'static str; 12],
    /// Sunday first, read out for each column.
    pub weekdays: [&'static str; 7],
    /// Sunday first, shown over each column.
    pub weekdays_short: [&'static str; 7],
    pub previous_month: &'static str,
    pub next_month: &'static str,
}

impl Default for CalendarLabels {
    fn default() -> Self {
        Self {
            months: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
            weekdays: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
            weekdays_short: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"],
            previous_month: "Previous month",
            next_month: "Next month",
        }
    }
}

impl CalendarLabels {
    /// "November 2026".
    pub fn month_title(&self, date: CivilDate) -> String {
        format!("{} {}", self.months[date.month as usize - 1], date.year)
    }
    /// "Friday 13 November 2026", the name of a day's cell.
    pub fn date_name(&self, date: CivilDate) -> String {
        format!("{} {} {} {}", self.weekdays[date.weekday().index()], date.day, self.months[date.month as usize - 1], date.year)
    }
}

/// Focus the element `id` once the browser has drawn the frame.
pub(crate) fn focus_day_script(id: &str) -> String {
    format!("requestAnimationFrame(() => document.getElementById('{}')?.focus())", super::popover::js_str(id))
}

/// A chevron for the month buttons, pointing back (`flip`) or on. Decorative: the button carries the name.
fn chevron(flip: bool) -> Element {
    let d = if flip { "M15 6l-6 6 6 6" } else { "M9 6l6 6-6 6" };
    rsx! {
        svg { class: "calendar-chevron", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", "focusable": "false",
            path { d }
        }
    }
}

/// A month grid that picks one date, such as
/// `Calendar { value: day(), onchange: move |d| day.set(Some(d)) }`.
///
/// It follows the WAI-ARIA date grid: a `role="grid"` named by the month title, one row per week and a `gridcell`
/// per day, with the focused day the only one in the tab order (roving tabindex). The arrows move by a day or a week,
/// PageUp and PageDown by a month (with Shift, a year), Home and End to the ends of the week, and Enter or Space
/// chooses the day; moving past the month shows the next one. The previous and next month buttons are 44px native
/// buttons. Controlled: pass `value` and update it from `onchange`.
///
/// The chosen day carries `aria-selected="true"` and a filled accent; today (`today`, or the clock's date) carries
/// `aria-current="date"` and a ring. Days outside `min` and `max` or in `disabled_dates` are `aria-disabled` and
/// struck through: focus may rest on them, but they cannot be chosen. `week_start` picks the first column (Monday by
/// default) and `labels` the words. Day cells are 44px tall, and 44px wide wherever seven of them fit.
#[component]
pub fn Calendar(
    #[props(default)] value: Option<CivilDate>,
    #[props(default)] onchange: EventHandler<CivilDate>,
    #[props(default)] week_start: Weekday,
    #[props(default)] min: Option<CivilDate>,
    #[props(default)] max: Option<CivilDate>,
    #[props(default)] disabled_dates: Vec<CivilDate>,
    #[props(default)] today: Option<CivilDate>,
    #[props(default)] labels: CalendarLabels,
    #[props(default)] id: String,
) -> Element {
    let base = if id.is_empty() { format!("calendar-{}", dioxus::core::current_scope_id().0) } else { id };
    let today = use_today(today);
    // Open ends are the first and last dates there are, so the month buttons stop at 0000-01 and 9999-12.
    let (min, max) = (Some(min.unwrap_or(CivilDate::MIN)), Some(max.unwrap_or(CivilDate::MAX)));
    let mut focus = use_signal(|| clamp_date(value.unwrap_or(today), min, max));
    // On desktop the local date arrives after the first render and changes at midnight: follow it, unless something
    // else set the focus.
    let mut last_today = use_hook(|| CopyValue::new(today));
    use_effect(use_reactive!(|today, value| {
        let before = last_today();
        if today != before {
            last_today.set(today);
            let now = *focus.peek();
            if let Some(day) = reseed_focus(value, now, before, today, min, max) {
                focus.set(day);
            }
        }
    }));
    // Set by a key that moved the focused day: once that day is drawn, focus goes to it.
    let mut pending = use_signal(|| false);
    // A new value from the owner (a typed date, say) shows its month.
    use_effect(use_reactive!(|value, min, max| {
        if let Some(v) = value {
            focus.set(clamp_date(v, min, max));
        }
    }));
    let focus_base = base.clone();
    use_effect(move || {
        if pending() {
            pending.set(false);
            document::eval(&focus_day_script(&format!("{focus_base}-{}", focus.peek())));
        }
    });
    let shown = focus();
    let title_id = format!("{base}-title");
    let previous_off = min.is_some_and(|m| shown.first_of_month() <= m);
    let next_off = max.is_some_and(|m| shown.last_of_month() >= m);
    // aria-disabled rather than disabled at the ends: a button that turns off as it is pressed keeps focus, so the
    // keyboard is not dropped on the page (and Escape still reaches a popover around the calendar).
    let mut step = move |months: i32, off: bool| {
        if !off {
            focus.set(clamp_date(focus().add_months(months), min, max));
        }
    };
    let off = disabled_dates.clone();
    let can_choose = move |d: CivilDate| selectable(d, min, max, &off);
    let weeks: Vec<Vec<Option<CivilDate>>> = month_grid(shown.year, shown.month, week_start).chunks(7).map(<[_]>::to_vec).collect();
    let columns: Vec<Weekday> = (0..7).map(|i| Weekday::ALL[(week_start.index() + i) % 7]).collect();
    rsx! {
        div { class: "calendar", id: "{base}", role: "group", aria_labelledby: "{title_id}",
            div { class: "calendar-header",
                button {
                    class: "calendar-nav",
                    id: "{base}-previous",
                    r#type: "button",
                    aria_label: labels.previous_month,
                    aria_disabled: previous_off.then_some("true"),
                    onclick: move |_| step(-1, previous_off),
                    {chevron(true)}
                }
                div { class: "calendar-title", id: "{title_id}", aria_live: "polite", {labels.month_title(shown)} }
                button {
                    class: "calendar-nav",
                    id: "{base}-next",
                    r#type: "button",
                    aria_label: labels.next_month,
                    aria_disabled: next_off.then_some("true"),
                    onclick: move |_| step(1, next_off),
                    {chevron(false)}
                }
            }
            div {
                class: "calendar-grid",
                role: "grid",
                aria_labelledby: "{title_id}",
                onkeydown: {
                    let can_choose = can_choose.clone();
                    move |e: KeyboardEvent| {
                        let key = e.key().to_string();
                        let at = focus();
                        if chooses(&key, e.modifiers()) {
                            e.prevent_default();
                            if can_choose(at) {
                                onchange.call(at);
                            }
                        } else if let Some(next) = calendar_move(at, &key, e.modifiers(), week_start) {
                            e.prevent_default();
                            focus.set(clamp_date(next, min, max));
                            pending.set(true);
                        }
                    }
                },
                div { class: "calendar-row", role: "row",
                    for day in columns {
                        div { class: "calendar-weekday", role: "columnheader", aria_label: labels.weekdays[day.index()], {labels.weekdays_short[day.index()]} }
                    }
                }
                for week in weeks {
                    div { class: "calendar-row", role: "row",
                        for cell in week {
                            match cell {
                                None => rsx! { div { class: "calendar-day calendar-day--blank", role: "gridcell", aria_hidden: "true" } },
                                Some(date) => {
                                    let open = can_choose(date);
                                    rsx! {
                                        div {
                                            class: "calendar-day",
                                            id: "{base}-{date}",
                                            role: "gridcell",
                                            tabindex: if date == shown { "0" } else { "-1" },
                                            aria_selected: "{value == Some(date)}",
                                            aria_current: (date == today).then_some("date"),
                                            aria_disabled: (!open).then_some("true"),
                                            aria_label: labels.date_name(date),
                                            onclick: move |_| {
                                                focus.set(date);
                                                if open {
                                                    onchange.call(date);
                                                }
                                            },
                                            "{date.day}"
                                        }
                                    }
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
    fn off_wasm_today_comes_from_the_webviews_local_clock() {
        // Natively the clock gives the UTC date; a desktop webview knows the reader's local one.
        assert_eq!(LOCAL_DATE_JS, "const d = new Date(); return [d.getFullYear(), d.getMonth() + 1, d.getDate()];");
        assert_eq!(local_date([2026, 3, 9]), CivilDate::new(2026, 3, 9));
        assert_eq!(local_date([2026, 13, 9]), None, "nonsense from the webview is ignored");
    }

    #[test]
    fn off_wasm_today_is_asked_again_at_each_local_midnight() {
        // Asked once, today went stale at the webview's midnight: a run across it marked yesterday (DAU-218).
        assert_eq!(
            NEXT_LOCAL_DATE_JS,
            "const n = new Date(); await new Promise((r) => setTimeout(r, new Date(n.getFullYear(), n.getMonth(), \
             n.getDate() + 1) - n)); const d = new Date(); return [d.getFullYear(), d.getMonth() + 1, d.getDate()];"
        );
        assert!(NEXT_LOCAL_DATE_JS.ends_with(LOCAL_DATE_JS), "it reports the date as the first ask does");
    }

    #[test]
    fn the_local_date_moves_the_grid_only_if_nothing_else_set_the_focus() {
        let d = |y, m, day| CivilDate::new(y, m, day).unwrap();
        let (utc, local) = (d(2026, 11, 30), d(2026, 12, 1));
        let (min, max) = (Some(CivilDate::MIN), Some(CivilDate::MAX));
        // Opened on the UTC day, untouched: go to the local day, so the grid shows its month and today's ring.
        assert_eq!(reseed_focus(None, utc, utc, local, min, max), Some(local));
        assert_eq!(reseed_focus(None, local, local, d(2026, 12, 2), min, max), Some(d(2026, 12, 2)), "and on at midnight");
        assert_eq!(reseed_focus(Some(d(2026, 11, 2)), d(2026, 11, 2), utc, local, min, max), None, "the owner's value wins");
        assert_eq!(reseed_focus(None, d(2026, 10, 30), utc, local, min, max), None, "the reader moved: leave it");
        assert_eq!(reseed_focus(None, utc, utc, utc, min, max), None, "the same day: nothing to do");
        let max = Some(d(2026, 11, 30));
        assert_eq!(reseed_focus(None, utc, utc, local, min, max), None, "kept within max, so already there");
    }

    fn d(y: i32, m: u8, day: u8) -> CivilDate {
        CivilDate::new(y, m, day).unwrap()
    }

    #[test]
    fn every_day_from_1600_to_2400_follows_the_one_before_it() {
        let mut date = d(1600, 1, 1);
        let mut weekday = date.weekday().index();
        while date < d(2400, 12, 31) {
            let next = date.add_days(1);
            let expected = CivilDate::new(date.year(), date.month(), date.day() + 1)
                .or_else(|| CivilDate::new(date.year(), date.month() + 1, 1))
                .unwrap_or_else(|| d(date.year() + 1, 1, 1));
            assert_eq!(next, expected, "after {date}");
            weekday = (weekday + 1) % 7;
            assert_eq!(next.weekday().index(), weekday, "{next}");
            assert_eq!(next.add_days(-1), date);
            date = next;
        }
    }

    #[test]
    fn the_grid_leads_with_blanks_up_to_the_first_weekday_and_fills_whole_weeks() {
        // November 2026 starts on a Sunday and has 30 days.
        let monday = month_grid(2026, 11, Weekday::Monday);
        assert_eq!(monday.len(), 42);
        assert!(monday[..6].iter().all(Option::is_none), "six blanks before Sunday the 1st");
        assert_eq!(monday[6], Some(d(2026, 11, 1)));
        assert_eq!(monday[35], Some(d(2026, 11, 30)));
        assert!(monday[36..].iter().all(Option::is_none));
        let sunday = month_grid(2026, 11, Weekday::Sunday);
        assert_eq!(sunday.len(), 35);
        assert_eq!(sunday[0], Some(d(2026, 11, 1)));
        // February 2026 starts on a Sunday and fills exactly four weeks from Sunday.
        assert_eq!(month_grid(2026, 2, Weekday::Sunday).len(), 28);
        assert_eq!(month_grid(2026, 2, Weekday::Monday).len(), 35);
        // A leap February from a Saturday start.
        let leap = month_grid(2024, 2, Weekday::Saturday);
        assert_eq!(leap.iter().flatten().count(), 29);
        assert_eq!(leap.len() % 7, 0);
        for (i, cell) in leap.iter().enumerate() {
            if let Some(date) = cell {
                assert_eq!((date.weekday().index() + 7 - Weekday::Saturday.index()) % 7, i % 7, "{date} is in its weekday's column");
            }
        }
    }

    #[test]
    fn keys_move_by_day_week_month_and_year_as_in_the_date_grid_pattern() {
        let mon = Weekday::Monday;
        let at = d(2026, 11, 13); // a Friday
        let (none, shift) = (Modifiers::empty(), Modifiers::SHIFT);
        let go = |key: &str, m: Modifiers| calendar_move(at, key, m, mon);
        assert_eq!(go("ArrowRight", none), Some(d(2026, 11, 14)));
        assert_eq!(go("ArrowLeft", none), Some(d(2026, 11, 12)));
        assert_eq!(go("ArrowDown", none), Some(d(2026, 11, 20)));
        assert_eq!(go("ArrowUp", none), Some(d(2026, 11, 6)));
        assert_eq!(go("PageDown", none), Some(d(2026, 12, 13)));
        assert_eq!(go("PageUp", none), Some(d(2026, 10, 13)));
        assert_eq!(go("PageDown", shift), Some(d(2027, 11, 13)));
        assert_eq!(go("PageUp", shift), Some(d(2025, 11, 13)));
        assert_eq!(go("Home", none), Some(d(2026, 11, 9)), "Monday of the week");
        assert_eq!(go("End", none), Some(d(2026, 11, 15)), "Sunday of the week");
        assert_eq!(calendar_move(at, "Home", none, Weekday::Sunday), Some(d(2026, 11, 8)));
        assert_eq!(calendar_move(at, "End", none, Weekday::Sunday), Some(d(2026, 11, 14)));
        assert_eq!(calendar_move(d(2026, 11, 8), "Home", none, Weekday::Sunday), Some(d(2026, 11, 8)), "already the first day");
        for key in ["Enter", " ", "Tab", "Escape", "a"] {
            assert_eq!(go(key, none), None, "{key:?}");
        }
        // Across the month and year ends, and clamped to the shorter month.
        assert_eq!(calendar_move(d(2026, 12, 31), "ArrowRight", none, mon), Some(d(2027, 1, 1)));
        assert_eq!(calendar_move(d(2026, 1, 31), "PageDown", none, mon), Some(d(2026, 2, 28)));
        assert_eq!(calendar_move(d(2024, 2, 29), "PageDown", shift, mon), Some(d(2025, 2, 28)));
    }

    #[test]
    fn keys_with_alt_ctrl_or_meta_and_shift_but_on_the_page_keys_are_left_to_the_browser() {
        let (at, mon) = (d(2026, 11, 13), Weekday::Monday);
        for m in [Modifiers::ALT, Modifiers::CONTROL, Modifiers::META, Modifiers::ALT | Modifiers::SHIFT] {
            for key in ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End"] {
                assert_eq!(calendar_move(at, key, m, mon), None, "{m:?} {key}: Alt+ArrowLeft is the browser's Back");
            }
            assert!(!chooses("Enter", m) && !chooses(" ", m), "{m:?}");
        }
        for key in ["ArrowLeft", "ArrowDown", "Home", "End"] {
            assert_eq!(calendar_move(at, key, Modifiers::SHIFT, mon), None, "Shift+{key}");
        }
        assert!(chooses("Enter", Modifiers::empty()) && chooses(" ", Modifiers::empty()));
        assert!(!chooses("Enter", Modifiers::SHIFT) && !chooses("a", Modifiers::empty()));
    }

    #[test]
    fn dates_stay_within_the_four_digit_years_so_they_print_and_parse_back() {
        assert_eq!(CivilDate::MIN, d(0, 1, 1));
        assert_eq!(CivilDate::MAX, d(9999, 12, 31));
        assert!(CivilDate::new(10_000, 1, 1).is_none() && CivilDate::new(-1, 12, 31).is_none());
        assert_eq!(CivilDate::MAX.add_days(1), CivilDate::MAX);
        assert_eq!(CivilDate::MAX.add_months(1), CivilDate::MAX);
        assert_eq!(d(9999, 11, 30).add_months(12), CivilDate::MAX);
        assert_eq!(d(9999, 12, 30).add_days(5), CivilDate::MAX);
        assert_eq!(CivilDate::MIN.add_days(-1), CivilDate::MIN);
        assert_eq!(d(0, 2, 15).add_months(-3), CivilDate::MIN);
        for date in [CivilDate::MIN, CivilDate::MAX] {
            assert_eq!(CivilDate::parse(&date.to_string()), Some(date), "{date}");
        }
        assert_eq!(calendar_move(CivilDate::MAX, "PageDown", Modifiers::SHIFT, Weekday::Monday), Some(CivilDate::MAX));
        fn last() -> Element {
            rsx! { Calendar { id: "z", value: CivilDate::new(9999, 12, 31) } }
        }
        let html = render(last);
        assert!(tag(&html, "z-next").contains(r#"aria-disabled="true""#), "no month after 9999-12: {html}");
    }

    #[test]
    fn dates_are_kept_within_min_and_max_and_disabled_ones_cannot_be_chosen() {
        let (lo, hi) = (Some(d(2026, 11, 5)), Some(d(2026, 11, 25)));
        assert_eq!(clamp_date(d(2026, 11, 1), lo, hi), d(2026, 11, 5));
        assert_eq!(clamp_date(d(2026, 12, 1), lo, hi), d(2026, 11, 25));
        assert_eq!(clamp_date(d(2026, 11, 10), lo, hi), d(2026, 11, 10));
        assert_eq!(clamp_date(d(1900, 1, 1), None, None), d(1900, 1, 1));
        let off = [d(2026, 11, 20)];
        assert!(selectable(d(2026, 11, 5), lo, hi, &off) && selectable(d(2026, 11, 25), lo, hi, &off), "the ends are inside");
        assert!(!selectable(d(2026, 11, 4), lo, hi, &off) && !selectable(d(2026, 11, 26), lo, hi, &off));
        assert!(!selectable(d(2026, 11, 20), lo, hi, &off));
        assert!(selectable(d(2026, 11, 20), None, None, &[]));
    }

    #[test]
    fn the_labels_name_months_and_days_in_english_unless_replaced() {
        let en = CalendarLabels::default();
        assert_eq!(en.month_title(d(2026, 11, 13)), "November 2026");
        assert_eq!(en.date_name(d(2026, 11, 13)), "Friday 13 November 2026");
        let fr = CalendarLabels {
            months: ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"],
            weekdays: ["dimanche", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi"],
            ..CalendarLabels::default()
        };
        assert_eq!(fr.date_name(d(2026, 2, 1)), "dimanche 1 février 2026");
    }

    /// The opening tag of the element with `id` in `html`.
    fn tag<'a>(html: &'a str, id: &str) -> &'a str {
        let at = html.find(&format!(r#"id="{id}""#)).unwrap_or_else(|| panic!("no {id}: {html}"));
        let start = html[..at].rfind('<').unwrap();
        &html[start..at + html[at..].find('>').unwrap() + 1]
    }

    fn november() -> Element {
        rsx! {
            Calendar { id: "cal", value: CivilDate::new(2026, 11, 13), today: CivilDate::new(2026, 11, 2) }
        }
    }

    #[test]
    fn it_renders_a_grid_of_rows_named_by_the_month_title() {
        let html = render(november);
        assert!(tag(&html, "cal").contains(r#"role="group" aria-labelledby="cal-title""#), "{html}");
        assert!(html.contains(r#"id="cal-title" aria-live="polite">November 2026</"#), "{html}");
        assert!(html.contains(r#"role="grid" aria-labelledby="cal-title""#), "{html}");
        assert_eq!(html.matches(r#"role="row""#).count(), 7, "a header row and six weeks: {html}");
        assert_eq!(html.matches(r#"role="columnheader""#).count(), 7);
        assert_eq!(html.matches(r#"role="gridcell""#).count(), 42);
        // November 2026 from Monday: six blanks before the 1st and six after the 30th, hidden from screen readers.
        assert_eq!(html.matches(r#"<div class="calendar-day calendar-day--blank" role="gridcell" aria-hidden="true"></div>"#).count(), 12, "{html}");
        let first = html.find(r#"role="columnheader""#).unwrap();
        assert!(html[first..].starts_with(r#"role="columnheader" aria-label="Monday">Mo<"#), "weeks start on Monday by default: {html}");
    }

    #[test]
    fn the_chosen_day_is_selected_and_the_one_tab_stop_and_today_is_marked() {
        let html = render(november);
        let chosen = tag(&html, "cal-2026-11-13");
        assert!(chosen.contains(r#"tabindex="0""#) && chosen.contains(r#"aria-selected="true""#), "{chosen}");
        assert!(chosen.contains(r#"aria-label="Friday 13 November 2026""#), "{chosen}");
        assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "one day in the tab order: {html}");
        assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1);
        let today = tag(&html, "cal-2026-11-02");
        assert!(today.contains(r#"aria-current="date""#) && today.contains(r#"tabindex="-1""#) && today.contains(r#"aria-selected="false""#), "{today}");
        assert_eq!(html.matches("aria-current").count(), 1);
    }

    #[test]
    fn the_month_buttons_are_named_and_disabled_at_min_and_max() {
        let html = render(november);
        assert!(tag(&html, "cal-previous").contains(r#"aria-label="Previous month""#), "{html}");
        assert!(!tag(&html, "cal-previous").contains("disabled") && !tag(&html, "cal-next").contains("disabled"), "{html}");
        // aria-disabled, not disabled: a button that turns off under the pointer or the keyboard keeps focus, so Escape
        // still reaches a popover around the calendar.
        fn bounded() -> Element {
            rsx! {
                Calendar {
                    id: "b",
                    value: CivilDate::new(2026, 11, 13),
                    min: CivilDate::new(2026, 11, 5),
                    max: CivilDate::new(2026, 11, 28),
                    disabled_dates: vec![CivilDate::new(2026, 11, 20).unwrap()],
                    week_start: Weekday::Sunday,
                }
            }
        }
        let html = render(bounded);
        for button in ["b-previous", "b-next"] {
            let tag = tag(&html, button);
            assert!(tag.contains(r#"aria-disabled="true""#) && !tag.contains(" disabled"), "{tag}");
        }
        for day in ["2026-11-04", "2026-11-20", "2026-11-29"] {
            assert!(tag(&html, &format!("b-{day}")).contains(r#"aria-disabled="true""#), "{day}: {html}");
        }
        assert!(!tag(&html, "b-2026-11-05").contains("aria-disabled"), "{html}");
        let first = html.find(r#"role="columnheader""#).unwrap();
        assert!(html[first..].starts_with(r#"role="columnheader" aria-label="Sunday">Su<"#), "{html}");
        assert_eq!(html.matches(r#"role="gridcell""#).count(), 35, "{html}");
    }

    #[test]
    fn with_no_value_it_opens_on_today_kept_within_min_and_max() {
        fn app() -> Element {
            rsx! { Calendar { id: "t", today: CivilDate::new(2026, 3, 9), min: CivilDate::new(2026, 4, 2) } }
        }
        let html = render(app);
        assert!(html.contains(">April 2026</"), "{html}");
        assert!(tag(&html, "t-2026-04-02").contains(r#"tabindex="0""#), "{html}");
        assert!(!html.contains(r#"aria-selected="true""#) && !html.contains("aria-current"), "{html}");
    }

    fn rule(selector: &str) -> &'static str {
        css::rule(css::section("Calendar"), selector)
    }

    #[test]
    fn day_cells_are_44px_tall_and_44px_wide_unless_the_screen_is_too_narrow_for_seven() {
        // The documented exception: seven 44px columns need 308px. Where there is less (the gallery's padded demo on a
        // phone) the columns shrink (minmax(0, 44px)), to about 42px at 390 and 32px at 320; the cells stay 44px tall, still
        // above the 24px of WCAG 2.5.8. tests/browser/test_calendar.py measures them.
        assert!(rule(".calendar-row").contains("grid-template-columns: repeat(7, minmax(0, 44px))"));
        assert!(rule(".calendar-day").contains("min-height: 44px"));
        assert!(rule(".calendar-nav").contains("min-height: 44px") && rule(".calendar-nav").contains("min-width: 44px"));
        assert!(rule(".calendar").contains("max-width: 100%"), "it never widens the page");
    }

    #[test]
    fn it_is_drawn_from_tokens_marks_states_without_colour_alone_and_holds_still_for_reduced_motion() {
        // 1px: borders; 44px: touch targets; 100%: never wider than its container.
        css::assert_tokens_only("Calendar", &["1px", "44px", "100%"]);
        let css = css::section("Calendar");
        assert!(rule(r#".calendar-nav[aria-disabled="true"]"#).contains("cursor: not-allowed"));
        let selected = rule(r#".calendar-day[aria-selected="true"]"#);
        assert!(selected.contains("background: var(--color-accent)") && selected.contains("color: var(--color-accent-contrast)"), "{selected}");
        assert!(rule(r#".calendar-day[aria-current="date"]"#).contains("border-color"), "today has a ring, not only a colour");
        assert!(rule(r#".calendar-day[aria-disabled="true"]"#).contains("text-decoration: line-through"));
        let reduced = css.split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion block");
        assert!(reduced.contains(".calendar-day") && reduced.contains("transition: none !important"), "beats the tokens' near-zero duration: {reduced}");
    }

    #[test]
    fn its_focus_script_escapes_the_id() {
        let script = focus_day_script("a'b-2026-11-13");
        assert!(script.contains(r"getElementById('a\'b-2026-11-13')?.focus()"), "{script}");
    }

    #[test]
    fn leap_years_are_every_fourth_year_except_centuries_not_divisible_by_400() {
        for y in [2024, 2028, 2000, 1600, 2400, 0, -4] {
            assert!(is_leap_year(y), "{y}");
        }
        for y in [2023, 2025, 1900, 2100, 1800, -1] {
            assert!(!is_leap_year(y), "{y}");
        }
    }

    #[test]
    fn months_have_their_lengths_and_february_follows_the_leap_years() {
        let lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for (i, len) in lengths.iter().enumerate() {
            assert_eq!(days_in_month(2025, i as u8 + 1), *len, "month {}", i + 1);
        }
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2025, 0), 0);
        assert_eq!(days_in_month(2025, 13), 0);
    }

    #[test]
    fn only_real_dates_can_be_made() {
        assert!(CivilDate::new(2024, 2, 29).is_some());
        for (y, m, day) in [(2025, 2, 29), (2025, 4, 31), (2025, 0, 1), (2025, 13, 1), (2025, 1, 0), (1900, 2, 29)] {
            assert!(CivilDate::new(y, m, day).is_none(), "{y}-{m}-{day}");
        }
        let date = d(2026, 11, 13);
        assert_eq!((date.year(), date.month(), date.day()), (2026, 11, 13));
    }

    #[test]
    fn weekdays_match_known_dates() {
        assert_eq!(d(1970, 1, 1).weekday(), Weekday::Thursday);
        assert_eq!(d(2000, 1, 1).weekday(), Weekday::Saturday);
        assert_eq!(d(2024, 2, 29).weekday(), Weekday::Thursday);
        assert_eq!(d(2026, 11, 13).weekday(), Weekday::Friday);
        assert_eq!(d(1900, 3, 1).weekday(), Weekday::Thursday);
        assert_eq!(d(1600, 1, 1).weekday(), Weekday::Saturday);
    }

    #[test]
    fn adding_days_crosses_months_years_and_leap_days() {
        assert_eq!(d(2024, 2, 28).add_days(1), d(2024, 2, 29));
        assert_eq!(d(2024, 2, 29).add_days(1), d(2024, 3, 1));
        assert_eq!(d(2025, 2, 28).add_days(1), d(2025, 3, 1));
        assert_eq!(d(2025, 12, 31).add_days(1), d(2026, 1, 1));
        assert_eq!(d(2026, 1, 1).add_days(-1), d(2025, 12, 31));
        assert_eq!(d(2026, 3, 1).add_days(-7), d(2026, 2, 22));
        assert_eq!(d(2024, 1, 1).add_days(366), d(2025, 1, 1));
        assert_eq!(d(1999, 12, 31).add_days(36525), d(2099, 12, 31), "a century with 25 leap days");
        assert_eq!(d(2026, 11, 13).add_days(0), d(2026, 11, 13));
    }

    #[test]
    fn adding_months_keeps_the_day_or_clamps_it_to_the_month_end() {
        assert_eq!(d(2026, 1, 15).add_months(1), d(2026, 2, 15));
        assert_eq!(d(2026, 1, 31).add_months(1), d(2026, 2, 28));
        assert_eq!(d(2024, 1, 31).add_months(1), d(2024, 2, 29));
        assert_eq!(d(2026, 3, 31).add_months(-1), d(2026, 2, 28));
        assert_eq!(d(2026, 5, 31).add_months(1), d(2026, 6, 30));
        assert_eq!(d(2026, 12, 15).add_months(1), d(2027, 1, 15));
        assert_eq!(d(2026, 1, 15).add_months(-1), d(2025, 12, 15));
        assert_eq!(d(2024, 2, 29).add_months(12), d(2025, 2, 28), "a year on from a leap day");
        assert_eq!(d(2024, 2, 29).add_months(48), d(2028, 2, 29));
        assert_eq!(d(2026, 6, 10).add_months(-30), d(2023, 12, 10));
    }

    #[test]
    fn months_have_a_first_and_last_day() {
        assert_eq!(d(2024, 2, 10).first_of_month(), d(2024, 2, 1));
        assert_eq!(d(2024, 2, 10).last_of_month(), d(2024, 2, 29));
        assert_eq!(d(2025, 12, 1).last_of_month(), d(2025, 12, 31));
    }

    #[test]
    fn dates_parse_from_and_print_as_iso_8601() {
        assert_eq!(CivilDate::parse("2026-11-13"), Some(d(2026, 11, 13)));
        assert_eq!(CivilDate::parse(" 2024-02-29 "), Some(d(2024, 2, 29)), "spaces around it are fine");
        for bad in ["", "2026-1-13", "2026-11-3", "26-11-13", "2025-02-29", "2026-13-01", "2026/11/13", "2026-11-13x", "abcd-ef-gh", "+202-11-13", "2026-+1-13"] {
            assert_eq!(CivilDate::parse(bad), None, "{bad:?}");
        }
        assert_eq!(d(2026, 1, 5).to_string(), "2026-01-05");
        assert_eq!(d(987, 12, 31).to_string(), "0987-12-31");
        assert_eq!(CivilDate::parse(&d(2024, 2, 29).to_string()), Some(d(2024, 2, 29)));
    }

    #[test]
    fn dates_order_by_year_then_month_then_day() {
        assert!(d(2025, 12, 31) < d(2026, 1, 1));
        assert!(d(2026, 1, 31) < d(2026, 2, 1));
        assert!(d(2026, 2, 1) < d(2026, 2, 2));
    }
}
