use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<span class="context-meter" id="context-meter-demo""#;

pub const SNIPPET: &str = r#"ContextMeter {
    max: 200_000,                  // the window, in tokens
    label: "Context",              // the meter's name; "Context" by default
    segments: vec![
        ContextSegment::new("System prompt", 3_200),
        ContextSegment::new("Tools", 18_400),
        ContextSegment::new("Messages", 102_800),
    ],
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

/// A meter in a prompt's toolbar; each press adds a long reply, so it passes 80% and then 95%.
#[component]
fn ContextMeterDemo() -> Element {
    let mut extra = use_signal(|| 0u64);
    rsx! {
        div { style: "display: grid; gap: var(--space-4); justify-items: start;",
            div { style: "display: flex; flex-wrap: wrap; gap: var(--space-2);",
                Button { variant: ButtonVariant::Secondary, onclick: move |_| extra += 20_000, "Add a long reply" }
                Button { variant: ButtonVariant::Ghost, onclick: move |_| extra.set(0), "Start over" }
            }
            // Room under the meter for its breakdown, which the demo frame would otherwise clip.
            div { style: "min-height: 18rem;",
                ContextMeter { id: "context-meter-demo", max: MAX, segments: demo_segments(extra()) }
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
        for text in ["ContextMeter {", "max:", "label:", "segments:", "ContextSegment::new(", "used:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
