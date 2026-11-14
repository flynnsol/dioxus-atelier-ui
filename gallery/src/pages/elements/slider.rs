use atelier_ui::elements::Slider;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"type="range""#;

pub const SNIPPET: &str = r#"let mut volume = use_signal(|| 40.0);
Slider {
    value: volume(),
    label: "Volume",
    step: 5.0,                          // min 0 and max 100 by default
    onchange: move |v| volume.set(v),   // arrows step, Home/End jump to the ends
}"#;

pub fn demo() -> Element {
    rsx! { SliderDemo {} }
}

#[component]
fn SliderDemo() -> Element {
    let mut volume = use_signal(|| 40.0);
    rsx! {
        div {
            p { class: "muted", "A native range input named by its label. Arrow keys step, Home and End jump to the ends." }
            div { style: "display: grid; gap: var(--space-4); max-width: 24rem;",
                Slider { value: volume(), label: "Volume", step: 5.0, onchange: move |v| volume.set(v) }
                Slider { value: 70.0, label: "Locked", disabled: true }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_demonstrates_a_slider_that_matches_its_example() {
        let html = render_at("/elements/slider");
        assert!(html.contains(r#"<span class="slider-label">Volume</span>"#), "{html}");
        assert!(html.contains(r#"type="range""#) && html.contains(r#"step="5""#), "{html}");
        for text in ["Slider {", "label: \"Volume\"", "step: 5.0", "onchange"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
