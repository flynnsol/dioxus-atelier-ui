use dioxus::prelude::*;

/// A progress bar, `role="progressbar"`. Give it a `value` (out of `max`, 100 by default) and it fills to
/// match and reports `aria-valuenow`; leave `value` unset and it is indeterminate: no value is reported and a
/// bar sweeps across, holding still for prefers-reduced-motion. `label` is its accessible name.
///
/// A `value` that is not finite (NaN or an infinity) is treated as unset, so the bar is indeterminate. A
/// `max` that is not finite or not above zero falls back to 100.
#[component]
pub fn Progress(
    value: Option<f64>,
    #[props(default = 100.0)] max: f64,
    #[props(into, default = "Progress".to_string())] label: String,
) -> Element {
    let max = if max.is_finite() && max > 0.0 { max } else { 100.0 };
    let now = value.filter(|v| v.is_finite()).map(|v| v.clamp(0.0, max));
    let class = if now.is_some() { "progress" } else { "progress progress--indeterminate" };
    let style = now.map(|v| format!("width: {}%;", (v / max * 10_000.0).round() / 100.0));
    rsx! {
        div {
            class,
            role: "progressbar",
            aria_label: label,
            aria_valuemin: "0",
            aria_valuemax: "{max}",
            aria_valuenow: now.map(|v| v.to_string()),
            div { class: "progress-bar", style }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn a_determinate_bar_reports_its_value_and_fills_to_match() {
        fn app() -> Element {
            rsx! { Progress { value: 40.0, label: "Uploading" } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="progress""#) && html.contains(r#"role="progressbar""#), "{html}");
        assert!(html.contains(r#"aria-label="Uploading""#), "{html}");
        assert!(html.contains(r#"aria-valuemin="0""#) && html.contains(r#"aria-valuemax="100""#), "{html}");
        assert!(html.contains(r#"aria-valuenow="40""#), "{html}");
        assert!(html.contains(r#"class="progress-bar""#) && html.contains("width: 40%;"), "{html}");
    }

    #[test]
    fn the_value_is_read_against_max_and_clamped() {
        fn app() -> Element {
            rsx! {
                Progress { value: 3.0, max: 4.0 }
                Progress { value: 12.0, max: 10.0 }
                Progress { value: -5.0 }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"aria-valuemax="4""#) && html.contains("width: 75%;"), "{html}");
        assert!(html.contains(r#"aria-valuenow="10""#) && html.contains("width: 100%;"), "{html}");
        assert!(html.contains(r#"aria-valuenow="0""#) && html.contains("width: 0%;"), "{html}");
    }

    #[test]
    fn without_a_value_it_is_indeterminate_and_reports_no_value() {
        fn app() -> Element {
            rsx! { Progress {} }
        }
        let html = render(app);
        assert!(html.contains(r#"class="progress progress--indeterminate""#), "{html}");
        assert!(html.contains(r#"role="progressbar""#) && html.contains(r#"aria-label="Progress""#), "{html}");
        assert!(!html.contains("aria-valuenow") && !html.contains("width:"), "{html}");
    }

    #[test]
    fn a_value_that_is_not_finite_is_indeterminate() {
        fn nan() -> Element {
            rsx! { Progress { value: f64::NAN } }
        }
        fn inf() -> Element {
            rsx! { Progress { value: f64::INFINITY } }
        }
        fn neg_inf() -> Element {
            rsx! { Progress { value: f64::NEG_INFINITY } }
        }
        for app in [nan, inf, neg_inf] {
            let html = render(app);
            assert!(html.contains(r#"class="progress progress--indeterminate""#), "{html}");
            assert!(!html.contains("aria-valuenow") && !html.contains("width:"), "{html}");
            assert!(!html.contains("NaN") && !html.contains("inf"), "{html}");
        }
    }

    #[test]
    fn a_max_that_is_not_finite_or_not_above_zero_falls_back_to_100() {
        fn nan() -> Element {
            rsx! { Progress { value: 40.0, max: f64::NAN } }
        }
        fn inf() -> Element {
            rsx! { Progress { value: 40.0, max: f64::INFINITY } }
        }
        fn neg_inf() -> Element {
            rsx! { Progress { value: 40.0, max: f64::NEG_INFINITY } }
        }
        fn zero() -> Element {
            rsx! { Progress { value: 40.0, max: 0.0 } }
        }
        fn negative() -> Element {
            rsx! { Progress { value: 40.0, max: -3.0 } }
        }
        for app in [nan, inf, neg_inf, zero, negative] {
            let html = render(app);
            assert!(html.contains(r#"aria-valuemax="100""#), "{html}");
            assert!(html.contains(r#"aria-valuenow="40""#) && html.contains("width: 40%;"), "{html}");
            assert!(!html.contains("NaN") && !html.contains("inf"), "{html}");
        }
    }

    #[test]
    fn the_bar_is_drawn_from_tokens_and_the_indeterminate_one_sweeps() {
        assert!(declarations(".progress").contains("var(--color-surface-alt)"));
        assert!(declarations(".progress-bar").contains("var(--color-accent)"));
        let sweep = declarations(".progress--indeterminate .progress-bar");
        assert!(sweep.contains("animation: progress-sweep"), "{sweep}");
        assert!(COMPONENTS_SRC.contains("@keyframes progress-sweep"));
    }

    #[test]
    fn the_sweep_holds_still_for_reduced_motion() {
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .find(|b| b.contains(".progress"))
            .expect("a reduced-motion rule for the progress bar");
        assert!(reduced.contains("animation: none"), "{reduced}");
    }
}
