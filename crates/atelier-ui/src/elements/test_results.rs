//! A test run's summary: the counts, a bar of their proportions, and each suite's tests with what failed.

use std::collections::HashMap;

use dioxus::prelude::*;

use super::code_block::CodeBlock;
use super::duration::format_duration;
use super::select::SelectOption;
use super::toggle::ToggleGroup;

/// How a test came out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TestStatus {
    /// It passed.
    #[default]
    Passed,
    /// It failed; its [`TestCase::failure`] says how.
    Failed,
    /// It did not run (ignored, filtered out, pending).
    Skipped,
}

impl TestStatus {
    /// The word for the status, as read out: "Passed", "Failed" or "Skipped".
    pub fn label(self) -> &'static str {
        match self {
            TestStatus::Passed => "Passed",
            TestStatus::Failed => "Failed",
            TestStatus::Skipped => "Skipped",
        }
    }

    /// The status as a class and `data-status` value: `passed`, `failed` or `skipped`.
    fn key(self) -> &'static str {
        match self {
            TestStatus::Passed => "passed",
            TestStatus::Failed => "failed",
            TestStatus::Skipped => "skipped",
        }
    }
}

/// One test in a [`TestSuite`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TestCase {
    /// The test's name (`parses_empty_rows`, `renders the header`).
    pub name: String,
    /// How it came out.
    pub status: TestStatus,
    /// How long it took, in milliseconds.
    pub duration_ms: f64,
    /// For a failed test, the message or diff, shown as it is (whitespace kept) in a monospace block.
    pub failure: Option<String>,
}

impl TestCase {
    /// A test named `name` with `status`, taking no time and with no failure text.
    pub fn new(name: impl Into<String>, status: TestStatus) -> Self {
        Self { name: name.into(), status, ..Self::default() }
    }

    /// Sets how long it took, in milliseconds.
    pub fn took(mut self, duration_ms: f64) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    /// Sets the failure's message or diff.
    pub fn failure(mut self, text: impl Into<String>) -> Self {
        self.failure = Some(text.into());
        self
    }
}

/// A named group of tests, such as a file or a module.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TestSuite {
    /// The suite's name (`parser::tests`, `tests/login.spec.ts`).
    pub name: String,
    /// Its tests, in the order they ran.
    pub tests: Vec<TestCase>,
}

impl TestSuite {
    /// A suite named `name` with `tests`.
    pub fn new(name: impl Into<String>, tests: Vec<TestCase>) -> Self {
        Self { name: name.into(), tests }
    }
}

/// The counts of a run (or a suite) and how long its tests took together.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TestTotals {
    /// Tests that passed.
    pub passed: usize,
    /// Tests that failed.
    pub failed: usize,
    /// Tests that were skipped.
    pub skipped: usize,
    /// The sum of the tests' durations, in milliseconds (a negative or non-finite one counts as 0).
    pub duration_ms: f64,
}

impl TestTotals {
    /// Every test counted.
    pub fn total(&self) -> usize {
        self.passed + self.failed + self.skipped
    }
}

/// The counts of `tests`.
fn totals_of<'a>(tests: impl IntoIterator<Item = &'a TestCase>) -> TestTotals {
    tests.into_iter().fold(TestTotals::default(), |mut t, test| {
        match test.status {
            TestStatus::Passed => t.passed += 1,
            TestStatus::Failed => t.failed += 1,
            TestStatus::Skipped => t.skipped += 1,
        }
        if test.duration_ms.is_finite() && test.duration_ms > 0.0 {
            t.duration_ms += test.duration_ms;
        }
        t
    })
}

/// The counts of every test in `suites`.
pub fn test_totals(suites: &[TestSuite]) -> TestTotals {
    totals_of(suites.iter().flat_map(|s| &s.tests))
}

/// The share of passed, failed and skipped tests, in percent, each rounded to two places; all zero when nothing ran.
pub fn test_proportions(totals: &TestTotals) -> [f64; 3] {
    let total = totals.total();
    if total == 0 {
        return [0.0; 3];
    }
    let share = |n: usize| (n as f64 / total as f64 * 10_000.0).round() / 100.0;
    [share(totals.passed), share(totals.failed), share(totals.skipped)]
}

/// The run in one line: "12 passed, 1 failed, 2 skipped in 1.2s" (the time from
/// [`format_duration`](super::duration)), or "No tests ran".
pub fn test_summary(totals: &TestTotals) -> String {
    if totals.total() == 0 {
        return "No tests ran".to_string();
    }
    let TestTotals { passed, failed, skipped, duration_ms } = *totals;
    format!("{passed} passed, {failed} failed, {skipped} skipped in {}", format_duration(duration_ms))
}

