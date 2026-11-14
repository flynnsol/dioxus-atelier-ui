use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<caption id="invoices-caption">Invoices</caption>"#;

pub const SNIPPET: &str = r#"let mut picked = use_signal(|| "INV-002".to_string());
Table {
    caption: "Invoices",   // names the table and its scroll region
    columns: vec![TableColumn::new("Invoice"), TableColumn::new("Client"), TableColumn::end("Amount")],
    rows: vec![
        TableRow::new("INV-001", ["INV-001", "Acme", "$120.00"]),
        TableRow::new("INV-002", ["INV-002", "Globex", "$89.50"]).state(TableRowState::Selected),
        TableRow::new("INV-004", ["INV-004", "Umbrella", "$45.00"]).state(TableRowState::Disabled),
    ],
    onselect: move |key| picked.set(key),   // optional: rows become tab stops; Enter or Space picks
}   // the header is sticky by default; cap the height with --table-max-height"#;

pub fn demo() -> Element {
    rsx! { TableDemo {} }
}

/// A table with a selected and a disabled row.
#[component]
fn TableDemo() -> Element {
    let mut invoice = use_signal(|| "INV-002".to_string());
    rsx! {
        div {
            p { class: "muted", "It scrolls in a region named by its caption. Rows are 44px, and with onselect each enabled row is a tab stop that Enter or Space picks." }
            div { style: "--table-max-height: 16rem;",
                Table {
                    caption: "Invoices",
                    id: "invoices",
                    columns: vec![TableColumn::new("Invoice"), TableColumn::new("Client"), TableColumn::end("Amount")],
                    rows: ["INV-001", "INV-002", "INV-003", "INV-004", "INV-005", "INV-006"]
                        .iter()
                        .zip(["Acme", "Globex", "Initech", "Umbrella", "Hooli", "Stark"])
                        .zip(["$120.00", "$89.50", "$1,200.00", "$45.00", "$310.25", "$999.99"])
                        .map(|((n, c), a)| {
                            let state = if invoice() == *n {
                                TableRowState::Selected
                            } else if *n == "INV-004" {
                                TableRowState::Disabled
                            } else {
                                TableRowState::Default
                            };
                            TableRow::new(*n, [*n, c, a]).state(state)
                        })
                        .collect(),
                    onselect: move |k| invoice.set(k),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_table_with_row_states_that_matches_its_example() {
        let html = render_at("/elements/table");
        assert!(html.contains(r#"<table class="table table--sticky" id="invoices">"#), "{html}");
        assert!(html.contains(r#"<caption id="invoices-caption">Invoices</caption>"#), "{html}");
        assert!(html.contains(r#"aria-selected="true""#) && html.contains(r#"aria-disabled="true""#), "{html}");
        for text in ["Table {", "caption: \"Invoices\"", "TableColumn::end", "TableRowState::Disabled", "onselect"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
