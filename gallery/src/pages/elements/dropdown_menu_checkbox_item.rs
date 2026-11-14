use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="view-menu""#;

pub const SNIPPET: &str = r#"let mut toolbar = use_signal(|| true);
let mut wrap = use_signal(|| false);
DropdownMenu { trigger: rsx! { "View" },
    DropdownMenuCheckboxItem {
        label: "Toolbar",
        checked: toolbar(),                                  // aria-checked, and a tick when on
        keep_open: true,                                     // stays open to change several in a row
        oncheckedchange: move |on: bool| toolbar.set(on),    // the new state; the owner keeps it
    }
    DropdownMenuCheckboxItem { label: "Word wrap", checked: wrap(), keep_open: true, oncheckedchange: move |on: bool| wrap.set(on) }
    DropdownMenuCheckboxItem { label: "Minimap", checked: false, disabled: true }
}"#;

pub fn demo() -> Element {
    rsx! { DropdownMenuCheckboxItemDemo {} }
}

/// A view menu of settings that stays open while they are switched, and what is shown.
#[component]
fn DropdownMenuCheckboxItemDemo() -> Element {
    let mut toolbar = use_signal(|| true);
    let mut status = use_signal(|| false);
    let mut numbers = use_signal(|| true);
    let mut wrap = use_signal(|| false);
    let on: Vec<&str> = [("toolbar", toolbar()), ("status bar", status()), ("line numbers", numbers()), ("word wrap", wrap())]
        .into_iter()
        .filter(|(_, on)| *on)
        .map(|(name, _)| name)
        .collect();
    let shown = if on.is_empty() { "nothing".to_string() } else { on.join(", ") };
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", style: "margin: 0;", "Space or Enter switches a setting; the menu stays open so you can switch several, then Escape closes it." }
            div { style: "padding-block: var(--space-4);",
                DropdownMenu { id: "view-menu", trigger: rsx! { "View" },
                    DropdownMenuCheckboxItem { label: "Toolbar", checked: toolbar(), keep_open: true, oncheckedchange: move |v: bool| toolbar.set(v) }
                    DropdownMenuCheckboxItem { label: "Status bar", checked: status(), keep_open: true, oncheckedchange: move |v: bool| status.set(v) }
                    DropdownMenuCheckboxItem { label: "Line numbers", checked: numbers(), keep_open: true, oncheckedchange: move |v: bool| numbers.set(v) }
                    DropdownMenuCheckboxItem { label: "Word wrap", checked: wrap(), keep_open: true, oncheckedchange: move |v: bool| wrap.set(v) }
                    DropdownMenuCheckboxItem { label: "Minimap", checked: false, disabled: true }
                }
            }
            p { id: "view-menu-shown", style: "margin: 0;", role: "status", "Showing: {shown}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_checkbox_items_with_their_states() {
        let html = render_at("/elements/dropdown-menu-checkbox-item");
        assert!(html.contains(r#"id="view-menu""#), "{html}");
        assert_eq!(html.matches(r#"role="menuitemcheckbox""#).count(), 5, "{html}");
        assert_eq!(html.matches(r#"aria-checked="true""#).count(), 2, "{html}");
        assert!(html.contains("Showing: toolbar, line numbers"), "{html}");
        for text in ["DropdownMenuCheckboxItem {", "checked:", "keep_open: true", "oncheckedchange:", "disabled: true"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
