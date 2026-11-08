use crate::code::Code;
use crate::snippets;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// Every hover effect with the role it is meant for. Use one effect per role, three or more per page.
#[component]
pub fn HoverPage() -> Element {
    rsx! {
        section { class: "section container",
            span { class: "pill", "Hover" }
            h1 { class: "page-title", "Hover effects" }
            p { class: "hero-lede",
                "Eleven effects, one per role. They only apply on devices that hover, and anything that moves is off under reduced motion."
            }
        }
        section { class: "container section-tight",
            div { class: "hover-grid",
                for hover in Hover::ALL {
                    div { class: "hover-cell", key: "{hover.number()}",
                        div { class: "hover-cell-head",
                            span { class: "pill", "{hover.number()}" }
                            h3 { "{hover:?}" }
                        }
                        p { class: "muted", "{hover.role()}" }
                        div { class: "hover-demo", Demo { hover } }
                        Code { snippet: snippets::hover(hover) }
                    }
                }
            }
        }
    }
}

#[component]
fn Demo(hover: Hover) -> Element {
    match hover {
        Hover::Arrow => rsx! {
            button { class: hover.class(), r#type: "button", "Get started" Arrow {} }
        },
        Hover::Underline => rsx! {
            a { class: hover.class(), href: "#main", "Read the docs" }
        },
        Hover::Roll => rsx! {
            button { class: hover.class(), r#type: "button", RollText { text: "Join the list" } }
        },
        Hover::Zoom => rsx! {
            div { class: hover.class(), div { class: "zoom-target demo-image" } }
        },
        Hover::IconPop => rsx! {
            span { class: hover.class(), aria_hidden: "true", "★" }
        },
        Hover::Glow => rsx! {
            article { class: hover.class(), p { "An information card." } }
        },
        Hover::Shine => rsx! {
            button { class: hover.class(), r#type: "button", "Shine" }
        },
        Hover::Row => rsx! {
            ul { class: "row-list",
                for name in ["Tokens", "Motion", "Widgets"] {
                    li { key: "{name}", class: hover.class(),
                        span { "{name}" }
                        span { class: "row-chevron", aria_hidden: "true", "→" }
                    }
                }
            }
        },
        Hover::Spotlight => rsx! {
            PointerVars { class: hover.class(), p { "Move over this card." } }
        },
        Hover::Tilt => rsx! {
            PointerVars { class: "pointer-zone",
                div { class: "{hover.class()} card", p { "Leans toward the pointer." } }
            }
        },
        Hover::Magnet => rsx! {
            PointerVars { class: "pointer-zone",
                button { class: "btn {hover.class()}", r#type: "button", "Magnetic" }
            }
        },
    }
}
