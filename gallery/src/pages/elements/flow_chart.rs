use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="budget-flow""#;

pub const SNIPPET: &str = r#"FlowChart {
    title: "Where the month's money went",
    id: "budget-flow",
    nodes: vec![
        FlowNode::new("salary", "Wages (main job)"), FlowNode::new("freelance", "Freelance"), FlowNode::new("rental", "Rental"),
        FlowNode::new("dividends", "Dividends"), FlowNode::new("gifts", "Gifts"),
        FlowNode::new("rent", "Mortgage payments"), FlowNode::new("groceries", "Groceries"), FlowNode::new("transport", "Transport"),
        FlowNode::new("savings", "Savings"), FlowNode::new("leisure", "Music and leisure"),
    ],
    links: vec![
        FlowLink::new("salary", "rent", 1400.0),   // from id, to id, amount: the band's width
        FlowLink::new("salary", "groceries", 600.0),
        FlowLink::new("salary", "savings", 900.0),
        FlowLink::new("freelance", "transport", 250.0),
        FlowLink::new("freelance", "leisure", 450.0),
        FlowLink::new("rental", "rent", 300.0),
        FlowLink::new("rental", "savings", 350.0),
        FlowLink::new("dividends", "groceries", 120.0),
        FlowLink::new("dividends", "leisure", 80.0),
        FlowLink::new("gifts", "transport", 60.0),
        FlowLink::new("gifts", "savings", 90.0),
    ],   // links to unknown ids, to themselves, of no amount or that close a cycle are ignored
    format: ChartFormat::new().prefix("$"),
}"#;

pub fn demo() -> Element {
    rsx! { FlowChartDemo {} }
}

/// A month's income, five sources, flowing into five kinds of spending, with bands that cross.
#[component]
fn FlowChartDemo() -> Element {
    let node = |id: &str, label: &str| FlowNode::new(id, label);
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", "Hover over or focus a source or a kind of spending to light its flows. Tab reaches the chart; Up and Down move along a column, Right and Left follow a flow to the other side. Where the labels need more room than the screen has, the chart scrolls sideways in its own box." }
            FlowChart {
                title: "Where the month's money went",
                id: "budget-flow",
                nodes: vec![
                    node("salary", "Wages (main job)"), node("freelance", "Freelance"), node("rental", "Rental"),
                    node("dividends", "Dividends"), node("gifts", "Gifts"),
                    node("rent", "Mortgage payments"), node("groceries", "Groceries"), node("transport", "Transport"),
                    node("savings", "Savings"), node("leisure", "Music and leisure"),
                ],
                links: vec![
                    FlowLink::new("salary", "rent", 1400.0),
                    FlowLink::new("salary", "groceries", 600.0),
                    FlowLink::new("salary", "savings", 900.0),
                    FlowLink::new("freelance", "transport", 250.0),
                    FlowLink::new("freelance", "leisure", 450.0),
                    FlowLink::new("rental", "rent", 300.0),
                    FlowLink::new("rental", "savings", 350.0),
                    FlowLink::new("dividends", "groceries", 120.0),
                    FlowLink::new("dividends", "leisure", 80.0),
                    FlowLink::new("gifts", "transport", 60.0),
                    FlowLink::new("gifts", "savings", 90.0),
                ],
                format: ChartFormat::new().prefix("$"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_two_column_flow_with_a_table_of_flows_that_matches_its_example() {
        let html = render_at("/elements/flow-chart");
        assert!(html.contains(r#"<figure class="flow-chart" id="budget-flow">"#), "{html}");
        assert!(html.contains("Flow chart of 11 flows between 10 nodes in 2 columns."), "{html}");
        assert!(html.contains(r#"aria-label="Wages (main job) to Mortgage payments, $1,400""#), "{html}");
        assert!(html.contains("<td>Gifts</td><td>Savings</td><td>$90</td>"), "{html}");
        for text in ["FlowChart {", "FlowNode::new", "FlowLink::new", "ChartFormat::new().prefix(\"$\")", "title:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
