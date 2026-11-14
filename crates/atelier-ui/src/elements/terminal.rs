//! A terminal: a command and its streaming output, with ANSI colours mapped to the tokens.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use super::clipboard::{copy_texts, use_copy};
use super::message_scroller::{follow_script, scroller_pinned};

/// One of the eight ANSI foreground colours or its bright twin (SGR 30-37 and 90-97). Each is drawn from a
/// `--color-*` token, never a fixed colour: see [`AnsiColor::class`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnsiColor {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
}

impl AnsiColor {
    const ALL: [AnsiColor; 16] = [
        Self::Black,
        Self::Red,
        Self::Green,
        Self::Yellow,
        Self::Blue,
        Self::Magenta,
        Self::Cyan,
        Self::White,
        Self::BrightBlack,
        Self::BrightRed,
        Self::BrightGreen,
        Self::BrightYellow,
        Self::BrightBlue,
        Self::BrightMagenta,
        Self::BrightCyan,
        Self::BrightWhite,
    ];

    /// The class that colours a span: `ansi-red`, `ansi-bright-red` and so on. In the stylesheet black is the muted
    /// text, red, green, yellow and blue the danger, success, warning and info tokens, magenta and cyan mixes of two
    /// of those, white the text; each bright colour is its colour mixed toward the text, so it never has less
    /// contrast. Every one keeps 4.5:1 on the terminal in every palette, light and dark.
    pub fn class(self) -> &'static str {
        [
            "ansi-black", "ansi-red", "ansi-green", "ansi-yellow", "ansi-blue", "ansi-magenta", "ansi-cyan", "ansi-white",
            "ansi-bright-black", "ansi-bright-red", "ansi-bright-green", "ansi-bright-yellow", "ansi-bright-blue",
            "ansi-bright-magenta", "ansi-bright-cyan", "ansi-bright-white",
        ][self as usize]
    }
}

/// The SGR state a span is drawn in: a foreground colour, bold and dim. Underline, italics and backgrounds are not
/// drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnsiStyle {
    /// The foreground colour, or `None` for the terminal's text colour.
    pub fg: Option<AnsiColor>,
    /// SGR 1.
    pub bold: bool,
    /// SGR 2: drawn in the muted text colour when there is no colour, so it never drops below 4.5:1.
    pub dim: bool,
}

/// A run of text in one [`AnsiStyle`], from [`parse_ansi`] or [`AnsiParser::feed`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnsiSpan {
    /// The text, with every escape sequence and control character but newline and tab removed.
    pub text: String,
    /// How it is drawn.
    pub style: AnsiStyle,
}

/// The longest unfinished escape sequence held back for the next chunk; one longer is dropped as garbage.
const MAX_PENDING: usize = 512;

const ESC: char = '\u{1b}';

/// How far an escape sequence at the start of `s` (which starts with ESC) goes.
enum Escape {
    /// A whole sequence of this many bytes; `Some(params)` for SGR (`ESC [ params m`).
    Whole(usize, Option<String>),
    /// A CSI cut short by a byte that cannot be in one: drop this many bytes and read on from there.
    Broken(usize),
    /// It may go on in the next chunk.
    Unfinished,
}

fn escape_at(s: &str) -> Escape {
    let bytes = s.as_bytes();
    match bytes.get(1) {
        None => Escape::Unfinished,
        Some(b'[') => {
            for (i, &b) in bytes.iter().enumerate().skip(2) {
                match b {
                    0x20..=0x3f => {}
                    0x40..=0x7e => return Escape::Whole(i + 1, (b == b'm').then(|| s[2..i].to_string())),
                    _ => return Escape::Broken(i),
                }
            }
            Escape::Unfinished
        }
        Some(b']') => {
            // An operating system command, ended by BEL or ST (ESC \).
            for (i, &b) in bytes.iter().enumerate().skip(2) {
                if b == 0x07 {
                    return Escape::Whole(i + 1, None);
                }
                if b == 0x1b && bytes.get(i + 1) == Some(&b'\\') {
                    return Escape::Whole(i + 2, None);
                }
            }
            Escape::Unfinished
        }
        // A lone ESC before another escape, a line break or any control: drop the ESC alone and read on from there.
        Some(&b) if b.is_ascii_control() => Escape::Whole(1, None),
        // A character set choice takes one more byte (unless that is a control, which is read on its own).
        Some(b'(' | b')' | b'*' | b'+') => match bytes.get(2) {
            None => Escape::Unfinished,
            Some(b) if b.is_ascii_control() => Escape::Whole(2, None),
            Some(_) => Escape::Whole(2 + s[2..].chars().next().map_or(1, char::len_utf8), None),
        },
        Some(_) => Escape::Whole(1 + s[1..].chars().next().map_or(1, char::len_utf8), None),
    }
}

