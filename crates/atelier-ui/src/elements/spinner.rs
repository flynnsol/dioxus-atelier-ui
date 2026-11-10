use dioxus::prelude::*;

/// A loading indicator. It is a `role="status"` live region, so the `label` (visually hidden, "Loading" by
/// default) is announced; the ring itself is decorative. It sizes with the text around it and stops spinning
/// for prefers-reduced-motion.
#[component]
pub fn Spinner(#[props(into, default = "Loading".to_string())] label: String) -> Element {
    rsx! {
        span { class: "spinner", role: "status",
            span { class: "spinner-ring", aria_hidden: "true" }
            span { class: "sr-only", "{label}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn is_a_status_with_a_default_loading_label_read_by_screen_readers() {
        fn app() -> Element {
            rsx! { Spinner {} }
        }
        let html = render(app);
        assert!(html.contains(r#"role="status""#) && html.contains(r#"class="spinner""#), "{html}");
        assert!(html.contains(r#"<span class="sr-only">Loading</span>"#), "{html}");
    }

    #[test]
    fn the_label_can_be_changed_and_the_ring_is_hidden_from_assistive_tech() {
        fn app() -> Element {
            rsx! { Spinner { label: "Saving your changes" } }
        }
        let html = render(app);
        assert!(html.contains("Saving your changes") && !html.contains("Loading"), "{html}");
        assert!(html.contains(r#"class="spinner-ring" aria-hidden="true""#), "{html}");
    }

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn the_ring_is_drawn_from_tokens_and_spins() {
        let ring = declarations(".spinner-ring");
        assert!(ring.contains("var(--color-border)") && ring.contains("var(--color-accent-text)"), "{ring}");
        assert!(ring.contains("animation: spinner-spin"), "{ring}");
        assert!(COMPONENTS_SRC.contains("@keyframes spinner-spin"));
    }

    #[test]
    fn the_ring_stops_spinning_for_reduced_motion() {
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .find(|b| b.contains(".spinner-ring"))
            .expect("a reduced-motion rule for the spinner");
        assert!(reduced.contains("animation: none"), "{reduced}");
    }
}
