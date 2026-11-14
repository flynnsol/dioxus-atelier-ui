use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="storage-chart""#;

pub const SNIPPET: &str = r#"AreaChart {
    title: "Storage used",
    id: "storage-chart",
    labels: ["Jan", "Feb", "Mar", "Apr", "May", "Jun"].map(String::from).to_vec(),
    series: vec![
        ChartSeries::new("Photos", [12.5, 14.0, 15.2, 17.8, 19.1, 21.4]),
        ChartSeries::new("Video", [8.0, 9.5, 13.0, 12.2, 15.6, 18.0]),
        ChartSeries::new("Documents", [2.1, 2.3, 2.4, 2.9, 3.0, 3.4]),
    ],
    stacked: true,   // each area sits on the ones before it; the points still name their own value
    format: ChartFormat::new().decimals(1).suffix(" GB"),
}"#;

pub fn demo() -> Element {
    rsx! { AreaChartDemo {} }
}

/// Half a year of storage in three kinds, stacked.
#[component]
fn AreaChartDemo() -> Element {
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", "Stacked, so the top edge is the total. Hover or focus a point for its own value; Escape hides the tooltip." }
            AreaChart {
                title: "Storage used",
                id: "storage-chart",
                labels: ["Jan", "Feb", "Mar", "Apr", "May", "Jun"].map(String::from).to_vec(),
                series: vec![
                    ChartSeries::new("Photos", [12.5, 14.0, 15.2, 17.8, 19.1, 21.4]),
                    ChartSeries::new("Video", [8.0, 9.5, 13.0, 12.2, 15.6, 18.0]),
                    ChartSeries::new("Documents", [2.1, 2.3, 2.4, 2.9, 3.0, 3.4]),
                ],
                stacked: true,
                format: ChartFormat::new().decimals(1).suffix(" GB"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_stacked_area_chart_that_matches_its_example() {
        let html = render_at("/elements/area-chart");
        assert!(html.contains(r#"<figure class="chart chart--area" id="storage-chart""#), "{html}");
        assert_eq!(html.matches(r#"class="chart-area""#).count(), 3, "{html}");
        assert!(html.contains(r#"aria-label="Documents, Jun, 3.4 GB""#), "{html}");
        for text in ["AreaChart {", "stacked: true", "decimals(1)", "ChartSeries::new"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
