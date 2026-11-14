//! DataTable: the Table's semantic markup and styles with sortable columns, row selection and an empty state.
//! [`Table`](super::Table) keeps its own API; this is a separate component with its own column type.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::*;

use super::empty_state::EmptyState;
use super::input::non_empty;
use super::table::{TableAlign, TableRow, TableRowState};

/// How a [`DataColumn`]'s cells compare when it is sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortKind {
    /// Text, ignoring case, by character code (the same in every locale).
    Text,
    /// Numbers, read past currency signs, separators and units (`$1,200.50`, `12%`).
    Number,
    /// ISO dates (`2026-11-14`, optionally with a time after it).
    Date,
}

/// Which way a column is sorted. A sortable header cycles None, Ascending, Descending, None.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortDirection {
    /// In the order given.
    #[default]
    None,
    /// Smallest, earliest or A first.
    Ascending,
    /// Largest, latest or Z first.
    Descending,
}

impl SortDirection {
    /// The `aria-sort` value.
    pub fn aria(self) -> &'static str {
        match self {
            SortDirection::None => "none",
            SortDirection::Ascending => "ascending",
            SortDirection::Descending => "descending",
        }
    }
}

/// A [`DataTable`]'s sort: the column (by index) and the direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DataSort {
    /// The sorted column's index.
    pub column: usize,
    /// Its direction; `None` means the rows are in the order given.
    pub direction: SortDirection,
}

/// One column of a [`DataTable`]: its header, alignment and, if it sorts, how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataColumn {
    /// The header text, and the sort button's name.
    pub label: String,
    /// Which edge its cells line up on.
    pub align: TableAlign,
    /// How it sorts, or `None` for a column that does not.
    pub sort: Option<SortKind>,
}

impl DataColumn {
    /// A column that does not sort.
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), align: TableAlign::Start, sort: None }
    }

    /// A text column that sorts A to Z.
    pub fn text(label: impl Into<String>) -> Self {
        Self { sort: Some(SortKind::Text), ..Self::new(label) }
    }

    /// A number column, lined up on the end edge, that sorts by value.
    pub fn number(label: impl Into<String>) -> Self {
        Self { align: TableAlign::End, sort: Some(SortKind::Number), ..Self::new(label) }
    }

    /// A column of ISO dates that sorts by date.
    pub fn date(label: impl Into<String>) -> Self {
        Self { sort: Some(SortKind::Date), ..Self::new(label) }
    }
}

/// The direction after a click on a header: the sorted column cycles Ascending, Descending, None; another column
/// starts at Ascending.
pub fn next_sort(current: DataSort, column: usize) -> DataSort {
    let direction = match (current.column == column, current.direction) {
        (true, SortDirection::Ascending) => SortDirection::Descending,
        (true, SortDirection::Descending) => SortDirection::None,
        _ => SortDirection::Ascending,
    };
    DataSort { column, direction }
}

/// A number read from a cell, or `None` when the cell is not a number (then it sorts last).
///
/// Accepted, with spaces around the parts allowed: an optional sign (`-`, `+` or the minus sign `−`) before or after
/// an optional currency symbol (`$`, `€`, `£`, `¥`, `₹`), or the whole number in parentheses for a negative amount
/// (`(3)` is -3); digits, grouped in threes by commas or not (`12,840`, `12840`); an optional fraction after a dot
/// (`.5`, `1200.50`); an optional exponent (`1e3`); then optionally `%`, `‰` or a unit of up to four letters (`ms`,
/// `GB`). Anything else is not a number: text around or between numbers (`v2`, `v2 beta`, `10 of 20`, `1-2`) and a
/// decimal comma (`1,5`), since a comma only groups thousands here; write European amounts with a dot.
pub fn parse_number(cell: &str) -> Option<f64> {
    let mut s = cell.trim();
    let mut negative = false;
    if let Some(inner) = s.strip_prefix('(').and_then(|r| r.strip_suffix(')')) {
        negative = true;
        s = inner.trim();
    }
    let sign = |s: &mut &str, negative: &mut bool| -> bool {
        if let Some(r) = s.strip_prefix('-').or_else(|| s.strip_prefix('\u{2212}')) {
            *negative = !*negative;
            *s = r.trim_start();
            true
        } else if let Some(r) = s.strip_prefix('+') {
            *s = r.trim_start();
            true
        } else {
            false
        }
    };
    let signed = sign(&mut s, &mut negative);
    if let Some(r) = ['$', '€', '£', '¥', '₹'].iter().find_map(|c| s.strip_prefix(*c)) {
        s = r.trim_start();
        if !signed {
            sign(&mut s, &mut negative);
        }
    }
    // The digits, grouped in threes by commas or not.
    let b = s.as_bytes();
    let mut at = 0;
    let mut text = String::new();
    let run = |from: usize| b[from..].iter().take_while(|c| c.is_ascii_digit()).count();
    let first = run(0);
    text.push_str(&s[..first]);
    at += first;
    while first > 0 && first <= 3 && b.get(at) == Some(&b',') {
        if run(at + 1) != 3 {
            return None;
        }
        text.push_str(&s[at + 1..at + 4]);
        at += 4;
    }
    if b.get(at) == Some(&b',') {
        return None;
    }
    if b.get(at) == Some(&b'.') {
        let frac = run(at + 1);
        if frac == 0 {
            return None;
        }
        text.push_str(&s[at..at + 1 + frac]);
        at += 1 + frac;
    }
    if !text.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    if matches!(b.get(at), Some(b'e' | b'E')) {
        let sign_len = usize::from(matches!(b.get(at + 1), Some(b'+' | b'-')));
        let digits = run(at + 1 + sign_len);
        if digits > 0 {
            text.push_str(&s[at..at + 1 + sign_len + digits]);
            at += 1 + sign_len + digits;
        }
    }
    let rest = s[at..].trim_start();
    let unit = rest.is_empty() || rest == "%" || rest == "‰" || (rest.chars().count() <= 4 && rest.chars().all(|c| c.is_alphabetic()));
    if !unit {
        return None;
    }
    let v: f64 = text.parse().ok()?;
    Some(if negative { -v } else { v })
}