/// Applies an SGR parameter list (such as `1;31`) to `style`. An empty list or parameter is 0 (reset). 38 and 48
/// (extended colours) skip their arguments; a parameter with a colon or out of range is ignored.
fn apply_sgr(style: &mut AnsiStyle, params: &str) {
    let codes: Vec<Option<u32>> = params.split(';').map(|p| if p.is_empty() { Some(0) } else { p.parse().ok() }).collect();
    let mut i = 0;
    while i < codes.len() {
        match codes[i] {
            Some(0) => *style = AnsiStyle::default(),
            Some(1) => style.bold = true,
            Some(2) => style.dim = true,
            Some(22) => (style.bold, style.dim) = (false, false),
            Some(n @ 30..=37) => style.fg = Some(AnsiColor::ALL[(n - 30) as usize]),
            Some(n @ 90..=97) => style.fg = Some(AnsiColor::ALL[(n - 90 + 8) as usize]),
            Some(39) => style.fg = None,
            Some(38 | 48) => {
                i += match codes.get(i + 1) {
                    Some(Some(5)) => 2,
                    Some(Some(2)) => 4,
                    _ => 0,
                };
            }
            _ => {}
        }
        i += 1;
    }
}

/// A streaming ANSI parser: feed it chunks as they arrive and it returns the styled text so far. The style carries
/// from chunk to chunk, and an escape sequence cut off at the end of a chunk is held until the next one completes
/// it (or dropped once it passes 512 bytes). Only SGR (colours, bold, dim, reset) is drawn; every other escape
/// sequence is removed, as are control characters other than newline and tab.
///
/// A carriage return followed by a newline is a newline. A lone carriage return goes back to the start of the line,
/// as a progress bar uses it: the text of that line before it is dropped and the text after it kept. That reaches
/// back only within one call to `feed` (what an earlier call returned is not taken back); a carriage return at the
/// very end of a chunk waits for the next one, to see whether a newline follows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnsiParser {
    style: AnsiStyle,
    pending: String,
}

/// A lone carriage return: drops the text of the current line so far, in `text` and back through `out`.
fn carriage_return(out: &mut Vec<AnsiSpan>, text: &mut String) {
    if let Some(at) = text.rfind('\n') {
        text.truncate(at + 1);
        return;
    }
    text.clear();
    while let Some(last) = out.last_mut() {
        match last.text.rfind('\n') {
            Some(at) => {
                last.text.truncate(at + 1);
                return;
            }
            None => {
                out.pop();
            }
        }
    }
}

impl AnsiParser {
    /// A parser in the default style.
    pub fn new() -> Self {
        Self::default()
    }

    /// Ends a line: an escape or carriage return left unfinished at its end is dropped, so it cannot run on into the
    /// next line. The style carries on.
    pub fn end_line(&mut self) {
        self.pending.clear();
    }

    /// Parses the next chunk, returning its text in styled runs (adjacent runs of one style joined, none empty).
    pub fn feed(&mut self, chunk: &str) -> Vec<AnsiSpan> {
        let input = std::mem::take(&mut self.pending) + chunk;
        let mut out: Vec<AnsiSpan> = Vec::new();
        let mut text = String::new();
        let mut rest = input.as_str();
        while let Some(c) = rest.chars().next() {
            if c == '\r' {
                match rest.as_bytes().get(1) {
                    None => {
                        self.pending = "\r".to_string();
                        break;
                    }
                    Some(b'\n') => {}
                    Some(_) => {
                        push_span(&mut out, std::mem::take(&mut text), self.style);
                        carriage_return(&mut out, &mut text);
                    }
                }
                rest = &rest[1..];
                continue;
            }
            if c == ESC {
                match escape_at(rest) {
                    Escape::Whole(len, sgr) => {
                        if let Some(params) = sgr {
                            push_span(&mut out, std::mem::take(&mut text), self.style);
                            apply_sgr(&mut self.style, &params);
                        }
                        rest = &rest[len..];
                    }
                    Escape::Broken(len) => rest = &rest[len..],
                    Escape::Unfinished => {
                        if rest.len() <= MAX_PENDING {
                            self.pending = rest.to_string();
                        }
                        break;
                    }
                }
                continue;
            }
            if c == '\n' || c == '\t' || !c.is_control() {
                text.push(c);
            }
            rest = &rest[c.len_utf8()..];
        }
        push_span(&mut out, text, self.style);
        out
    }
}

/// Adds `text` in `style` to `out`, joining it to the last run when the style is the same.
fn push_span(out: &mut Vec<AnsiSpan>, text: String, style: AnsiStyle) {
    if text.is_empty() {
        return;
    }
    match out.last_mut() {
        Some(last) if last.style == style => last.text.push_str(&text),
        _ => out.push(AnsiSpan { text, style }),
    }
}

/// Parses a whole text with ANSI escapes into styled runs; an unfinished escape at the very end is dropped.
pub fn parse_ansi(text: &str) -> Vec<AnsiSpan> {
    AnsiParser::new().feed(text)
}

/// The text without its escape sequences and control characters (newline and tab stay), such as for copying.
pub fn strip_ansi(text: &str) -> String {
    parse_ansi(text).into_iter().map(|s| s.text).collect()
}

/// The classes of a span in `style`: its colour, then `ansi-bold` and `ansi-dim`; empty for the default style.
pub(crate) fn span_class(style: &AnsiStyle) -> String {
    let mut classes: Vec<&str> = style.fg.map(AnsiColor::class).into_iter().collect();
    if style.bold {
        classes.push("ansi-bold");
    }
    if style.dim {
        classes.push("ansi-dim");
    }
    classes.join(" ")
}

/// What a [`TerminalLine`] is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TerminalLineKind {
    /// A command typed at the prompt.
    Command,
    /// Output, which may carry ANSI colours.
    #[default]
    Output,
    /// Error output (stderr), drawn in the danger colour unless it sets its own.
    Error,
}

