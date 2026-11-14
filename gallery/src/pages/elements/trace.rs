use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="trace-title">Agent run</h2>"#;

pub const SNIPPET: &str = r#"Trace {
    label: "Agent run",   // names the group
    heading_level: Some(2),   // and shows it as an h2 in the page outline; left out, it is only the name
    spans: vec![
        TraceSpan::new("agent", 0.0, 3_400.0)   // name, start and duration in ms
            .child(TraceSpan::new("plan", 0.0, 420.0))
            .child(
                TraceSpan::new("search_docs", 420.0, 1_180.0)
                    .child(TraceSpan::new("fetch", 460.0, 640.0))
                    .child(TraceSpan::new("rank", 1_100.0, 500.0)),
            )
            .child(TraceSpan::new("answer", 1_600.0, 1_800.0)),
    ],
}
// Every bar is scaled to the whole run; each span with children folds with Enter or Space."#;

/// The demo run; `slow` makes the search take three times as long, so every bar rescales.
fn spans(slow: bool) -> Vec<TraceSpan> {
    let k = if slow { 3.0 } else { 1.0 };
    let search_end = 420.0 + 1_180.0 * k;
    vec![TraceSpan::new("agent", 0.0, search_end + 1_800.0)
        .child(TraceSpan::new("plan", 0.0, 420.0))
        .child(
            TraceSpan::new("search_docs", 420.0, 1_180.0 * k)
                .child(TraceSpan::new("fetch", 460.0, 640.0 * k))
                .child(TraceSpan::new("rank", 420.0 + 680.0 * k, 500.0 * k)),
        )
        .child(TraceSpan::new("answer", search_end, 1_800.0))]
}

pub fn demo() -> Element {
    rsx! { TraceDemo {} }
}

/// An agent run whose search a button slows down, so the bars rescale to the new total.
#[component]
fn TraceDemo() -> Element {
    let mut slow = use_signal(|| false);
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: 48rem;",
            div { class: "element-row",
                Button { id: "trace-slow", size: ButtonSize::Small, onclick: move |_| slow.toggle(),
                    if slow() { "Speed the search up" } else { "Slow the search down" }
                }
            }
            div { id: "trace-demo",
                Trace { label: "Agent run", heading_level: 2, spans: spans(slow()) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::spans;
    use crate::testing::render_at;
    use atelier_ui::elements::trace_total;

    #[test]
    fn slowing_the_search_lengthens_the_run() {
        assert_eq!(trace_total(&spans(false)), 3_400.0);
        assert_eq!(trace_total(&spans(true)), 5_760.0);
    }

    #[test]
    fn its_page_shows_a_nested_trace_like_its_example() {
        let html = render_at("/elements/trace");
        assert!(html.contains(">6 steps in 3.4s<") && html.contains("trace-toggle"), "{html}");
        for text in ["Trace {", "TraceSpan::new", ".child(", "label:", "Agent run", "search_docs"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
