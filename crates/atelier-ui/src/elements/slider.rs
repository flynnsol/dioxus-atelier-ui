use dioxus::prelude::*;

/// A slider for picking a number in a range. Controlled: pass `value` and update it from `onchange`, which
/// receives the new number as the thumb moves.
///
/// It is a native `<input type="range">` inside a `<label>`, so the visible `label` is its accessible name,
/// and the browser supplies the keyboard (arrows and Page Up/Down step, Home and End jump to the ends) and
/// reports the value to assistive technology. `value` is clamped into `min..=max`; `max` at or below `min`
/// falls back to `min + 100`. The current value is shown beside the label unless `show_value` is false.
/// The input is a 44px-tall target, the filled part of the track follows the value, and the thumb's
/// press feedback holds still for prefers-reduced-motion.
#[component]
pub fn Slider(
    value: f64,
    #[props(into)] label: String,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    #[props(default)] id: String,
    #[props(default)] disabled: bool,
    #[props(default = true)] show_value: bool,
    #[props(default)] onchange: EventHandler<f64>,
) -> Element {
    let max = if max > min { max } else { min + 100.0 };
    let step = if step > 0.0 { step } else { 1.0 };
    let value = if value.is_nan() { min } else { value.clamp(min, max) };
    let fill = ((value - min) / (max - min) * 10_000.0).round() / 100.0;
    rsx! {
        label { class: "slider",
            span { class: "slider-header",
                span { class: "slider-label", "{label}" }
                if show_value {
                    span { class: "slider-value", aria_hidden: "true", "{value}" }
                }
            }
            input {
                id: if id.is_empty() { None } else { Some(id.clone()) },
                class: "slider-input",
                r#type: "range",
                min: "{min}",
                max: "{max}",
                step: "{step}",
                value: "{value}",
                style: "--slider-fill: {fill}%;",
                disabled: if disabled { Some("true") } else { None },
                oninput: move |event| {
                    if let Ok(next) = event.value().parse::<f64>() {
                        onchange.call(next.clamp(min, max));
                    }
                },
            }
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
    fn renders_a_native_range_input_named_by_its_visible_label() {
        fn app() -> Element {
            rsx! { Slider { value: 40.0, label: "Volume" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<label class="slider""#), "the label wraps the input, naming it: {html}");
        assert!(html.contains(r#"<span class="slider-label">Volume</span>"#), "{html}");
        assert!(html.contains(r#"type="range""#) && html.contains(r#"class="slider-input""#), "{html}");
        assert!(html.contains(r#"min="0""#) && html.contains(r#"max="100""#) && html.contains(r#"step="1""#), "{html}");
        assert!(html.contains(r#"value="40""#) && html.contains("--slider-fill: 40%;"), "{html}");
        assert!(!html.contains("aria-label") && !html.contains("disabled"), "{html}");
    }

    #[test]
    fn shows_the_current_value_beside_the_label_unless_asked_not_to() {
        fn shown() -> Element {
            rsx! { Slider { value: 7.0, label: "Rating", min: 1.0, max: 10.0 } }
        }
        fn hidden() -> Element {
            rsx! { Slider { value: 7.0, label: "Rating", show_value: false } }
        }
        let shown = render(shown);
        assert!(shown.contains(r#"<span class="slider-value" aria-hidden="true">7</span>"#), "{shown}");
        assert!(!render(hidden).contains("slider-value"));
    }

    #[test]
    fn the_value_is_clamped_and_the_fill_is_read_against_the_range() {
        fn app() -> Element {
            rsx! {
                Slider { value: 15.0, label: "A", min: 10.0, max: 20.0, step: 0.5 }
                Slider { value: 250.0, label: "B" }
                Slider { value: -3.0, label: "C" }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"step="0.5""#) && html.contains("--slider-fill: 50%;"), "{html}");
        assert!(html.contains(r#"value="100""#) && html.contains("--slider-fill: 100%;"), "{html}");
        assert!(html.contains(r#"value="0""#) && html.contains("--slider-fill: 0%;"), "{html}");
    }

    #[test]
    fn a_disabled_slider_is_really_disabled_and_an_id_is_written_only_when_given() {
        fn app() -> Element {
            rsx! { Slider { value: 30.0, label: "Locked", id: "lock", disabled: true } }
        }
        let html = render(app);
        assert!(html.contains("disabled") && html.contains(r#"id="lock""#), "{html}");
        fn plain() -> Element {
            rsx! { Slider { value: 30.0, label: "Plain" } }
        }
        assert!(!render(plain).contains("id="));
    }

    #[test]
    fn it_is_a_44px_target_drawn_from_tokens() {
        let input = declarations(".slider-input");
        assert!(input.contains("min-height: 44px") || input.contains("height: 44px"), "{input}");
        let track = declarations(".slider-input::-webkit-slider-runnable-track");
        assert!(track.contains("var(--color-accent)") && track.contains("var(--color-surface-alt)"), "{track}");
        assert!(track.contains("var(--slider-fill"), "the fill follows the value: {track}");
        let thumb = declarations(".slider-input::-moz-range-thumb");
        assert!(thumb.contains("var(--color-accent)"), "{thumb}");
        for rule in [".slider", ".slider-input", ".slider-input::-webkit-slider-runnable-track", ".slider-input::-moz-range-thumb"] {
            assert!(!declarations(rule).contains('#'), "colours come from tokens in {rule}");
        }
        assert!(COMPONENTS_SRC.contains(".slider-input:focus-visible"), "a visible focus ring");
    }

    #[test]
    fn the_thumb_feedback_holds_still_for_reduced_motion() {
        assert!(declarations(".slider-input::-webkit-slider-thumb").contains("transition: transform"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .find(|b| b.contains(".slider-input"))
            .expect("a reduced-motion rule for the slider");
        assert!(reduced.contains("transition: none"), "{reduced}");
    }
}
