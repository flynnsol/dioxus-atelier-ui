//! Two menus side by side: which model answers, and how hard it thinks.

use dioxus::prelude::*;

use super::select::{Select, SelectOption};

/// A choice in a [`ModelSelector`] menu: a model, or a level of effort.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelOption {
    /// The value `onmodel` or `oneffort` receives (`"sonnet"`, `"high"`).
    pub id: String,
    /// What the reader sees ("Sonnet", "High").
    pub label: String,
    /// A line under the label in the open list ("Fast and capable"), if any.
    pub description: Option<String>,
}

impl ModelOption {
    /// A choice with `id` and `label` and no description.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), description: None }
    }

    /// Adds the line shown under the label in the open list.
    pub fn describe(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// The usual efforts: Low, Medium and High (ids `low`, `medium`, `high`), each with a line on what it costs.
pub fn default_efforts() -> Vec<ModelOption> {
    vec![
        ModelOption::new("low", "Low").describe("Answers quickly"),
        ModelOption::new("medium", "Medium").describe("Thinks a little first"),
        ModelOption::new("high", "High").describe("Thinks longest, for hard problems"),
    ]
}

/// The [`Select`] options for `choices`, their descriptions shown in the list.
pub(crate) fn select_options(choices: &[ModelOption]) -> Vec<SelectOption> {
    choices
        .iter()
        .map(|c| {
            let option = SelectOption::new(c.id.clone(), c.label.clone());
            match &c.description {
                Some(d) => option.describe(d.clone()),
                None => option,
            }
        })
        .collect()
}

/// A model menu and an effort menu, such as `ModelSelector { models, model: model(), onmodel: move |m| model.set(m),
/// effort: effort(), oneffort: move |e| effort.set(e) }`.
///
/// Each is a library [`Select`] (the WAI-ARIA select-only combobox: arrows, Home, End, type-ahead, Escape; a sheet
/// at the bottom of a phone screen) with a visible label, `model_label` ("Model") and `effort_label` ("Effort"), and
/// each option's description under its label in the open list. Controlled: `model` and `effort` are the chosen ids,
/// and `onmodel` and `oneffort` receive the new ones. `efforts` defaults to [`default_efforts`]; an empty list leaves
/// the effort menu out. `disabled` turns both off (while a reply streams, say). The two sit in a row, named as a
/// group by `label` ("Model settings"), and wrap onto two lines on a narrow screen. Colours come from tokens.
#[component]
pub fn ModelSelector(
    models: Vec<ModelOption>,
    #[props(into)] model: String,
    #[props(default)] onmodel: EventHandler<String>,
    #[props(default = default_efforts())] efforts: Vec<ModelOption>,
    #[props(into, default)] effort: String,
    #[props(default)] oneffort: EventHandler<String>,
    #[props(default)] disabled: bool,
    #[props(into, default = "Model".to_string())] model_label: String,
    #[props(into, default = "Effort".to_string())] effort_label: String,
    #[props(into, default = "Model settings".to_string())] label: String,
    #[props(default)] id: String,
) -> Element {
    let base = if id.is_empty() { format!("model-selector-{}", dioxus::core::current_scope_id().0) } else { id };
    rsx! {
        div { class: "model-selector", id: "{base}", role: "group", aria_label: "{label}",
            div { class: "model-selector-field",
                label { class: "model-selector-label", r#for: "{base}-model", "{model_label}" }
                Select {
                    id: "{base}-model",
                    class: "model-selector-select",
                    options: select_options(&models),
                    value: model,
                    disabled,
                    oninput: move |v| onmodel.call(v),
                }
            }
            if !efforts.is_empty() {
                div { class: "model-selector-field",
                    label { class: "model-selector-label", r#for: "{base}-effort", "{effort_label}" }
                    Select {
                        id: "{base}-effort",
                        class: "model-selector-select",
                        options: select_options(&efforts),
                        value: effort,
                        disabled,
                        oninput: move |v| oneffort.call(v),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    fn models() -> Vec<ModelOption> {
        vec![ModelOption::new("opus", "Opus").describe("Most capable"), ModelOption::new("haiku", "Haiku")]
    }

    #[test]
    fn choices_become_select_options_with_their_descriptions() {
        let options = select_options(&models());
        assert_eq!(options[0], SelectOption::new("opus", "Opus").describe("Most capable"));
        assert_eq!(options[1].description, None);
        assert!(select_options(&[]).is_empty());
        let efforts: Vec<String> = default_efforts().into_iter().map(|e| e.id).collect();
        assert_eq!(efforts, ["low", "medium", "high"]);
    }

    #[test]
    fn it_is_a_named_group_of_two_labelled_menus_showing_the_chosen_ones() {
        fn app() -> Element {
            rsx! { ModelSelector { id: "ms", models: models(), model: "opus", effort: "high" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<div class="model-selector" id="ms" role="group" aria-label="Model settings">"#), "{html}");
        assert!(html.contains(r#"<label class="model-selector-label" for="ms-model">Model</label>"#), "{html}");
        assert!(html.contains(r#"<label class="model-selector-label" for="ms-effort">Effort</label>"#), "{html}");
        assert!(html.contains(r#"<div class="dropdown model-selector-select">"#), "{html}");
        assert!(html.contains(r#"id="ms-model" type="button" role="combobox""#) && html.contains(r#"id="ms-effort" type="button" role="combobox""#), "{html}");
        assert!(html.contains(r#"<span class="dropdown-label">Opus</span>"#) && html.contains(r#"<span class="dropdown-label">High</span>"#), "{html}");
        assert!(
            html.contains(r#"<span class="dropdown-option-text"><span class="dropdown-option-label" id="ms-model-option-0-label">Opus</span><span class="dropdown-option-description" id="ms-model-option-0-description">Most capable</span></span>"#),
            "{html}"
        );
        assert!(html.contains(r#"<span class="dropdown-option-label">Haiku</span><span class="dropdown-check""#), "no description, no wrapper: {html}");
        assert!(html.contains(r#"<span class="dropdown-option-description" id="ms-effort-option-2-description">Thinks longest, for hard problems</span>"#), "{html}");
    }

    #[test]
    fn disabled_turns_both_off_and_no_efforts_leaves_one_menu() {
        fn app() -> Element {
            rsx! { ModelSelector { id: "d", models: models(), model: "haiku", efforts: vec![], disabled: true, model_label: "Model to use" } }
        }
        let html = render(app);
        assert_eq!(html.matches(r#"role="combobox""#).count(), 1, "{html}");
        assert!(html.contains(">Model to use</label>") && !html.contains("Effort"), "{html}");
        assert!(html.contains(r#"aria-expanded="false" aria-controls="d-model-list" disabled="true""#), "{html}");
    }

    /// The lengths the selector may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 1] = [
        "48rem", // the library's breakpoint, from which the lists drop down from their buttons
    ];

    #[test]
    fn it_is_drawn_from_tokens_and_wraps_on_a_phone() {
        crate::styles::css::assert_tokens_only("ModelSelector", &OWN_LENGTHS);
        let css = crate::styles::css_section("ModelSelector");
        assert!(crate::styles::css::rule(css, ".model-selector").contains("flex-wrap: wrap"), "{css}");
        assert!(css.contains(".model-selector .dropdown-list"), "the lists are wide enough for their descriptions: {css}");
        assert!(crate::styles::COMPONENTS_SRC.contains(".dropdown-option-description {"), "the Select styles the descriptions");
    }
}
