use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<span class="stack-trace-name">TypeError</span>"#;

pub const SNIPPET: &str = r#"let trace = "TypeError: Cannot read properties of undefined (reading 'id')
    at renderRow (src/table.js:42:17)
    at Array.map (<anonymous>)
    at render (node_modules/ui-lib/dist/render.js:88:12)
    at loadPage (src/page.js:9:3)";

StackTrace {
    name: "TypeError",
    message: "Cannot read properties of undefined (reading 'id')",
    heading_level: Some(2),         // a heading in the page outline; a p when left out
    own: vec!["src/".to_string()],  // frames whose file or function starts with one of these
    frames: parse_stack_trace(trace),   // Rust backtraces, V8 and Firefox lines
}
// Your frames are marked; library frames fold behind "+N more frames". Copy copies the trace as text."#;

/// The demo's trace, as a browser would print it.
pub(crate) const TRACE: &str = "TypeError: Cannot read properties of undefined (reading 'id')
    at renderRow (src/table.js:42:17)
    at Array.map (<anonymous>)
    at renderList (node_modules/ui-lib/dist/list.js:120:5)
    at render (node_modules/ui-lib/dist/render.js:88:12)
    at loadPage (src/page.js:9:3)
    at async Promise.all (index 0)
    at processTicksAndRejections (node:internal/process/task_queues:95:5)";

pub fn demo() -> Element {
    rsx! { StackTraceDemo {} }
}

/// A failed render with the reader's two frames shown and the library frames folded.
#[component]
fn StackTraceDemo() -> Element {
    rsx! {
        div { style: "max-width: 44rem;",
            StackTrace {
                id: "stack-trace-demo",
                name: "TypeError",
                message: "Cannot read properties of undefined (reading 'id')",
                heading_level: 2,
                own: vec!["src/".to_string()],
                frames: parse_stack_trace(TRACE),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::render_at;

    #[test]
    fn the_demo_trace_has_two_own_frames_between_library_ones() {
        let frames = parse_stack_trace(TRACE);
        assert_eq!(frames.len(), 7, "{frames:?}");
        let own: Vec<bool> = frames.iter().map(|f| is_own(f, &["src/".to_string()])).collect();
        assert_eq!(own, [true, false, false, false, true, false, false]);
    }

    #[test]
    fn its_page_shows_the_error_with_folded_frames_like_its_example() {
        let html = render_at("/elements/stack-trace");
        assert!(html.contains(">+3 more frames</button>") && html.contains(">+2 more frames</button>"), "{html}");
        for text in ["StackTrace {", "parse_stack_trace(", "own:", "name:", "message:", "heading_level:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
