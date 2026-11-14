//! A failed call's stack trace, with the reader's own frames shown and library frames folded away.

use std::collections::HashSet;
use std::ops::Range;

use dioxus::prelude::*;

use super::clipboard::{copy_texts, use_copy};

/// One frame of a stack trace: the function and, when known, where it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StackFrame {
    /// The function (`my_app::parse::read_row`, `renderRow`, `<anonymous>`).
    pub function: String,
    /// The file or URL, if the trace gave one.
    pub file: Option<String>,
    /// The line in it.
    pub line: Option<u32>,
    /// The column on that line.
    pub column: Option<u32>,
}

impl StackFrame {
    /// A frame for `function` with no location.
    pub fn new(function: impl Into<String>) -> Self {
        Self { function: function.into(), ..Self::default() }
    }

    /// Adds where the frame is.
    pub fn at(mut self, file: impl Into<String>, line: u32, column: u32) -> Self {
        (self.file, self.line, self.column) = (Some(file.into()), Some(line), Some(column));
        self
    }
}

/// Splits `file:line:col` (or `file:line`, or a bare file) from the right, so a `C:\` drive or a URL's `https:` stays
/// in the file. A part that is not a number stays in the file.
fn split_location(loc: &str) -> (Option<String>, Option<u32>, Option<u32>) {
    let loc = loc.trim();
    if loc.is_empty() {
        return (None, None, None);
    }
    let number = |s: &str| s.parse::<u32>().ok();
    // A file that is a bare origin (`http://localhost`) leaves its port as part of it, not a line.
    let real_file = |f: &str| !f.is_empty() && !is_bare_origin(f);
    let parts: Vec<&str> = loc.rsplitn(3, ':').collect();
    if let [col, line, file] = parts[..] {
        if let (Some(l), Some(c), true) = (number(line), number(col), real_file(file)) {
            return (Some(file.to_string()), Some(l), Some(c));
        }
    }
    if let Some((file, line)) = loc.rsplit_once(':') {
        if let (Some(l), true) = (number(line), real_file(file)) {
            return (Some(file.to_string()), Some(l), None);
        }
    }
    (Some(loc.to_string()), None, None)
}

/// Whether `file` is a URL's scheme and host with no path, such as `http://localhost`.
fn is_bare_origin(file: &str) -> bool {
    file.split_once("://").is_some_and(|(scheme, rest)| !scheme.is_empty() && !rest.contains('/'))
}

/// A Firefox frame, `function@file:line:col`: the function may be empty (anonymous) or carry an async cause before a
/// `*` (`async*load@…`, `promise callback*load@…`). The split is at the first `@` whose remainder is a location with
/// a line, so an `@` inside a URL stays in the file; a line with none is no frame.
fn firefox_frame(line: &str) -> Option<StackFrame> {
    line.match_indices('@').find_map(|(at, _)| {
        let raw = &line[..at];
        let function = raw.rsplit_once('*').map_or(raw, |(_, f)| f);
        if function.contains(char::is_whitespace) || raw.starts_with(char::is_whitespace) {
            return None;
        }
        match split_location(&line[at + 1..]) {
            (file @ Some(_), line @ Some(_), column) => {
                let function = if function.is_empty() { "<anonymous>".to_string() } else { function.to_string() };
                Some(StackFrame { function, file, line, column })
            }
            _ => None,
        }
    })
}

/// A Rust backtrace frame line, `5: crate::module::function` (with or without `0x55d4… - ` before the name): its
/// function, or `None` for any other line.
fn rust_frame(line: &str) -> Option<&str> {
    let (number, rest) = line.split_once(':')?;
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let rest = rest.trim();
    let rest = match rest.split_once(" - ") {
        Some((address, name)) if address.starts_with("0x") => name.trim(),
        _ => rest,
    };
    (!rest.is_empty()).then_some(rest)
}

/// A JavaScript frame from the text after `at `: `fn (file:line:col)` (the `)` may be missing) or a bare location,
/// which is an anonymous function.
fn js_frame(body: &str) -> StackFrame {
    let (function, loc) = match body.split_once(" (") {
        Some((function, loc)) => (function.trim(), loc.trim_end_matches(')')),
        None => ("<anonymous>", body),
    };
    let (file, line, column) = split_location(loc);
    StackFrame { function: function.to_string(), file, line, column }
}

