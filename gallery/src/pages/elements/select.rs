use super::FORM_GRID;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="city""#;

pub const SNIPPET: &str = r#"let mut topic = use_signal(String::new);
let mut city = use_signal(String::new);
let mut sort = use_signal(|| "new".to_string());
let options = vec![SelectOption::new("question", "A question"), SelectOption::new("bug", "A bug"), SelectOption::new("idea", "An idea")];
let cities = ["Amsterdam", "Berlin", "Bogotá", "Lagos", "Lima", "Lisbon", "London", "Osaka", "Oslo", "Seoul"]
    .map(|c| SelectOption::new(c.to_lowercase(), c))
    .to_vec();
let sorts = vec![SelectOption::new("new", "Newest first"), SelectOption::new("old", "Oldest first"), SelectOption::new("name", "By name")];
let regions = vec![SelectOption::new("eu", "Europe"), SelectOption::new("us", "Americas")];
Field {                                  // the label, hint and error, wired to the Select
    id: "topic",
    label: "Topic",
    control: FieldControl::Select,
    options,
    placeholder: "Choose a topic",       // shown while the value is empty
    hint: "Arrows, Home and End move, Enter or Space chooses, Escape closes, and typing jumps to a label.",
    value: topic(),
    oninput: move |v: String| topic.set(v),
}
label { r#for: "city", "City" }
// Typed quickly, "li" reaches Lima and "lis" Lisbon; "l" again and again steps through the L cities.
Select { id: "city", name: "city", options: cities, placeholder: "Choose a city", value: city(), oninput: move |v: String| city.set(v) }
Select {                                 // in a toolbar: no visible label, so name it
    aria_label: "Sort by",
    leading: rsx! { span { aria_hidden: "true", "↕" } },   // decorative, before the label
    options: sorts,
    value: sort(),
    oninput: move |v: String| sort.set(v),
}
label { r#for: "region", "Region" }
Select { id: "region", options: regions, value: "eu", disabled: true }   // skipped by Tab"#;

pub fn demo() -> Element {
    rsx! { SelectDemo {} }
}

/// The custom Select: in a Field with a placeholder, a longer list to try type-ahead on, a toolbar one named
/// by `aria_label` with a leading mark, and a disabled one.
#[component]
fn SelectDemo() -> Element {
    let mut topic = use_signal(String::new);
    let mut city = use_signal(String::new);
    let mut sort = use_signal(|| "new".to_string());
    let cities = ["Amsterdam", "Berlin", "Bogotá", "Lagos", "Lima", "Lisbon", "London", "Osaka", "Oslo", "Seoul"]
        .map(|c| SelectOption::new(c.to_lowercase(), c))
        .to_vec();
    rsx! {
        div { style: "display: grid; gap: var(--space-6); max-width: 36rem;",
            p { class: "muted", "Drawn from the tokens, the same in every browser; on a phone the open list is a sheet at the bottom of the screen." }
            Field {
                id: "topic",
                label: "Topic",
                control: FieldControl::Select,
                options: vec![SelectOption::new("question", "A question"), SelectOption::new("bug", "A bug"), SelectOption::new("idea", "An idea")],
                placeholder: "Choose a topic",
                hint: "Arrows, Home and End move, Enter or Space chooses, Escape closes, and typing jumps to a label.",
                value: topic(),
                oninput: move |v: String| topic.set(v),
            }
            div { style: FORM_GRID,
                div { class: "field",
                    label { class: "field-label", r#for: "city", "City" }
                    Select { id: "city", name: "city", options: cities, placeholder: "Choose a city", value: city(), oninput: move |v: String| city.set(v) }
                    p { class: "field-hint", "Typed quickly, \u{201c}li\u{201d} reaches Lima and \u{201c}lis\u{201d} Lisbon; \u{201c}l\u{201d} again and again steps through the L cities." }
                }
                div { class: "field",
                    label { class: "field-label", r#for: "region", "Region" }
                    Select { id: "region", options: vec![SelectOption::new("eu", "Europe"), SelectOption::new("us", "Americas")], value: "eu", disabled: true }
                }
            }
            div { class: "element-row",
                span { class: "muted", "In a toolbar:" }
                Select {
                    aria_label: "Sort by",
                    leading: rsx! { span { aria_hidden: "true", "\u{2195}" } },
                    options: vec![SelectOption::new("new", "Newest first"), SelectOption::new("old", "Oldest first"), SelectOption::new("name", "By name")],
                    value: sort(),
                    oninput: move |v: String| sort.set(v),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn the_select_page_shows_the_custom_select_alone_in_a_field_disabled_and_in_a_toolbar() {
        let demo = demo_html("select");
        assert!(demo.contains(r#"for="topic""#) && demo.contains("Choose a topic") && demo.contains("A question"), "{demo}");
        assert!(demo.contains(r#"id="city""#) && demo.contains("Lisbon") && demo.contains(r#"aria-label="Sort by""#), "{demo}");
        assert!(demo.contains(r#"id="region""#) && demo.contains(r#"disabled="true""#), "{demo}");
        assert!(!demo.contains("<textarea") && !demo.contains("<form") && !demo.contains("<select"), "{demo}");
        for text in ["Select {", "FieldControl::Select", "placeholder: \"Choose a city\"", "aria_label:", "leading:", "disabled: true", "let mut topic", "let mut city", "let mut sort", "let cities", "let sorts", "let regions"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
    }
}
