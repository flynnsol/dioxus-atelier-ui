use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="signups-chart""#;

pub const SNIPPET: &str = r#"let mut stacked = use_signal(|| false);
Switch { label: "Stack the bars", checked: stacked(), onchange: move |on| stacked.set(on) }
BarChart {
    title: "Sign-ups by channel",   // names the chart and its data table
    id: "signups-chart",
    labels: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map(String::from).to_vec(),
    series: vec![
        ChartSeries::new("Web", [120.0, 132.0, 101.0, 134.0, 190.0, 230.0, 210.0]),
        ChartSeries::new("App", [220.0, 182.0, 191.0, 234.0, 290.0, 330.0, 310.0]),
        ChartSeries::new("Referral", [Some(40.0), Some(52.0), None, Some(64.0), Some(70.0), Some(95.0), Some(88.0)]),   // None: no bar
    ],
    stacked: stacked(),   // piled up rather than side by side
    format: ChartFormat::new().compact(),   // 1.2k on the axis, the tooltip and the table
}"#;

pub fn demo() -> Element {
    rsx! { BarChartDemo {} }
}

/// A week of sign-ups in three channels, grouped or stacked.
#[component]
fn BarChartDemo() -> Element {
    let mut stacked = use_signal(|| false);
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", "Tab to the chart, then use the arrow keys: Left and Right along a channel, Up and Down between channels. Escape hides the tooltip. Bars after the first are patterned, so the channels differ without colour." }
            Switch { label: "Stack the bars", checked: stacked(), onchange: move |on| stacked.set(on) }
            BarChart {
                title: "Sign-ups by channel",
                id: "signups-chart",
                labels: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map(String::from).to_vec(),
                series: vec![
                    ChartSeries::new("Web", [120.0, 132.0, 101.0, 134.0, 190.0, 230.0, 210.0]),
                    ChartSeries::new("App", [220.0, 182.0, 191.0, 234.0, 290.0, 330.0, 310.0]),
                    ChartSeries::new("Referral", [Some(40.0), Some(52.0), None, Some(64.0), Some(70.0), Some(95.0), Some(88.0)]),
                ],
                stacked: stacked(),
                format: ChartFormat::new().compact(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_bar_chart_with_a_table_fallback_that_matches_its_example() {
        let html = render_at("/elements/bar-chart");
        assert!(html.contains(r#"<figure class="chart chart--bar" id="signups-chart""#), "{html}");
        assert!(html.contains(r#"aria-label="Web, Mon, 120""#), "{html}");
        assert!(html.contains(r#"<table class="sr-only chart-table"><caption>Sign-ups by channel</caption>"#), "{html}");
        assert!(html.contains(r#"role="switch" aria-checked="false""#), "{html}");
        for text in ["BarChart {", "ChartSeries::new", "None", "stacked:", "ChartFormat::new().compact()", "title:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