/// A suite's counts for its disclosure button: "3 passed", "2 passed, 1 failed", "1 skipped", "No tests".
pub(crate) fn suite_counts(totals: &TestTotals) -> String {
    let parts: Vec<String> = [(totals.passed, "passed"), (totals.failed, "failed"), (totals.skipped, "skipped")]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, word)| format!("{n} {word}"))
        .collect();
    if parts.is_empty() { "No tests".to_string() } else { parts.join(", ") }
}

/// Whether a suite is open: as the reader left it, else open when it has a failure.
pub(crate) fn suite_open(toggled: Option<bool>, has_failures: bool) -> bool {
    toggled.unwrap_or(has_failures)
}

/// The tests of `suite` that `failed_only` shows, by index.
pub(crate) fn shown_tests(suite: &TestSuite, failed_only: bool) -> Vec<usize> {
    (0..suite.tests.len()).filter(|&i| !failed_only || suite.tests[i].status == TestStatus::Failed).collect()
}

/// The title at `level` (clamped to 2..=6), or a paragraph without one.
fn heading(level: Option<u8>, id: String, text: String) -> Element {
    let class = "test-results-title";
    match level.map(|l| l.clamp(2, 6)) {
        None => rsx! { p { id, class, "{text}" } },
        Some(2) => rsx! { h2 { id, class, "{text}" } },
        Some(3) => rsx! { h3 { id, class, "{text}" } },
        Some(4) => rsx! { h4 { id, class, "{text}" } },
        Some(5) => rsx! { h5 { id, class, "{text}" } },
        Some(_) => rsx! { h6 { id, class, "{text}" } },
    }
}

/// A count in the summary line, after a swatch drawn like its part of the bar.
fn count(status: TestStatus, n: usize) -> Element {
    let key = status.key();
    rsx! {
        span { class: "test-results-count",
            span { class: "test-results-swatch test-results-swatch--{key}", aria_hidden: "true" }
            "{n} {key}"
        }
    }
}

