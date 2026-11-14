use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="file-context""#;

pub const SNIPPET: &str = r#"let mut did = use_signal(String::new);
let mut menu_open = use_signal(|| false);
ContextMenu {
    label: "Actions for report.pdf",   // names the target area (a Tab stop) and the menu
    menu: rsx! {                        // the DropdownMenu's parts, with the same keys
        DropdownMenuItem { label: "Open", onselect: move |_| did.set("Open".into()) }
        DropdownMenuItem { label: "Rename", onselect: move |_| did.set("Rename".into()) }
        DropdownMenuSub { label: "Share",
            DropdownMenuItem { label: "Copy link", onselect: move |_| did.set("Copy link".into()) }
        }
        DropdownMenuSeparator {}
        DropdownMenuItem { label: "Delete", onselect: move |_| did.set("Delete".into()) }
    },
    onopenchange: move |open: bool| menu_open.set(open),
    div { strong { "report.pdf" } span { "2.4 MB" } }   // the target: right click, long press, or Shift+F10 when focused
}   // at the pointer from 48rem, kept on screen; a sheet on a phone; Escape returns focus to the target"#;

pub fn demo() -> Element {
    rsx! { ContextMenuDemo {} }
}

/// A file card with a context menu: right click it, hold a finger on it, or Tab to it and press Shift+F10.
#[component]
fn ContextMenuDemo() -> Element {
    let mut did = use_signal(|| "nothing yet".to_string());
    let mut act = move |what: &str| did.set(what.to_string());
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", style: "margin: 0;", "Right-click the card, or hold a finger on it. From the keyboard, Tab to the card (or its Download button) and press Shift+F10 or the menu key; Escape puts focus back where it was. The Sort menu beside it is a DropdownMenu: opening one closes the other." }
            ContextMenu { id: "file-context", label: "Actions for quarterly-report.pdf",
                menu: rsx! {
                    DropdownMenuItem { label: "Open", onselect: move |_| act("Open") }
                    DropdownMenuItem { label: "Rename", onselect: move |_| act("Rename") }
                    DropdownMenuItem { label: "Duplicate", onselect: move |_| act("Duplicate") }
                    DropdownMenuSub { label: "Share",
                        DropdownMenuItem { label: "Email", onselect: move |_| act("Email") }
                        DropdownMenuItem { label: "Copy link", onselect: move |_| act("Copy link") }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem { label: "Move to trash", onselect: move |_| act("Move to trash") }
                },
                div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-4); padding: var(--space-6); border: 1px dashed var(--color-border); border-radius: var(--radius-md); background: var(--color-surface);",
                    svg { view_box: "0 0 24 24", width: "32", height: "32", fill: "none", stroke: "currentColor", stroke_width: "1.5", "aria-hidden": "true", "focusable": "false",
                        path { d: "M14 3H6a1 1 0 0 0-1 1v16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V8z M14 3v5h5" }
                    }
                    span { style: "display: grid; gap: var(--space-1);",
                        strong { "quarterly-report.pdf" }
                        span { class: "muted", "2.4 MB, edited today" }
                    }
                    Button { id: "file-context-download", variant: ButtonVariant::Secondary, class: "file-context-download", onclick: move |_| act("Download"), "Download" }
                }
            }
            div {
                DropdownMenu { id: "files-sort-menu", trigger: rsx! { "Sort files" },
                    DropdownMenuItem { label: "By name", onselect: move |_| act("Sort by name") }
                    DropdownMenuItem { label: "By date", onselect: move |_| act("Sort by date") }
                }
            }
            p { id: "file-context-did", style: "margin: 0;", role: "status", "Last action: {did}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_focusable_target_with_a_context_menu() {
        let html = render_at("/elements/context-menu");
        assert!(html.contains(r#"<div class="context-menu" id="file-context" data-state="closed">"#), "{html}");
        assert!(html.contains(r#"id="file-context-target" tabindex="0" role="group" aria-label="Actions for quarterly-report.pdf" aria-keyshortcuts="Shift+F10""#), "{html}");
        assert!(html.contains(r#"id="file-context-menu" role="menu""#), "{html}");
        assert!(html.contains(r#"aria-controls="file-context-menu-item-3-menu""#), "the shared submenu: {html}");
        for text in ["ContextMenu {", "label:", "menu: rsx!", "DropdownMenuItem {", "DropdownMenuSub {", "onopenchange"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
