use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="actions-menu""#;

pub const SNIPPET: &str = r#"let mut chose = use_signal(String::new);
let mut more_open = use_signal(|| false);
DropdownMenu { id: "actions-menu", trigger: rsx! { "Actions" },   // Enter, Space or Down opens it at the first item
    DropdownMenuItem { label: "Edit", onselect: move |_| chose.set("Edit".into()) }
    DropdownMenuItem { label: "Duplicate", onselect: move |_| chose.set("Duplicate".into()) }
    DropdownMenuItem { label: "Archive", disabled: true }   // muted and skipped by the keys
    DropdownMenuSeparator {}
    DropdownMenuSub { label: "Share",                        // Right opens it, Left closes it
        DropdownMenuItem { label: "Email", onselect: move |_| chose.set("Email".into()) }
        DropdownMenuItem { label: "Copy link", onselect: move |_| chose.set("Copy link".into()) }
    }
    DropdownMenuSeparator {}
    DropdownMenuItem { label: "Delete", onselect: move |_| chose.set("Delete".into()) }
}   // typing "d" jumps to Duplicate, then Delete; Escape puts focus back here
DropdownMenu {
    trigger: rsx! { svg { /* three dots */ } },
    label: "More options",                       // names a trigger that shows only an icon
    placement: DropdownMenuPlacement::Top,       // Bottom (the default) or Top; it flips when there is no room
    onopenchange: move |open: bool| more_open.set(open),   // hears every open and close
    DropdownMenuItem { label: "Pin" }
    DropdownMenuItem { label: "Mute" }
}"#;

pub fn demo() -> Element {
    rsx! { DropdownMenuDemo {} }
}

/// An actions menu with a disabled item, separators and a submenu, and an icon-only menu that opens above.
#[component]
fn DropdownMenuDemo() -> Element {
    let mut chose = use_signal(|| "nothing yet".to_string());
    let mut pick = move |what: &str| chose.set(what.to_string());
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", style: "margin: 0;", "Open a menu by click, Enter, Space or the down arrow. Type a letter to jump to an item; Escape puts focus back on the button." }
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-4); padding-block: var(--space-4);",
                DropdownMenu { id: "actions-menu", trigger: rsx! { "Actions" },
                    DropdownMenuItem { label: "Edit", onselect: move |_| pick("Edit") }
                    DropdownMenuItem { label: "Duplicate", onselect: move |_| pick("Duplicate") }
                    DropdownMenuItem { label: "Archive", disabled: true }
                    DropdownMenuSeparator {}
                    DropdownMenuSub { label: "Share",
                        DropdownMenuItem { label: "Email", onselect: move |_| pick("Email") }
                        DropdownMenuItem { label: "Copy link", onselect: move |_| pick("Copy link") }
                        DropdownMenuItem { label: "Message", onselect: move |_| pick("Message") }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem { label: "Delete", onselect: move |_| pick("Delete") }
                }
                DropdownMenu { id: "more-menu", label: "More options", placement: DropdownMenuPlacement::Top,
                    trigger: rsx! {
                        svg { view_box: "0 0 16 16", width: "16", height: "16", "aria-hidden": "true", "focusable": "false",
                            circle { cx: "3", cy: "8", r: "1.5", fill: "currentColor" }
                            circle { cx: "8", cy: "8", r: "1.5", fill: "currentColor" }
                            circle { cx: "13", cy: "8", r: "1.5", fill: "currentColor" }
                        }
                    },
                    DropdownMenuItem { label: "Pin", onselect: move |_| pick("Pin") }
                    DropdownMenuItem { label: "Mute", onselect: move |_| pick("Mute") }
                }
            }
            p { id: "actions-menu-chose", style: "margin: 0;", role: "status", "Chose: {chose}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_menu_button_that_matches_its_example() {
        let html = render_at("/elements/dropdown-menu");
        assert!(html.contains(r#"<div class="dropdown-menu dropdown-menu--bottom" id="actions-menu" data-state="closed">"#), "{html}");
        assert!(html.contains(r#"aria-haspopup="menu" aria-expanded="false" aria-controls="actions-menu-menu""#), "{html}");
        assert!(html.contains(r#"role="menu" aria-labelledby="actions-menu-trigger""#), "{html}");
        assert!(html.contains(r#"class="dropdown-menu dropdown-menu--top" id="more-menu""#) && html.contains(r#"aria-label="More options""#), "{html}");
        assert!(html.contains(r#"aria-controls="actions-menu-menu-item-3-menu""#), "the submenu: {html}");
        for text in ["DropdownMenu {", "trigger: rsx!", "DropdownMenuItem {", "disabled: true", "DropdownMenuSub {", "label:", "DropdownMenuPlacement::Top", "onopenchange"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
