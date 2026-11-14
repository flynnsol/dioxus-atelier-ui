use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<div class="test-results" id="test-results-demo" role="group""#;

pub const SNIPPET: &str = r#"use TestStatus::*;

TestResults {
    title: "cargo test",      // "Test results" when left out
    heading_level: Some(2),   // a heading in the page outline; a p when left out
    duration_ms: Some(1840.0),  // the run's wall time; the tests' times added up when left out
    suites: vec![
        TestSuite::new("parser", vec![
            TestCase::new("reads a row", Passed).took(12.0),
            TestCase::new("reads quoted commas", Failed).took(31.0)
                .failure("assertion `left == right` failed\n  left: [\"a\", \"b\"]\n right: [\"a,b\"]"),
        ]),
        TestSuite::new("export", vec![TestCase::new("writes to S3", Skipped)]),
    ],
}
// "1 passed, 1 failed, 1 skipped in 1.8s" is announced once; suites with a failure open by themselves."#;

/// The demo's run: three suites, one with two failures, one with a skipped test.
pub(crate) fn demo_suites() -> Vec<TestSuite> {
    use TestStatus::*;
    vec![
        TestSuite::new(
            "parser::tests",
            vec![
                TestCase::new("reads_a_row", Passed).took(12.0),
                TestCase::new("reads_an_empty_file", Passed).took(4.0),
                TestCase::new("reads_quoted_commas", Failed).took(31.0).failure(
                    "assertion `left == right` failed\n  left: [\"a\", \"b\"]\n right: [\"a,b\"]\n\n    at src/parser.rs:88:9",
                ),
                TestCase::new("reads_crlf_line_endings", Passed).took(6.0),
            ],
        ),
        TestSuite::new(
            "render::tests",
            vec![
                TestCase::new("draws_the_header", Passed).took(420.0),
                TestCase::new("wraps_long_cells_at_the_column_width", Failed).took(812.0).failure(
                    "Snapshot mismatch: render__wraps_long_cells\n-  | a very long cell |\n+  | a very long |\n+  | cell        |",
                ),
                TestCase::new("prints_to_pdf", Skipped),
            ],
        ),
        TestSuite::new("export::tests", vec![TestCase::new("writes_csv", Passed).took(95.0), TestCase::new("writes_json", Passed).took(88.0)]),
    ]
}

pub fn demo() -> Element {
    rsx! { TestResultsDemo {} }
}

/// A finished run with two failures in one suite: that suite opens by itself; Failed narrows to the failures.
#[component]
fn TestResultsDemo() -> Element {
    rsx! {
        div { style: "max-width: 44rem;",
            TestResults { id: "test-results-demo", title: "cargo test, main branch", heading_level: 2, duration_ms: 1840.0, suites: demo_suites() }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::render_at;

    #[test]
    fn the_demo_run_has_failures_in_one_suite_and_a_skipped_test() {
        let t = test_totals(&demo_suites());
        assert_eq!((t.passed, t.failed, t.skipped), (6, 2, 1));
        assert_eq!(test_summary(&TestTotals { duration_ms: 1840.0, ..t }), "6 passed, 2 failed, 1 skipped in 1.8s");
    }

    #[test]
    fn its_page_shows_the_run_like_its_example() {
        let html = render_at("/elements/test-results");
        assert!(html.contains(">All (9)</button>") && html.contains(">Failed (2)</button>"), "{html}");
        assert!(html.contains(r#"aria-expanded="true" aria-controls="test-results-demo-suite-1""#), "the failing suite is open: {html}");
        for text in ["TestResults {", "TestSuite::new(", "TestCase::new(", ".took(", ".failure(", "heading_level:", "duration_ms:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
