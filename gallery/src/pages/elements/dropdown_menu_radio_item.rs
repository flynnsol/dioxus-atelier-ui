use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="sort-menu""#;

pub const SNIPPET: &str = r#"let mut sort = use_signal(|| "Name");
DropdownMenu { trigger: rsx! { "Sort: {sort}" },
    DropdownMenuGroup { label: "Sort by",              // names the choices
        for by in ["Name", "Date modified", "Size"] {
            DropdownMenuRadioItem {
                label: by,
                checked: sort() == by,                 // aria-checked, and a dot on the chosen one
                onselect: move |_| sort.set(by),       // the owner keeps which one is chosen
            }
        }
    }
}"#;

pub fn demo() -> Element {
    rsx! { DropdownMenuRadioItemDemo {} }
}

/// A sort menu with two sets of choices, the field and the order, shown on its button.
#[component]
fn DropdownMenuRadioItemDemo() -> Element {
    let mut by = use_signal(|| "Name");
    let mut order = use_signal(|| "Ascending");
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", style: "margin: 0;", "One choice in each group. The button shows the current sort, and choosing closes the menu." }
            div { style: "padding-block: var(--space-4);",
                DropdownMenu { id: "sort-menu", trigger: rsx! { "Sort: {by}, {order}" },
                    DropdownMenuGroup { label: "Sort by",
                        for b in ["Name", "Date modified", "Size"] {
                            DropdownMenuRadioItem { key: "{b}", label: b, checked: by() == b, onselect: move |_| by.set(b) }
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuGroup { label: "Order",
                        for o in ["Ascending", "Descending"] {
                            DropdownMenuRadioItem { key: "{o}", label: o, checked: order() == o, onselect: move |_| order.set(o) }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_two_groups_of_radio_items_with_one_chosen_in_each() {
        let html = render_at("/elements/dropdown-menu-radio-item");
        assert!(html.contains(r#"id="sort-menu""#) && html.contains("Sort: Name, Ascending"), "{html}");
        assert_eq!(html.matches(r#"role="menuitemradio""#).count(), 5, "{html}");
        assert_eq!(html.matches(r#"aria-checked="true""#).count(), 2, "{html}");
        assert_eq!(html.matches(r#"role="group""#).count(), 2, "{html}");
        for text in ["DropdownMenuRadioItem {", "checked:", "onselect:", "DropdownMenuGroup {"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
