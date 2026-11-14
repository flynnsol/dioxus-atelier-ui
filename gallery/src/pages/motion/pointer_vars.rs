use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="tilt card""#;

pub const SNIPPET: &str = r#"PointerVars { class: "spotlight card",
    h3 { "Spotlight" }
    p { "A soft glow follows the cursor inside the card." }
}

PointerVars { class: "pointer-zone",
    div { class: "tilt card",
        h3 { "Tilt" }
        p { "Leans toward the pointer." }
    }
}

PointerVars { class: "pointer-zone",
    button { class: "btn btn--primary magnet", r#type: "button", "Magnetic button" }
}"#;

pub fn demo() -> Element {
    rsx! { PointerEffects {} }
}

/// Spotlight, tilt and magnet. One example covers all three, in the page's Code section.
#[component]
fn PointerEffects() -> Element {
    rsx! {
        div {
            p { class: "muted", "Move the cursor over each one. They need a mouse or trackpad and stay still under reduced motion." }
            div { class: "grid-3",
                div { class: "pointer-demo",
                    PointerVars { class: "spotlight card",
                        h3 { "Spotlight" }
                        p { class: "muted", "A soft glow follows the cursor inside the card." }
                    }
                }
                div { class: "pointer-demo",
                    div { class: "demo-zone",
                        PointerVars { class: "pointer-zone",
                            div { class: "tilt card",
                                h3 { "Tilt" }
                                p { class: "muted", "Leans toward the pointer." }
                            }
                        }
                    }
                }
                div { class: "pointer-demo",
                    div { class: "demo-zone",
                        PointerVars { class: "pointer-zone",
                            button { class: "btn btn--primary magnet", r#type: "button", "Magnetic button" }
                        }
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
    fn the_pointer_vars_page_shows_each_effect_once_with_one_example_for_each() {
        let html = render_at("/motion/pointer-vars");
        for live in [r#"class="spotlight card""#, r#"class="tilt card""#, r#"class="btn btn--primary magnet""#] {
            assert_eq!(html.matches(live).count(), 1, "{live}");
        }
        // One example for all three, in the page's Code section.
        assert_eq!(html.matches(r#"<pre class="code" tabindex="0" aria-label="Code example">"#).count(), 1, "{html}");
    }

    #[test]
    fn the_pointer_vars_example_covers_spotlight_tilt_and_magnet() {
        let code = super::SNIPPET;
        for marker in [r#"class: "spotlight card""#, r#"class: "tilt card""#, r#"class: "btn btn--primary magnet""#] {
            assert!(code.contains(marker), "missing {marker}: {code}");
        }
    }
}
