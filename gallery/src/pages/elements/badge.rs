use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="pill pill--success""#;

pub const SNIPPET: &str = r#"Badge { "Draft" }                                    // outline is the default fill
Badge { tone: BadgeTone::Accent, "New" }
Badge { fill: BadgeFill::Soft, "Archived" }
Badge { tone: BadgeTone::Accent, fill: BadgeFill::Soft, "Beta" }
Badge { fill: BadgeFill::Solid, "Live" }
Badge { tone: BadgeTone::Accent, fill: BadgeFill::Solid, "Featured" }
Badge { tone: BadgeTone::Success, "Paid" }              // also Warning, Danger and Info, in every fill
Badge { tone: BadgeTone::Danger, fill: BadgeFill::Solid, "Failed" }
Badge { size: BadgeSize::Small, "Small" }               // Medium is the default; also Large

// A leading dot or icon is decoration: the words say the status.
Badge { tone: BadgeTone::Success, fill: BadgeFill::Soft, dot: true, "Online" }
Badge { tone: BadgeTone::Warning, dot: true, "Away" }
Badge { icon: rsx! { svg { /* a decorative pin */ } }, "Pinned" }

// A remove button: native, so Enter and Space press it; a small cross with a 44px hit area.
let mut tags = use_signal(|| vec!["Rust", "Dioxus", "WebAssembly"]);
for tag in tags() {
    Badge {
        key: "{tag}",
        fill: BadgeFill::Soft,
        removable: true,
        remove_label: "Remove {tag}",                   // say which badge it removes
        onremove: move |_| tags.write().retain(|t| *t != tag),
        "{tag}"
    }
}"#;

/// After a removal the pressed button is gone: focus the next remove button, or Reset when none is left. Two frames,
/// so the browser has laid out what the render wrote.
const FOCUS_NEXT: &str = "requestAnimationFrame(() => requestAnimationFrame(() => (document.querySelector('#badge-demo-tags .pill-remove') || document.getElementById('badge-demo-reset'))?.focus()))";

/// The tags the removable row starts with.
const TAGS: [&str; 3] = ["Rust", "Dioxus", "WebAssembly"];

pub fn demo() -> Element {
    rsx! { BadgesDemo {} }
}

/// A small pin, decorative: the badge hides it.
fn pin() -> Element {
    rsx! {
        svg { view_box: "0 0 16 16", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round",
            path { d: "M6 2h4l-.5 4 2.5 2v1H4V8l2.5-2zM8 9v5" }
        }
    }
}

#[component]
fn BadgesDemo() -> Element {
    let mut tags = use_signal(|| TAGS.to_vec());
    let mut said = use_signal(String::new);
    // Set by a removal; the effect below runs once the row has re-rendered without the pressed button (and with
    // Reset after the last one), so focus goes to an element that exists rather than racing the render.
    let mut refocus = use_signal(|| false);
    use_effect(move || {
        let _ = tags.read().len();
        if *refocus.peek() {
            refocus.set(false);
            document::eval(FOCUS_NEXT);
        }
    });
    rsx! {
        div {
            div { class: "element-row",
                Badge { "Draft" }
                Badge { tone: BadgeTone::Accent, "New" }
                Badge { fill: BadgeFill::Soft, "Archived" }
                Badge { tone: BadgeTone::Accent, fill: BadgeFill::Soft, "Beta" }
                Badge { fill: BadgeFill::Solid, "Live" }
                Badge { tone: BadgeTone::Accent, fill: BadgeFill::Solid, "Featured" }
            }
            div { class: "element-row",
                Badge { tone: BadgeTone::Success, "Paid" }
                Badge { tone: BadgeTone::Warning, fill: BadgeFill::Soft, "Pending" }
                Badge { tone: BadgeTone::Danger, fill: BadgeFill::Solid, "Failed" }
                Badge { tone: BadgeTone::Info, fill: BadgeFill::Soft, "Beta" }
            }
            div { class: "element-row",
                Badge { size: BadgeSize::Small, "Small" }
                Badge { "Medium" }
                Badge { size: BadgeSize::Large, tone: BadgeTone::Accent, "Large" }
            }
            div { class: "element-row", id: "badge-demo-parts",
                Badge { tone: BadgeTone::Success, fill: BadgeFill::Soft, dot: true, "Online" }
                Badge { tone: BadgeTone::Warning, dot: true, "Away" }
                Badge { icon: pin(), "Pinned" }
            }
            div { class: "element-row", id: "badge-demo-tags",
                for tag in tags() {
                    Badge {
                        key: "{tag}",
                        fill: BadgeFill::Soft,
                        removable: true,
                        remove_label: "Remove {tag}",
                        onremove: move |_| {
                            refocus.set(true);
                            tags.write().retain(|t| *t != tag);
                            said.set(format!("Removed {tag}."));
                        },
                        "{tag}"
                    }
                }
                if tags().len() < TAGS.len() {
                    Button {
                        id: "badge-demo-reset",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Small,
                        onclick: move |_| {
                            tags.set(TAGS.to_vec());
                            said.set(String::new());
                        },
                        "Reset tags"
                    }
                }
            }
            p { id: "badge-demo-said", class: "muted", role: "status", "{said}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn the_demo_shows_dots_an_icon_and_named_remove_buttons() {
        let html = render_at("/elements/badge");
        assert_eq!(html.matches(r#"class="pill-dot""#).count(), 2, "{html}");
        assert_eq!(html.matches(r#"class="pill-icon""#).count(), 1, "{html}");
        for tag in super::TAGS {
            assert!(html.contains(&format!(r#"aria-label="Remove {tag}""#)), "{tag}: {html}");
            assert!(super::SNIPPET.contains(tag), "the example leaves out {tag}");
        }
        for word in ["Online", "Away", "Pinned"] {
            assert!(html.contains(word) && super::SNIPPET.contains(word), "{word}");
        }
        assert!(!html.contains("badge-demo-reset"), "nothing to reset until a tag is removed");
    }
}
