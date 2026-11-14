use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="message-menu""#;

pub const SNIPPET: &str = r#"let mut folder = use_signal(|| "Inbox");
DropdownMenu { trigger: rsx! { "Message" },
    DropdownMenuSub { label: "Move to",           // a menuitem with aria-haspopup="menu"
        for f in ["Inbox", "Archive", "Trash"] {
            DropdownMenuRadioItem { label: f, checked: folder() == f, onselect: move |_| folder.set(f) }
        }
    }   // Right, Enter or a click opens it at its first item; Left or Escape goes back
    DropdownMenuSub { label: "Label",
        DropdownMenuItem { label: "Work" }
        DropdownMenuItem { label: "Travel", disabled: true }
    }
    DropdownMenuItem { label: "Snooze" }
}   // beside its item from 48rem, in place under it on a phone; one level deep"#;

pub fn demo() -> Element {
    rsx! { DropdownMenuSubDemo {} }
}

/// A message menu with two submenus: the folder to move it to, and labels.
#[component]
fn DropdownMenuSubDemo() -> Element {
    let mut folder = use_signal(|| "Inbox");
    let mut label = use_signal(|| "none");
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", style: "margin: 0;", "Rest the pointer on Move to, or press the right arrow on it, to open its submenu. Left or Escape goes back to it." }
            div { style: "padding-block: var(--space-4);",
                DropdownMenu { id: "message-menu", trigger: rsx! { "Message" },
                    DropdownMenuSub { label: "Move to",
                        for f in ["Inbox", "Archive", "Trash"] {
                            DropdownMenuRadioItem { key: "{f}", label: f, checked: folder() == f, onselect: move |_| folder.set(f) }
                        }
                    }
                    DropdownMenuSub { label: "Label",
                        DropdownMenuItem { label: "Work", onselect: move |_| label.set("Work") }
                        DropdownMenuItem { label: "Personal", onselect: move |_| label.set("Personal") }
                        DropdownMenuItem { label: "Travel", disabled: true }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem { label: "Snooze" }
                    DropdownMenuItem { label: "Mark as read" }
                }
            }
            p { id: "message-menu-state", style: "margin: 0;", role: "status", "In {folder}, labelled {label}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_two_closed_submenus() {
        let html = render_at("/elements/dropdown-menu-sub");
        assert!(html.contains(r#"id="message-menu""#), "{html}");
        assert_eq!(html.matches(r#"aria-haspopup="menu" aria-expanded="false" aria-controls="message-menu-menu-item-"#).count(), 2, "{html}");
        assert!(html.contains(r#"id="message-menu-menu-item-0-menu" role="menu" aria-labelledby="message-menu-menu-item-0""#), "{html}");
        for text in ["DropdownMenuSub {", "label:", "DropdownMenuRadioItem {"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
