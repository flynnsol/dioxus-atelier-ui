//! Opens the real desktop window: the binary checks the page in the webview, prints a report and closes itself.
//!
//! Needs a reachable display (X11 or Wayland). Without one the test fails, unless `ATELIER_SMOKE_SKIP_LAUNCH=1`
//! is set: then it passes without launching and writes `desktop launch NOT verified` to the terminal (past the
//! test harness's capture, so a normal `cargo test` run shows it).
#![cfg(unix)]

use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const NEEDS_DISPLAY: &str =
    "the desktop launch test needs a reachable display (DISPLAY or WAYLAND_DISPLAY); on a headless machine set \
     ATELIER_SMOKE_SKIP_LAUNCH=1 or leave this crate out (cargo test -p atelier-ui -p gallery)";

/// How long the window may take to check itself and close before it is killed.
fn timeout() -> Duration {
    let secs = std::env::var("ATELIER_SMOKE_LAUNCH_TIMEOUT_SECS").ok().and_then(|v| v.parse().ok());
    Duration::from_secs(secs.unwrap_or(60))
}

/// Reads a pipe to its end on its own thread, so a chatty child never blocks on a full pipe.
fn drain(pipe: impl Read + Send + 'static) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut text = String::new();
        let mut pipe = pipe;
        pipe.read_to_string(&mut text).ok();
        text
    })
}

/// Kills the child's whole process group (the binary and the WebKit helpers it started).
fn kill_group(child: &mut Child) {
    Command::new("kill").args(["-KILL", "--", &format!("-{}", child.id())]).status().ok();
    child.kill().ok();
}

/// A time zone whose date differs from the UTC date at `minute` of the UTC day, so the `calendar-local-today` end
/// state tells the webview's local date from the native clock's UTC one. UTC+14 differs from 10:00 to 24:00 UTC and
/// UTC-12 from 00:00 to 12:00; each is picked at least an hour clear of its 10:00 or 12:00 flip. Near midnight UTC
/// the pick can still straddle the change, so the window reports `utc-differs` and the test relaunches once.
fn local_date_is_not_utc(minute: u64) -> &'static str {
    if minute >= 11 * 60 { "Etc/GMT-14" } else { "Etc/GMT+12" }
}

/// The minute of the UTC day now.
fn utc_minute() -> u64 {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    (secs % 86_400) / 60
}

#[test]
fn the_time_zone_always_has_another_date_than_utc() {
    for minute in 0..24 * 60 {
        let (tz, hour) = (local_date_is_not_utc(minute), minute / 60);
        let differs = if tz == "Etc/GMT-14" { hour >= 10 } else { hour < 12 };
        assert!(differs, "{tz} at {hour}h");
    }
}

#[test]
fn the_desktop_window_opens_renders_and_closes() {
    if std::env::var("ATELIER_SMOKE_SKIP_LAUNCH").is_ok_and(|v| v == "1") {
        // Written straight to stderr, not with eprintln!, which the harness captures for a passing test.
        writeln!(std::io::stderr(), "\nwarning: desktop launch NOT verified (ATELIER_SMOKE_SKIP_LAUNCH=1)").ok();
        return;
    }
    let has_display = ["DISPLAY", "WAYLAND_DISPLAY"].iter().any(|v| std::env::var_os(v).is_some_and(|s| !s.is_empty()));
    assert!(has_display, "no DISPLAY or WAYLAND_DISPLAY: {NEEDS_DISPLAY}");
    let first = launch();
    // A run that straddled midnight UTC saw the same date in both clocks; the next pick is hours clear of it.
    let stdout = if first.contains(" utc-differs=false") { launch() } else { first };
    assert!(stdout.contains(" utc-differs=true"), "the local date was the UTC date, so the calendar check proved nothing:\n{stdout}");
}

/// A `$BROWSER` that only writes down what it is asked to open, so nothing handed to the system opener opens a
/// browser. Its directory goes when this is dropped, a failed assertion included.
struct FakeBrowser {
    dir: std::path::PathBuf,
}

impl FakeBrowser {
    fn new() -> Self {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("desktop-smoke-browser-{}", std::process::id()));
        let fake = Self { dir };
        std::fs::create_dir_all(&fake.dir).and_then(|_| std::fs::write(fake.record(), "")).expect("an empty record");
        std::fs::write(fake.script(), format!("#!/bin/sh\necho \"$@\" >> '{}'\n", fake.record().display())).expect("the script");
        std::fs::set_permissions(fake.script(), std::fs::Permissions::from_mode(0o755)).expect("an executable script");
        fake
    }
    fn script(&self) -> std::path::PathBuf {
        self.dir.join("browser.sh")
    }
    fn record(&self) -> std::path::PathBuf {
        self.dir.join("opened.txt")
    }
}

impl Drop for FakeBrowser {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.dir).ok();
    }
}

/// Opens the window in a time zone picked now, checks it closed itself cleanly with a complete report, and returns
/// its stdout.
fn launch() -> String {
    let browser = FakeBrowser::new();
    let mut child = Command::new(env!("CARGO_BIN_EXE_desktop-smoke"))
        .env("ATELIER_SMOKE_EXIT_AFTER_MS", "20000")
        .env("BROWSER", browser.script())
        .env("TZ", local_date_is_not_utc(utc_minute()))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .expect("the smoke binary starts");
    let stdout = drain(child.stdout.take().expect("stdout is piped"));
    let stderr = drain(child.stderr.take().expect("stderr is piped"));
    let deadline = Instant::now() + timeout();
    let status = loop {
        if let Some(status) = child.try_wait().expect("the smoke binary can be waited on") {
            break Some(status);
        }
        if Instant::now() > deadline {
            break None;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    // Also on success: no WebKit helper outlives the run.
    kill_group(&mut child);
    let (stdout, stderr) = (stdout.join().unwrap_or_default(), stderr.join().unwrap_or_default());
    let Some(status) = status else {
        panic!("the smoke window did not close itself within {:?} and was killed\nstdout:\n{stdout}\nstderr:\n{stderr}", timeout());
    };
    assert!(status.success(), "exit {status:?} ({NEEDS_DISPLAY})\nstdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(!stderr.contains("panicked"), "a panic:\n{stderr}");
    let sections = desktop_smoke::SECTIONS.len();
    assert!(
        stdout.contains(&format!("atelier-smoke: ok sections={sections}/{sections} styled=true")),
        "the webview report is wrong:\n{stdout}\nstderr:\n{stderr}"
    );
    // The desktop fallbacks reached their end states in the real window (docs/desktop-fallbacks.md).
    let ends = desktop_smoke::END_STATES.len();
    assert!(stdout.contains(&format!(" ends={ends}/{ends} missing=-")), "an end state does not hold:\n{stdout}\nstderr:\n{stderr}");
    // Asked to shrink below its minimum, the window kept it. A window manager that ignored the request proves
    // nothing either way: that is reported past the harness's capture, as the skipped launch is, not failed.
    if stdout.contains("atelier-smoke: min-size=unverified ") {
        writeln!(std::io::stderr(), "\nwarning: minimum window size NOT verified (the window manager kept the size)").ok();
    } else {
        assert!(stdout.contains("atelier-smoke: min-size=ok "), "the window went below its minimum size:\n{stdout}\nstderr:\n{stderr}");
    }
    // In smoke mode links are only recorded in the page.
    let handed = std::fs::read_to_string(browser.record()).unwrap_or_default();
    assert!(handed.is_empty(), "the window handed links to the system opener:\n{handed}");
    stdout
}
