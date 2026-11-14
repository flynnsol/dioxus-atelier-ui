use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<h3 class="empty-state-title">No messages yet</h3>"#;

pub const SNIPPET: &str = r#"EmptyState {
    icon: rsx! { "📭" },                 // decorative: hidden from screen readers
    title: "No messages yet",            // an h2 by default
    level: 3,                            // set `level` to change the heading
    action: rsx! { Button { variant: ButtonVariant::Primary, "Write one" } },
    "When someone writes to you, it shows up here."
}"#;

pub fn demo() -> Element {
    rsx! { EmptyStateDemo {} }
}

/// An empty state with an action.
#[component]
fn EmptyStateDemo() -> Element {
    rsx! {
        div {
            EmptyState {
                icon: rsx! { "📭" },
                title: "No messages yet",
                level: 3,
                action: rsx! { Button { variant: ButtonVariant::Primary, "Write one" } },
                "When someone writes to you, it shows up here."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_an_empty_state_that_matches_its_example() {
        let html = render_at("/elements/empty-state");
        assert!(html.contains(r#"<h3 class="empty-state-title">No messages yet</h3>"#), "{html}");
        for text in ["No messages yet", "When someone writes to you, it shows up here.", "Write one", "level: 3"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(html.contains("When someone writes to you, it shows up here.") && html.contains("Write one"), "{html}");
    }
}
