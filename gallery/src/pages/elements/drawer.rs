use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<dialog class="drawer drawer--end""#;

pub const SNIPPET: &str = r#"let mut side = use_signal(|| None);   // which edge is open, if any
Button { onclick: move |_| side.set(Some(DrawerSide::Start)), "From Start" }   // and End, Top, Bottom
Drawer {
    open: side().is_some(),                 // the single source of truth
    onclose: move |_| side.set(None),       // Escape, the backdrop, the close button or a drag
    side: side().unwrap_or_default(),       // DrawerSide::Start, End (default), DrawerSide::Top or DrawerSide::Bottom
    label: "Filters",                       // the visible heading and the accessible name
    p { "Narrow the list." }
}   // Start and End follow the writing direction; the slide is off under reduced motion"#;

pub fn demo() -> Element {
    rsx! { DrawerDemo {} }
}

/// One drawer that opens from whichever edge's button was pressed.
#[component]
fn DrawerDemo() -> Element {
    let mut drawer_side = use_signal(|| None::<DrawerSide>);
    rsx! {
        div {
            p { class: "muted", "It is built on the native dialog: focus stays inside, and Escape, the backdrop and the close button close it. Start and End follow the writing direction; the slide is off under reduced motion." }
            div { style: "display: flex; flex-wrap: wrap; gap: var(--space-3);",
                for (side, name) in [(DrawerSide::Start, "Start"), (DrawerSide::End, "End"), (DrawerSide::Top, "Top"), (DrawerSide::Bottom, "Bottom")] {
                    Button { key: "{name}", onclick: move |_| drawer_side.set(Some(side)), "From {name}" }
                }
            }
            Drawer {
                open: drawer_side().is_some(),
                onclose: move |_| drawer_side.set(None),
                side: drawer_side().unwrap_or_default(),
                label: "Filters",
                p { "Narrow the list, then close the panel." }
                Button { onclick: move |_| drawer_side.set(None), "Done" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_a_drawer_from_each_edge() {
        let demo = demo_html("drawer");
        assert!(demo.contains(r#"<dialog class="drawer drawer--end""#), "{demo}");
        for side in ["Start", "End", "Top", "Bottom"] {
            assert!(demo.contains(&format!(">From {side}</button>")), "no {side} button: {demo}");
        }
        assert!(!demo.contains("drawer--sheet"), "{demo}");
        for text in ["Drawer {", "DrawerSide::Start", "DrawerSide::Top", "DrawerSide::Bottom", "onclose", "label"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
