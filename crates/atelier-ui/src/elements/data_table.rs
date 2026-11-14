//! DataTable: the Table's semantic markup and styles with sortable columns, row selection and an empty state.
//! [`Table`](super::Table) keeps its own API; this is a separate component with its own column type.

use std::cmp::Ordering;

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

/// A number read from a cell: everything but digits, the decimal point and a leading minus is dropped
/// (`$1,200.50` is 1200.5, `-12%` is -12). `None` when no number is left.
pub fn parse_number(cell: &str) -> Option<f64> {
    let trimmed = cell.trim();
    let negative = trimmed.starts_with('-') || trimmed.starts_with('\u{2212}');
    let digits: String = trimmed.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
    if !digits.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let v: f64 = digits.parse().ok()?;
    Some(if negative { -v } else { v })
}

/// The ISO date at the start of a cell (`YYYY-MM-DD`, with anything after it, such as a time, kept for comparing).
fn iso_date(cell: &str) -> Option<&str> {
    let c = cell.trim();
    let b = c.as_bytes();
    let ok = b.len() >= 10 && b[4] == b'-' && b[7] == b'-' && [0, 1, 2, 3, 5, 6, 8, 9].iter().all(|i| b[*i].is_ascii_digit());
    ok.then_some(c)
}

/// How two cells compare as `kind`, or `None` when either cannot be read as one (a blank, or text in a number
/// column), which [`sort_rows`] puts last.
fn compare_values(a: &str, b: &str, kind: SortKind) -> Option<Ordering> {
    match kind {
        SortKind::Text => {
            let (a, b) = (a.trim(), b.trim());
            if a.is_empty() || b.is_empty() {
                return None;
            }
            Some(a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b)))
        }
        SortKind::Number => Some(parse_number(a)?.total_cmp(&parse_number(b)?)),
        SortKind::Date => Some(iso_date(a)?.cmp(iso_date(b)?)),
    }
}

/// Whether a cell can be read as `kind`.
fn readable(cell: &str, kind: SortKind) -> bool {
    match kind {
        SortKind::Text => !cell.trim().is_empty(),
        SortKind::Number => parse_number(cell).is_some(),
        SortKind::Date => iso_date(cell).is_some(),
    }
}

/// The order to show `rows` in, as indices: sorted on `column` as `kind` in `direction`, or as given for
/// `SortDirection::None`. The sort is stable (equal cells keep their order), and cells that cannot be read as `kind`
/// (blanks, or text in a number or date column) go last in either direction, in their given order.
pub fn sort_rows(rows: &[TableRow], column: usize, kind: SortKind, direction: SortDirection) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    if direction == SortDirection::None {
        return order;
    }
    let cell = |i: usize| rows[i].cells.get(column).map(String::as_str).unwrap_or("");
    order.sort_by(|a, b| {
        let (ca, cb) = (cell(*a), cell(*b));
        match (readable(ca, kind), readable(cb, kind)) {
            (true, true) => {
                let o = compare_values(ca, cb, kind).unwrap_or(Ordering::Equal);
                if direction == SortDirection::Descending { o.reverse() } else { o }
            }
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => Ordering::Equal,
        }
    });
    order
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
    let all = selectable.iter().all(|k| selected.contains(k));
    let kept = selected.iter().filter(|k| !selectable.contains(k)).cloned();
    if all { kept.collect() } else { kept.chain(selectable.iter().cloned()).collect() }
}

/// The selection after the row `key` is set to `on`, and with `range_from` (a shift-click after another click) every
/// selectable row shown between them as well, in the shown `order`.
pub fn select_rows(selected: &[String], order: &[String], selectable: &[String], key: &str, on: bool, range_from: Option<&str>) -> Vec<String> {
    let span: Vec<&String> = match range_from.and_then(|f| order.iter().position(|k| k == f)).zip(order.iter().position(|k| k == key)) {
        Some((a, b)) => order[a.min(b)..=a.max(b)].iter().filter(|k| selectable.contains(k)).collect(),
        None => order.iter().filter(|k| *k == key).collect(),
    };
    let mut out: Vec<String> = selected.iter().filter(|k| !span.contains(k)).cloned().collect();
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

fn align_class(columns: &[DataColumn], i: usize) -> Option<&'static str> {
    (columns.get(i).map(|c| c.align) == Some(TableAlign::End)).then_some("table-cell--end")
}

