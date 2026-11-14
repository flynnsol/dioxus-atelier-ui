use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"aria-label="Resize Folders" aria-valuenow="30" aria-valuemin="20" aria-valuemax="45""#;

pub const SNIPPET: &str = r#"let mut sizes = use_signal(|| vec![30.0, 70.0]);   // kept by you; nothing is stored for you
Resizable { sizes: sizes(), onchange: move |next| sizes.set(next),
    ResizablePanel { label: "Folders", min_size: 20.0, max_size: 45.0, /* … */ }   // the handle: "Resize Folders"
    ResizablePanel { label: "Messages", min_size: 40.0, /* … */ }
}
Button { onclick: move |_| sizes.set(vec![30.0, 70.0]), "Reset" }"#;

pub fn demo() -> Element {
    rsx! { ResizablePanelDemo {} }
}

/// The two sizes we start from.
const START: [f64; 2] = [30.0, 70.0];

/// Two panels with limits, their sizes kept by the page and shown under them, and a reset.
#[component]
fn ResizablePanelDemo() -> Element {
    let mut sizes = use_signal(|| START.to_vec());
    let shown = sizes().iter().map(|s| format!("{}%", s.round())).collect::<Vec<_>>().join(" and ");
    rsx! {
        div { class: "resizable-demo",
            p { class: "muted", "Folders keeps between 20% and 45% of the width, Messages at least 40%. The page keeps the sizes." }
            Resizable { id: "mail-split", sizes: sizes(), onchange: move |next| sizes.set(next),
                ResizablePanel { label: "Folders", min_size: 20.0, max_size: 45.0,
                    div { class: "resizable-demo-pane",
                        p { class: "resizable-demo-pane-title", "Folders" }
                        p { class: "muted", "Inbox, Archive, Sent" }
                    }
                }
                ResizablePanel { label: "Messages", min_size: 40.0,
                    div { class: "resizable-demo-pane",
                        p { class: "resizable-demo-pane-title", "Messages" }
                        p { class: "muted", "The list grows as Folders gives way." }
                    }
                }
            }
            div { class: "resizable-demo-row",
                p { id: "mail-split-sizes", "Folders and Messages: {shown}" }
                Button { variant: ButtonVariant::Secondary, onclick: move |_| sizes.set(START.to_vec()), "Reset" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::demo_html;

    #[test]
    fn its_demo_shows_the_panels_limits_on_their_handle_and_the_sizes_kept_by_the_page() {
        let demo = demo_html("resizable-panel");
        assert!(demo.contains(r#"<div class="resizable-panel" id="mail-split-panel-0" style="--resizable-size: 30;">"#), "{demo}");
        assert!(demo.contains("Folders and Messages: 30% and 70%"), "{demo}");
        for text in ["ResizablePanel {", "label:", "min_size:", "max_size:", "sizes:", "onchange:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
