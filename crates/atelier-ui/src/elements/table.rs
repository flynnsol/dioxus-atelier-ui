use dioxus::prelude::*;

use super::input::non_empty;

/// Which edge a [`TableColumn`]'s cells line up on. Use `End` for numbers so their digits align.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableAlign {
    #[default]
    Start,
    End,
}

/// One column of a [`Table`]: its header text and alignment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableColumn {
    pub label: String,
    pub align: TableAlign,
}

impl TableColumn {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), align: TableAlign::Start }
    }

    /// A column whose cells line up on the end edge, for numbers.
    pub fn end(label: impl Into<String>) -> Self {
        Self { label: label.into(), align: TableAlign::End }
    }
}

/// How a [`TableRow`] is shown: as usual, picked, or out of use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableRowState {
    #[default]
    Default,
    Selected,
    Disabled,
}

/// One row of a [`Table`]. The first cell is the row header (`<th scope="row">`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableRow {
    /// Unique among the rows; passed to `onselect`.
    pub key: String,
    pub cells: Vec<String>,
    pub state: TableRowState,
}

impl TableRow {
    pub fn new(key: impl Into<String>, cells: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { key: key.into(), cells: cells.into_iter().map(Into::into).collect(), state: TableRowState::Default }
    }

    pub fn state(mut self, state: TableRowState) -> Self {
        self.state = state;
        self
    }
}

/// Whether a key press on a selectable row picks it.
pub(crate) fn activates(key: &str) -> bool {
    key == "Enter" || key == " "
}

fn align_class(columns: &[TableColumn], i: usize) -> Option<&'static str> {
    (columns.get(i).map(|c| c.align) == Some(TableAlign::End)).then_some("table-cell--end")
}

