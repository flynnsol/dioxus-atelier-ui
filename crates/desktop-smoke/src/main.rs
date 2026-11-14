//! A Dioxus desktop window showing the smoke page (`cargo run -p desktop-smoke`).
//!
//! With `ATELIER_SMOKE_EXIT_AFTER_MS=<ms>` (or `--smoke`, which waits 1500ms) it waits, checks the page in the
//! webview, prints `atelier-smoke: ok sections=N/N styled=true` (or `FAILED ...` and exits 1) and closes itself.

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
    use std::time::Duration;

    /// How long to wait before checking and closing, when asked to.
    fn exit_after() -> Option<u64> {
        if let Some(ms) = std::env::var("ATELIER_SMOKE_EXIT_AFTER_MS").ok().and_then(|v| v.parse().ok()) {
            return Some(ms);
        }
        std::env::args().any(|a| a == "--smoke").then_some(1500)
    }

    #[component]
    pub fn App() -> Element {
        use_hook(|| {
            if let Some(ms) = exit_after() {
                spawn(async move {
                    tokio::time::sleep(Duration::from_millis(ms)).await;
                    let report = document::eval(&check_script()).join::<String>().await;
                    let report = report.unwrap_or_else(|e| format!("eval failed: {e:?}"));
                    let (sections, styled) = report.split_once(' ').unwrap_or((&report, "?"));
                    let ok = styled == "true" && sections.split_once('/').is_some_and(|(found, all)| found == all);
                    let status = if ok { "ok" } else { "FAILED" };
                    println!("atelier-smoke: {status} sections={sections} styled={styled}");
                    if !ok {
                        std::process::exit(1);
                    }
                    dioxus::desktop::window().close();
                });
            }
        });
        rsx! { Showcase {} }
    }
}