/// The ISO date at the start of a cell (`YYYY-MM-DD`, with anything after it, such as a time, kept for comparing).
fn iso_date(cell: &str) -> Option<&str> {
    let c = cell.trim();
    let b = c.as_bytes();
    let ok = b.len() >= 10 && b[4] == b'-' && b[7] == b'-' && [0, 1, 2, 3, 5, 6, 8, 9].iter().all(|i| b[*i].is_ascii_digit());
    ok.then_some(c)
}

/// What a cell sorts by, worked out once per cell per sort.
#[derive(Clone, Debug, PartialEq)]
pub enum SortKey {
    /// Lowercased text, then the text itself to break ties.
    Text(String, String),
    /// A number.
    Number(f64),
    /// An ISO date (and anything after it).
    Date(String),
}

impl SortKey {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (SortKey::Text(a, x), SortKey::Text(b, y)) => a.cmp(b).then_with(|| x.cmp(y)),
            (SortKey::Number(a), SortKey::Number(b)) => a.total_cmp(b),
            (SortKey::Date(a), SortKey::Date(b)) => a.cmp(b),
            _ => Ordering::Equal,
        }
    }
}

/// What `cell` sorts by as `kind`, or `None` when it cannot be read as one (a blank; text in a number or date column).
///
/// Text compares lowercased, character by character by code point, the same in every locale: so `é` sorts after
/// `z`. Equal text in different case sorts capitals first (`Alpha` before `alpha`).
pub fn sort_key(cell: &str, kind: SortKind) -> Option<SortKey> {
    match kind {
        SortKind::Text => {
            let t = cell.trim();
            (!t.is_empty()).then(|| SortKey::Text(t.to_lowercase(), t.to_string()))
        }
        SortKind::Number => parse_number(cell).map(SortKey::Number),
        SortKind::Date => iso_date(cell).map(|d| SortKey::Date(d.to_string())),
    }
}

/// The order to show `rows` in, as indices: sorted on `column` as `kind` in `direction`, or as given for
/// `SortDirection::None`. Each cell's [`sort_key`] is worked out once. The sort is stable (equal cells keep their
/// order), and cells that cannot be read as `kind` go last in either direction, in their given order.
pub fn sort_rows(rows: &[TableRow], column: usize, kind: SortKind, direction: SortDirection) -> Vec<usize> {
    if direction == SortDirection::None {
        return (0..rows.len()).collect();
    }
    let mut keyed: Vec<(Option<SortKey>, usize)> = rows.iter().enumerate().map(|(i, r)| (r.cells.get(column).and_then(|c| sort_key(c, kind)), i)).collect();
    keyed.sort_by(|(a, _), (b, _)| match (a, b) {
        (Some(a), Some(b)) => {
            let o = a.cmp(b);
            if direction == SortDirection::Descending { o.reverse() } else { o }
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    });
    keyed.into_iter().map(|(_, i)| i).collect()
}

/// The select-all box's state for `selected` of `total` selectable rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAll {
    /// None selected: unticked.
    None,
    /// Some selected: mixed.
    Some,
    /// Every selectable row: ticked.
    All,
}