/// The frames of a stack trace in the common text forms, top first. It reads Rust backtraces (`  5: crate::func`,
/// then `at path:line:col` on the next line), V8 (`at fn (file:line:col)`, `at file:line:col`) and Firefox
/// (`fn@file:line:col`, `@file:line:col` for an anonymous function, `async*fn@…`). Every other line (the message, `stack backtrace:`, notes) is skipped, as are malformed
/// frames; an `at` line that follows no Rust frame is read as a JavaScript one.
pub fn parse_stack_trace(text: &str) -> Vec<StackFrame> {
    let mut frames: Vec<StackFrame> = Vec::new();
    // Whether the last line was a Rust frame still waiting for its `at` line.
    let mut rust_waiting = false;
    for line in text.lines().map(str::trim) {
        if let Some(function) = rust_frame(line) {
            frames.push(StackFrame::new(function));
            rust_waiting = true;
            continue;
        }
        if let Some(body) = line.strip_prefix("at ").map(str::trim).filter(|b| !b.is_empty()) {
            match frames.last_mut() {
                Some(last) if rust_waiting => (last.file, last.line, last.column) = split_location(body),
                _ => frames.push(js_frame(body)),
            }
        } else if let Some(frame) = firefox_frame(line) {
            frames.push(frame);
        }
        rust_waiting = false;
    }
    frames
}

/// Whether `frame` is the reader's own code, by one of the `prefixes`:
/// - a pattern that starts with `/` (such as `/src/` or `/my-app/`) matches anywhere in the file's path, as whole path
///   segments when it also ends with `/`;
/// - any other pattern (`src/`, `my_app::`) matches the start of the file (a leading `./` aside) or of the function;
///   a trait-impl frame's leading `<` (`<my_app::Row as Display>::fmt`) is skipped.
///
/// Backslashes count as `/`, so Windows paths match too. Limits: it is plain text matching, so `/src/` also matches a
/// dependency's own `src` folder (vendored code, `~/.cargo/registry/…/src/`): use a pattern only your paths have,
/// such as the project folder's name. An empty pattern matches nothing.
pub fn is_own(frame: &StackFrame, prefixes: &[String]) -> bool {
    let file = frame.file.as_deref().unwrap_or_default().replace('\\', "/");
    let start = file.trim_start_matches("./");
    let function = frame.function.trim_start_matches('<');
    prefixes.iter().map(|p| p.replace('\\', "/")).filter(|p| !p.is_empty()).any(|p| {
        if p.starts_with('/') {
            file.contains(&p)
        } else {
            let p = p.trim_start_matches("./");
            start.starts_with(p) || function.starts_with(p)
        }
    })
}

/// A frame shown as it is, or a run of library frames folded behind one button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FrameGroup {
    Own(usize),
    Library(Range<usize>),
}

/// How the frames are shown, given which are the reader's own: each own frame alone, each run of other frames
/// folded. With none of the reader's own, nothing folds (there would be nothing left to see).
pub(crate) fn frame_groups(own: &[bool]) -> Vec<FrameGroup> {
    if !own.contains(&true) {
        return (0..own.len()).map(FrameGroup::Own).collect();
    }
    let mut groups = Vec::new();
    let mut i = 0;
    while i < own.len() {
        if own[i] {
            groups.push(FrameGroup::Own(i));
            i += 1;
        } else {
            let end = own[i..].iter().position(|o| *o).map_or(own.len(), |n| i + n);
            groups.push(FrameGroup::Library(i..end));
            i = end;
        }
    }
    groups
}

/// The fold button's text: "+3 more frames" while folded, "Hide 3 frames" while open.
pub(crate) fn more_label(count: usize, open: bool) -> String {
    let frames = if count == 1 { "frame" } else { "frames" };
    if open { format!("Hide {count} {frames}") } else { format!("+{count} more {frames}") }
}

/// Where a frame is, `file:line:col` as far as it is known.
pub(crate) fn location(frame: &StackFrame) -> Option<String> {
    let file = frame.file.as_deref()?;
    Some(match (frame.line, frame.column) {
        (Some(l), Some(c)) => format!("{file}:{l}:{c}"),
        (Some(l), None) => format!("{file}:{l}"),
        _ => file.to_string(),
    })
}