/// One line of a [`Terminal`]: a command, or a line of output or error output (with ANSI escapes or without).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TerminalLine {
    /// What the line is.
    pub kind: TerminalLineKind,
    /// The text, without its newline.
    pub text: String,
}

impl TerminalLine {
    /// A command typed at the prompt.
    pub fn command(text: impl Into<String>) -> Self {
        Self { kind: TerminalLineKind::Command, text: text.into() }
    }

    /// A line of output.
    pub fn output(text: impl Into<String>) -> Self {
        Self { kind: TerminalLineKind::Output, text: text.into() }
    }

    /// A line of error output.
    pub fn error(text: impl Into<String>) -> Self {
        Self { kind: TerminalLineKind::Error, text: text.into() }
    }
}

/// Adds a chunk of streamed output to `lines`: the text up to the first newline joins the last line if that is an
/// output line still open, and each newline opens a new one (a `\r\n` closes a line like a `\n`). An escape cut off at
/// the end of a chunk is completed by the next, since a line is parsed whole when it is drawn. An open, empty last
/// line is not drawn.
pub fn terminal_push(lines: &mut Vec<TerminalLine>, chunk: &str) {
    let mut parts = chunk.split('\n');
    let first = parts.next().unwrap_or_default();
    match lines.last_mut() {
        Some(last) if last.kind == TerminalLineKind::Output => last.text.push_str(first),
        _ if chunk.is_empty() => {}
        _ => lines.push(TerminalLine::output(first)),
    }
    for part in parts {
        if let Some(last) = lines.last_mut().filter(|l| l.text.ends_with('\r')) {
            last.text.pop();
        }
        lines.push(TerminalLine::output(part));
    }
}

/// The lines to show with at most `max_lines` (at least one): how many of the oldest are dropped, and the rest.
pub(crate) fn kept_lines(lines: &[TerminalLine], max_lines: usize) -> (usize, &[TerminalLine]) {
    let dropped = lines.len().saturating_sub(max_lines.max(1));
    (dropped, &lines[dropped..])
}

/// The marker shown in place of the dropped lines: "… 3 earlier lines trimmed".
pub(crate) fn trimmed_marker(dropped: usize) -> String {
    format!("\u{2026} {dropped} earlier {} trimmed", if dropped == 1 { "line" } else { "lines" })
}

/// `spans` cut to at most `max_chars` characters, with "…" after them when anything was cut.
pub(crate) fn cap_spans(mut spans: Vec<AnsiSpan>, max_chars: usize) -> Vec<AnsiSpan> {
    let mut left = max_chars;
    for (i, span) in spans.iter_mut().enumerate() {
        let n = span.text.chars().count();
        if n > left {
            let end = span.text.char_indices().nth(left).map_or(span.text.len(), |(at, _)| at);
            span.text.truncate(end);
            span.text.push('\u{2026}');
            spans.truncate(i + 1);
            return spans;
        }
        left -= n;
    }
    spans
}

/// The lines as plain text, as the copy button copies them: commands after `prompt` and a space, escapes removed, a
/// line longer than `max_chars` cut with "…".
pub fn terminal_text(lines: &[TerminalLine], prompt: &str, max_chars: usize) -> String {
    let mut text: Vec<String> = lines
        .iter()
        .map(|l| {
            let plain = match l.kind {
                TerminalLineKind::Command => format!("{prompt} {}", l.text),
                _ => strip_ansi(&l.text),
            };
            cap_spans(vec![AnsiSpan { text: plain, style: AnsiStyle::default() }], max_chars).remove(0).text
        })
        .collect();
    if text.last().is_some_and(String::is_empty) {
        text.pop();
    }
    text.join("\n")
}

/// The lines parsed so far and the parser after each (a line ended), so a render parses only the lines that changed:
/// the new ones, and the open last one that grew.
#[derive(Default)]
pub(crate) struct LineCache {
    lines: Vec<TerminalLine>,
    parsed: Vec<(Vec<AnsiSpan>, AnsiParser)>,
}

/// The styled runs of every line, with one parser running through the output and reset at each command, so a colour
/// left on at the end of a line carries on into the next, as in a real terminal; an unfinished escape does not. Lines
/// the cache already holds, unchanged, are not parsed again. An open, empty last output line is left out.
pub(crate) fn styled_lines(cache: &mut LineCache, lines: &[TerminalLine]) -> Vec<(TerminalLineKind, Vec<AnsiSpan>)> {
    let same = cache.lines.iter().zip(lines).take_while(|(a, b)| a == b).count();
    cache.lines.truncate(same);
    cache.parsed.truncate(same);
    let mut parser = cache.parsed.last().map(|(_, p)| p.clone()).unwrap_or_default();
    for line in &lines[same..] {
        let spans = if line.kind == TerminalLineKind::Command {
            parser = AnsiParser::new();
            vec![AnsiSpan { text: line.text.clone(), style: AnsiStyle::default() }]
        } else {
            let spans = parser.feed(&line.text);
            parser.end_line();
            spans
        };
        cache.lines.push(line.clone());
        cache.parsed.push((spans, parser.clone()));
    }
    let mut out: Vec<_> = lines.iter().zip(&cache.parsed).map(|(l, (spans, _))| (l.kind, spans.clone())).collect();
    if out.last().is_some_and(|(kind, spans)| *kind != TerminalLineKind::Command && spans.is_empty()) {
        out.pop();
    }
    out
}