/// [`SelectAll`] for `selected` of `total` selectable rows (none when there are no rows).
pub fn select_all_state(selected: usize, total: usize) -> SelectAll {
    match selected {
        0 => SelectAll::None,
        n if n >= total => SelectAll::All,
        _ => SelectAll::Some,
    }
}

/// The selection after the select-all box is pressed: every selectable key when some or none are selected, none of
/// them when all are. Keys that are not selectable (disabled rows) are kept as they were.
pub fn toggle_all(selected: &[String], selectable: &[String]) -> Vec<String> {
    let chosen: HashSet<&str> = selected.iter().map(String::as_str).collect();
    let pickable: HashSet<&str> = selectable.iter().map(String::as_str).collect();
    let all = selectable.iter().all(|k| chosen.contains(k.as_str()));
    let kept = selected.iter().filter(|k| !pickable.contains(k.as_str())).cloned();
    if all { kept.collect() } else { kept.chain(selectable.iter().cloned()).collect() }
}

/// The selection after the row `key` is set to `on`, and with `range_from` (a shift-click after another click) every
/// selectable row shown between them as well, in the shown `order`.
pub fn select_rows(selected: &[String], order: &[String], selectable: &[String], key: &str, on: bool, range_from: Option<&str>) -> Vec<String> {
    let pickable: HashSet<&str> = selectable.iter().map(String::as_str).collect();
    let span: Vec<&String> = match range_from.and_then(|f| order.iter().position(|k| k == f)).zip(order.iter().position(|k| k == key)) {
        Some((a, b)) => order[a.min(b)..=a.max(b)].iter().filter(|k| pickable.contains(k.as_str())).collect(),
        None => order.iter().filter(|k| *k == key).collect(),
    };
    let in_span: HashSet<&str> = span.iter().map(|k| k.as_str()).collect();
    let mut out: Vec<String> = selected.iter().filter(|k| !in_span.contains(k.as_str())).cloned().collect();
    if on {
        out.extend(span.into_iter().cloned());
    }
    out
}

/// The polite count under the table: `No rows selected`, `2 of 6 rows selected` or `All 6 rows selected`.
pub fn selection_count(selected: usize, total: usize) -> String {
    match (selected, total) {
        (0, _) => "No rows selected".into(),
        (s, t) if s >= t && t > 1 => format!("All {t} rows selected"),
        (s, t) => format!("{s} of {t} row{} selected", if t == 1 { "" } else { "s" }),
    }
}

/// A row key made safe for an element id: ASCII letters, digits, `-` and `_` are kept, anything else becomes `_`.
/// Two keys that differ only there share an id, so keep keys to those characters if their ids matter.
pub fn id_part(key: &str) -> String {
    key.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect()
}

fn align_class(columns: &[DataColumn], i: usize) -> Option<&'static str> {
    (columns.get(i).map(|c| c.align) == Some(TableAlign::End)).then_some("table-cell--end")
}

/// The selection state every row's checkbox reads, shared rather than copied per row.
struct Picks {
    shown: Vec<String>,
    selectable: Vec<String>,
    chosen: Vec<String>,
}

