//! The Motion pages: one module per component, each with its demo, its code example and its marker.

use super::{page, Page};
use atelier_ui::prelude::*;
use dioxus::prelude::*;

pub mod count_up;
pub mod pointer_vars;
pub mod reveal;

/// Every Motion page, in registry order. Its demo, snippet and marker come from the component's module.
pub const PAGES: &[Page] = &[
    page!("count-up", count_up),
    page!("reveal", reveal),
    page!("pointer-vars", pointer_vars),
];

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

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    fn count(html: &str, needle: &str) -> usize {
        html.matches(needle).count()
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
}
