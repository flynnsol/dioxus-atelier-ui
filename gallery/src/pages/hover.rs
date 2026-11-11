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
                "{Hover::ALL.len()} effects, one per role. They only apply on devices that hover, and anything that moves is off under reduced motion."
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
                        RoleAndDemo { hover }
                        Code { snippet: snippets::hover(hover) }
                    }
                }
            }
        }
    }
}

/// Each registry slug under `/hover/` and the effect it shows. The tests tie every Hover entry to a row here.
const EFFECTS: [(&str, Hover); 11] = [
    ("arrow", Hover::Arrow),
    ("underline", Hover::Underline),
    ("roll-text", Hover::Roll),
    ("zoom", Hover::Zoom),
    ("icon-pop", Hover::IconPop),
    ("glow", Hover::Glow),
    ("shine", Hover::Shine),
    ("row", Hover::Row),
    ("spotlight", Hover::Spotlight),
    ("tilt", Hover::Tilt),
    ("magnet", Hover::Magnet),
];

/// The effect at `/hover/<slug>`, by registry slug.
pub fn effect(slug: &str) -> Option<Hover> {
    EFFECTS.iter().find(|(s, _)| *s == slug).map(|(_, hover)| *hover)
}

/// The live demo and code for a hover effect's own page: the same demo and code as its cell on the Hover page.
pub fn demo(slug: &str) -> Option<super::Demo> {
    let hover = effect(slug)?;
    let view = rsx! { RoleAndDemo { hover } };
    Some(super::Demo { view, code: snippets::hover(hover) })
}

/// The role an effect is for and its live demo, shared by its cell on the Hover page and its own page.
#[component]
fn RoleAndDemo(hover: Hover) -> Element {
    rsx! {
        p { class: "muted", "For: {hover.role()}" }
        div { class: "hover-demo", Demo { hover } }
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

    /// Kept apart from `EFFECTS` on purpose: each slug's effect-specific class, from `Hover::class`.
    const EXPECTED: [(&str, &str); 11] = [
        ("arrow", "btn--arrow"),
        ("underline", "link-draw"),
        ("roll-text", "btn--roll"),
        ("zoom", "zoom-frame"),
        ("icon-pop", "icon-pop"),
        ("glow", "glow"),
        ("shine", "btn--shine"),
        ("row", "row-hover"),
        ("spotlight", "spotlight"),
        ("tilt", "tilt"),
        ("magnet", "magnet"),
    ];

    #[test]
    fn each_slug_resolves_to_the_effect_named_for_it() {
        let entries: Vec<_> = all().iter().filter(|e| e.category == Category::Hover).collect();
        assert_eq!(entries.len(), EXPECTED.len());
        for (slug, class) in EXPECTED {
            let entry = entries.iter().find(|e| e.slug == slug).unwrap_or_else(|| panic!("no entry {slug}"));
            let hover = super::effect(slug).unwrap_or_else(|| panic!("{slug} has no effect"));
            assert!(hover.class().split_whitespace().any(|c| c == class), "{slug} resolves to {hover:?}, not the {class} effect");
            // The entry is named after its variant, except `RollText`, the component that `Hover::Roll` styles.
            let debug = format!("{hover:?}");
            let expected = if debug == "Roll" { "RollText" } else { debug.as_str() };
            assert_eq!(entry.name, expected, "{slug}");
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
            let (demo, rest) = demo.split_once(r#"class="component-page-code""#).unwrap_or_else(|| panic!("{} has no code", entry.name));
            assert!(demo.contains(r#"class="component-page-demo-fill""#), "{}: the demo does not fill its slot: {demo}", entry.name);
            let pre = r#"<pre class="code" tabindex="0" aria-label="Code example">"#;
            let code = rest.split_once(pre).unwrap_or_else(|| panic!("{}: the code is not a keyboard-scrollable region", entry.name)).1;
            let code = code.split_once("</pre>").unwrap_or_else(|| panic!("{}: the code block is not closed", entry.name)).0;
            let (_, specific) = EXPECTED.iter().find(|(s, _)| *s == entry.slug).unwrap_or_else(|| panic!("{} is not in EXPECTED", entry.slug));
            // Every class of the effect, and its effect-specific one above all, is in the demo and the code.
            for class in hover.class().split_whitespace().chain([*specific]) {
                assert!(demo.contains(class), "{}: the demo has no {class}: {demo}", entry.name);
                assert!(code.contains(class), "{}: the code does not show {class}: {code}", entry.name);
            }
        }
    }
}
