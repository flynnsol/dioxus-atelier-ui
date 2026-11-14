use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = "type-specimen";

pub const SNIPPET: &str = r#"// Fullstack apps (no static page head) add the fonts from the app:
fn Head() -> Element {
    rsx! {
        Fonts {}   // Space Grotesk 700 and Inter 400 and 600, shown at once in a fallback (font-display: swap)
    }
}

// Then use them through the tokens:
p { style: "font-family: var(--font-display)", "Space Grotesk display" }
p { style: "font-family: var(--font-body)", "Body text in Inter" }"#;

pub fn demo() -> Element {
    rsx! { TypeSpecimen {} }
}

#[component]
fn TypeSpecimen() -> Element {
    rsx! {
        div { class: "card type-specimen",
            p { class: "type-display", "Space Grotesk display" }
            p { class: "type-h2", "Heading two" }
            p { "Body text in Inter, set at the body size with a comfortable line height." }
            p { class: "muted", "Muted text for captions and supporting lines." }
        }
    }
}
