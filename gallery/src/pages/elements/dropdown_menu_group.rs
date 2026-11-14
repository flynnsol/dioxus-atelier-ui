use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="account-menu""#;

pub const SNIPPET: &str = r#"DropdownMenu { trigger: rsx! { "Account" },
    DropdownMenuGroup { label: "Workspace",     // role="group", named by its label
        DropdownMenuItem { label: "Settings" }
        DropdownMenuItem { label: "Members" }
    }
    DropdownMenuSeparator {}
    DropdownMenuGroup { label: "You",
        DropdownMenuItem { label: "Profile" }
        DropdownMenuItem { label: "Sign out" }
    }
}   // the arrow keys run through both groups as one list"#;

pub fn demo() -> Element {
    rsx! { DropdownMenuGroupDemo {} }
}

/// An account menu with a labelled group for the workspace and one for the person.
#[component]
fn DropdownMenuGroupDemo() -> Element {
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", style: "margin: 0;", "Each group has a small label that names it for a screen reader too. The arrow keys move through every group." }
            div { style: "padding-block: var(--space-4);",
                DropdownMenu { id: "account-menu", trigger: rsx! { "Account" },
                    DropdownMenuGroup { label: "Workspace",
                        DropdownMenuItem { label: "Settings" }
                        DropdownMenuItem { label: "Members" }
                        DropdownMenuItem { label: "Billing" }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuGroup { label: "You",
                        DropdownMenuItem { label: "Profile" }
                        DropdownMenuItem { label: "Sign out" }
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
    fn its_page_shows_labelled_groups() {
        let html = render_at("/elements/dropdown-menu-group");
        assert!(html.contains(r#"id="account-menu""#), "{html}");
        assert_eq!(html.matches(r#"class="dropdown-menu-group" role="group" aria-labelledby="account-menu-menu-group-"#).count(), 2, "{html}");
        assert!(html.contains(r#"aria-hidden="true">Workspace</div>"#) && html.contains(r#"aria-hidden="true">You</div>"#), "{html}");
        for text in ["DropdownMenuGroup {", "label:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
