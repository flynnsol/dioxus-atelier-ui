use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="edit-menu""#;

pub const SNIPPET: &str = r#"DropdownMenu { trigger: rsx! { "Edit" },
    DropdownMenuItem { label: "Undo" }
    DropdownMenuItem { label: "Redo" }
    DropdownMenuSeparator {}            // a hairline, role="separator"; the arrow keys pass over it
    DropdownMenuItem { label: "Cut" }
    DropdownMenuItem { label: "Copy" }
    DropdownMenuItem { label: "Paste" }
    DropdownMenuSeparator {}
    DropdownMenuItem { label: "Select all" }
}"#;

pub fn demo() -> Element {
    rsx! { DropdownMenuSeparatorDemo {} }
}

/// An edit menu split into history, the clipboard and selection.
#[component]
fn DropdownMenuSeparatorDemo() -> Element {
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", style: "margin: 0;", "Separators split the menu into groups at a glance. They are not focusable: Down goes from Redo straight to Cut." }
            div { style: "padding-block: var(--space-4);",
                DropdownMenu { id: "edit-menu", trigger: rsx! { "Edit" },
                    DropdownMenuItem { label: "Undo" }
                    DropdownMenuItem { label: "Redo" }
                    DropdownMenuSeparator {}
                    DropdownMenuItem { label: "Cut" }
                    DropdownMenuItem { label: "Copy" }
                    DropdownMenuItem { label: "Paste" }
                    DropdownMenuSeparator {}
                    DropdownMenuItem { label: "Select all" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_splits_a_menu_with_separators() {
        let html = render_at("/elements/dropdown-menu-separator");
        assert!(html.contains(r#"id="edit-menu""#), "{html}");
        let demo = &html[html.find(r#"id="edit-menu""#).unwrap()..];
        assert_eq!(demo.matches(r#"<div class="dropdown-menu-separator" role="separator"></div>"#).count(), 2, "{html}");
        assert!(super::SNIPPET.contains("DropdownMenuSeparator {}"));
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
