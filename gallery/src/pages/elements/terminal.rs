use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"aria-label="Shell output""#;

pub const SNIPPET: &str = r#"let mut lines = use_signal(|| vec![TerminalLine::command("cargo test")]);
// As output arrives, add each chunk; an escape cut off at a chunk's end is finished by the next.
// terminal_push(&mut lines.write(), "test parse ... \x1b[32mok\x1b[0m\n");

Terminal {
    label: "Shell",      // the header, and "Shell output" names the log
    prompt: "$",         // before each command
    running: true,       // "Running" and a caret after the last line
    max_height: "14rem", // then it scrolls, sticking to the bottom until you scroll up
    max_lines: 5_000,    // the scrollback kept; older lines are trimmed with a note
    announce: true,      // new lines are read politely; false for a stream too busy to read
    lines: lines(),
}
// TerminalLine::output and ::error take ANSI colours, drawn from the tokens; Copy copies the plain text."#;

const ESC: &str = "\x1b";

/// The demo's first lines: every colour, a failed command, then the start of a test run.
fn first_lines() -> Vec<TerminalLine> {
    let names = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"];
    let row = |base: usize, prefix: &str| {
        names.iter().enumerate().map(|(i, n)| format!("{ESC}[{}m{prefix}{n}{ESC}[0m", base + i)).collect::<Vec<_>>().join(" ")
    };
    vec![
        TerminalLine::command("./colours.sh"),
        TerminalLine::output(row(30, "")),
        TerminalLine::output(row(90, "bright-")),
        TerminalLine::output(format!("{ESC}[1mbold{ESC}[22m {ESC}[2mdim{ESC}[0m {ESC}[1;31mbold red{ESC}[0m")),
        TerminalLine::command("cat ./notes/a-rather-long-file-name-that-has-to-wrap-on-a-phone.txt"),
        TerminalLine::error("cat: ./notes/a-rather-long-file-name-that-has-to-wrap-on-a-phone.txt: No such file or directory"),
        TerminalLine::command("cargo test"),
    ]
}

/// The test run's output, in the chunks it arrives in. Two escapes are cut across chunks on purpose.
pub(crate) const CHUNKS: [&str; 6] = [
    "\x1b[1;32m   Compiling\x1b[0m atelier-ui v0.1.0\n\x1b[1;33mwarning\x1b[0m: unused variable: `width`\n",
    "\x1b[1;32m    Finished\x1b[0m `test` profile in 4.2s\n\x1b[1;32m     Running\x1b[0m unittests src/lib.rs\n\nrunning 5 tests\n",
    "test ansi::parses_colours ... \x1b[32mok\x1b[0m\ntest ansi::strips_unknown ... \x1b[3",
    "2mok\x1b[0m\ntest ansi::holds_partial_escapes ... \x1b[32mok\x1b[0m\n",
    "test terminal::sticks_to_the_bottom ... \x1b[32mok\x1b[0m\ntest terminal::copies_plain_text ... \x1b",
    "[32mok\x1b[0m\n\ntest result: \x1b[32mok\x1b[0m. 5 passed; 0 failed \x1b[2m(finished in 0.04s)\x1b[0m\n",
];

/// The demo's lines after `streamed` chunks.
pub(crate) fn lines_after(streamed: usize) -> Vec<TerminalLine> {
    let mut lines = first_lines();
    for chunk in CHUNKS.iter().take(streamed) {
        terminal_push(&mut lines, chunk);
    }
    lines
}

pub fn demo() -> Element {
    rsx! { TerminalDemo {} }
}

/// A test run whose output a button streams in, chunk by chunk.
#[component]
fn TerminalDemo() -> Element {
    let mut streamed = use_signal(|| 2usize);
    let running = streamed() < CHUNKS.len();
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: 44rem;",
            Terminal { id: "terminal-demo", label: "Shell", running, max_height: "14rem", lines: lines_after(streamed()) }
            div { class: "element-row",
                Button { id: "terminal-more", size: ButtonSize::Small, disabled: !running, onclick: move |_| streamed += 1, "Stream more output" }
                Button { id: "terminal-reset", size: ButtonSize::Small, variant: ButtonVariant::Ghost, onclick: move |_| streamed.set(2), "Run again" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::render_at;

    #[test]
    fn the_chunks_add_up_to_the_whole_run_even_with_escapes_cut_in_two() {
        let text = terminal_text(&lines_after(CHUNKS.len()), "$", 10_000);
        assert!(text.contains("test ansi::strips_unknown ... ok\n") && text.contains("copies_plain_text ... ok\n"), "{text}");
        assert!(text.ends_with("test result: ok. 5 passed; 0 failed (finished in 0.04s)"), "{text}");
        assert!(!text.contains('\x1b'), "{text}");
        assert!(lines_after(2).len() < lines_after(CHUNKS.len()).len());
    }

    #[test]
    fn its_page_shows_every_colour_and_a_running_test_like_its_example() {
        let html = render_at("/elements/terminal");
        for class in ["ansi-black", "ansi-bright-white", "ansi-bold", "ansi-dim", "terminal-line--error", "terminal-status"] {
            assert!(html.contains(class), "the demo has no {class}: {html}");
        }
        for text in ["Terminal {", "TerminalLine::command", "terminal_push", "running: true", "max_height:", "label:", "prompt:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