/// A data table: the [`Table`](super::Table)'s semantic markup, scroll region and sticky header, plus sortable
/// columns, row selection and an empty state.
///
/// A sortable column's header is a button (44px) that cycles ascending, descending and unsorted, with `aria-sort` on
/// its `<th>`; the sort is stable and typed by [`SortKind`] (see [`sort_rows`]), and the sorted order is a memo of the
/// rows and the sort. Pass `sort` to control it, with `onsort`, which receives each new [`DataSort`]; or leave both
/// out and the table keeps its own.
///
/// With `selectable`, each row starts with a 44px checkbox named after its first cell, and the header has a
/// select-all box that is mixed when some rows are selected. A selected row is marked `data-selected="true"` and
/// takes the accent (the checkbox's `aria-checked` carries the state for assistive technology: `aria-selected` is not
/// allowed on a row of a plain table). Disabled rows (`TableRowState::Disabled`) cannot be selected and always show
/// unticked. Shift-click selects or clears every row shown between the last box clicked and this one. A polite live
/// region under the table says how many rows are selected. Pass `selected` (row keys) to control the selection, with
/// `onselectionchange`; otherwise the rows marked `TableRowState::Selected` start selected, the table keeps its own,
/// and keys that leave `rows` leave the selection.
///
/// Row keys must be unique (checked in debug builds), as must be each row's cell count against the columns; a box's
/// id is `{id}-row-{key}` with the key made safe by [`id_part`]. With no rows, the body is one row holding an
/// [`EmptyState`] with `empty_title` and `empty_text`. The scroll region is always a tab stop (as the Table's is),
/// so a keyboard can scroll it on a phone, where it scrolls sideways with the header still sticky.
#[component]
pub fn DataTable(
    #[props(into)] caption: String,
    columns: Vec<DataColumn>,
    rows: Vec<TableRow>,
    sort: Option<DataSort>,
    onsort: Option<EventHandler<DataSort>>,
    #[props(default)] selectable: bool,
    selected: Option<Vec<String>>,
    onselectionchange: Option<EventHandler<Vec<String>>>,
    #[props(into, default = "Nothing to show".to_string())] empty_title: String,
    #[props(into, default)] empty_text: String,
    #[props(default = true)] sticky_header: bool,
    #[props(default)] id: String,
) -> Element {
    debug_assert!(sort.is_none() || onsort.is_some(), "a controlled DataTable sort needs onsort, or its headers do nothing");
    debug_assert!(rows.iter().map(|r| &r.key).collect::<HashSet<_>>().len() == rows.len(), "DataTable row keys must be unique");
    debug_assert!(rows.iter().all(|r| r.cells.len() == columns.len()), "every DataTable row needs one cell per column");
    let base = non_empty(&id).unwrap_or_else(|| format!("data-table-{}", dioxus::core::current_scope_id().0));
    let initial: Vec<String> = rows.iter().filter(|r| r.state == TableRowState::Selected).map(|r| r.key.clone()).collect();
    let mut own_sort = use_signal(DataSort::default);
    let mut own_selected = use_signal(move || initial);
    let mut anchor = use_signal(|| None::<String>);
    let mut ready = use_signal(|| false);
    use_effect(move || ready.set(true));
    let controlled = selected.is_some();
    // Rows that go take their keys out of the table's own selection, and the Shift-click anchor resets.
    use_effect(use_reactive((&rows,), move |(rows,)| {
        let keys: HashSet<&str> = rows.iter().map(|r| r.key.as_str()).collect();
        if !controlled && own_selected.peek().iter().any(|k| !keys.contains(k.as_str())) {
            let kept: Vec<String> = own_selected.peek().iter().filter(|k| keys.contains(k.as_str())).cloned().collect();
            own_selected.set(kept);
        }
        if anchor.peek().as_ref().is_some_and(|a| !keys.contains(a.as_str())) {
            anchor.set(None);
        }
    }));
    let current_sort = match sort {
        Some(s) => s,
        None => own_sort(),
    };
    let order = use_memo(use_reactive((&rows, &columns, &current_sort), |(rows, columns, s)| {
        let order = match columns.get(s.column).and_then(|c| c.sort) {
            Some(kind) => sort_rows(&rows, s.column, kind, s.direction),
            None => (0..rows.len()).collect(),
        };
        Rc::new(order)
    }))();
    let chosen: Vec<String> = match &selected {
        Some(keys) => keys.clone(),
        None => own_selected(),
    };
    let chosen_set: HashSet<&str> = chosen.iter().map(String::as_str).collect();
    let selectable_keys: Vec<String> = rows.iter().filter(|r| r.state != TableRowState::Disabled).map(|r| r.key.clone()).collect();
    let count = selectable_keys.iter().filter(|k| chosen_set.contains(k.as_str())).count();
    let all_state = select_all_state(count, selectable_keys.len());
    let picks = Rc::new(Picks { shown: order.iter().map(|i| rows[*i].key.clone()).collect(), selectable: selectable_keys, chosen: chosen.clone() });

    let caption_id = format!("{base}-caption");
    let class = if sticky_header { "table table--sticky data-table" } else { "table data-table" };
    let span = columns.len() + usize::from(selectable);
    // Copy, so every checkbox can hold it: it copies the signal handle rather than borrowing it mutably.
    let commit = move |next: Vec<String>| {
        if !controlled {
            let mut own = own_selected;
            own.set(next.clone());
        }
        if let Some(h) = onselectionchange {
            h.call(next);
        }
    };
    let all_picks = picks.clone();
    let none_selectable = picks.selectable.is_empty();
    let all_checked = match all_state { SelectAll::None => "false", SelectAll::Some => "mixed", SelectAll::All => "true" };
    rsx! {
        div { class: "data-table-wrap", "data-ready": ready().then_some("true"),
            div { class: "table-scroll", role: "region", aria_labelledby: "{caption_id}", tabindex: "0",
                table { class, id: non_empty(&id),
                    caption { id: "{caption_id}", "{caption}" }
                    thead {
                        tr {
                            if selectable {
                                th { scope: "col", class: "data-table-check-cell",
                                    button {
                                        class: "data-table-check",
                                        r#type: "button",
                                        role: "checkbox",
                                        id: "{base}-all",
                                        aria_label: "Select all rows",
                                        aria_checked: all_checked,
                                        disabled: none_selectable.then_some("true"),
                                        onclick: move |_| commit(toggle_all(&all_picks.chosen, &all_picks.selectable)),
                                        span { class: "checkbox-box", "data-checked": all_checked, aria_hidden: "true",
                                            span { class: "checkbox-mark" }
                                        }
                                    }
                                }
                            }
                            for (i, column) in columns.iter().enumerate() {
                                {
                                    let direction = if current_sort.column == i { current_sort.direction } else { SortDirection::None };
                                    let end = column.align == TableAlign::End;
                                    let th_class = match (end, column.sort.is_some()) {
                                        (true, true) => Some("table-cell--end data-table-sortable"),
                                        (false, true) => Some("data-table-sortable"),
                                        (true, false) => Some("table-cell--end"),
                                        _ => None,
                                    };
                                    rsx! {
                                        th {
                                            key: "{i}",
                                            scope: "col",
                                            class: th_class,
                                            aria_sort: column.sort.map(|_| direction.aria()),
                                            if column.sort.is_some() {
                                                button {
                                                    class: "data-table-sort",
                                                    r#type: "button",
                                                    id: "{base}-sort-{i}",
                                                    "data-direction": direction.aria(),
                                                    onclick: move |_| {
                                                        let next = next_sort(current_sort, i);
                                                        if sort.is_none() {
                                                            own_sort.set(next);
                                                        }
                                                        if let Some(h) = onsort {
                                                            h.call(next);
                                                        }
                                                    },
                                                    span { "{column.label}" }
                                                    span { class: "data-table-sort-icon", aria_hidden: "true" }
                                                }
                                            } else {
                                                "{column.label}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    tbody {
                        if rows.is_empty() {
                            tr { class: "data-table-empty",
                                td { colspan: "{span}",
                                    EmptyState { title: empty_title.clone(), level: 3, "{empty_text}" }
                                }
                            }
                        }
                        for &r in order.iter() {
                            {
                                let row = &rows[r];
                                let disabled = row.state == TableRowState::Disabled;
                                let on = !disabled && chosen_set.contains(row.key.as_str());
                                let name = row.cells.first().cloned().unwrap_or_else(|| row.key.clone());
                                let (key, picks) = (row.key.clone(), picks.clone());
                                let checked = if on { "true" } else { "false" };
                                rsx! {
                                    tr {
                                        key: "{row.key}",
                                        class: "table-row",
                                        "data-selected": (selectable && on).then_some("true"),
                                        aria_disabled: disabled.then_some("true"),
                                        if selectable {
                                            td { class: "data-table-check-cell",
                                                button {
                                                    class: "data-table-check",
                                                    r#type: "button",
                                                    role: "checkbox",
                                                    id: "{base}-row-{id_part(&row.key)}",
                                                    aria_label: "Select {name}",
                                                    aria_checked: checked,
                                                    disabled: disabled.then_some("true"),
                                                    onclick: move |e: MouseEvent| {
                                                        let from = if e.modifiers().shift() { anchor() } else { None };
                                                        commit(select_rows(&picks.chosen, &picks.shown, &picks.selectable, &key, !on, from.as_deref()));
                                                        anchor.set(Some(key.clone()));
                                                    },
                                                    span { class: "checkbox-box", "data-checked": checked, aria_hidden: "true",
                                                        span { class: "checkbox-mark" }
                                                    }
                                                }
                                            }
                                        }
                                        for (i, cell) in row.cells.iter().enumerate() {
                                            if i == 0 {
                                                th { key: "{i}", scope: "row", class: align_class(&columns, i), "{cell}" }
                                            } else {
                                                td { key: "{i}", class: align_class(&columns, i), "{cell}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if selectable {
                p { class: "data-table-count", id: "{base}-count", role: "status", aria_live: "polite", {selection_count(count, picks.selectable.len())} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::css;

    fn rows() -> Vec<TableRow> {
        vec![
            TableRow::new("a", ["beta", "$1,200.50", "2026-03-01"]),
            TableRow::new("b", ["Alpha", "12", "2025-12-31"]),
            TableRow::new("c", ["alpha", "", "not a date"]),
            TableRow::new("d", ["Gamma", "-3%", "2026-03-01T09:00"]),
            TableRow::new("e", ["", "n/a", "2026-01-15"]),
        ]
    }

    fn keys(order: &[usize]) -> String {
        order.iter().map(|i| rows()[*i].key.clone()).collect()
    }

    #[test]
    fn a_header_cycles_ascending_descending_and_back_to_the_given_order() {
        let none = DataSort::default();
        let asc = next_sort(none, 2);
        assert_eq!(asc, DataSort { column: 2, direction: SortDirection::Ascending });
        let desc = next_sort(asc, 2);
        assert_eq!(desc.direction, SortDirection::Descending);
        assert_eq!(next_sort(desc, 2).direction, SortDirection::None);
        assert_eq!(next_sort(desc, 0), DataSort { column: 0, direction: SortDirection::Ascending }, "another column starts at ascending");
        assert_eq!([SortDirection::None, SortDirection::Ascending, SortDirection::Descending].map(SortDirection::aria), ["none", "ascending", "descending"]);
    }

    #[test]
    fn numbers_are_read_past_currency_separators_and_units() {
        assert_eq!(parse_number("$1,200.50"), Some(1200.5));
        assert_eq!(parse_number("-3%"), Some(-3.0));
        assert_eq!(parse_number("\u{2212}7 ms"), Some(-7.0));
        assert_eq!(parse_number("n/a"), None);
        assert_eq!(parse_number(""), None);
        assert_eq!(parse_number("."), None);
    }

    #[test]
    fn a_number_is_one_numeric_token_with_an_optional_sign_currency_grouping_fraction_exponent_and_unit() {
        for (cell, v) in [
            ("1e3", 1000.0),
            ("2.5E-1", 0.25),
            ("$-5", -5.0),
            ("-$5", -5.0),
            ("(3)", -3.0),
            ("($1,200)", -1200.0),
            ("+7", 7.0),
            ("€ 12", 12.0),
            ("12,840", 12840.0),
            ("1,234,567.89", 1234567.89),
            (".5", 0.5),
            ("12 ms", 12.0),
            ("3.4 GB", 3.4),
            ("45‰", 45.0),
        ] {
            assert_eq!(parse_number(cell), Some(v), "{cell}");
        }
        for cell in ["1,5", "v2", "v2 beta", "10 of 20", "1-2", "12,34", "1,2345", "5.", "abc", "$", "-", "12 apples", "1.2.3", "(3"] {
            assert_eq!(parse_number(cell), None, "{cell}");
        }
    }

    #[test]
    fn sort_keys_are_worked_out_once_per_cell() {
        assert_eq!(sort_key(" Éclair ", SortKind::Text), Some(SortKey::Text("éclair".into(), "Éclair".into())));
        assert_eq!(sort_key("   ", SortKind::Text), None);
        assert_eq!(sort_key("$3", SortKind::Number), Some(SortKey::Number(3.0)));
        assert_eq!(sort_key("2026-01-02 09:00", SortKind::Date), Some(SortKey::Date("2026-01-02 09:00".into())));
        assert_eq!(sort_key("Jan 2", SortKind::Date), None);
        let accents = vec![TableRow::new("e", ["éclair"]), TableRow::new("z", ["zebra"]), TableRow::new("a", ["apple"])];
        assert_eq!(sort_rows(&accents, 0, SortKind::Text, SortDirection::Ascending), vec![2, 1, 0], "by code point, é after z (documented)");
    }

    #[test]
    fn a_key_is_made_safe_for_an_id() {
        assert_eq!(id_part("api-gateway_2"), "api-gateway_2");
        assert_eq!(id_part("a b/c\"d"), "a_b_c_d");
    }

    #[test]
    fn text_sorts_ignoring_case_and_stays_stable_with_blanks_last() {
        let asc = sort_rows(&rows(), 0, SortKind::Text, SortDirection::Ascending);
        assert_eq!(keys(&asc), "bcade", "Alpha before alpha (by code on a tie), blank last");
        let desc = sort_rows(&rows(), 0, SortKind::Text, SortDirection::Descending);
        assert_eq!(keys(&desc), "dacbe", "blank still last");
        assert_eq!(sort_rows(&rows(), 0, SortKind::Text, SortDirection::None), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn numbers_sort_by_value_with_unreadable_cells_last_in_either_direction() {
        assert_eq!(keys(&sort_rows(&rows(), 1, SortKind::Number, SortDirection::Ascending)), "dbace");
        assert_eq!(keys(&sort_rows(&rows(), 1, SortKind::Number, SortDirection::Descending)), "abdce", "c (blank) and e (n/a) keep their order at the end");
    }

    #[test]
    fn iso_dates_sort_by_date_and_time_and_equal_ones_keep_their_order() {
        assert_eq!(keys(&sort_rows(&rows(), 2, SortKind::Date, SortDirection::Ascending)), "beadc");
        assert_eq!(keys(&sort_rows(&rows(), 2, SortKind::Date, SortDirection::Descending)), "daebc");
        let same = vec![TableRow::new("x", ["2026-01-01"]), TableRow::new("y", ["2026-01-01"]), TableRow::new("z", ["2025-01-01"])];
        assert_eq!(sort_rows(&same, 0, SortKind::Date, SortDirection::Descending), vec![0, 1, 2], "stable when descending too");
        assert_eq!(sort_rows(&same, 5, SortKind::Text, SortDirection::Ascending), vec![0, 1, 2], "a column past the cells sorts nothing");
    }

    #[test]
    fn select_all_is_mixed_for_some_and_toggles_every_selectable_row() {
        assert_eq!(select_all_state(0, 4), SelectAll::None);
        assert_eq!(select_all_state(2, 4), SelectAll::Some);
        assert_eq!(select_all_state(4, 4), SelectAll::All);
        assert_eq!(select_all_state(0, 0), SelectAll::None);
        let s = |v: &[&str]| v.iter().map(|k| k.to_string()).collect::<Vec<_>>();
        assert_eq!(toggle_all(&s(&["a"]), &s(&["a", "b", "c"])), s(&["a", "b", "c"]));
        assert_eq!(toggle_all(&s(&["a", "b", "c"]), &s(&["a", "b", "c"])), s(&[]));
        assert_eq!(toggle_all(&s(&["x", "a", "b"]), &s(&["a", "b"])), s(&["x"]), "a key that is not selectable is kept");
    }

    #[test]
    fn a_shift_click_selects_or_clears_the_shown_range_skipping_disabled_rows() {
        let s = |v: &[&str]| v.iter().map(|k| k.to_string()).collect::<Vec<_>>();
        let order = s(&["d", "b", "a", "c", "e"]);
        let selectable = s(&["a", "b", "d", "e"]);
        assert_eq!(select_rows(&s(&[]), &order, &selectable, "b", true, None), s(&["b"]));
        assert_eq!(select_rows(&s(&["b"]), &order, &selectable, "e", true, Some("b")), s(&["b", "a", "e"]), "b to e in shown order, without c");
        assert_eq!(select_rows(&s(&["d", "b", "a"]), &order, &selectable, "d", false, Some("a")), s(&[]), "clears the range");
        assert_eq!(select_rows(&s(&["a"]), &order, &selectable, "a", false, Some("gone")), s(&[]), "an anchor that is not shown is a plain click");
    }

    #[test]
    fn the_count_says_how_many_rows_are_selected() {
        assert_eq!(selection_count(0, 5), "No rows selected");
        assert_eq!(selection_count(2, 5), "2 of 5 rows selected");
        assert_eq!(selection_count(5, 5), "All 5 rows selected");
        assert_eq!(selection_count(1, 1), "1 of 1 row selected");
    }

    fn columns() -> Vec<DataColumn> {
        vec![DataColumn::text("Name"), DataColumn::number("Amount"), DataColumn::new("Note")]
    }

    #[test]
    fn sortable_headers_are_buttons_with_aria_sort_on_their_th() {
        fn app() -> Element {
            let rows = vec![TableRow::new("a", ["Bo", "3", "x"]), TableRow::new("b", ["Al", "10", "y"])];
            rsx! { DataTable { caption: "People", id: "p", columns: columns(), rows, sort: DataSort { column: 1, direction: SortDirection::Descending }, onsort: move |_| {} } }
        }
        let html = render(app);
        assert!(html.contains(r#"<div class="table-scroll" role="region" aria-labelledby="p-caption" tabindex="0"><table class="table table--sticky data-table" id="p">"#), "{html}");
        assert!(html.contains(r#"<th scope="col" class="data-table-sortable" aria-sort="none"><button class="data-table-sort" type="button" id="p-sort-0" data-direction="none"><span>Name</span>"#), "{html}");
        assert!(html.contains(r#"<th scope="col" class="table-cell--end data-table-sortable" aria-sort="descending"><button"#), "{html}");
        assert!(html.contains(r#"<th scope="col">Note</th>"#), "an unsortable column has no button and no aria-sort: {html}");
        assert!(html.find(">Al</th>").unwrap() < html.find(">Bo</th>").unwrap(), "10 before 3, descending by number: {html}");
        assert!(!html.contains("role=\"checkbox\"") && !html.contains("data-table-count"), "not selectable: {html}");
    }

    #[test]
    fn selectable_rows_have_named_checkboxes_a_mixed_select_all_and_a_polite_count() {
        fn app() -> Element {
            let rows = vec![
                TableRow::new("a", ["Bo", "3", "x"]).state(TableRowState::Selected),
                TableRow::new("b", ["Al", "10", "y"]),
                TableRow::new("c", ["Cy", "1", "z"]).state(TableRowState::Disabled),
            ];
            rsx! { DataTable { caption: "People", id: "p", columns: columns(), rows, selectable: true } }
        }
        let html = render(app);
        assert!(html.contains(r#"id="p-all" aria-label="Select all rows" aria-checked="mixed""#), "{html}");
        assert!(html.contains(r#"<tr class="table-row" data-selected="true"><td class="data-table-check-cell"><button class="data-table-check" type="button" role="checkbox" id="p-row-a" aria-label="Select Bo" aria-checked="true"><span class="checkbox-box" data-checked="true" aria-hidden="true">"#), "{html}");
        assert!(html.contains(r#"<tr class="table-row"><td"#), "{html}");
        assert!(!html.contains("aria-selected"), "not allowed on a row of a plain table: {html}");
        assert!(html.contains(r#"<tr class="table-row" aria-disabled="true">"#) && html.contains(r#"aria-label="Select Cy" aria-checked="false" disabled="true""#), "{html}");
        assert!(html.contains(r#"<p class="data-table-count" id="p-count" role="status" aria-live="polite">1 of 2 rows selected</p>"#), "{html}");
    }

    #[test]
    fn a_controlled_selection_wins_over_the_row_states() {
        fn app() -> Element {
            let rows = vec![TableRow::new("a", ["Bo"]).state(TableRowState::Selected), TableRow::new("b", ["Al"])];
            rsx! { DataTable { caption: "People", id: "p", columns: vec![DataColumn::text("Name")], rows, selectable: true, selected: vec!["b".to_string()] } }
        }
        let html = render(app);
        assert!(html.contains(r#"id="p-row-b" aria-label="Select Al" aria-checked="true""#) && html.contains(r#"id="p-row-a" aria-label="Select Bo" aria-checked="false""#), "{html}");
    }

    #[test]
    fn a_disabled_row_shows_unticked_even_when_its_key_is_selected() {
        fn app() -> Element {
            let rows = vec![TableRow::new("a b", ["Bo"]).state(TableRowState::Disabled), TableRow::new("c", ["Al"])];
            rsx! { DataTable { caption: "People", id: "p", columns: vec![DataColumn::text("Name")], rows, selectable: true, selected: vec!["a b".to_string(), "c".to_string()] } }
        }
        let html = render(app);
        assert!(html.contains(r#"<tr class="table-row" aria-disabled="true"><td class="data-table-check-cell"><button class="data-table-check" type="button" role="checkbox" id="p-row-a_b" aria-label="Select Bo" aria-checked="false" disabled="true">"#), "{html}");
        assert!(html.contains(r#"aria-label="Select all rows" aria-checked="true""#), "the one selectable row is selected: {html}");
        assert!(html.contains("1 of 1 row selected"), "{html}");
    }

    #[test]
    fn no_rows_shows_an_empty_state_across_every_column() {
        fn app() -> Element {
            rsx! { DataTable { caption: "People", columns: columns(), rows: vec![], selectable: true, empty_title: "No people yet", empty_text: "Invite someone to see them here." } }
        }
        let html = render(app);
        assert!(html.contains(r#"<tr class="data-table-empty"><td colspan="4"><div class="empty-state">"#), "{html}");
        assert!(html.contains(r#"<h3 class="empty-state-title">No people yet</h3>"#) && html.contains("Invite someone to see them here."), "{html}");
        assert!(html.contains(r#"aria-checked="false" disabled="true""#), "nothing to select: {html}");
        assert!(html.contains("No rows selected"), "{html}");
    }

    #[test]
    fn data_tables_are_styled_from_tokens_with_44px_controls_and_hold_still_for_reduced_motion() {
        // 44px: the touch targets; 2px: the focus ring.
        css::assert_tokens_only("DataTable", &["44px", "2px"]);
        let section = css::section("DataTable");
        let check = css::rule(section, ".data-table-check");
        assert!(check.contains("min-width: 44px") && check.contains("min-height: 44px"), "{check}");
        assert!(css::rule(section, ".data-table-sort").contains("min-height: 44px"));
        let boxes = crate::styles::COMPONENTS_SRC;
        assert!(boxes.contains(r#".checkbox-box[data-checked="mixed"] .checkbox-mark"#), "the box, tick and dash are the Checkbox's");
        assert!(boxes.contains(r#".checkbox-box[data-checked="true"], .checkbox-box[data-checked="mixed"]"#));
        assert!(css::rule(section, r#".data-table .table-row[data-selected="true"]"#).contains("var(--color-accent)"), "a selected row takes the accent");
        assert!(section.contains(r#".data-table .table-row[data-selected="true"] .checkbox-box"#), "the box stands out on a selected row");
        assert!(!section.contains("[aria-selected"), "no rule keys on aria-selected");
        assert!(section.contains(r#".data-table-sort[data-direction="ascending"] .data-table-sort-icon"#));
    }
}
