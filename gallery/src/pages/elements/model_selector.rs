use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<div class="model-selector" id="model-selector-demo" role="group""#;

pub const SNIPPET: &str = r#"let mut model = use_signal(|| "sonnet".to_string());
let mut effort = use_signal(|| "medium".to_string());

ModelSelector {
    models: vec![
        ModelOption::new("opus", "Opus").describe("Most capable, for hard problems"),
        ModelOption::new("sonnet", "Sonnet").describe("Fast and capable"),
        ModelOption::new("haiku", "Haiku").describe("Fastest, for quick answers"),
    ],
    model: model(),
    onmodel: move |id| model.set(id),
    efforts: default_efforts(),   // Low, Medium, High; or your own ModelOptions; vec![] for none
    effort: effort(),
    oneffort: move |id| effort.set(id),
    disabled: false,              // true while a reply streams
}"#;

pub(crate) fn demo_models() -> Vec<ModelOption> {
    vec![
        ModelOption::new("opus", "Opus").describe("Most capable, for hard problems"),
        ModelOption::new("sonnet", "Sonnet").describe("Fast and capable"),
        ModelOption::new("haiku", "Haiku").describe("Fastest, for quick answers"),
    ]
}

pub fn demo() -> Element {
    rsx! { ModelSelectorDemo {} }
}

/// Both menus, controlled, with what they chose said back underneath.
#[component]
fn ModelSelectorDemo() -> Element {
    let mut model = use_signal(|| "sonnet".to_string());
    let mut effort = use_signal(|| "medium".to_string());
    let name = demo_models().into_iter().find(|m| m.id == model()).map(|m| m.label).unwrap_or_default();
    rsx! {
        // Room under the menus for an open list, which the demo frame would otherwise clip.
        div { style: "display: grid; gap: var(--space-3); align-content: start; min-height: 18rem;",
            ModelSelector {
                id: "model-selector-demo",
                models: demo_models(),
                model: model(),
                onmodel: move |id| model.set(id),
                effort: effort(),
                oneffort: move |id| effort.set(id),
            }
            p { class: "muted", id: "model-selector-choice", style: "margin: 0;", "Replies use {name} at {effort} effort." }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_both_menus_like_its_example() {
        let html = render_at("/elements/model-selector");
        assert!(html.contains(r#"<span class="dropdown-label">Sonnet</span>"#) && html.contains(r#"<span class="dropdown-label">Medium</span>"#), "{html}");
        assert!(html.contains(">Replies use Sonnet at medium effort.</p>"), "{html}");
        for text in ["ModelSelector {", "ModelOption::new(", ".describe(", "models:", "model:", "onmodel:", "efforts:", "effort:", "oneffort:", "disabled:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
