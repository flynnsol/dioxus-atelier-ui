//! A Dioxus desktop window showing the smoke page (`cargo run -p desktop-smoke`).
//!
//! With `ATELIER_SMOKE_EXIT_AFTER_MS=<ms>` (or `--smoke`, which allows 10000ms) it checks the page in the webview
//! until every section holds its component, the tokens apply and every end state holds (`END_STATES`), or until
//! `<ms>` has passed. Then it prints `atelier-smoke: ok sections=N/N styled=true ends=E/E missing=- utc-differs=B`
//! (whether the local date was not the UTC date) and closes itself, or prints `FAILED ...` (naming the end states
//! that do not hold) and exits 1. After a complete report it asks the window to shrink below `MIN_WINDOW` and prints
//! `atelier-smoke: min-size=ok WxH page=WxH`, or `min-size=FAILED ...` and exits 1. A watchdog exits 2 if the check
//! itself has not answered 10s after that deadline, so the app cannot hang. In smoke mode an off-origin link is
//! recorded on `<html data-opened>`, never opened.

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
    let (width, height) = desktop_smoke::MIN_WINDOW;
    let window = WindowBuilder::new().with_title("Atelier UI desktop smoke").with_min_inner_size(LogicalSize::new(width, height));
    dioxus::LaunchBuilder::desktop().with_cfg(Config::new().with_window(window).with_menu(None)).launch(app::App);
}

/// The desktop renderer is native only; the wasm32 workspace check builds this as an empty program.
#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
mod app {
    use desktop_smoke::links::{fragment_script, link_action, opener_script, LinkAction, LINKS_JS};
    use desktop_smoke::{check_script, Showcase, MIN_WINDOW};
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

    /// Unmaximizes the window and asks for half its minimum, then reads its inner size (logical pixels, which
    /// `MIN_WINDOW` bounds) and the page's (smaller on GNOME Wayland, where GTK's shadow and header bar count as inner).
    async fn shrunk_size() -> ((f64, f64), (f64, f64)) {
        let window = dioxus::desktop::window();
        window.set_maximized(false);
        tokio::time::sleep(Duration::from_millis(300)).await;
        window.set_inner_size(dioxus::desktop::LogicalSize::new(MIN_WINDOW.0 / 2.0, MIN_WINDOW.1 / 2.0));
        tokio::time::sleep(Duration::from_millis(700)).await;
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());
        let page = document::eval("return [innerWidth, innerHeight]").join::<(f64, f64)>().await.unwrap_or_default();
        ((size.width, size.height), page)
    }

    /// Takes link clicks over from dioxus-desktop (`desktop_smoke::links`); in smoke mode it never opens a browser.
    fn follow_links() {
        let smoke = deadline_ms().is_some();
        spawn(async move {
            let mut clicks = document::eval(LINKS_JS);
            while let Ok((href, page)) = clicks.recv::<(String, String)>().await {
                match link_action(&href, &page) {
                    LinkAction::System(url) => document::eval(&opener_script(&url, smoke)),
                    LinkAction::Fragment(fragment) => document::eval(&fragment_script(&fragment)),
                    LinkAction::Stay => continue,
                };
            }
        });
    }

    #[component]
    pub fn App() -> Element {
        use_hook(follow_links);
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
                    let ((width, height), (page_width, page_height)) = shrunk_size().await;
                    let held = width >= MIN_WINDOW.0 && height >= MIN_WINDOW.1;
                    println!("atelier-smoke: min-size={} {width}x{height} page={page_width}x{page_height}", if held { "ok" } else { "FAILED" });
                    if !held {
                        std::process::exit(1);
                    }
                    dioxus::desktop::window().close();
                });
            }
        });
        rsx! { Showcase {} }
    }
}
