use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="dropdown combobox""#;

/// The demo's code, abridged: its placeholders, hints and layout are left out.
pub const SNIPPET: &str = r#"let mut city = use_signal(String::new);
let mut tag = use_signal(String::new);
let cities = ["Amsterdam", "Berlin", "Bogotá", "Lagos", "Lima", "Lisbon", "London", "Osaka", "Oslo", "Seoul"]
    .map(|c| SelectOption::new(c.to_lowercase(), c))
    .to_vec();
Field {                                  // the label, hint and error, wired to the Combobox
    id: "combo-city",
    label: "City",
    control: FieldControl::Combobox,     // strict in a Field: only an option is a value
    options: cities,
    value: city(),
    oninput: move |v: String| city.set(v),   // an option's value, or "" once the input is emptied
}
label { id: "combo-tag-label", r#for: "combo-tag", "Tag" }
Combobox {
    id: "combo-tag",                     // the input's id, for the label
    label_id: "combo-tag-label",         // the label names the list too
    options: tags,
    free_text: true,                     // any text is a value; Enter keeps what was typed
    empty_label: "No such tag yet",      // shown, and announced, when nothing matches
    value: tag(),
    oninput: move |v: String| tag.set(v),
}
Combobox { id: "combo-team", aria_label: "Team", options: teams, value: "design", disabled: true }   // no visible label, so name it; skipped by Tab
let mut topics = use_signal(|| vec!["accessibility".to_string()]);
label { id: "combo-topics-label", r#for: "combo-topics", "Topics" }
Combobox {
    id: "combo-topics",
    label_id: "combo-topics-label",
    options: tags,
    multiple: true,                      // picks are chips; Enter or a click adds or removes, the list stays open
    values: topics(),
    onchange: move |v: Vec<String>| topics.set(v),   // Backspace in the empty input removes the last chip
}"#;

pub fn demo() -> Element {
    rsx! { ComboboxDemo {} }
}

fn options(labels: &[&str]) -> Vec<SelectOption> {
    labels.iter().map(|l| SelectOption::new(l.to_lowercase(), *l)).collect()
}

/// A strict city picker in a Field, a free-text tag box, and a disabled one, with the chosen values shown.
#[component]
fn ComboboxDemo() -> Element {
    let mut city = use_signal(String::new);
    let mut tag = use_signal(String::new);
    let mut topics = use_signal(|| vec!["accessibility".to_string()]);
    let cities = options(&["Amsterdam", "Berlin", "Bogotá", "Lagos", "Lima", "Lisbon", "London", "Osaka", "Oslo", "Seoul"]);
    let tags = options(&["Accessibility", "Bug", "Design", "Docs", "Motion", "Performance"]);
    let teams = options(&["Design", "Engineering"]);
    let shown = |v: String| if v.is_empty() { "nothing yet".to_string() } else { format!("“{v}”") };
    rsx! {
        div { style: "display: grid; gap: var(--space-6); max-width: 36rem;",
            p { class: "muted", "Type to narrow the list. Focus stays in the input, and the highlighted option is announced as you move." }
            Field {
                id: "combo-city",
                label: "City",
                control: FieldControl::Combobox,
                options: cities,
                placeholder: "Type a city",
                hint: "Type to narrow the list; the arrows move, Enter chooses and Escape closes.",
                value: city(),
                oninput: move |v: String| city.set(v),
            }
            div { style: "display: grid; gap: var(--space-2);",
                label { class: "field-label", id: "combo-tag-label", r#for: "combo-tag", "Tag" }
                Combobox {
                    id: "combo-tag",
                    label_id: "combo-tag-label",
                    options: tags.clone(),
                    free_text: true,
                    empty_label: "No such tag yet",
                    placeholder: "Pick or type a tag",
                    value: tag(),
                    oninput: move |v: String| tag.set(v),
                }
                p { class: "field-hint", "Any text will do: Enter keeps what you typed unless an option is highlighted." }
            }
            div { style: "display: grid; gap: var(--space-2);",
                span { class: "field-label", aria_hidden: "true", "Team (disabled)" }
                Combobox { id: "combo-team", aria_label: "Team", options: teams, value: "design", disabled: true }
            }
            div { style: "display: grid; gap: var(--space-2);",
                label { class: "field-label", id: "combo-topics-label", r#for: "combo-topics", "Topics" }
                Combobox {
                    id: "combo-topics",
                    label_id: "combo-topics-label",
                    options: tags,
                    multiple: true,
                    placeholder: "Add topics",
                    values: topics(),
                    onchange: move |v: Vec<String>| topics.set(v),
                }
                p { class: "field-hint", "Pick as many as you like; Backspace in the empty box removes the last." }
            }
            p { class: "muted", id: "combo-values", role: "status", "City: {shown(city())} · Tag: {shown(tag())} · Topics: {topics().join(\", \")}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_a_field_a_free_text_box_and_a_disabled_one_that_match_their_example() {
        let demo = demo_html("combobox");
        assert_eq!(demo.matches(r#"class="dropdown combobox""#).count(), 4, "{demo}");
        assert!(demo.contains(r#"<div class="combobox-multi">"#) && demo.contains(r#"aria-multiselectable="true""#), "{demo}");
        assert!(demo.contains(r#"aria-label="Remove Accessibility""#), "a chip to start with: {demo}");
        assert!(demo.contains(r#"<label class="field-label" for="combo-city" id="combo-city-label">"#) && demo.contains(r#"id="combo-city""#), "{demo}");
        assert!(demo.contains(r#"<label class="field-label" id="combo-tag-label" for="combo-tag">Tag</label>"#), "{demo}");
        assert!(demo.contains(r#"aria-labelledby="combo-tag-label""#) && demo.contains(r#"aria-labelledby="combo-city-label""#), "{demo}");
        assert!(!demo.contains("combobox-empty"), "every option shows while closed: {demo}");
        assert!(demo.contains(r#"id="combo-team""#) && demo.contains("disabled"), "{demo}");
        assert!(!demo.contains(r#"id="city""#), "the Select page's marker stays on its page");
        for text in ["Combobox {", "FieldControl::Combobox", "free_text: true", "empty_label", "label_id", "aria_label", "disabled: true", "oninput", "multiple: true", "values:", "onchange"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        for id in ["combo-city", "combo-tag", "combo-tag-label", "combo-team", "combo-topics", "combo-topics-label"] {
            assert!(super::SNIPPET.contains(&format!("\"{id}\"")) && demo.contains(&format!("\"{id}\"")), "the example and the demo use {id}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