/// The trace as the copy button copies it: `name: message`, then `    at function (file:line:col)` a frame.
pub fn stack_trace_text(name: &str, message: &str, frames: &[StackFrame]) -> String {
    let mut lines = vec![if message.is_empty() { name.to_string() } else { format!("{name}: {message}") }];
    lines.extend(frames.iter().map(|f| match location(f) {
        Some(loc) => format!("    at {} ({loc})", f.function),
        None => format!("    at {}", f.function),
    }));
    lines.join("\n")
}

/// The title at `level` (clamped to 2..=6), or a paragraph without one.
fn title(level: Option<u8>, id: String, children: Element) -> Element {
    let class = "stack-trace-title";
    match level.map(|l| l.clamp(2, 6)) {
        None => rsx! { p { id, class, {children} } },
        Some(2) => rsx! { h2 { id, class, {children} } },
        Some(3) => rsx! { h3 { id, class, {children} } },
        Some(4) => rsx! { h4 { id, class, {children} } },
        Some(5) => rsx! { h5 { id, class, {children} } },
        Some(_) => rsx! { h6 { id, class, {children} } },
    }
}

/// One frame's row.
fn frame_row(frame: &StackFrame, own: bool) -> Element {
    let class = if own { "stack-trace-frame stack-trace-frame--own" } else { "stack-trace-frame" };
    rsx! {
        li { class,
            code { class: "stack-trace-fn", "{frame.function}" }
            if let Some(loc) = location(frame) {
                span { class: "stack-trace-loc", "{loc}" }
            }
            if own {
                span { class: "stack-trace-tag", "Your code" }
            }
        }
    }
}

