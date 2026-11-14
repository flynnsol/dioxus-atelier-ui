use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<div class="resizable resizable--horizontal" id="editor-split""#;

pub const SNIPPET: &str = r#"Resizable { default_sizes: vec![20.0, 50.0, 30.0],   // percent, scaled to add up to 100
    ResizablePanel { label: "Files", /* … */ }
    ResizablePanel { label: "Editor", /* … */ }        // a handle before every panel after the first
    ResizablePanel { label: "Preview", /* … */ }
}   // drag a handle, or focus it: the arrows (Shift for 10%), Home and End; a stack on a phone
Resizable { orientation: ResizableOrientation::Vertical, height: "18rem",
    ResizablePanel { label: "Editor", /* … */ }
    ResizablePanel { label: "Terminal", /* … */ }
}"#;

pub fn demo() -> Element {
    rsx! { ResizableDemo {} }
}

/// A pane of the demo: a title and a line under it.
fn pane(title: &'static str, text: &'static str) -> Element {
    rsx! {
        div { class: "resizable-demo-pane",
            p { class: "resizable-demo-pane-title", "{title}" }
            p { class: "muted", "{text}" }
        }
    }
}

/// Three panels side by side, and two stacked in a box of a set height.
#[component]
fn ResizableDemo() -> Element {
    rsx! {
        div { class: "resizable-demo",
            p { class: "muted", "Drag a handle, or Tab to it and use the arrow keys (Shift for bigger steps), Home or End. On a phone the panels stack." }
            Resizable { id: "editor-split", default_sizes: vec![20.0, 50.0, 30.0],
                ResizablePanel { label: "Files", min_size: 10.0, {pane("Files", "src, assets, tests")} }
                ResizablePanel { label: "Editor", min_size: 20.0, {pane("Editor", "The file you are working on, given the most room.")} }
                ResizablePanel { label: "Preview", min_size: 10.0, {pane("Preview", "What it looks like.")} }
            }
            Resizable { id: "console-split", orientation: ResizableOrientation::Vertical, height: "18rem", default_sizes: vec![65.0, 35.0],
                ResizablePanel { label: "Source", min_size: 20.0, {pane("Source", "One above the other: the handle moves up and down.")} }
                ResizablePanel { label: "Terminal", min_size: 20.0, {pane("Terminal", "cargo test")} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::demo_html;

    #[test]
    fn its_demo_splits_three_panels_side_by_side_and_two_stacked() {
        let demo = demo_html("resizable");
        assert_eq!(demo.matches(r#"id="editor-split-handle-"#).count(), 2, "{demo}");
        assert!(demo.contains(r#"<div class="resizable resizable--vertical" id="console-split" data-orientation="vertical" style="--resizable-height: 18rem;">"#), "{demo}");
        assert!(demo.contains(r#"aria-orientation="horizontal" aria-controls="console-split-panel-0" aria-label="Resize Source" aria-valuenow="65""#), "{demo}");
        for text in ["Resizable {", "ResizablePanel {", "default_sizes:", "ResizableOrientation::Vertical", "height:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
