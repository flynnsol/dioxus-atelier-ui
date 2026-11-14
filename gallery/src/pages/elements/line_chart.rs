use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="latency-chart""#;

pub const SNIPPET: &str = r#"LineChart {
    title: "Response time",
    id: "latency-chart",
    labels: ["09:00", "10:00", "11:00", "12:00", "13:00", "14:00", "15:00", "16:00"].map(String::from).to_vec(),
    series: vec![
        ChartSeries::new("Median", [Some(42.0), Some(45.0), Some(51.0), None, Some(48.0), Some(44.0), Some(47.0), Some(43.0)]),   // the line breaks at None
        ChartSeries::new("95th percentile", [118.0, 126.0, 162.0, 171.0, 140.0, 122.0, 131.0, 119.0]),
    ],
    format: ChartFormat::new().suffix(" ms"),
}"#;

pub fn demo() -> Element {
    rsx! { LineChartDemo {} }
}

/// Two latency lines over a working day, one with a missing hour.
#[component]
fn LineChartDemo() -> Element {
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", "The median has no reading at noon, so its line breaks there. Each line has its own marker shape and dash, and the data is also in a table for screen readers." }
            LineChart {
                title: "Response time",
                id: "latency-chart",
                labels: ["09:00", "10:00", "11:00", "12:00", "13:00", "14:00", "15:00", "16:00"].map(String::from).to_vec(),
                series: vec![
                    ChartSeries::new("Median", [Some(42.0), Some(45.0), Some(51.0), None, Some(48.0), Some(44.0), Some(47.0), Some(43.0)]),
                    ChartSeries::new("95th percentile", [118.0, 126.0, 162.0, 171.0, 140.0, 122.0, 131.0, 119.0]),
                ],
                format: ChartFormat::new().suffix(" ms"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_line_chart_with_a_gap_that_matches_its_example() {
        let html = render_at("/elements/line-chart");
        assert!(html.contains(r#"<figure class="chart chart--line" id="latency-chart""#), "{html}");
        assert!(html.contains(r#"aria-label="95th percentile, 12:00, 171 ms""#), "{html}");
        assert!(!html.contains("latency-chart-s0-p3"), "no point for the missing reading: {html}");
        for text in ["LineChart {", "ChartSeries::new", "None", "suffix(\" ms\")"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
