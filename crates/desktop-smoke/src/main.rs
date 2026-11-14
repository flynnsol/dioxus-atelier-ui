//! A Dioxus desktop window showing the smoke page (`cargo run -p desktop-smoke`).
//!
//! With `ATELIER_SMOKE_EXIT_AFTER_MS=<ms>` (or `--smoke`, which allows 10000ms) it checks the page in the webview
//! until every section holds its component, the tokens apply and every end state holds (`END_STATES`), or until
//! `<ms>` has passed. Then it prints `atelier-smoke: ok sections=N/N styled=true ends=E/E missing=- utc-differs=B`
//! (whether the local date was not the UTC date) and closes itself, or prints `FAILED ...` (naming the end states
//! that do not hold) and exits 1. A watchdog exits 2 if the check itself has not answered 10s after that deadline,
//! so the app cannot hang.

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use dioxus::desktop::{Config, WindowBuilder};
    let window = WindowBuilder::new().with_title("Atelier UI desktop smoke");
    dioxus::LaunchBuilder::desktop().with_cfg(Config::new().with_window(window).with_menu(None)).launch(app::App);
}

/// The desktop renderer is native only; the wasm32 workspace check builds this as an empty program.
#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
mod app {
    use desktop_smoke::{check_script, Showcase};
    use dioxus::prelude::*;
    use std::time::{Duration, Instant};

    /// How long the page may take to be complete, when asked to check it and close.
    fn deadline_ms() -> Option<u64> {
        if let Some(ms) = std::env::var("ATELIER_SMOKE_EXIT_AFTER_MS").ok().and_then(|v| v.parse().ok()) {
            return Some(ms);
        }
        std::env::args().any(|a| a == "--smoke").then_some(10_000)
    }

    /// Exits 2 unless the check reports first: a webview that never answers must not hang the run.
    fn watchdog(after: Duration) {
        std::thread::spawn(move || {
            std::thread::sleep(after);
            println!("atelier-smoke: FAILED the webview check did not answer within {}ms", after.as_millis());
            std::process::exit(2);
        });
    }

    /// `"found/total styled held/total missing utc-differs"` from the page, split into its five fields.
    fn fields(report: &str) -> [&str; 5] {
        let mut f = report.split(' ');
        [(); 5].map(|_| f.next().unwrap_or("?"))
    }

    /// Whether every one of `n/m` is there.
    fn all_of(count: &str) -> bool {
        count.split_once('/').is_some_and(|(found, all)| found == all)
    }

    /// The report read as whether the page is complete: every section, the tokens and every end state.
    fn complete(report: &str) -> bool {
        let [sections, styled, ends, _, _] = fields(report);
        styled == "true" && all_of(sections) && all_of(ends)
    }

    #[component]
    pub fn App() -> Element {
        use_hook(|| {
            if let Some(ms) = deadline_ms() {
                let limit = Duration::from_millis(ms);
                watchdog(limit + Duration::from_secs(10));
                spawn(async move {
                    let start = Instant::now();
                    let report = loop {
                        let report = document::eval(&check_script()).join::<String>().await;
                        let report = report.unwrap_or_else(|e| format!("eval-failed:{e:?} ?"));
                        if complete(&report) || start.elapsed() >= limit {
                            break report;
                        }
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    };
                    let [sections, styled, ends, missing, differs] = fields(&report);
                    let status = if complete(&report) { "ok" } else { "FAILED" };
                    println!("atelier-smoke: {status} sections={sections} styled={styled} ends={ends} missing={missing} utc-differs={differs}");
                    if status != "ok" {
                        std::process::exit(1);
                    }
                    dioxus::desktop::window().close();
                });
            }
        });
        rsx! { Showcase {} }
    }
}