/// `value` when it is safe to write into a style attribute as a length (`14rem`, `calc(50vh - 2rem)`): only
/// lowercase letters, digits, `.`, `%`, `(`, `)`, `+`, `-` and spaces, so nothing can end the declaration.
pub(crate) fn safe_css_length(value: &str) -> Option<&str> {
    let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || ".%()+- ".contains(c);
    (!value.trim().is_empty() && value.chars().all(ok)).then_some(value)
}

/// A command line and its streaming output with scrollback, such as `Terminal { running: true, lines: vec![
/// TerminalLine::command("cargo test"), TerminalLine::output("\x1b[32mok\x1b[0m")] }`.
///
/// A header with the `label` ("Terminal"), "Running" while `running`, and a 44px copy button; under it the output, a
/// monospace `role="log"` that is a tab stop named "{label} output", so the keyboard can scroll it. New lines are read
/// politely; set `announce: false` for a stream too busy to read (`aria-live="off"`). It grows to
/// `--terminal-max-height` (20rem by default; set `max_height`, a CSS length, or the variable) and then scrolls. Long
/// lines wrap, so a phone never scrolls sideways. Commands follow the `prompt` ("$"); output may carry ANSI SGR
/// colours, bold and dim, each drawn from a token (see [`AnsiColor::class`]); other escapes are removed, and a lone
/// carriage return rewrites its line, as a progress bar does. Error lines start with a visually hidden "error:".
/// While `running`, a caret (the [`Streaming`](super::Streaming) caret, still for reduced motion) follows the last
/// line.
///
/// The scrollback keeps the newest `max_lines` (5,000) and says how many earlier lines were trimmed; a line longer
/// than `max_line_chars` (10,000) is cut with "…". Lines are parsed once and kept, so a render parses only the lines
/// that changed. It sticks to the bottom: as lines arrive it stays scrolled to the newest, until the reader scrolls
/// up; scrolling back to the bottom sticks it again. The copy button copies the plain text of the kept lines (see
/// [`terminal_text`]), then reads "Copied" for two seconds and a polite live region says so, as
/// [`CodeBlock`](super::CodeBlock) does. Add streamed chunks with [`terminal_push`]. Colours come from tokens.
#[component]
pub fn Terminal(
    lines: Vec<TerminalLine>,
    #[props(into, default = "Terminal".to_string())] label: String,
    #[props(into, default = "$".to_string())] prompt: String,
    #[props(default)] running: bool,
    #[props(default = true)] announce: bool,
    #[props(default = 5_000)] max_lines: usize,
    #[props(default = 10_000)] max_line_chars: usize,
    #[props(default, into)] max_height: String,
    #[props(default)] id: String,
) -> Element {
    let base = if id.is_empty() { format!("terminal-{}", dioxus::core::current_scope_id().0) } else { id };
    let output_id = format!("{base}-output");
    let (result, copy_text) = use_copy();
    let mut pinned = use_signal(|| true);
    let mut last_top = use_signal(|| 0.0_f64);
    let cache = use_hook(|| Rc::new(RefCell::new(LineCache::default())));
    let (button_text, announcement, state) = copy_texts(result());
    let (dropped, kept) = kept_lines(&lines, max_lines);
    let styled = styled_lines(&mut cache.borrow_mut(), kept);
    let count = styled.len();
    let kept: Rc<Vec<TerminalLine>> = Rc::new(kept.to_vec());
    let style = safe_css_length(&max_height).map(|h| format!("--terminal-max-height: {h};"));
    let follow = follow_script(&output_id);
    let copy = {
        let prompt = prompt.clone();
        move |_| {
            let mut text = terminal_text(&kept, &prompt, max_line_chars);
            if dropped > 0 {
                text = format!("{}\n{text}", trimmed_marker(dropped));
            }
            copy_text.call(text);
        }
    };
    rsx! {
        div { class: "terminal", id: "{base}",
            div { class: "terminal-header",
                span { class: "terminal-title", "{label}" }
                if running {
                    span { class: "terminal-status", "Running" }
                }
                button {
                    class: "terminal-copy",
                    r#type: "button",
                    aria_label: "{button_text} {label} output",
                    "data-state": state,
                    onclick: copy,
                    "{button_text}"
                }
            }
            div {
                class: "terminal-output",
                id: "{output_id}",
                role: "log",
                aria_live: if announce { None } else { Some("off") },
                aria_label: "{label} output",
                tabindex: "0",
                "data-pinned": "{pinned}",
                style,
                onmounted: move |_| {
                    document::eval(&follow);
                },
                onscroll: move |e: ScrollEvent| {
                    let top = e.scroll_top();
                    let was = *pinned.peek();
                    let next = scroller_pinned(was, *last_top.peek(), top, e.client_height() as f64, e.scroll_height() as f64, 24.0);
                    last_top.set(top);
                    if next != was {
                        pinned.set(next);
                    }
                },
                if dropped > 0 {
                    div { class: "terminal-line terminal-line--trimmed", "{trimmed_marker(dropped)}" }
                }
                for (i, (kind, spans)) in styled.into_iter().enumerate() {
                    div {
                        key: "{dropped + i}",
                        class: match kind {
                            TerminalLineKind::Command => "terminal-line terminal-line--command",
                            TerminalLineKind::Output => "terminal-line",
                            TerminalLineKind::Error => "terminal-line terminal-line--error",
                        },
                        if kind == TerminalLineKind::Command {
                            span { class: "terminal-prompt", "{prompt}" }
                            " "
                        }
                        if kind == TerminalLineKind::Error {
                            span { class: "sr-only", "error: " }
                        }
                        // Every run is a keyed span, plain text included: a list must not mix keyed and unkeyed nodes.
                        for (j, s) in cap_spans(spans, max_line_chars).into_iter().enumerate() {
                            span { key: "{j}", class: Some(span_class(&s.style)).filter(|c| !c.is_empty()), "{s.text}" }
                        }
                        if running && i + 1 == count {
                            span { class: "streaming-marker streaming-marker--caret", aria_hidden: "true" }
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
    use super::AnsiColor::*;
    use super::*;
    use crate::elements::render;

    fn span(text: &str, fg: Option<AnsiColor>, bold: bool, dim: bool) -> AnsiSpan {
        AnsiSpan { text: text.into(), style: AnsiStyle { fg, bold, dim } }
    }

    fn plain(text: &str) -> AnsiSpan {
        span(text, None, false, false)
    }

    #[test]
    fn plain_text_is_one_unstyled_span_and_empty_text_none() {
        assert_eq!(parse_ansi("hello world"), [plain("hello world")]);
        assert_eq!(parse_ansi(""), []);
        assert_eq!(parse_ansi("\x1b[31m\x1b[0m"), [], "styles with no text make no spans");
    }

    #[test]
    fn the_eight_and_the_eight_bright_colours_bold_dim_and_reset() {
        assert_eq!(parse_ansi("\x1b[31mred\x1b[0m plain"), [span("red", Some(Red), false, false), plain(" plain")]);
        let all: Vec<_> = (30..38).chain(90..98).map(|n| parse_ansi(&format!("\x1b[{n}mx"))[0].style.fg.unwrap()).collect();
        assert_eq!(all, [Black, Red, Green, Yellow, Blue, Magenta, Cyan, White, BrightBlack, BrightRed, BrightGreen, BrightYellow, BrightBlue, BrightMagenta, BrightCyan, BrightWhite]);
        assert_eq!(parse_ansi("\x1b[1;32mok\x1b[22m!"), [span("ok", Some(Green), true, false), span("!", Some(Green), false, false)]);
        assert_eq!(parse_ansi("\x1b[2mfaint\x1b[39m"), [span("faint", None, false, true)]);
        assert_eq!(parse_ansi("\x1b[1;31ma\x1b[mb"), [span("a", Some(Red), true, false), plain("b")], "ESC[m is a reset");
        assert_eq!(parse_ansi("\x1b[1;;31ma"), [span("a", Some(Red), false, false)], "an empty parameter is a 0");
        assert_eq!(parse_ansi("\x1b[33mwarn\x1b[39m done"), [span("warn", Some(Yellow), false, false), plain(" done")]);
    }

    #[test]
    fn unsupported_sgr_codes_and_extended_colours_are_skipped_whole() {
        assert_eq!(parse_ansi("\x1b[4;41mu"), [plain("u")], "underline and backgrounds are ignored");
        assert_eq!(parse_ansi("\x1b[38;5;196;1mx"), [span("x", None, true, false)], "a 256-colour code takes its argument");
        assert_eq!(parse_ansi("\x1b[38;2;255;0;0;32mx"), [span("x", Some(Green), false, false)], "a true colour takes three");
        assert_eq!(parse_ansi("\x1b[48;5;1mx"), [plain("x")]);
        assert_eq!(parse_ansi("\x1b[4:3;31mx"), [span("x", Some(Red), false, false)], "a colon sub-parameter is ignored");
        assert_eq!(parse_ansi("\x1b[999999999999999999999mx"), [plain("x")], "a number too big is ignored");
    }

    #[test]
    fn other_escape_sequences_and_control_characters_are_stripped() {
        assert_eq!(parse_ansi("a\x1b[2Kb\x1b[1Ac"), [plain("abc")], "cursor and erase sequences");
        assert_eq!(parse_ansi("\x1b]0;title\x07x\x1b]8;;http://a\x1b\\link"), [plain("xlink")], "OSC, ended by BEL or ST");
        assert_eq!(parse_ansi("\x1b(Bx\x1b=y"), [plain("xy")], "a charset choice and a two-byte escape");
        assert_eq!(parse_ansi("a\r\nb\x07\x08c\td"), [plain("a\nbc\td")], "CR, BEL and backspace go; newline and tab stay");
        assert_eq!(parse_ansi("\x1b[31\x01mx"), [plain("mx")], "a broken CSI is dropped up to the bad byte (a control, dropped too)");
        assert_eq!(parse_ansi("\x1b[31\u{e9}x"), [plain("\u{e9}x")], "and the text after it is kept");
    }

    #[test]
    fn an_escape_split_across_chunks_is_held_until_it_is_whole() {
        let mut p = AnsiParser::new();
        assert_eq!(p.feed("ok \x1b"), [plain("ok ")]);
        assert_eq!(p.feed("[3"), []);
        assert_eq!(p.feed("1mred"), [span("red", Some(Red), false, false)]);
        assert_eq!(p.feed(" still"), [span(" still", Some(Red), false, false)], "the style carries on to the next chunk");
        assert_eq!(p.feed("\x1b[0"), []);
        assert_eq!(p.feed("m\x1b]0;ti"), []);
        assert_eq!(p.feed("tle\x07end"), [plain("end")]);
    }

    /// Joins adjacent runs of one style, so two chunks' spans compare with one whole parse.
    fn joined(spans: Vec<AnsiSpan>) -> Vec<AnsiSpan> {
        let mut out = Vec::new();
        for s in spans {
            push_span(&mut out, s.text, s.style);
        }
        out
    }

    #[test]
    fn every_split_of_every_input_parses_as_the_whole() {
        let inputs = [
            "a\x1b[1;31mb\x1b]0;t\x07c\x1b[0md\x1b[2Ke",
            "x\x1b]8;;http://a\x1b\\link\x1b]8;;\x1b\\y",       // OSC ended by ST, which a split can cut between ESC and \
            "\x1b[38;5;196mred?\x1b[32mgreen",                  // a 256-colour code and its argument
            "\x1b[38;2;10;20;30;1mbold\x1b[0m",                 // a true colour and its three
            "\x1b(Bcharset\x1b)0x",                             // charset choices
            "caf\u{e9} \u{1f980} \x1b[35mna\u{ef}ve\x1b[0m \u{4e2d}", // non-ASCII, wide and four-byte characters
            "a\r\nb\r\n", // CR LF, which a split can cut in two (a lone CR only rewrites within one chunk: tested below)
            "\x1b\x1b[31mred\x1b\nnext",                        // a lone ESC before an escape and before a newline
        ];
        for whole in inputs {
            let expected = parse_ansi(whole);
            for (at, _) in whole.char_indices().chain([(whole.len(), ' ')]) {
                let mut p = AnsiParser::new();
                let mut got = p.feed(&whole[..at]);
                got.extend(p.feed(&whole[at..]));
                assert_eq!(joined(got), expected, "{whole:?} split at {at}");
            }
        }
        assert_eq!(parse_ansi("x\x1b]8;;http://a\x1b\\link\x1b]8;;\x1b\\y"), [plain("xlinky")]);
        assert_eq!(parse_ansi("\x1b[38;2;10;20;30;1mbold\x1b[0m"), [span("bold", None, true, false)]);
    }

    #[test]
    fn a_lone_carriage_return_rewrites_its_line_and_crlf_is_a_newline() {
        assert_eq!(parse_ansi("50%\r75%\r100%"), [plain("100%")]);
        assert_eq!(parse_ansi("keep\n50%\r100%"), [plain("keep\n100%")], "only the current line is rewritten");
        assert_eq!(parse_ansi("a\r\nb"), [plain("a\nb")]);
        assert_eq!(parse_ansi("\x1b[31mred\x1b[0m wait\rdone"), [plain("done")], "styled runs of the line go too");
        assert_eq!(parse_ansi("x\n\x1b[32mok\x1b[0m\r\x1b[31mno"), [plain("x\n"), span("no", Some(Red), false, false)]);
        assert_eq!(parse_ansi("trailing\r"), [plain("trailing")], "a final CR waits for the next chunk");
        let mut p = AnsiParser::new();
        assert_eq!(p.feed("10%\r"), [plain("10%")]);
        assert_eq!(p.feed("\nnext"), [plain("\nnext")], "CR then LF across chunks is one newline");
        assert_eq!(strip_ansi("a\r\nb\r\n"), "a\nb\n");
        assert_eq!(terminal_text(&[TerminalLine::output("10%\r20%\r30%")], "$", 100), "30%", "the copy text too");
    }

    #[test]
    fn a_lone_esc_never_swallows_a_newline_or_the_next_escape() {
        assert_eq!(parse_ansi("a\x1b\nb"), [plain("a\nb")]);
        assert_eq!(parse_ansi("\x1b\x1b[31mr"), [span("r", Some(Red), false, false)]);
        assert_eq!(parse_ansi("\x1b(\nx"), [plain("\nx")], "nor does a charset choice");
    }

    #[test]
    fn an_unfinished_escape_at_a_line_end_does_not_run_into_the_next_line() {
        let lines = [TerminalLine::output("one\x1b[3"), TerminalLine::output("1mtwo")];
        let styled = styled_lines(&mut LineCache::default(), &lines);
        assert_eq!(styled[0].1, [plain("one")]);
        assert_eq!(styled[1].1, [plain("1mtwo")], "the cut escape is dropped, not finished by the next line");
        let carried = styled_lines(&mut LineCache::default(), &[TerminalLine::output("\x1b[31mred"), TerminalLine::output("still")]);
        assert_eq!(carried[1].1, [span("still", Some(Red), false, false)], "a style still carries on");
    }

    #[test]
    fn the_cache_parses_only_what_changed() {
        let mut cache = LineCache::default();
        let mut lines = vec![TerminalLine::command("ls"), TerminalLine::output("\x1b[32ma")];
        let first = styled_lines(&mut cache, &lines);
        terminal_push(&mut lines, "b\nc");
        let second = styled_lines(&mut cache, &lines);
        assert_eq!(second[1].1, [span("ab", Some(Green), false, false)], "the open line grew and was parsed again");
        assert_eq!(second[2].1, [span("c", Some(Green), false, false)]);
        assert_eq!(first[0], second[0]);
        assert_eq!(styled_lines(&mut cache, &lines), styled_lines(&mut LineCache::default(), &lines), "a cached parse equals a fresh one");
        lines[0] = TerminalLine::command("pwd");
        assert_eq!(styled_lines(&mut cache, &lines), styled_lines(&mut LineCache::default(), &lines), "and after an edit to an early line");
    }

    #[test]
    fn the_scrollback_keeps_the_newest_lines_and_cuts_long_ones() {
        let lines: Vec<_> = (0..5).map(|i| TerminalLine::output(format!("{i}"))).collect();
        let (dropped, kept) = kept_lines(&lines, 3);
        assert_eq!((dropped, kept.len(), kept[0].text.as_str()), (2, 3, "2"));
        assert_eq!(kept_lines(&lines, 0).0, 4, "at least one line is kept");
        assert_eq!(kept_lines(&lines, 99).0, 0);
        assert_eq!(trimmed_marker(1), "\u{2026} 1 earlier line trimmed");
        assert_eq!(trimmed_marker(2), "\u{2026} 2 earlier lines trimmed");
        let cut = cap_spans(vec![plain("ab"), span("cdef", Some(Red), false, false), plain("gh")], 4);
        assert_eq!(cut, [plain("ab"), span("cd\u{2026}", Some(Red), false, false)]);
        assert_eq!(cap_spans(vec![plain("\u{e9}\u{e9}\u{e9}")], 2), [plain("\u{e9}\u{e9}\u{2026}")], "cut on characters, not bytes");
        assert_eq!(cap_spans(vec![plain("abc")], 3), [plain("abc")]);
    }

    #[test]
    fn a_max_height_that_could_break_out_of_the_style_is_ignored() {
        assert_eq!(safe_css_length("14rem"), Some("14rem"));
        assert_eq!(safe_css_length("calc(50vh - 2rem)"), Some("calc(50vh - 2rem)"));
        for bad in ["", " ", "1rem; color: red", "1rem}body{x:y", "url(x)\"", "10REM"] {
            assert_eq!(safe_css_length(bad), None, "{bad:?}");
        }
        fn app() -> Element {
            rsx! { Terminal { max_height: "1rem; background: red", lines: vec![] } }
        }
        assert!(!render(app).contains("background: red"));
    }

    /// Dioxus checks in debug builds (as these tests run) that a list does not mix keyed and unkeyed nodes; a list is
    /// only diffed on a second render, so this renders twice, with changed lines in between.
    #[test]
    fn it_renders_and_rerenders_in_a_debug_build() {
        use std::cell::Cell;
        thread_local!(static STEP: Cell<usize> = const { Cell::new(0) });
        fn app() -> Element {
            let step = STEP.with(Cell::get);
            // The first output line changes its runs every render (plain and coloured), so its list is diffed.
            let first = if step.is_multiple_of(2) { "plain \x1b[31mred\x1b[0m plain".to_string() } else { format!("\x1b[32m{step}\x1b[0m plain") };
            let mut lines = vec![TerminalLine::command("ls"), TerminalLine::output(first)];
            for i in 0..step {
                terminal_push(&mut lines, &format!("\n\x1b[3{i}mline {i}\x1b[0m and text"));
            }
            lines.push(TerminalLine::error("oops"));
            rsx! { Terminal { running: step.is_multiple_of(2), max_lines: if step < 4 { 100 } else { 4 }, lines } }
        }
        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
        for step in 1..5 {
            STEP.with(|s| s.set(step));
            vdom.mark_dirty(ScopeId::APP);
            vdom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
        let html = dioxus_ssr::render(&vdom);
        assert!(html.contains("earlier lines trimmed") && html.contains(r#"<span class="sr-only">error: </span>"#), "{html}");
    }

    #[test]
    fn an_unfinished_escape_at_the_very_end_is_dropped_and_a_runaway_one_does_not_grow_forever() {
        assert_eq!(parse_ansi("done\x1b[3"), [plain("done")]);
        assert_eq!(parse_ansi("done\x1b"), [plain("done")]);
        let mut p = AnsiParser::new();
        assert_eq!(p.feed(&format!("\x1b]{}", "x".repeat(10_000))), []);
        assert_eq!(p.feed("after"), [plain("after")], "an endless OSC is given up on");
    }

    #[test]
    fn strip_ansi_leaves_the_text() {
        assert_eq!(strip_ansi("\x1b[1;32m   Compiling\x1b[0m atelier\r\n"), "   Compiling atelier\n");
        assert_eq!(strip_ansi("no escapes"), "no escapes");
    }

    #[test]
    fn each_colour_has_a_class_and_the_text_to_copy_drops_the_escapes() {
        assert_eq!(Red.class(), "ansi-red");
        assert_eq!(BrightCyan.class(), "ansi-bright-cyan");
        assert_eq!(span_class(&AnsiStyle { fg: Some(Blue), bold: true, dim: true }), "ansi-blue ansi-bold ansi-dim");
        assert_eq!(span_class(&AnsiStyle::default()), "");
        let lines = vec![TerminalLine::command("cargo test"), TerminalLine::output("\x1b[32mok\x1b[0m"), TerminalLine::error("boom")];
        assert_eq!(terminal_text(&lines, "$", 100), "$ cargo test\nok\nboom");
        assert_eq!(terminal_text(&[TerminalLine::output("abcdef")], "$", 3), "abc\u{2026}", "a long line is cut");
    }

    #[test]
    fn streamed_chunks_join_the_open_line_and_newlines_start_new_ones() {
        let mut lines = vec![TerminalLine::command("ls")];
        terminal_push(&mut lines, "a\nb");
        terminal_push(&mut lines, "c\x1b[3");
        terminal_push(&mut lines, "1md\n");
        assert_eq!(lines[1..].iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["a", "bc\x1b[31md", ""]);
        terminal_push(&mut lines, "");
        assert_eq!(lines.len(), 4);
        lines.push(TerminalLine::command("pwd"));
        terminal_push(&mut lines, "/home");
        assert_eq!(lines.last().unwrap(), &TerminalLine::output("/home"), "after a command a new output line opens");
    }

    fn app() -> Element {
        rsx! {
            Terminal { id: "t", lines: vec![
                TerminalLine::command("cargo test"),
                TerminalLine::output("\x1b[32mok\x1b[0m done"),
                TerminalLine::error("warning: unused"),
                TerminalLine::output(""),
            ] }
        }
    }

    #[test]
    fn it_renders_a_named_focusable_log_with_the_prompt_coloured_spans_and_a_copy_button() {
        let html = render(app);
        assert!(html.contains(r#"<div class="terminal" id="t">"#), "{html}");
        assert!(html.contains(r#"<span class="terminal-title">Terminal</span>"#), "{html}");
        assert!(html.contains(r#"<button class="terminal-copy" type="button" aria-label="Copy Terminal output" data-state="idle">Copy</button>"#), "{html}");
        assert!(html.contains(r#"<div class="terminal-output" id="t-output" role="log" aria-label="Terminal output" tabindex="0" data-pinned="true">"#), "{html}");
        assert!(html.contains(r#"<div class="terminal-line terminal-line--command"><span class="terminal-prompt">$</span> <span>cargo test</span></div>"#), "{html}");
        assert!(html.contains(r#"<div class="terminal-line"><span class="ansi-green">ok</span><span> done</span></div>"#), "{html}");
        assert!(html.contains(r#"<div class="terminal-line terminal-line--error"><span class="sr-only">error: </span><span>warning: unused</span></div>"#), "{html}");
        assert_eq!(html.matches(r#"<div class="terminal-line"#).count(), 3, "the open, empty last line is not drawn: {html}");
        assert!(html.contains(r#"<p class="sr-only" aria-live="polite"></p>"#), "{html}");
        assert!(!html.contains("streaming-marker") && !html.contains("terminal-status"), "{html}");
    }

    #[test]
    fn while_running_it_says_so_and_shows_a_caret() {
        fn running() -> Element {
            rsx! { Terminal { label: "Build", prompt: "%", running: true, lines: vec![TerminalLine::command("make"), TerminalLine::output("cc")] } }
        }
        let html = render(running);
        assert!(html.contains(r#"<span class="terminal-status">Running</span>"#), "{html}");
        assert!(html.contains(r#"<span class="streaming-marker streaming-marker--caret" aria-hidden="true"></span>"#), "{html}");
        assert!(html.contains(r#"aria-label="Build output""#) && html.contains(">%</span> <span>make</span>"), "{html}");
    }

    #[test]
    fn announce_false_turns_the_log_quiet() {
        fn quiet() -> Element {
            rsx! { Terminal { id: "q", announce: false, lines: vec![] } }
        }
        assert!(render(quiet).contains(r#"id="q-output" role="log" aria-live="off""#));
    }

    /// The lengths the terminal may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 7] = [
        "1px",   // the border and the header rule
        "2px",   // the focus rings, as wide as the page's own
        "44px",  // the copy button, a touch target
        "20rem", // the default scrollback height, about twelve lines; override with --terminal-max-height
        "50%",   // colour-mix weights, not lengths: magenta and cyan are halfway between two status colours,
        "60%",   // white is mostly the text with a little of the muted text,
        "70%",   // and each bright colour is its colour mixed 30% toward the text
    ];

    #[test]
    fn it_is_drawn_from_tokens_wraps_long_lines_and_maps_every_colour_to_a_token() {
        let css = crate::styles::css_section("Terminal");
        crate::styles::assert_tokens_only(css, &OWN_LENGTHS);
        assert!(css.contains("max-height: var(--terminal-max-height, 20rem)") && css.contains("overflow-y: auto"), "{css}");
        assert!(css.contains("white-space: pre-wrap") && css.contains("overflow-wrap: anywhere"), "long lines wrap: {css}");
        assert!(css.contains(r#".terminal-line:empty::before { content: " "; }"#), "a blank line keeps its height: {css}");
        for colour in [Black, Red, Green, Yellow, Blue, Magenta, Cyan, White, BrightBlack, BrightRed, BrightGreen, BrightYellow, BrightBlue, BrightMagenta, BrightCyan, BrightWhite] {
            let rule = css.split(&format!(".{} {{", colour.class())).nth(1).unwrap_or_else(|| panic!("{colour:?} has no rule"));
            let rule = &rule[..rule.find('}').unwrap()];
            let value = rule.trim().strip_prefix("color: ").unwrap_or_else(|| panic!("{colour:?} sets only its colour: {rule}"));
            assert!(value.starts_with("var(--color-") || value.starts_with("color-mix(in srgb, "), "{colour:?}: {rule}");
            assert!(value.matches("var(").count() == value.matches("var(--color-").count(), "{colour:?} mixes only colour tokens: {rule}");
        }
        assert!(css.contains("min-height: 44px"), "{css}");
        let reduced = css.split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion rule");
        assert!(reduced.contains("transition: none"), "{reduced}");
    }
}
