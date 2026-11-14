//! Opens the real desktop window: the binary loads the page, checks it in the webview, prints a report and closes
//! itself. Needs a display (X11 or Wayland); without one the test says so and passes without launching anything.

use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn the_desktop_window_opens_renders_and_closes() {
    let has_display = ["DISPLAY", "WAYLAND_DISPLAY"].iter().any(|v| std::env::var_os(v).is_some_and(|s| !s.is_empty()));
    if !has_display || std::env::var_os("ATELIER_SMOKE_SKIP_LAUNCH").is_some() {
        eprintln!("desktop launch NOT verified: no DISPLAY or WAYLAND_DISPLAY (or ATELIER_SMOKE_SKIP_LAUNCH is set)");
        return;
    }
    let child = Command::new(env!("CARGO_BIN_EXE_desktop-smoke"))
        .env("ATELIER_SMOKE_EXIT_AFTER_MS", "1500")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the smoke binary starts");
    let pid = child.id().to_string();
    let (done, finished) = mpsc::channel();
    std::thread::spawn(move || done.send(child.wait_with_output()));
    // A window that never closes fails the test instead of hanging it.
    let out = match finished.recv_timeout(Duration::from_secs(60)) {
        Ok(out) => out.expect("the smoke binary's output"),
        Err(_) => {
            Command::new("kill").arg(&pid).status().ok();
            panic!("the smoke window did not close itself within 60s");
        }
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "exit {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}", out.status);
    assert!(!stderr.contains("panicked"), "a panic:\n{stderr}");
    let sections = desktop_smoke::SECTIONS.len();
    assert!(
        stdout.contains(&format!("atelier-smoke: ok sections={sections}/{sections} styled=true")),
        "the webview report is wrong:\n{stdout}\nstderr:\n{stderr}"
    );
}
