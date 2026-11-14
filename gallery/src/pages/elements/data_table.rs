use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<caption id="deployments-caption">Deployments</caption>"#;

pub const SNIPPET: &str = r#"let mut picked = use_signal(Vec::<String>::new);
let mut order = use_signal(DataSort::default);
let mut failing_only = use_signal(|| false);
DataTable {
    caption: "Deployments",   // names the table and its scroll region
    id: "deployments",
    columns: vec![
        DataColumn::text("Service"),      // header buttons cycle ascending, descending, unsorted
        DataColumn::text("Region"),
        DataColumn::number("Requests"),   // reads 12,840 as a number
        DataColumn::date("Deployed"),     // ISO dates
    ],
    rows: if failing_only() { vec![] } else { vec![
        TableRow::new("api", ["api-gateway", "eu-west", "12,840", "2026-11-12"]),
        TableRow::new("search", ["search", "ap-south", "3,410", "2026-11-09"]).state(TableRowState::Disabled),
        // ...
    ] },
    sort: order(),                    // controlled: leave sort and onsort out to let the table keep its own
    onsort: move |s| order.set(s),
    selectable: true,                // checkboxes, select all, a polite count
    selected: picked(),               // leave out to let the table keep its own
    onselectionchange: move |keys| picked.set(keys),
    empty_title: "No failing deployments",
    empty_text: "Every service is healthy.",
}"#;

pub fn demo() -> Element {
    rsx! { DataTableDemo {} }
}

/// Six deployments to sort and pick, one paused, and a switch that empties the table.
#[component]
fn DataTableDemo() -> Element {
    let mut picked = use_signal(|| vec!["cdn".to_string()]);
    let mut failing_only = use_signal(|| false);
    let mut order = use_signal(DataSort::default);
    let headers = ["Service", "Region", "Requests", "Deployed"];
    let sorted = match order().direction {
        SortDirection::None => "In the order given.".to_string(),
        SortDirection::Ascending => format!("Sorted by {}, ascending.", headers[order().column]),
        SortDirection::Descending => format!("Sorted by {}, descending.", headers[order().column]),
    };
    let rows = vec![
        TableRow::new("api", ["api-gateway", "eu-west", "12,840", "2026-11-12"]),
        TableRow::new("auth", ["auth", "us-east", "8,215", "2026-11-03"]),
        TableRow::new("billing", ["billing", "eu-west", "1,092", "2026-10-28"]),
        TableRow::new("cdn", ["cdn-edge", "ap-south", "48,300", "2026-11-14"]),
        TableRow::new("mail", ["mailer", "us-east", "655", "2026-09-30"]),
        TableRow::new("search", ["search", "ap-south", "3,410", "2026-11-09"]).state(TableRowState::Disabled),
    ];
    rsx! {
        div { style: "display: grid; gap: var(--space-4); min-width: 0;",
            p { class: "muted", "Sort by any column with its header button, tick rows (Shift-click ticks a range) or all of them at once. The search service is paused, so it cannot be picked. On a phone the table scrolls sideways in its own region." }
            Switch { label: "Show only failing deployments", checked: failing_only(), onchange: move |on| failing_only.set(on) }
            p { class: "muted", id: "deployments-sorted", "{sorted}" }
            DataTable {
                caption: "Deployments",
                id: "deployments",
                columns: vec![DataColumn::text("Service"), DataColumn::text("Region"), DataColumn::number("Requests"), DataColumn::date("Deployed")],
                rows: if failing_only() { vec![] } else { rows },
                sort: order(),
                onsort: move |s| order.set(s),
                selectable: true,
                selected: picked(),
                onselectionchange: move |keys| picked.set(keys),
                empty_title: "No failing deployments",
                empty_text: "Every service is healthy.",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_sortable_selectable_table_that_matches_its_example() {
        let html = render_at("/elements/data-table");
        assert!(html.contains(r#"<table class="table table--sticky data-table" id="deployments">"#), "{html}");
        assert_eq!(html.matches(r#"class="data-table-sort""#).count(), 4, "{html}");
        assert!(html.contains(r#"aria-label="Select cdn-edge" aria-checked="true""#), "{html}");
        assert!(html.contains(r#"aria-label="Select all rows" aria-checked="mixed""#), "{html}");
        assert!(html.contains("1 of 5 rows selected"), "{html}");
        assert!(html.contains(r#"<p class="muted" id="deployments-sorted">In the order given.</p>"#), "{html}");
        for text in ["DataTable {", "sort: order()", "onsort:", "DataColumn::number", "DataColumn::date", "selectable: true", "onselectionchange", "empty_title", "TableRowState::Disabled"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
