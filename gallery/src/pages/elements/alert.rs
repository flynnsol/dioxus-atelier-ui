use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="alert-close""#;

pub const SNIPPET: &str = r#"let mut shown = use_signal(|| true);
Alert { title: "Heads up", "The beta ends on Friday." }   // AlertTone::Info by default, role="status"
Alert { tone: AlertTone::Success, "Your changes are live." }
Alert { tone: AlertTone::Warning, "Your card expires next month." }   // role="alert"
if shown() {
    Alert { tone: AlertTone::Danger, title: "Payment failed", onclose: move |_| shown.set(false), "Check your card details." }
}"#;

pub fn demo() -> Element {
    rsx! { AlertDemo {} }
}

/// Every alert tone, and one that closes.
#[component]
fn AlertDemo() -> Element {
    let mut alert_shown = use_signal(|| true);
    rsx! {
        div {
            p { class: "muted", "Info and success are polite; warning and danger interrupt. The close button is a 44px target." }
            div { style: "display: grid; gap: var(--space-3); max-width: 36rem;",
                Alert { title: "Heads up", "The beta ends on Friday." }
                Alert { tone: AlertTone::Success, "Your changes are live." }
                Alert { tone: AlertTone::Warning, "Your card expires next month." }
                if alert_shown() {
                    Alert { tone: AlertTone::Danger, title: "Payment failed", onclose: move |_| alert_shown.set(false), "Check your card details." }
                } else {
                    Button { onclick: move |_| alert_shown.set(true), "Show the alert again" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_every_alert_tone_and_a_close() {
        let html = render_at("/elements/alert");
        for (tone, variant) in [("info", "Info"), ("success", "Success"), ("warning", "Warning"), ("danger", "Danger")] {
            assert!(html.contains(&format!("alert alert--{tone}")), "no {tone} alert: {html}");
            assert!(super::SNIPPET.contains(&format!("AlertTone::{variant}")), "the example leaves out {variant}");
        }
        assert!(html.contains(r#"class="alert-close""#), "{html}");
        assert!(super::SNIPPET.contains("onclose"));
    }
}