/// A failed call with its stack, such as `StackTrace { name: "TypeError", message: "x is undefined", own:
/// vec!["src/".into()], frames: parse_stack_trace(&trace) }`.
///
/// A group named by its title, the error's `name` and `message` (a heading with `heading_level: Some(2..=6)`, else a
/// paragraph), with a 44px copy button that copies the trace as text ([`stack_trace_text`]) and confirms it as
/// [`CodeBlock`](super::CodeBlock) does: "Copied" for two seconds and a polite live region. Then the frames, top
/// first, each its function and `file:line:col`. Frames of the reader's own code (see [`is_own`]: a file or function
/// starting with one of the `own` prefixes) are shown and marked with an accent edge and the words "Your code"; each
/// run of other (library) frames between them is folded behind a 44px "+N more frames" disclosure button
/// (`aria-expanded`, `aria-controls`; Enter and Space), which reads "Hide N frames" while open. With no own frames
/// nothing folds. Long names and paths wrap. Colours come from tokens.
#[component]
pub fn StackTrace(
    frames: Vec<StackFrame>,
    #[props(into, default = "Error".to_string())] name: String,
    #[props(into, default)] message: String,
    #[props(default)] own: Vec<String>,
    #[props(default)] heading_level: Option<u8>,
    #[props(default)] id: String,
) -> Element {
    let base = if id.is_empty() { format!("stack-trace-{}", dioxus::core::current_scope_id().0) } else { id };
    let (result, copy_text) = use_copy();
    let mut open = use_signal(HashSet::<usize>::new);
    let (button_text, announcement, state) = copy_texts(result());
    let text = stack_trace_text(&name, &message, &frames);
    let owned: Vec<bool> = frames.iter().map(|f| is_own(f, &own)).collect();
    let groups = frame_groups(&owned);
    let heading = rsx! {
        span { class: "stack-trace-name", "{name}" }
        if !message.is_empty() {
            ": {message}"
        }
    };
    rsx! {
        div { class: "stack-trace", id: "{base}", role: "group", aria_labelledby: "{base}-title",
            div { class: "stack-trace-head",
                {title(heading_level, format!("{base}-title"), heading)}
                button {
                    class: "stack-trace-copy",
                    r#type: "button",
                    aria_label: "{button_text} stack trace",
                    "data-state": state,
                    onclick: move |_| copy_text.call(text.clone()),
                    "{button_text}"
                }
            }
            if !frames.is_empty() {
                ol { class: "stack-trace-frames",
                    for (k, group) in groups.into_iter().enumerate() {
                        match group {
                            FrameGroup::Own(i) => frame_row(&frames[i], owned[i]),
                            FrameGroup::Library(range) => {
                                let shown = open.read().contains(&k);
                                let count = range.len();
                                rsx! {
                                    li { class: "stack-trace-group",
                                        button {
                                            class: "stack-trace-more",
                                            r#type: "button",
                                            aria_expanded: "{shown}",
                                            aria_controls: "{base}-more-{k}",
                                            onclick: move |_| {
                                                let mut set = open.write();
                                                if !set.remove(&k) {
                                                    set.insert(k);
                                                }
                                            },
                                            "{more_label(count, shown)}"
                                        }
                                        ol { class: "stack-trace-folded", id: "{base}-more-{k}", hidden: !shown,
                                            for i in range {
                                                {frame_row(&frames[i], false)}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p { class: "sr-only", aria_live: "polite", "{announcement}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    fn frame(function: &str, file: &str, line: Option<u32>, column: Option<u32>) -> StackFrame {
        StackFrame { function: function.into(), file: (!file.is_empty()).then(|| file.into()), line, column }
    }

    const RUST: &str = "thread 'main' panicked at src/main.rs:12:5:
index out of bounds: the len is 3 but the index is 7
stack backtrace:
   0: rust_begin_unwind
             at /rustc/90b35a6/library/std/src/panicking.rs:665:5
   1: core::panicking::panic_bounds_check
             at /rustc/90b35a6/library/core/src/panicking.rs:280:5
   2: my_app::parse::read_row
             at ./src/parse.rs:41:17
   3: 0x55d4c1e2a3b0 - my_app::main
             at ./src/main.rs:12:5
   4: std::rt::lang_start
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.";

    const JS: &str = "TypeError: Cannot read properties of undefined (reading 'id')
    at renderRow (http://localhost:8080/src/table.js:42:17)
    at Array.map (<anonymous>)
    at async loadPage (/app/src/page.ts:9:3)
    at new Widget (node_modules/lib/widget.js:3:9)
    at node_modules/lib/index.js:120:5
    at Object.<anonymous> (C:\\app\\main.js:1:1)";

    #[test]
    fn rust_backtrace_frames_take_their_at_line() {
        assert_eq!(
            parse_stack_trace(RUST),
            [
                frame("rust_begin_unwind", "/rustc/90b35a6/library/std/src/panicking.rs", Some(665), Some(5)),
                frame("core::panicking::panic_bounds_check", "/rustc/90b35a6/library/core/src/panicking.rs", Some(280), Some(5)),
                frame("my_app::parse::read_row", "./src/parse.rs", Some(41), Some(17)),
                frame("my_app::main", "./src/main.rs", Some(12), Some(5)),
                frame("std::rt::lang_start", "", None, None),
            ]
        );
    }

    #[test]
    fn js_frames_with_and_without_a_function() {
        assert_eq!(
            parse_stack_trace(JS),
            [
                frame("renderRow", "http://localhost:8080/src/table.js", Some(42), Some(17)),
                frame("Array.map", "<anonymous>", None, None),
                frame("async loadPage", "/app/src/page.ts", Some(9), Some(3)),
                frame("new Widget", "node_modules/lib/widget.js", Some(3), Some(9)),
                frame("<anonymous>", "node_modules/lib/index.js", Some(120), Some(5)),
                frame("Object.<anonymous>", "C:\\app\\main.js", Some(1), Some(1)),
            ]
        );
        assert_eq!(parse_stack_trace("handler@https://a.io/app.js:10:4"), [frame("handler", "https://a.io/app.js", Some(10), Some(4))], "Firefox's form");
    }

    #[test]
    fn malformed_and_unrelated_lines_are_skipped() {
        assert_eq!(parse_stack_trace(""), []);
        assert_eq!(parse_stack_trace("Error: boom\nnot a frame\n   at\n  x: nope\n  12:\n  -3: neg"), []);
        assert_eq!(
            parse_stack_trace("  12:\n             at ./orphan.rs:1:1"),
            [frame("<anonymous>", "./orphan.rs", Some(1), Some(1))],
            "an at line with no Rust frame before it reads as a JS one"
        );
        assert_eq!(parse_stack_trace("    at fn (file.js:abc:2)"), [frame("fn", "file.js:abc", Some(2), None)], "a part that is no number stays in the file");
        assert_eq!(parse_stack_trace("    at fn (file.js)"), [frame("fn", "file.js", None, None)]);
        assert_eq!(parse_stack_trace("    at fn (file.js:99999999999:1)"), [frame("fn", "file.js:99999999999", Some(1), None)], "too big for a line");
        assert_eq!(parse_stack_trace("    at fn (file.js:7)"), [frame("fn", "file.js", Some(7), None)]);
        assert_eq!(parse_stack_trace("    at fn (unclosed.js:1:2"), [frame("fn", "unclosed.js", Some(1), Some(2))], "a missing ) is forgiven");
        assert_eq!(parse_stack_trace("  99999999999: huge::frame"), [frame("huge::frame", "", None, None)], "the frame number is only a marker");
        assert_eq!(parse_stack_trace("\r\n   0: a\r\n             at b.rs:1:2\r\n"), [frame("a", "b.rs", Some(1), Some(2))], "CRLF");
    }

    #[test]
    fn own_frames_match_a_file_or_function_prefix() {
        let own = vec!["src/".to_string(), "my_app::".to_string()];
        assert!(is_own(&frame("x", "./src/parse.rs", None, None), &own), "a leading ./ is ignored");
        assert!(is_own(&frame("my_app::main", "", None, None), &own));
        assert!(!is_own(&frame("std::rt::lang_start", "/rustc/library/std/src/rt.rs", None, None), &own), "src/ deeper in a path is not a prefix");
        assert!(!is_own(&frame("x", "./src/a.rs", None, None), &[]));
        assert!(!is_own(&frame("x", "", None, None), &["".to_string()]), "an empty prefix matches nothing");
    }

    #[test]
    fn own_frames_match_path_segments_windows_paths_and_trait_impls() {
        let segment = vec!["/my-app/".to_string()];
        assert!(is_own(&frame("f", "/home/me/my-app/src/a.rs", None, None), &segment));
        assert!(is_own(&frame("f", "C:\\work\\my-app\\src\\a.rs", None, None), &segment), "backslashes count as /");
        assert!(!is_own(&frame("f", "/home/me/my-app-old/a.rs", None, None), &segment), "a whole segment, not a part of one");
        assert!(is_own(&frame("f", "src\\parse.rs", None, None), &["src/".to_string()]));
        assert!(is_own(&frame("<my_app::Row as core::fmt::Display>::fmt", "", None, None), &["my_app::".to_string()]), "a trait impl");
        assert!(!is_own(&frame("<std::io::Error as Display>::fmt", "", None, None), &["my_app::".to_string()]));
    }

    #[test]
    fn firefox_frames_with_no_name_or_an_async_cause_and_urls_with_an_at() {
        assert_eq!(parse_stack_trace("@https://a.io/app.js:10:4"), [frame("<anonymous>", "https://a.io/app.js", Some(10), Some(4))]);
        assert_eq!(parse_stack_trace("async*load@https://a.io/app.js:3:1"), [frame("load", "https://a.io/app.js", Some(3), Some(1))]);
        assert_eq!(parse_stack_trace("promise callback*run@https://a.io/a.js:5:2"), [frame("run", "https://a.io/a.js", Some(5), Some(2))]);
        assert_eq!(
            parse_stack_trace("f@https://user@cdn.io/x.js:1:2"),
            [frame("f", "https://user@cdn.io/x.js", Some(1), Some(2))],
            "the first @ that leaves a location splits; the URL keeps its own @"
        );
        assert_eq!(parse_stack_trace("mail me@example.com\nme@example.com"), [], "no location with a line: no frame");
    }

    #[test]
    fn a_bare_origin_is_not_a_file_and_a_line_and_windows_paths_need_no_column() {
        assert_eq!(parse_stack_trace("    at http://localhost:8080"), [frame("<anonymous>", "http://localhost:8080", None, None)]);
        assert_eq!(parse_stack_trace("    at f (http://localhost:8080/app.js:7:3)"), [frame("f", "http://localhost:8080/app.js", Some(7), Some(3))]);
        assert_eq!(parse_stack_trace("    at f (C:\\app\\main.js:12)"), [frame("f", "C:\\app\\main.js", Some(12), None)]);
        assert_eq!(parse_stack_trace("    at C:\\app\\main.js:12:4"), [frame("<anonymous>", "C:\\app\\main.js", Some(12), Some(4))]);
    }

    #[test]
    fn library_runs_fold_and_own_frames_stay() {
        use FrameGroup::*;
        let own = [false, false, true, true, false];
        assert_eq!(frame_groups(&own), [Library(0..2), Own(2), Own(3), Library(4..5)]);
        assert_eq!(frame_groups(&[true]), [Own(0)]);
        assert_eq!(frame_groups(&[false, false]), [Own(0), Own(1)], "with none of the reader's own, nothing folds");
        assert_eq!(frame_groups(&[]), []);
        assert_eq!(more_label(1, false), "+1 more frame");
        assert_eq!(more_label(3, false), "+3 more frames");
        assert_eq!(more_label(3, true), "Hide 3 frames");
    }

    #[test]
    fn the_text_to_copy_is_the_error_then_one_frame_a_line() {
        let frames = parse_stack_trace(RUST);
        let text = stack_trace_text("panic", "index out of bounds", &frames[2..]);
        assert_eq!(text, "panic: index out of bounds\n    at my_app::parse::read_row (./src/parse.rs:41:17)\n    at my_app::main (./src/main.rs:12:5)\n    at std::rt::lang_start");
        assert_eq!(location(&frame("f", "a.js", Some(3), None)).as_deref(), Some("a.js:3"));
        assert_eq!(stack_trace_text("Error", "", &[]), "Error");
    }

    fn app() -> Element {
        rsx! {
            StackTrace { id: "s", name: "panic", message: "index out of bounds", heading_level: 3, own: vec!["src/".to_string()], frames: parse_stack_trace(RUST) }
        }
    }

    #[test]
    fn it_renders_the_error_own_frames_and_folded_library_frames() {
        let html = render(app);
        assert!(html.contains(r#"<div class="stack-trace" id="s" role="group" aria-labelledby="s-title">"#), "{html}");
        assert!(html.contains(r#"<h3 id="s-title" class="stack-trace-title"><span class="stack-trace-name">panic</span>: index out of bounds</h3>"#), "{html}");
        assert!(html.contains(r#"<button class="stack-trace-copy" type="button" aria-label="Copy stack trace" data-state="idle">Copy</button>"#), "{html}");
        assert_eq!(html.matches(r#"class="stack-trace-frame stack-trace-frame--own""#).count(), 2, "{html}");
        assert_eq!(html.matches(r#"<span class="stack-trace-tag">Your code</span>"#).count(), 2, "own frames are marked in words: {html}");
        assert!(html.contains(r#"<button class="stack-trace-more" type="button" aria-expanded="false" aria-controls="s-more-0">+2 more frames</button>"#), "{html}");
        assert!(html.contains(r#"<ol class="stack-trace-folded" id="s-more-0" hidden"#), "{html}");
        assert!(html.contains(">+1 more frame</button>"), "{html}");
        assert!(html.contains(r#"<code class="stack-trace-fn">my_app::parse::read_row</code>"#), "{html}");
        assert!(html.contains(r#"<span class="stack-trace-loc">./src/parse.rs:41:17</span>"#), "{html}");
        assert!(html.contains(r#"<p class="sr-only" aria-live="polite"></p>"#), "{html}");
    }

    /// The lengths the stack trace may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 3] = [
        "1px",  // the border and the rules between frames
        "2px",  // the focus ring, as wide as the page's own
        "44px", // the copy and fold buttons, touch targets
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_44px_buttons_and_own_frames_marked_beyond_colour() {
        let css = crate::styles::css_section("StackTrace");
        crate::styles::assert_tokens_only(css, &OWN_LENGTHS);
        assert!(css.contains("min-height: 44px") && css.contains(".stack-trace-folded[hidden] { display: none; }"), "{css}");
        assert!(css.contains(".stack-trace-frame--own {") && css.contains("border-inline-start"), "an edge as well as a colour: {css}");
        assert!(css.contains("overflow-wrap: anywhere"), "long names wrap: {css}");
        let reduced = css.split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion rule");
        assert!(reduced.contains("transition: none"), "{reduced}");
    }
}