/// A test run's results, such as `TestResults { suites: vec![TestSuite::new("parser", vec![TestCase::new("reads a
/// row", TestStatus::Passed).took(12.0)])] }`.
///
/// A group named by `title` ("Test results"; a heading with `heading_level: Some(2..=6)`, else a paragraph). Under it
/// the summary line ("12 passed, 1 failed, 2 skipped in 1.2s", see [`test_summary`]; the time is `duration_ms` when
/// given, the wall time of a parallel run, else the tests' durations added up), which a polite status region announces
/// once it is shown and again only when it changes. A bar shows the passed, failed and skipped shares (see
/// [`test_proportions`]), each drawn with its own pattern (solid, stripes, dots) as well as its colour, matched by a
/// swatch beside each count.
///
/// The filter is a [`ToggleGroup`] (All and Failed, each with its count; one is always pressed). Each suite is a 44px
/// disclosure button (`aria-expanded`, `aria-controls`) with its counts, open at first when it has a failure. Each
/// test shows its status as a shape (a tick, a cross, a dash) and a word for screen readers, its name and duration; a
/// failed test with failure text is its own disclosure, which opens on a [`CodeBlock`] of the text (whitespace kept,
/// scrolling inside itself) with a Copy button. Colours come from tokens.
#[component]
pub fn TestResults(
    suites: Vec<TestSuite>,
    #[props(into, default = "Test results".to_string())] title: String,
    #[props(default)] heading_level: Option<u8>,
    #[props(default)] duration_ms: Option<f64>,
    #[props(default)] id: String,
) -> Element {
    let base = if id.is_empty() { format!("test-results-{}", dioxus::core::current_scope_id().0) } else { id };
    let mut totals = test_totals(&suites);
    if let Some(ms) = duration_ms {
        totals.duration_ms = ms;
    }
    let summary = test_summary(&totals);
    // Filled once the results are on screen, so the status region announces them (and again only if they change).
    let mut announced = use_signal(String::new);
    use_effect(use_reactive!(|summary| announced.set(summary)));
    let mut failed_only = use_signal(|| false);
    let mut suites_toggled = use_signal(HashMap::<usize, bool>::new);
    let failures_open = use_signal(HashMap::<(usize, usize), bool>::new);
    let filter = vec![SelectOption::new("all", format!("All ({})", totals.total())), SelectOption::new("failed", format!("Failed ({})", totals.failed))];
    let pressed = vec![if failed_only() { "failed" } else { "all" }.to_string()];
    let [pass_pct, fail_pct, skip_pct] = test_proportions(&totals);
    let segments = [(TestStatus::Passed, pass_pct), (TestStatus::Failed, fail_pct), (TestStatus::Skipped, skip_pct)];
    let only = failed_only();
    let shown: Vec<(usize, Vec<usize>)> = (0..suites.len()).map(|s| (s, shown_tests(&suites[s], only))).filter(|(_, t)| !only || !t.is_empty()).collect();
    rsx! {
        div { class: "test-results", id: "{base}", role: "group", aria_labelledby: "{base}-title",
            div { class: "test-results-head",
                {heading(heading_level, format!("{base}-title"), title.clone())}
                if totals.total() == 0 {
                    p { class: "test-results-summary", "{summary}" }
                } else {
                    p { class: "test-results-summary",
                        {count(TestStatus::Passed, totals.passed)}
                        ", "
                        {count(TestStatus::Failed, totals.failed)}
                        ", "
                        {count(TestStatus::Skipped, totals.skipped)}
                        " in {format_duration(totals.duration_ms)}"
                    }
                }
                p { class: "sr-only", role: "status", aria_live: "polite", "{announced}" }
            }
            div { class: "test-results-bar", aria_hidden: "true",
                for (status, pct) in segments.into_iter().filter(|(_, p)| *p > 0.0) {
                    span { key: "{status.key()}", class: "test-results-segment test-results-segment--{status.key()}", style: "width: {pct}%;" }
                }
            }
            ToggleGroup {
                label: "Show tests",
                options: filter,
                value: pressed,
                id: "{base}-filter",
                // One is always pressed: pressing the pressed one again leaves it.
                onchange: move |v: Vec<String>| {
                    if let Some(v) = v.first() {
                        failed_only.set(v == "failed");
                    }
                },
            }
            if shown.is_empty() {
                p { class: "test-results-none", if only { "No failed tests" } else { "No tests ran" } }
            }
            div { class: "test-results-suites",
                for (s, tests) in shown {
                    {
                        let suite = &suites[s];
                        let suite_totals = totals_of(&suite.tests);
                        let open = suite_open(suites_toggled.read().get(&s).copied(), suite_totals.failed > 0);
                        rsx! {
                            section { key: "{s}", class: "test-results-suite",
                                button {
                                    class: "test-results-suite-toggle",
                                    r#type: "button",
                                    aria_expanded: "{open}",
                                    aria_controls: "{base}-suite-{s}",
                                    onclick: move |_| {
                                        suites_toggled.write().insert(s, !open);
                                    },
                                    span { class: "test-results-suite-name", "{suite.name}" }
                                    span { class: "test-results-suite-counts", "{suite_counts(&suite_totals)}" }
                                }
                                ul { class: "test-results-tests", id: "{base}-suite-{s}", hidden: !open,
                                    for t in tests {
                                        {test_row(&base, s, t, &suite.tests[t], failures_open)}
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

/// One test's row: its status, name and time, and for a failure with text, a disclosure of that text.
fn test_row(base: &str, s: usize, t: usize, test: &TestCase, mut failures_open: Signal<HashMap<(usize, usize), bool>>) -> Element {
    let status = test.status;
    let line = rsx! {
        span { class: "test-results-icon", aria_hidden: "true" }
        span { class: "sr-only", "{status.label()}: " }
        span { class: "test-results-name", "{test.name}" }
        if status != TestStatus::Skipped || test.duration_ms > 0.0 {
            span { class: "test-results-time", "{format_duration(test.duration_ms)}" }
        }
    };
    let failure = test.failure.clone().filter(|_| status == TestStatus::Failed);
    let Some(text) = failure else {
        return rsx! {
            li { key: "{t}", class: "test-results-test", "data-status": status.key(), {line} }
        };
    };
    let open = failures_open.read().get(&(s, t)).copied().unwrap_or(false);
    let panel = format!("{base}-failure-{s}-{t}");
    rsx! {
        li { key: "{t}", class: "test-results-test", "data-status": status.key(),
            button {
                class: "test-results-failure-toggle",
                r#type: "button",
                aria_expanded: "{open}",
                aria_controls: "{panel}",
                onclick: move |_| {
                    failures_open.write().insert((s, t), !open);
                },
                {line}
            }
            div { class: "test-results-failure", id: "{panel}", hidden: !open,
                CodeBlock { code: text, language: "Failure", label: "Failure of {test.name}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use TestStatus::*;

    fn run() -> Vec<TestSuite> {
        vec![
            TestSuite::new("parser", vec![TestCase::new("reads a row", Passed).took(12.0), TestCase::new("reads an empty file", Passed).took(3.0)]),
            TestSuite::new(
                "render",
                vec![
                    TestCase::new("draws the header", Passed).took(400.0),
                    TestCase::new("wraps long cells", Failed).took(800.0).failure("assertion failed\n  left: 3\n right: 4"),
                    TestCase::new("prints", Skipped),
                ],
            ),
        ]
    }

    #[test]
    fn totals_count_each_status_and_add_up_the_time() {
        let t = test_totals(&run());
        assert_eq!(t, TestTotals { passed: 3, failed: 1, skipped: 1, duration_ms: 1215.0 });
        assert_eq!(t.total(), 5);
        assert_eq!(test_totals(&[]), TestTotals::default());
        let odd = [TestSuite::new("x", vec![TestCase::new("a", Passed).took(-5.0), TestCase::new("b", Passed).took(f64::NAN)])];
        assert_eq!(test_totals(&odd).duration_ms, 0.0, "a negative or non-finite time counts as nothing");
    }

    #[test]
    fn proportions_are_percentages_and_zero_when_nothing_ran() {
        assert_eq!(test_proportions(&test_totals(&run())), [60.0, 20.0, 20.0]);
        assert_eq!(test_proportions(&TestTotals::default()), [0.0, 0.0, 0.0]);
        let thirds = TestTotals { passed: 1, failed: 1, skipped: 1, duration_ms: 0.0 };
        assert_eq!(test_proportions(&thirds), [33.33, 33.33, 33.33]);
        assert_eq!(test_proportions(&TestTotals { failed: 4, ..TestTotals::default() }), [0.0, 100.0, 0.0]);
    }

    #[test]
    fn the_summary_reads_the_counts_and_the_time() {
        assert_eq!(test_summary(&test_totals(&run())), "3 passed, 1 failed, 1 skipped in 1.2s");
        assert_eq!(test_summary(&TestTotals { passed: 2, duration_ms: 40.0, ..TestTotals::default() }), "2 passed, 0 failed, 0 skipped in 40ms");
        assert_eq!(test_summary(&TestTotals::default()), "No tests ran");
        assert_eq!(suite_counts(&TestTotals { passed: 2, failed: 1, ..TestTotals::default() }), "2 passed, 1 failed");
        assert_eq!(suite_counts(&TestTotals { skipped: 1, ..TestTotals::default() }), "1 skipped");
        assert_eq!(suite_counts(&TestTotals::default()), "No tests");
    }

    #[test]
    fn suites_with_failures_open_until_the_reader_says_otherwise_and_the_filter_keeps_failures() {
        assert!(suite_open(None, true) && !suite_open(None, false));
        assert!(!suite_open(Some(false), true) && suite_open(Some(true), false));
        let suites = run();
        assert_eq!(shown_tests(&suites[1], false), [0, 1, 2]);
        assert_eq!(shown_tests(&suites[1], true), [1]);
        assert!(shown_tests(&suites[0], true).is_empty());
    }

    fn app() -> Element {
        rsx! { TestResults { id: "t", heading_level: 2, suites: run() } }
    }

    #[test]
    fn it_renders_a_labelled_group_with_the_summary_the_bar_and_the_filter() {
        let html = render(app);
        assert!(html.contains(r#"<div class="test-results" id="t" role="group" aria-labelledby="t-title">"#), "{html}");
        assert!(html.contains(r#"<h2 id="t-title" class="test-results-title">Test results</h2>"#), "{html}");
        assert!(html.contains(r#"<span class="test-results-swatch test-results-swatch--passed" aria-hidden="true"></span>3 passed</span>"#), "{html}");
        assert!(html.contains(">1 failed</span>") && html.contains(">1 skipped</span>") && html.contains(" in 1.2s</p>"), "{html}");
        assert!(html.contains(r#"<p class="sr-only" role="status" aria-live="polite"></p>"#), "announced after it is shown, not in the first HTML: {html}");
        assert!(html.contains(r#"<div class="test-results-bar" aria-hidden="true">"#), "{html}");
        assert!(html.contains(r#"<span class="test-results-segment test-results-segment--passed" style="width: 60%;"></span>"#), "{html}");
        assert!(html.contains(r#"test-results-segment--failed" style="width: 20%;""#), "{html}");
        assert!(html.contains(r#"<div class="toggle-group" role="group" aria-label="Show tests""#), "{html}");
        assert!(html.contains(r#"aria-pressed="true" tabindex="0">All (5)</button>"#), "{html}");
        assert!(html.contains(r#"aria-pressed="false" tabindex="-1">Failed (1)</button>"#), "{html}");
    }

    #[test]
    fn suites_are_disclosures_open_when_they_have_a_failure() {
        let html = render(app);
        assert!(
            html.contains(r#"<button class="test-results-suite-toggle" type="button" aria-expanded="false" aria-controls="t-suite-0"><span class="test-results-suite-name">parser</span><span class="test-results-suite-counts">2 passed</span></button>"#),
            "{html}"
        );
        assert!(html.contains(r#"<ul class="test-results-tests" id="t-suite-0" hidden"#), "{html}");
        assert!(html.contains(r#"aria-expanded="true" aria-controls="t-suite-1"><span class="test-results-suite-name">render</span><span class="test-results-suite-counts">1 passed, 1 failed, 1 skipped</span>"#), "{html}");
        assert!(!html.contains(r#"<ul class="test-results-tests" id="t-suite-1" hidden"#), "{html}");
    }

    #[test]
    fn each_test_shows_its_status_as_a_shape_and_a_word_and_a_failure_opens_on_its_text() {
        let html = render(app);
        assert!(
            html.contains(r#"<li class="test-results-test" data-status="passed"><span class="test-results-icon" aria-hidden="true"></span><span class="sr-only">Passed: </span><span class="test-results-name">reads a row</span><span class="test-results-time">12ms</span></li>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"data-status="skipped"><span class="test-results-icon" aria-hidden="true"></span><span class="sr-only">Skipped: </span><span class="test-results-name">prints</span></li>"#),
            "a skipped test that took no time shows none: {html}"
        );
        assert!(
            html.contains(r#"<button class="test-results-failure-toggle" type="button" aria-expanded="false" aria-controls="t-failure-1-1"><span class="test-results-icon" aria-hidden="true"></span><span class="sr-only">Failed: </span><span class="test-results-name">wraps long cells</span><span class="test-results-time">800ms</span></button>"#),
            "{html}"
        );
        assert!(html.contains(r#"<div class="test-results-failure" id="t-failure-1-1" hidden"#), "{html}");
        assert!(html.contains("<code>assertion failed\n  left: 3\n right: 4</code>"), "the text as it is: {html}");
        assert!(html.contains(r#"aria-label="Copy Failure of wraps long cells""#), "{html}");
    }

    #[test]
    fn a_run_with_no_tests_says_so_and_draws_no_segments() {
        fn empty() -> Element {
            rsx! { TestResults { id: "e", suites: vec![] } }
        }
        let html = render(empty);
        assert!(html.contains(r#"<p id="e-title" class="test-results-title">Test results</p>"#), "{html}");
        assert!(html.contains(">No tests ran</p>") && !html.contains("test-results-segment"), "{html}");
        assert!(html.contains(">All (0)</button>") && html.contains(">Failed (0)</button>"), "{html}");
    }

    /// The lengths the test results may write themselves, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 3] = [
        "1px",  // the border and the rules between suites
        "2px",  // the focus ring, as wide as the page's own
        "44px", // the disclosure buttons, touch targets
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_44px_buttons_and_patterns_beside_the_colours() {
        crate::styles::css::assert_tokens_only("TestResults", &OWN_LENGTHS);
        let css = crate::styles::css_section("TestResults");
        assert!(css.contains("min-height: 44px"), "{css}");
        assert!(css.contains(".test-results-tests[hidden], .test-results-failure[hidden] { display: none; }"), "{css}");
        for status in ["failed", "skipped"] {
            let rule = crate::styles::css::rule(css, &format!(".test-results-segment--{status}, .test-results-swatch--{status}"));
            assert!(rule.contains("repeating-"), "{status} has a pattern as well as a colour: {rule}");
        }
        for status in ["passed", "failed", "skipped"] {
            assert!(css.contains(&format!(r#"[data-status="{status}"] > .test-results-icon"#)) || css.contains(&format!(r#"[data-status="{status}"] .test-results-icon"#)), "{status} has its shape: {css}");
        }
        assert!(css.contains("overflow-wrap: anywhere"), "long names wrap: {css}");
        assert!(css.contains("white-space: pre-wrap"), "failure text keeps its whitespace and wraps: {css}");
    }
}