/// A data table: the [`Table`](super::Table)'s semantic markup, scroll region and sticky header, plus sortable
/// columns, row selection and an empty state.
///
/// A sortable column's header is a button (44px) that cycles ascending, descending and unsorted, with `aria-sort` on
/// its `<th>`; the sort is stable and typed by [`SortKind`] (see [`sort_rows`]). Pass `sort` to control it (with
/// `onsort`, which receives each new [`DataSort`]), or leave it out and the table keeps its own.
///
/// With `selectable`, each row starts with a 44px checkbox named after its first cell, and the header has a
/// select-all box that is mixed when some rows are selected. Selected rows have `aria-selected="true"`; disabled rows
/// (`TableRowState::Disabled`) cannot be selected. Shift-click selects or clears every row between the last box
/// clicked and this one. A polite live region under the table says how many rows are selected. Pass `selected` (row
/// keys) to control the selection, with `onselectionchange`; otherwise the rows marked `TableRowState::Selected`
/// start selected and the table keeps its own.
///
/// With no rows, the body is one row holding an [`EmptyState`] with `empty_title` and `empty_text`. On a phone the
/// region scrolls sideways (it is named by the caption and a tab stop) with the header still sticky.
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
    let base = non_empty(&id).unwrap_or_else(|| format!("data-table-{}", dioxus::core::current_scope_id().0));
    let initial: Vec<String> = rows.iter().filter(|r| r.state == TableRowState::Selected).map(|r| r.key.clone()).collect();
    let mut own_sort = use_signal(DataSort::default);
    let own_selected = use_signal(move || initial);
    let mut anchor = use_signal(|| None::<String>);
    let current_sort = match sort {
        Some(s) => s,
        None => own_sort(),
    };
    let chosen: Vec<String> = match &selected {
        Some(keys) => keys.clone(),
        None => own_selected(),
    };

    let kind = columns.get(current_sort.column).and_then(|c| c.sort);
    let order = match kind {
        Some(kind) => sort_rows(&rows, current_sort.column, kind, current_sort.direction),
        None => (0..rows.len()).collect(),
    };
    let shown_keys: Vec<String> = order.iter().map(|i| rows[*i].key.clone()).collect();
    let selectable_keys: Vec<String> = rows.iter().filter(|r| r.state != TableRowState::Disabled).map(|r| r.key.clone()).collect();
    let count = chosen.iter().filter(|k| selectable_keys.contains(k)).count();
    let all_state = select_all_state(count, selectable_keys.len());

    let caption_id = format!("{base}-caption");
    let class = if sticky_header { "table table--sticky data-table" } else { "table data-table" };
    let span = columns.len() + usize::from(selectable);
    let controlled = selected.is_some();
    // Copy, so every checkbox can hold it: it copies the signal handle rather than borrowing it mutably.
    let commit = move |next: Vec<String>| {
        let mut own = own_selected;
        if !controlled {
            own.set(next.clone());
        }
        if let Some(h) = onselectionchange {
            h.call(next);
        }
    };
    let (all_chosen, all_keys) = (chosen.clone(), selectable_keys.clone());
    rsx! {
        div { class: "data-table-wrap",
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
                                        aria_checked: match all_state { SelectAll::None => "false", SelectAll::Some => "mixed", SelectAll::All => "true" },
                                        disabled: selectable_keys.is_empty().then_some("true"),
                                        onclick: move |_| commit(toggle_all(&all_chosen, &all_keys)),
                                        span { class: "data-table-box", aria_hidden: "true" }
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
                                let on = chosen.contains(&row.key);
                                let name = row.cells.first().cloned().unwrap_or_else(|| row.key.clone());
                                let (key, shown, keys, picked) = (row.key.clone(), shown_keys.clone(), selectable_keys.clone(), chosen.clone());
                                rsx! {
                                    tr {
                                        key: "{row.key}",
                                        class: "table-row",
                                        aria_selected: (selectable && !disabled).then_some(if on { "true" } else { "false" }),
                                        aria_disabled: disabled.then_some("true"),
                                        if selectable {
                                            td { class: "data-table-check-cell",
                                                button {
                                                    class: "data-table-check",
                                                    r#type: "button",
                                                    role: "checkbox",
                                                    id: "{base}-row-{row.key}",
                                                    aria_label: "Select {name}",
                                                    aria_checked: if on { "true" } else { "false" },
                                                    disabled: disabled.then_some("true"),
                                                    onclick: move |e: MouseEvent| {
                                                        let from = if e.modifiers().shift() { anchor() } else { None };
                                                        commit(select_rows(&picked, &shown, &keys, &key, !on, from.as_deref()));
                                                        anchor.set(Some(key.clone()));
                                                    },
                                                    span { class: "data-table-box", aria_hidden: "true" }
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
                p { class: "data-table-count", id: "{base}-count", role: "status", aria_live: "polite", {selection_count(count, selectable_keys.len())} }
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
            rsx! { DataTable { caption: "People", id: "p", columns: columns(), rows, sort: DataSort { column: 1, direction: SortDirection::Descending } } }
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
        assert!(html.contains(r#"<tr class="table-row" aria-selected="true"><td class="data-table-check-cell"><button class="data-table-check" type="button" role="checkbox" id="p-row-a" aria-label="Select Bo" aria-checked="true">"#), "{html}");
        assert!(html.contains(r#"<tr class="table-row" aria-selected="false">"#), "{html}");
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
        // 44px: the touch targets; 2px: the box's border and the focus ring; 6px, 11px, 10px and -10%: the tick and
        // the dash, drawn as the Checkbox draws them.
        css::assert_tokens_only("DataTable", &["44px", "2px", "6px", "11px", "10px", "10%"]);
        let section = css::section("DataTable");
        let check = css::rule(section, ".data-table-check");
        assert!(check.contains("min-width: 44px") && check.contains("min-height: 44px"), "{check}");
        assert!(css::rule(section, ".data-table-sort").contains("min-height: 44px"));
        assert!(section.contains(r#".data-table-check[aria-checked="mixed"] .data-table-box"#), "a mixed look");
        assert!(section.contains(r#".table-row[aria-selected="true"] .data-table-box"#), "the box stands out on a selected row");
        assert!(section.contains(r#".data-table-sort[data-direction="ascending"] .data-table-sort-icon"#));
    }
}
