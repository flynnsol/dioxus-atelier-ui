use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"aria-label="Checkout steps""#;

pub const SNIPPET: &str = r#"let mut current = use_signal(|| 1usize);
Stepper {
    label: "Checkout steps",                 // names the ol
    current: current(),                     // aria-current="step"; earlier steps are done
    steps: vec![
        Step::new("Account"),
        Step::new("Shipping").description("Where it goes"),
        Step::new("Gift note").optional(),  // marked "Optional"
        Step::new("Review"),
    ],
    onselect: move |i: usize| current.set(i),   // done steps become 44px buttons that go back
    orientation: StepperOrientation::Horizontal, // a row from 48rem, stacked on a phone
}
// Each title is followed by a hidden "completed", "current" or "upcoming";
// the marker is a check mark, a filled number or a hollow number."#;

/// The demo's steps, shared by its two steppers.
fn steps() -> Vec<Step> {
    vec![
        Step::new("Account").description("Sign in or create one"),
        Step::new("Shipping").description("Where it goes"),
        Step::new("Gift note").optional(),
        Step::new("Review").description("Check and pay"),
    ]
}

pub fn demo() -> Element {
    rsx! { StepperDemo {} }
}

/// A checkout that Back and Next move through; done steps can be chosen to go back. A vertical copy follows along.
#[component]
fn StepperDemo() -> Element {
    let mut current = use_signal(|| 1usize);
    let last = steps().len();
    rsx! {
        div { style: "display: grid; gap: var(--space-6);",
            div { id: "stepper-demo",
                Stepper { label: "Checkout steps", current: current(), steps: steps(), onselect: move |i: usize| current.set(i) }
            }
            div { class: "element-row",
                Button { id: "stepper-back", size: ButtonSize::Small, variant: ButtonVariant::Ghost, disabled: current() == 0, onclick: move |_| current -= 1, "Back" }
                Button { id: "stepper-next", size: ButtonSize::Small, disabled: current() >= last, onclick: move |_| current += 1, "Next" }
                p { id: "stepper-status", class: "muted", style: "margin: 0;", aria_live: "polite",
                    if current() >= last { "All steps done" } else { "Step {current() + 1} of {last}" }
                }
            }
            div { id: "stepper-vertical", style: "max-width: 24rem;",
                Stepper { label: "Checkout steps, listed", current: current(), steps: steps(), orientation: StepperOrientation::Vertical }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_a_stepper_on_its_second_step_like_its_example() {
        let html = render_at("/elements/stepper");
        assert!(html.contains(r#"<ol class="stepper stepper--horizontal" aria-label="Checkout steps">"#), "{html}");
        assert!(html.contains(r#"<ol class="stepper stepper--vertical" aria-label="Checkout steps, listed">"#), "{html}");
        assert_eq!(html.matches(r#"aria-current="step""#).count(), 2, "one per stepper: {html}");
        assert_eq!(html.matches(r#"class="stepper-target">"#).count(), 8, "{html}");
        assert_eq!(html.matches(r#"<button type="button" class="stepper-target">"#).count(), 1, "only the done step of the first: {html}");
        assert!(html.contains(">Step 2 of 4<"), "{html}");
        for text in ["Stepper {", "Step::new", ".description(", ".optional()", "onselect:", "current:", "StepperOrientation::"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
