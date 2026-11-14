use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = "drawer--sheet";

pub const SNIPPET: &str = r#"let mut open = use_signal(|| false);
Button { onclick: move |_| open.set(true), "Share" }
Sheet {
    open: open(),
    onclose: move |_| open.set(false),   // Escape, the backdrop, the close button or a drag down
    label: "Share",                      // the visible heading and the accessible name
    div { style: "display: grid; gap: var(--space-2);",
        Button { onclick: move |_| { copy(); open.set(false); }, "Copy link" }
        Button { "Email" }
    }
}   // from the bottom, with rounded top corners and a 44px handle to drag it closed"#;

pub fn demo() -> Element {
    rsx! { SheetDemo {} }
}

/// A share sheet: a short list of actions at the bottom of the screen, and what the last one did.
#[component]
fn SheetDemo() -> Element {
    let mut open = use_signal(|| false);
    let mut picked = use_signal(|| None::<&'static str>);
    rsx! {
        div {
            p { class: "muted", "It rises from the bottom with rounded top corners. On touch, drag its 44px handle down to close it. It suits a few quick choices on a phone." }
            div { class: "element-row",
                Button { variant: ButtonVariant::Primary, onclick: move |_| open.set(true), "Share this page" }
                p { class: "field-hint", id: "sheet-picked", role: "status", style: "margin: 0;",
                    if let Some(action) = picked() { "Chose {action}." } else { "Nothing chosen yet." }
                }
            }
            Sheet { open: open(), onclose: move |_| open.set(false), label: "Share",
                div { style: "display: grid; gap: var(--space-2); padding-block-end: var(--space-4);",
                    for action in ["Copy link", "Email", "Embed"] {
                        Button { key: "{action}", variant: ButtonVariant::Secondary, onclick: move |_| { picked.set(Some(action)); open.set(false); }, "{action}" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_a_sheet_with_its_actions() {
        let demo = demo_html("sheet");
        assert!(demo.contains(r#"<dialog class="drawer drawer--bottom drawer--sheet""#), "{demo}");
        for action in ["Copy link", "Email", "Embed"] {
            assert!(demo.contains(&format!(">{action}</button>")), "no {action}: {demo}");
        }
        assert!(demo.contains(r#"id="sheet-picked""#), "the demo shows what the sheet did: {demo}");
        assert!(!demo.contains("drawer--end") && !demo.contains("From Start"), "{demo}");
        for text in ["Sheet {", "onclose", "label: \"Share\""] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