/// A semantic data table: `<table>` with a `<caption>`, a header row of `<th scope="col">`, and the first
/// cell of each row as its `<th scope="row">`.
///
/// It sits in a scroll region named by the caption, so a narrow screen scrolls it sideways rather than
/// squashing it, and the region is a tab stop so the arrow keys can scroll it. The header stays in view
/// while the region scrolls (set `--table-max-height` on it to cap its height); turn this off with
/// `sticky_header: false`. Rows are at least 44px tall. A row's state shows as `aria-selected` or
/// `aria-disabled`. Pass `onselect` to make rows pickable: each enabled row becomes a tab stop that a click,
/// Enter or Space picks, and `onselect` receives its key.
#[component]
pub fn Table(
    #[props(into)] caption: String,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    #[props(default = true)] sticky_header: bool,
    #[props(default)] id: String,
    onselect: Option<EventHandler<String>>,
) -> Element {
    let base = non_empty(&id).unwrap_or_else(|| format!("table-{}", dioxus::core::current_scope_id().0));
    let caption_id = format!("{base}-caption");
    let class = if sticky_header { "table table--sticky" } else { "table" };
    let selectable = onselect.is_some();
    let row_class = if selectable { "table-row table-row--selectable" } else { "table-row" };
    rsx! {
        div { class: "table-scroll", role: "region", aria_labelledby: "{caption_id}", tabindex: "0",
            table { class, id: non_empty(&id),
                caption { id: "{caption_id}", "{caption}" }
                thead {
                    tr {
                        for (i, column) in columns.iter().enumerate() {
                            th { key: "{i}", scope: "col", class: align_class(&columns, i), "{column.label}" }
                        }
                    }
                }
                tbody {
                    for row in rows {
                        {
                            let disabled = row.state == TableRowState::Disabled;
                            let selected = match (row.state, selectable) {
                                (TableRowState::Selected, _) => Some("true"),
                                (TableRowState::Default, true) => Some("false"),
                                _ => None,
                            };
                            let pick = (!disabled).then_some(onselect).flatten();
                            let (click_key, press_key) = (row.key.clone(), row.key.clone());
                            rsx! {
                                tr {
                                    key: "{row.key}",
                                    class: row_class,
                                    aria_selected: selected,
                                    aria_disabled: disabled.then_some("true"),
                                    tabindex: pick.is_some().then_some("0"),
                                    onclick: move |_| if let Some(h) = pick { h.call(click_key.clone()) },
                                    onkeydown: move |e: KeyboardEvent| {
                                        if let Some(h) = pick {
                                            if activates(&e.key().to_string()) {
                                                e.prevent_default();
                                                h.call(press_key.clone());
                                            }
                                        }
                                    },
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    fn rows() -> Vec<TableRow> {
        vec![
            TableRow::new("ada", ["Ada", "Admin", "12"]),
            TableRow::new("bo", ["Bo", "Editor", "3"]).state(TableRowState::Selected),
            TableRow::new("cy", ["Cy", "Viewer", "0"]).state(TableRowState::Disabled),
        ]
    }

    fn columns() -> Vec<TableColumn> {
        vec![TableColumn::new("Name"), TableColumn::new("Role"), TableColumn::end("Posts")]
    }

    #[test]
    fn a_table_is_semantic_with_a_caption_column_headers_and_row_headers() {
        fn app() -> Element {
            rsx! { Table { caption: "Team", columns: columns(), rows: rows(), id: "team" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<table class="table table--sticky" id="team">"#), "{html}");
        assert!(html.contains(r#">Team</caption>"#), "{html}");
        assert_eq!(html.matches(r#"<th scope="col""#).count(), 3, "{html}");
        assert_eq!(html.matches(r#"<th scope="row""#).count(), 3, "{html}");
        assert!(html.contains(r#"<th scope="col" class="table-cell--end">Posts</th>"#), "{html}");
        assert!(html.contains(r#"<td class="table-cell--end">12</td>"#), "{html}");
    }

    #[test]
    fn the_scroll_region_is_named_by_the_caption_and_reachable_by_keyboard() {
        fn app() -> Element {
            rsx! { Table { caption: "Team", columns: columns(), rows: rows(), id: "team" } }
        }
        let html = render(app);
        assert!(
            html.starts_with(r#"<div class="table-scroll" role="region" aria-labelledby="team-caption" tabindex="0">"#),
            "{html}"
        );
        assert!(html.contains(r#"<caption id="team-caption">Team</caption>"#), "{html}");
    }

    #[test]
    fn row_states_are_exposed_to_assistive_technology() {
        fn app() -> Element {
            rsx! { Table { caption: "Team", columns: columns(), rows: rows(), sticky_header: false } }
        }
        let html = render(app);
        assert!(html.contains(r#"<table class="table">"#), "{html}");
        assert!(html.contains(r#"<tr class="table-row" aria-selected="true">"#), "{html}");
        assert!(html.contains(r#"<tr class="table-row" aria-disabled="true">"#), "{html}");
        assert!(!html.contains("tabindex=\"-1\"") && html.matches("tabindex").count() == 1, "only the region is a tab stop: {html}");
    }

    #[test]
    fn selectable_rows_are_tab_stops_unless_disabled_and_pick_with_enter_or_space() {
        fn app() -> Element {
            rsx! { Table { caption: "Team", columns: columns(), rows: rows(), onselect: move |_: String| {} } }
        }
        let html = render(app);
        assert!(html.contains(r#"<tr class="table-row table-row--selectable" aria-selected="false" tabindex="0">"#), "{html}");
        assert!(html.contains(r#"<tr class="table-row table-row--selectable" aria-selected="true" tabindex="0">"#), "{html}");
        assert!(html.contains(r#"<tr class="table-row table-row--selectable" aria-disabled="true">"#), "{html}");
        assert!(activates("Enter") && activates(" ") && !activates("a") && !activates("Tab"));
    }

    #[test]
    fn tables_use_tokens_44px_rows_a_sticky_header_and_hold_still_for_reduced_motion() {
        let rule = |sel: &str| {
            let at = COMPONENTS_SRC.find(&format!("\n{sel} {{")).unwrap_or_else(|| panic!("{sel} rule"));
            &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()]
        };
        let cell = rule(".table th,\n.table td");
        assert!(cell.contains("height: 44px") && cell.contains("var(--color-border)") && !cell.contains('#'), "{cell}");
        let head = rule(".table--sticky thead th");
        assert!(head.contains("position: sticky") && head.contains("var(--color-surface-alt)"), "{head}");
        assert!(rule(".table-scroll").contains("overflow: auto"));
        assert!(COMPONENTS_SRC.contains(r#".table-row[aria-selected="true"] {"#));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .any(|b| b.contains(".table-row { transition: none; }"));
        assert!(reduced, "a reduced-motion rule for table rows");
    }
}
