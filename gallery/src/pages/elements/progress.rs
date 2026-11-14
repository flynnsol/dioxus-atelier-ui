use atelier_ui::elements::Progress;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"role="progressbar""#;

pub const SNIPPET: &str = r#"Progress { value: 40.0, label: "Uploading" }   // aria-valuenow="40" of 100
Progress { value: 3.0, max: 4.0, label: "Step 3 of 4" }
Progress { label: "Loading" }   // no value: indeterminate, still for reduced motion"#;

pub fn demo() -> Element {
    rsx! { ProgressDemo {} }
}

#[component]
fn ProgressDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Fills to its value and reports it to screen readers. With no value it sweeps, and holds still for reduced motion." }
            div { style: "display: grid; gap: var(--space-4); max-width: 24rem;",
                Progress { value: 40.0, label: "Uploading" }
                Progress { value: 3.0, max: 4.0, label: "Step 3 of 4" }
                Progress { label: "Loading" }
            }
        }
    }
}
