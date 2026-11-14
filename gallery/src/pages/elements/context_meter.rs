use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<span class="context-meter context-meter--end" id="context-meter-demo""#;

pub const SNIPPET: &str = r#"ContextMeter {
    max: 200_000,                  // the window, in tokens
    label: "Context",              // the meter's name; "Context" by default
    segments: vec![
        ContextSegment::new("System prompt", 3_200),
        ContextSegment::new("Tools", 18_400),
        ContextSegment::new("Messages", 102_800),
    ],
    align: ContextMeterAlign::End, // at the end of a row: the breakdown opens towards the start
    // used: Some(n) when the total is not the segments' sum
}
// Hover or focus it for the breakdown; Escape hides it. Nearly full from 80%, full from 95%."#;

/// The demo's window, and its segments at the start: a third of it used.
const MAX: u64 = 200_000;
const BASE: [(&str, u64); 4] = [("System prompt", 3_200), ("Tools", 18_400), ("Files", 24_000), ("Messages", 78_600)];

pub(crate) fn demo_segments(extra: u64) -> Vec<ContextSegment> {
    BASE.iter().map(|(l, t)| ContextSegment::new(*l, if *l == "Messages" { t + extra } else { *t })).collect()
}

pub fn demo() -> Element {
    rsx! { ContextMeterDemo {} }
}

/// A meter at the end of a prompt's toolbar (so its breakdown opens towards the start); each press adds a long
/// reply, so it passes 80% and then 95%.
#[component]
fn ContextMeterDemo() -> Element {
    let mut extra = use_signal(|| 0u64);
    rsx! {
        // Room under the toolbar for the breakdown, which the demo frame would otherwise clip.
        div { style: "min-height: 20rem; max-width: 40rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2);",
                Button { variant: ButtonVariant::Secondary, onclick: move |_| extra += 20_000, "Add a long reply" }
                Button { variant: ButtonVariant::Ghost, onclick: move |_| extra.set(0), "Start over" }
                // Pushed to the end of the row, and of its own line when the row wraps on a phone.
                span { style: "margin-inline-start: auto;",
                    ContextMeter { id: "context-meter-demo", max: MAX, align: ContextMeterAlign::End, segments: demo_segments(extra()) }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::render_at;

    #[test]
    fn the_demo_starts_at_62_percent_two_replies_pass_the_warning_and_four_fill_it() {
        let used = |extra| demo_segments(extra).iter().map(|s| s.tokens).sum::<u64>();
        assert_eq!(context_percent(used(0), MAX), 62.1);
        assert_eq!(ContextLevel::at(context_percent(used(40_000), MAX)), ContextLevel::Warn);
        assert_eq!(ContextLevel::at(context_percent(used(80_000), MAX)), ContextLevel::Danger);
    }

    #[test]
    fn its_page_shows_a_meter_like_its_example() {
        let html = render_at("/elements/context-meter");
        assert!(html.contains(r#"aria-valuetext="124k of 200k tokens used (62.1%)""#), "{html}");
        for text in ["ContextMeter {", "max:", "label:", "segments:", "ContextSegment::new(", "used:", "align:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
