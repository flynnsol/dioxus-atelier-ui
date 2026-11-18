//! A Dioxus desktop window showing the smoke page (`cargo run -p desktop-smoke`).
//!
//! With `ATELIER_SMOKE_EXIT_AFTER_MS=<ms>` (or `--smoke`, which allows 10000ms) it checks the page in the webview
//! until every section holds its component, the tokens apply and every end state holds (`END_STATES`), or until
//! `<ms>` has passed. Then it prints `atelier-smoke: ok sections=N/N styled=true ends=E/E missing=- utc-differs=B`
//! (whether the local date was not the UTC date) and closes itself, or prints `FAILED ...` (naming the end states
//! that do not hold) and exits 1. `MIN_WINDOW` bounds the page, not the window: once floating, the minimum inner
//! size is raised by whatever the window counts as inner but the page does not get (`MinFit`). After a
//! complete report it asks the window to shrink below the minimum and prints `atelier-smoke: min-size=ok WxH page=WxH
//! from=WxH`, `min-size=unverified ...` when the window manager left the size unchanged, or `min-size=FAILED ...`
//! (the page went below `MIN_WINDOW`) and exits 1. A watchdog exits 2 if the check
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
    use atelier_ui::desktop_links::{use_desktop_links, use_desktop_links_with};
    use desktop_smoke::{check_script, min_size_verdict, physical_min, MinFit, Showcase, MIN_WINDOW};
    use dioxus::desktop::tao::event::{Event, WindowEvent};
    use dioxus::desktop::tao::dpi::PhysicalSize;
    use dioxus::desktop::{use_wry_event_handler, LogicalSize};
    use dioxus::prelude::*;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    static FIT: Mutex<MinFit> = Mutex::new(MinFit::new());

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

    /// The window's inner size in logical pixels once it has stopped changing: the same in three samples 100ms apart,
    /// or whatever it is after 3s.
    async fn settled_size() -> (f64, f64) {
        let window = dioxus::desktop::window();
        let size = || window.inner_size().to_logical::<f64>(window.scale_factor());
        let (mut last, mut same, start) = (size(), 0, Instant::now());
        while same < 2 && start.elapsed() < Duration::from_secs(3) {
            tokio::time::sleep(Duration::from_millis(100)).await;
            let now = size();
            same = if now == last { same + 1 } else { 0 };
            last = now;
        }
        (last.width, last.height)
    }

    /// The page's size: the webview's viewport in CSS pixels, which are logical pixels at the default zoom.
    async fn page_size() -> (f64, f64) {
        document::eval("return [innerWidth, innerHeight]").join::<(f64, f64)>().await.unwrap_or_default()
    }

    /// Neither maximized nor fullscreen, the states where GTK drops its shadow.
    fn floating() -> bool {
        let window = dioxus::desktop::window();
        !window.is_maximized() && window.fullscreen().is_none()
    }

    /// Raises the minimum inner size so the page keeps `MIN_WINDOW` (`MinFit`), from the settled inner size and the
    /// page's. Returns whether it applied one.
    async fn fit_min_to_page() -> bool {
        let generation = FIT.lock().unwrap().start();
        let (before, was_floating) = (settled_size().await, floating());
        let page = page_size().await;
        let after = dioxus::desktop::window().inner_size().to_logical::<f64>(dioxus::desktop::window().scale_factor());
        let fitted = FIT.lock().unwrap().finish(generation, was_floating && floating(), before, page, (after.width, after.height));
        if let Some(min) = fitted {
            let (width, height) = physical_min(min, dioxus::desktop::window().scale_factor());
            dioxus::desktop::window().set_min_inner_size(Some(PhysicalSize::new(width, height)));
        }
        fitted.is_some()
    }

    /// Unmaximizes the window, resizes it in a burst (the refit must coalesce), fits its minimum to the page and asks
    /// for half of `MIN_WINDOW`. Returns its settled inner size before and after, and the page's after (logical).
    async fn shrink() -> ((f64, f64), (f64, f64), (f64, f64)) {
        dioxus::desktop::window().set_maximized(false);
        for (width, height) in [(900.0, 700.0), (500.0, 900.0), (1100.0, 520.0), (700.0, 640.0)] {
            dioxus::desktop::window().set_inner_size(LogicalSize::new(width, height));
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let before = settled_size().await;
        for _ in 0..5 {
            if fit_min_to_page().await {
                break;
            }
        }
        dioxus::desktop::window().set_inner_size(LogicalSize::new(MIN_WINDOW.0 / 2.0, MIN_WINDOW.1 / 2.0));
        let after = settled_size().await;
        (before, after, page_size().await)
    }

    #[component]
    pub fn App() -> Element {
        // Smoke mode (fixed for the process, so the hook order never changes) only records an off-origin link on
        // `<html data-opened>`, so a check never opens a browser.
        if deadline_ms().is_some() {
            use_desktop_links_with(|url| {
                document::eval(&format!("(d => {{ d.opened = (d.opened ? d.opened + ' ' : '') + {url:?}; }})(document.documentElement.dataset)"));
            });
        } else {
            use_desktop_links();
        }
        // The decoration difference is only known once the window is shown unmaximized, so each resize restarts the fit.
        let mut fitting = use_signal(|| None::<dioxus::core::Task>);
        use_wry_event_handler(move |event, _| {
            if let Event::WindowEvent { event: WindowEvent::Resized(_), .. } = event {
                if let Some(task) = fitting.take() {
                    task.cancel();
                }
                fitting.set(Some(spawn(async {
                    fit_min_to_page().await;
                })));
            }
        });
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
                    let (before, (width, height), (page_width, page_height)) = shrink().await;
                    let verdict = min_size_verdict(before, (width, height), (page_width, page_height), MIN_WINDOW);
                    println!("atelier-smoke: min-size={verdict} {width}x{height} page={page_width}x{page_height} from={}x{}", before.0, before.1);
                    if verdict == "FAILED" {
                        std::process::exit(1);
                    }
                    dioxus::desktop::window().close();
                });
            }
        });
        rsx! { Showcase {} }
    }
}
