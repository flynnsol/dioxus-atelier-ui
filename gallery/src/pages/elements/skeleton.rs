use atelier_ui::elements::Skeleton;
use atelier_ui::elements::SkeletonShape;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="skeleton"#;

pub const SNIPPET: &str = r#"div { aria_busy: "true",          // the region announces the wait
    Skeleton { shape: SkeletonShape::Circle }
    Skeleton { width: "60%" }        // a line of text
    Skeleton { shape: SkeletonShape::Block, height: "6rem" }
}"#;

pub fn demo() -> Element {
    rsx! { SkeletonDemo {} }
}

#[component]
fn SkeletonDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Hidden from screen readers; it holds still for reduced motion." }
            div { aria_busy: "true", style: "display: grid; gap: var(--space-2); max-width: 24rem;",
                Skeleton { shape: SkeletonShape::Circle }
                Skeleton { width: "60%" }
                Skeleton {}
                Skeleton { shape: SkeletonShape::Block, height: "6rem" }
            }
        }
    }
}
