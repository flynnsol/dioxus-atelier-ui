use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="toast-region" role="region""#;

pub const SNIPPET: &str = r#"ToastRegion { label: "Notifications", max_visible: 3,   // a polite live region; the rest queue
    App {}   // anything inside can push toasts
}
let toasts = use_toasts();   // in a component inside the region
toasts.push(Toast::new("Saved").body("Your draft is safe.").tone(AlertTone::Success));   // goes after 5s
toasts.push(
    Toast::new("Message archived")
        .action("Undo", Callback::new(move |_| undo()))   // pressing it also dismisses the toast
        .duration_ms(0),   // 0 stays until dismissed; hover or focus pauses every countdown
);"#;

pub fn demo() -> Element {
    rsx! { ToastRegionDemo {} }
}

/// A toast region with buttons that push toasts into it.
#[component]
fn ToastRegionDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "It sits in a corner and shows up to three toasts at once. The action and dismiss buttons are 44px targets." }
            ToastRegion { label: "Notifications", ToastDemo {} }
        }
    }
}

/// The toast demo buttons; they sit inside the region so `use_toasts` finds it.
#[component]
fn ToastDemo() -> Element {
    let toasts = use_toasts();
    let mut count = use_signal(|| 0);
    let mut undone = use_signal(|| 0);
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: var(--space-2); align-items: center;",
            Button {
                variant: ButtonVariant::Primary,
                onclick: move |_| {
                    count += 1;
                    toasts.push(Toast::new(format!("Saved draft {count}")).body("It is safe on this device.").tone(AlertTone::Success));
                },
                "Show a toast"
            }
            Button {
                onclick: move |_| {
                    toasts.push(Toast::new("Message archived").duration_ms(8000).action("Undo", Callback::new(move |_| undone += 1)));
                },
                "Show one with Undo"
            }
            span { class: "muted", "Undone {undone} times" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_toasts_that_match_their_example() {
        let html = render_at("/elements/toast-region");
        assert!(html.contains(r#"<div class="toast-region" role="region" aria-live="polite" aria-label="Notifications">"#), "{html}");
        assert!(html.contains(">Show a toast</button>") && html.contains(">Show one with Undo</button>"), "{html}");
        for text in ["ToastRegion {", "use_toasts()", "Toast::new", ".action(", ".duration_ms(", "max_visible"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
