use super::Demo;
use crate::code::Code;
use crate::snippets;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

const STATS: [(i64, &str); 3] = [
    (12500, "downloads"),
    (48, "components"),
    (99, "accessibility score"),
];
const SPEEDS: [(RevealSpeed, &str); 3] = [
    (RevealSpeed::Slow, "Slow · 1100ms"),
    (RevealSpeed::Normal, "Normal · 700ms"),
    (RevealSpeed::Fast, "Fast · 300ms"),
];
const CARDS: [(&str, &str); 3] = [
    ("Reveal", "Fades and rises once when scrolled into view."),
    (
        "Stagger",
        "Siblings enter one after another through an index.",
    ),
    (
        "Reduced motion",
        "Everything is visible at once when motion is off.",
    ),
];

/// Motion primitives, live. Each animated section has its own "Replay" button that restarts only that section.
#[component]
pub fn Motion() -> Element {
    let mut count_run = use_signal(|| 0u32);
    let mut reveal_run = use_signal(|| 0u32);
    rsx! {
        section { class: "section container",
            span { class: "pill", "Motion" }
            h1 { class: "page-title", "Motion primitives" }
            p { class: "hero-lede",
                "CSS does the motion and Rust decides when. Under reduced motion everything shows at once."
            }
            div { class: "motion-controls", MotionStatus {} }
        }
        section { class: "container section-tight",
            div { class: "demo-head",
                h2 { class: "section-title", "Count-up" }
                button { class: "btn", r#type: "button", aria_label: "Replay the count-up", onclick: move |_| count_run += 1, "Replay" }
            }
            CountUpStats { round: count_run() }
            Code { snippet: snippets::COUNT_UP }
        }
        section { class: "container section-tight",
            div { class: "demo-head",
                h2 { class: "section-title", "Reveal" }
                button { class: "btn", r#type: "button", aria_label: "Replay the reveal", onclick: move |_| reveal_run += 1, "Replay" }
            }
            RevealRows { round: reveal_run() }
            Code { snippet: snippets::REVEAL }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Pointer effects" }
            PointerEffects { spotlight_code: true }
        }
    }
}

/// The live demo and code for a motion primitive's own page, by registry slug.
pub fn demo(slug: &str) -> Option<Demo> {
    let (view, code) = match slug {
        "count-up" => (rsx! { CountUpDemo {} }, snippets::COUNT_UP),
        "reveal" => (rsx! { RevealDemo {} }, snippets::REVEAL),
        // Spotlight is the page's code example; tilt and magnet show theirs under them.
        "pointer-vars" => (rsx! { PointerEffects { spotlight_code: false } }, snippets::SPOTLIGHT),
        _ => return None,
    };
    Some(Demo { view, code })
}

/// Says whether the system asks for reduced motion, so a still demo is not mistaken for a broken one.
#[component]
fn MotionStatus() -> Element {
    let mut reduced = use_signal(|| false);
    // Asked after mount, in the browser only.
    use_effect(move || reduced.set(prefers_reduced_motion()));
    rsx! {
        span { class: "pill", "data-testid": "motion-status",
            if reduced() { "Reduced motion: on (nothing will animate)" } else { "Reduced motion: off" }
        }
    }
}

#[component]
fn CountUpDemo() -> Element {
    let mut run = use_signal(|| 0u32);
    rsx! {
        div { class: "demo-head",
            MotionStatus {}
            button { class: "btn", r#type: "button", aria_label: "Replay the count-up", onclick: move |_| run += 1, "Replay" }
        }
        CountUpStats { round: run() }
    }
}

#[component]
fn RevealDemo() -> Element {
    let mut run = use_signal(|| 0u32);
    rsx! {
        div { class: "demo-head",
            MotionStatus {}
            button { class: "btn", r#type: "button", aria_label: "Replay the reveal", onclick: move |_| run += 1, "Replay" }
        }
        RevealRows { round: run() }
    }
}

/// A new `round` remounts the numbers, so Replay starts them from zero without touching the other sections.
#[component]
fn CountUpStats(round: u32) -> Element {
    rsx! {
        p { class: "muted", "Demo numbers, counted up from zero once they scroll into view." }
        for round in [round] {
            div { key: "{round}", class: "grid-3",
                for (target, label) in STATS {
                    div { key: "{label}",
                        CountUp { target }
                        p { class: "muted", "{label}" }
                    }
                }
            }
        }
    }
}

#[component]
fn RevealRows(round: u32) -> Element {
    rsx! {
        p { class: "muted", "Three speeds. Slow and Fast change the fade and the gap between cards." }
        for round in [round] {
            div { key: "{round}",
                for (speed, label) in SPEEDS {
                    div { key: "{label}", class: "reveal-row",
                        h3 { class: "reveal-row-label", "{label}" }
                        div { class: "grid-3",
                            for (i, (title, text)) in CARDS.into_iter().enumerate() {
                                Reveal { key: "{title}", index: i as u32, speed,
                                    article { class: "card",
                                        h3 { "{title}" }
                                        p { class: "muted", "{text}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Spotlight, tilt and magnet, each with its code under it (spotlight's only when the page does not show it already).
#[component]
fn PointerEffects(spotlight_code: bool) -> Element {
    rsx! {
        div {
            p { class: "muted", "Move the cursor over each one. They need a mouse or trackpad and stay still under reduced motion." }
            div { class: "grid-3",
                div { class: "pointer-demo",
                    PointerVars { class: "spotlight card",
                        h3 { "Spotlight" }
                        p { class: "muted", "A soft glow follows the cursor inside the card." }
                    }
                    if spotlight_code {
                        Code { snippet: snippets::SPOTLIGHT }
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
                    Code { snippet: snippets::TILT }
                }
                div { class: "pointer-demo",
                    div { class: "demo-zone",
                        PointerVars { class: "pointer-zone",
                            button { class: "btn btn--primary magnet", r#type: "button", "Magnetic button" }
                        }
                    }
                    Code { snippet: snippets::MAGNET }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::Category;
    use crate::testing::render_at;

    fn count(html: &str, needle: &str) -> usize {
        html.matches(needle).count()
    }

    #[test]
    fn every_motion_component_has_its_own_page_with_a_demo_and_its_code() {
        for entry in crate::registry::all().iter().filter(|e| e.category == Category::Motion) {
            let html = render_at(&entry.route().to_string());
            assert_eq!(count(&html, "<h1"), 1, "{}", entry.name);
            assert!(html.contains(&format!(">{}</h1>", entry.name)), "{}: {html}", entry.name);
            let demo = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{} has no demo", entry.name));
            let code = demo.split(r#"class="component-page-code""#).nth(1).unwrap_or_else(|| panic!("{} has no code", entry.name));
            assert!(code.contains(&format!("{} {{", entry.name)), "{}: the code does not use it: {code}", entry.name);
            assert!(code.contains(r#"<pre class="code" tabindex="0" aria-label="Code example">"#), "{}: the code is not a keyboard-scrollable region", entry.name);
            let demo = demo.split(r#"class="component-page-code""#).next().unwrap();
            assert!(demo.contains(r#"class="component-page-demo-fill""#), "{}: the demo does not fill its slot", entry.name);
            let marker = match entry.slug {
                "count-up" => "data-target",
                "reveal" => "reveal--slow",
                "pointer-vars" => r#"class="tilt card""#,
                other => panic!("no demo marker for the motion component {other}"),
            };
            assert!(demo.contains(marker), "{}: the demo has no {marker}: {demo}", entry.name);
        }
    }

    #[test]
    fn each_animated_motion_page_has_one_replay_button_and_the_reduced_motion_status() {
        for (path, label) in [("/motion/count-up", "Replay the count-up"), ("/motion/reveal", "Replay the reveal")] {
            let html = render_at(path);
            assert_eq!(count(&html, &format!(r#"aria-label="{label}""#)), 1, "{path}");
            assert_eq!(count(&html, ">Replay<"), 1, "{path}");
            assert_eq!(count(&html, r#"data-testid="motion-status""#), 1, "{path}");
            assert!(html.contains("Reduced motion: off"), "{path}");
        }
    }

    #[test]
    fn the_count_up_and_reveal_pages_show_only_their_own_demo() {
        let count_up = render_at("/motion/count-up");
        assert_eq!(count(&count_up, "data-target"), 3);
        assert!(!count_up.contains("reveal--slow"));
        let reveal = render_at("/motion/reveal");
        assert_eq!(count(&reveal, "reveal--slow"), 3);
        assert_eq!(count(&reveal, "reveal--fast"), 3);
        assert_eq!(count(&reveal, "data-target"), 0);
    }

    #[test]
    fn the_pointer_vars_page_shows_each_effect_once_with_one_example_for_each() {
        let html = render_at("/motion/pointer-vars");
        for live in [r#"class="spotlight card""#, r#"class="tilt card""#, r#"class="btn btn--primary magnet""#] {
            assert_eq!(count(&html, live), 1, "{live}");
        }
        // Spotlight is the page's code example; tilt and magnet keep theirs under them.
        assert_eq!(count(&html, r#"<pre class="code" tabindex="0" aria-label="Code example">"#), 3, "{html}");
    }
}
