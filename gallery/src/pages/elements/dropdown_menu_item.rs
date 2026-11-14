use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="file-menu""#;

pub const SNIPPET: &str = r#"let mut last = use_signal(String::new);
let mut can_revert = use_signal(|| false);
DropdownMenu { trigger: rsx! { "File" },
    DropdownMenuItem { label: "New file", onselect: move |_| last.set("New file".into()) }   // a role="menuitem"
    DropdownMenuItem { label: "Open", onselect: move |_| last.set("Open".into()) }
    if can_revert() {                                        // items may come and go: the keys follow the screen
        DropdownMenuItem { label: "Revert", onselect: move |_| last.set("Revert".into()) }
    }
    DropdownMenuItem { label: "Save", onselect: move |_| last.set("Save".into()) }
    DropdownMenuItem { label: "Save as", disabled: true }   // aria-disabled: shown, but skipped and inert
    DropdownMenuItem { label: "Close", onselect: move |_| last.set("Close".into()) }
}   // click, Enter or Space calls onselect, closes the menu and puts focus back on File"#;

pub fn demo() -> Element {
    rsx! { DropdownMenuItemDemo {} }
}

/// A file menu of plain items, one of them disabled, and the last one chosen.
#[component]
fn DropdownMenuItemDemo() -> Element {
    let mut last = use_signal(|| "none".to_string());
    let mut can_revert = use_signal(|| false);
    let mut pick = move |what: &str| last.set(what.to_string());
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", style: "margin: 0;", "Each item calls its own action. Save as is disabled: the arrow keys and typing skip it, and a click does nothing. Revert shows only while there are changes to revert." }
            div { Toggle { id: "file-menu-changes", pressed: can_revert(), onchange: move |v: bool| can_revert.set(v), "Unsaved changes" } }
            div { style: "padding-block: var(--space-4);",
                DropdownMenu { id: "file-menu", trigger: rsx! { "File" },
                    DropdownMenuItem { label: "New file", onselect: move |_| pick("New file") }
                    DropdownMenuItem { label: "Open", onselect: move |_| pick("Open") }
                    if can_revert() {
                        DropdownMenuItem { label: "Revert", onselect: move |_| pick("Revert") }
                    }
                    DropdownMenuItem { label: "Save", onselect: move |_| pick("Save") }
                    DropdownMenuItem { label: "Save as", disabled: true }
                    DropdownMenuItem { label: "Close", onselect: move |_| pick("Close") }
                }
            }
            p { id: "file-menu-last", style: "margin: 0;", role: "status", "Last action: {last}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_plain_items_and_a_disabled_one() {
        let html = render_at("/elements/dropdown-menu-item");
        assert!(html.contains(r#"id="file-menu""#), "{html}");
        assert_eq!(html.matches(r#"role="menuitem""#).count(), 5, "{html}");
        assert!(html.contains(r#"id="file-menu-menu-item-3" role="menuitem" tabindex="-1" aria-disabled="true""#), "{html}");
        assert!(!html.contains("Revert</span>"), "Revert shows only with changes: {html}");
        for text in ["DropdownMenuItem {", "onselect:", "disabled: true", "if can_revert()"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
