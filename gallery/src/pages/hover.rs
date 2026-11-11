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

/// The effect at `/hover/<slug>`, by registry slug.
pub fn effect(slug: &str) -> Option<Hover> {
    Some(match slug {
        "arrow" => Hover::Arrow,
        "underline" => Hover::Underline,
        "roll-text" => Hover::Roll,
        "zoom" => Hover::Zoom,
        "icon-pop" => Hover::IconPop,
        "glow" => Hover::Glow,
        "shine" => Hover::Shine,
        "row" => Hover::Row,
        "spotlight" => Hover::Spotlight,
        "tilt" => Hover::Tilt,
        "magnet" => Hover::Magnet,
        _ => return None,
    })
}

/// The live demo and code for a hover effect's own page: the same demo and code as its cell on the Hover page.
pub fn demo(slug: &str) -> Option<super::Demo> {
    let hover = effect(slug)?;
    let view = rsx! {
        p { class: "muted", "For: {hover.role()}" }
        div { class: "hover-demo", Demo { hover } }
    };
    Some(super::Demo { view, code: snippets::hover(hover) })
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

#[cfg(test)]
mod tests {
    use crate::registry::{all, Category};
    use crate::testing::render_at;
    use atelier_ui::prelude::*;

    #[test]
    fn every_hover_effect_is_a_registry_entry() {
        let entries: Vec<_> = all().iter().filter(|e| e.category == Category::Hover).collect();
        assert_eq!(entries.len(), Hover::ALL.len(), "{entries:?}");
        for hover in Hover::ALL {
            assert!(entries.iter().any(|e| super::effect(e.slug) == Some(hover)), "{hover:?} has no entry");
        }
    }

    #[test]
    fn every_hover_entry_has_its_own_page_with_its_demo_and_code() {
        for entry in all().iter().filter(|e| e.category == Category::Hover) {
            let hover = super::effect(entry.slug).unwrap_or_else(|| panic!("{} has no effect", entry.slug));
            let html = render_at(&entry.route().to_string());
            assert_eq!(html.matches("<h1").count(), 1, "{}", entry.name);
            assert!(html.contains(&format!(">{}</h1>", entry.name)), "{}: {html}", entry.name);
            let demo = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{} has no demo", entry.name));
            let (demo, code) = demo.split_once(r#"class="component-page-code""#).unwrap_or_else(|| panic!("{} has no code", entry.name));
            assert!(demo.contains(r#"class="component-page-demo-fill""#), "{}: the demo does not fill its slot: {demo}", entry.name);
            // The effect's own class (the last one, e.g. `glow` in `card glow`) is in the demo and the code.
            let class = hover.class().split_whitespace().last().unwrap();
            assert!(demo.contains(class), "{}: the demo has no {class}: {demo}", entry.name);
            assert!(code.contains(r#"<pre class="code" tabindex="0" aria-label="Code example">"#), "{}: the code is not a keyboard-scrollable region", entry.name);
            assert!(code.contains(class), "{}: the code does not show {class}: {code}", entry.name);
        }
    }
}
