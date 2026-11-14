use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="settings-account""#;

pub const SNIPPET: &str = r#"ItemGroup { id: "settings-account", label: "Account",   // the label is shown and names the list
    Item { title: "Profile", description: "Name, photo and bio", href: "/elements/avatar" }
    Item { title: "Email", description: "ada@example.com", href: "/elements/input" }
    Item { title: "Password", description: "Changed 3 months ago", href: "/elements/field" }
}   // a hairline between rows by default
ItemGroup { id: "settings-danger", label: "Danger zone", separated: false,   // no hairlines
    Item { title: "Delete account", description: "This cannot be undone",
        actions: rsx! { Button { variant: ButtonVariant::Secondary, size: ButtonSize::Small, "Delete" } } }
}"#;

pub fn demo() -> Element {
    rsx! { ItemGroupDemo {} }
}

/// Settings in two groups, one separated and one not.
#[component]
fn ItemGroupDemo() -> Element {
    rsx! {
        div { style: "display: grid; gap: var(--space-6); max-width: min(100%, 36rem);",
            ItemGroup { id: "settings-account", label: "Account",
                Item { title: "Profile", description: "Name, photo and bio", href: "/elements/avatar" }
                Item { title: "Email", description: "ada@example.com", href: "/elements/input" }
                Item { title: "Password", description: "Changed 3 months ago", href: "/elements/field" }
            }
            ItemGroup { id: "settings-danger", label: "Danger zone", separated: false,
                Item {
                    title: "Delete account",
                    description: "This cannot be undone",
                    actions: rsx! { Button { variant: ButtonVariant::Secondary, size: ButtonSize::Small, "Delete" } },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_separated_and_a_plain_group_that_match_their_example() {
        let html = render_at("/elements/item-group");
        assert!(html.contains(r#"<div class="item-group item-group--separated" id="settings-account"><p class="item-group-label" id="settings-account-label">Account</p><ul class="item-list" role="list" aria-labelledby="settings-account-label">"#), "{html}");
        assert!(html.contains(r#"<div class="item-group" id="settings-danger">"#), "{html}");
        assert!(!html.contains("inbox-items"), "the Item page's demo is its own");
        for text in ["ItemGroup {", "label:", "separated: false", "Account", "Danger zone", "Profile", "Delete"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
