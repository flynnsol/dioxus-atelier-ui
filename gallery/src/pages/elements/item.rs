use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="inbox-items""#;

pub const SNIPPET: &str = r#"let mut open = use_signal(|| "ada".to_string());
// Usually the rows go in an ItemGroup, which shows and names the list; here a named list of the same style.
ul { class: "item-list", role: "list", id: "inbox-items", aria_label: "Inbox",
    Item {
        title: "Ada Lovelace",
        description: "The engine notes are ready for review.",
        media: rsx! { Avatar { name: "Ada Lovelace" } },   // leading media: an avatar, an icon
        onclick: move |_| open.set("ada".into()),          // a button; href: makes it a link
        selected: open() == "ada",                          // aria-current, an accent bar and a bolder title
        actions: rsx! { Button { variant: ButtonVariant::Ghost, size: ButtonSize::Small, "Reply" } },   // beside, not inside
    }
    Item { title: "Grace Hopper", description: "Compiler meeting moved to Friday.", media: rsx! { Avatar { name: "Grace Hopper" } },
        onclick: move |_| open.set("grace".into()), selected: open() == "grace" }
    Item { title: "Release notes", description: "Read the changelog", href: "/elements/item-group" }
    Item { title: "Archived thread", description: "Read only", onclick: move |_| {}, disabled: true }
}"#;

pub fn demo() -> Element {
    rsx! { ItemDemo {} }
}

/// An inbox: rows that open a message, one link and one disabled row.
#[component]
fn ItemDemo() -> Element {
    let mut open = use_signal(|| "ada".to_string());
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: min(100%, 36rem);",
            p { class: "muted", "Each row is a 44px button or link with its actions beside it; a link ends in a chevron. The open message is marked current. Rows usually go in an ItemGroup; any list will do." }
            ul { class: "item-list", role: "list", id: "inbox-items", aria_label: "Inbox",
                Item {
                    title: "Ada Lovelace",
                    description: "The engine notes are ready for review.",
                    media: rsx! { Avatar { name: "Ada Lovelace" } },
                    onclick: move |_| open.set("ada".into()),
                    selected: open() == "ada",
                    actions: rsx! { Button { variant: ButtonVariant::Ghost, size: ButtonSize::Small, "Reply" } },
                }
                Item {
                    title: "Grace Hopper",
                    description: "Compiler meeting moved to Friday.",
                    media: rsx! { Avatar { name: "Grace Hopper" } },
                    onclick: move |_| open.set("grace".into()),
                    selected: open() == "grace",
                }
                Item { title: "Release notes", description: "Read the changelog", href: "/elements/item-group" }
                Item { title: "Archived thread", description: "Read only", onclick: move |_| {}, disabled: true }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_button_link_selected_and_disabled_rows_that_match_their_example() {
        let html = render_at("/elements/item");
        assert!(html.contains(r#"<ul class="item-list" role="list" id="inbox-items" aria-label="Inbox">"#), "{html}");
        assert!(html.contains(r#"<li class="item item--selected"><button class="item-main" type="button" aria-current="true">"#), "{html}");
        assert!(html.contains(r#"<a class="item-main" href="/elements/item-group">"#), "{html}");
        assert!(html.contains(r#"<li class="item item--disabled"><button class="item-main" type="button" disabled="true">"#), "{html}");
        assert!(html.contains(r#"<div class="item-actions">"#), "{html}");
        for text in ["Item {", "media:", "onclick:", "selected:", "actions:", "href:", "disabled: true", "Ada Lovelace", "Grace Hopper", "Release notes", "Archived thread", "Reply"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(!super::SNIPPET.contains("ItemGroup {"), "the group has its own page");
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
