use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="code-block""#;

pub const SNIPPET: &str = r#"CodeBlock { language: "Rust", code: "let total = price * qty;" }   // the code region is named "Rust code"
// In rsx a literal brace is written twice: code: "fn main() {{}}"
CodeBlock { language: "Shell", label: "Install command", code: "cargo add atelier-ui" }
// The copy button reads Copied for two seconds and a live region announces it."#;

pub fn demo() -> Element {
    rsx! { CodeBlockDemo {} }
}

/// Two code blocks.
#[component]
fn CodeBlockDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "After a copy the button reads Copied for two seconds and a screen reader hears it; the code itself is a tab stop, so the arrow keys scroll a long line." }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
                CodeBlock { language: "Rust", code: "fn main() {{\n    println!(\"Hello from Atelier\");\n}}" }
                CodeBlock { language: "Shell", label: "Install command", code: "cargo add atelier-ui" }
            }
        }
    }
}
