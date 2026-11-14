use dioxus::prelude::*;
use std::collections::HashMap;
use std::rc::Rc;

use super::input::non_empty;
use super::select::SelectOption;

/// A movement requested from the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RadioKey {
    Next,
    Previous,
    First,
    Last,
}

/// Down/Right go forward and Up/Left back, as in a native radio group.
pub(crate) fn radio_key(name: &str) -> Option<RadioKey> {
    match name {
        "ArrowDown" | "ArrowRight" => Some(RadioKey::Next),
        "ArrowUp" | "ArrowLeft" => Some(RadioKey::Previous),
        "Home" => Some(RadioKey::First),
        "End" => Some(RadioKey::Last),
        _ => None,
    }
}

/// The radio to check after `key`, wrapping at the ends.
pub(crate) fn next_index(current: usize, count: usize, key: RadioKey) -> usize {
    if count == 0 {
        return 0;
    }
    match key {
        RadioKey::Next => (current + 1) % count,
        RadioKey::Previous => (current + count - 1) % count,
        RadioKey::First => 0,
        RadioKey::Last => count - 1,
    }
}

/// The value to check after `key` from the radio holding `current`, in the options' present order, and its
/// focus target. Targets are kept by value, not mount-time index, so they follow their radios when the
/// options are reordered. `None` when `current` is no longer an option.
pub(crate) fn next_target<'a, T>(
    values: &'a [String],
    targets: &'a HashMap<String, T>,
    current: &str,
    key: RadioKey,
) -> Option<(&'a str, Option<&'a T>)> {
    let at = values.iter().position(|v| v == current)?;
    let next = values[next_index(at, values.len(), key)].as_str();
    Some((next, targets.get(next)))
}

/// The one radio in the tab order: the checked one, or the first when none is checked.
pub(crate) fn tab_stop(checked: Option<usize>) -> usize {
    checked.unwrap_or(0)
}

/// A group of radios that picks one option, following the WAI-ARIA radio group pattern. Controlled:
/// pass `value` and update it from `onchange`, which receives the chosen option's value.
///
/// `label` names the group. Only one radio is in the tab order (the checked one, or the first); the
/// arrow keys move between radios and check them, wrapping at the ends, and Home/End jump to the first
/// and last. Space checks the focused radio. Each row is a 44px touch target.
#[component]
pub fn RadioGroup(
    #[props(into)] label: String,
    options: Vec<SelectOption>,
    #[props(default, into)] value: String,
    #[props(default)] disabled: bool,
    #[props(default)] id: String,
    /// Ids of elements that describe the group, such as an error message.
    #[props(default, into)]
    describedby: String,
    /// Marks the group `aria-invalid` (say why in the element `describedby` names).
    #[props(default)]
    invalid: bool,
    #[props(default)] onchange: EventHandler<String>,
) -> Element {
    let checked = options.iter().position(|o| o.value == value);
    let stop = tab_stop(checked);
    // Keyed by option value: a radio keeps its node when the options change order, but `onmounted` runs once.
    let mut mounted: Signal<HashMap<String, Rc<MountedData>>> = use_signal(HashMap::new);
    let values: Vec<String> = options.iter().map(|o| o.value.clone()).collect();
    rsx! {
        div {
            class: "radio-group",
            role: "radiogroup",
            aria_label: "{label}",
            id: non_empty(&id),
            aria_describedby: non_empty(&describedby),
            aria_invalid: if invalid { Some("true") } else { None },
            for (i, option) in options.into_iter().enumerate() {
                button {
                    key: "{option.value}",
                    r#type: "button",
                    class: "radio",
                    role: "radio",
                    aria_checked: "{checked == Some(i)}",
                    tabindex: if i == stop { "0" } else { "-1" },
                    disabled: if disabled { Some("true") } else { None },
                    onmounted: {
                        let v = option.value.clone();
                        move |e: MountedEvent| {
                            mounted.write().insert(v.clone(), e.data());
                        }
                    },
                    onclick: {
                        let v = option.value.clone();
                        move |_| onchange.call(v.clone())
                    },
                    onkeydown: {
                        let values = values.clone();
                        let own = option.value.clone();
                        move |e: KeyboardEvent| {
                            let name = e.key().to_string();
                            if name == "Enter" {
                                // Radios check on Space or arrows; a button would also activate on Enter.
                                e.prevent_default();
                            } else if let Some(key) = radio_key(&name) {
                                e.prevent_default();
                                let found = next_target(&values, &mounted.read(), &own, key)
                                    .map(|(v, t)| (v.to_string(), t.cloned()));
                                if let Some((next, target)) = found {
                                    onchange.call(next);
                                    if let Some(target) = target {
                                        spawn(async move {
                                            let _ = target.set_focus(true).await;
                                        });
                                    }
                                }
                            }
                        }
                    },
                    span { class: "radio-dot", aria_hidden: "true" }
                    span { class: "radio-label", "{option.label}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    fn sizes() -> Vec<SelectOption> {
        vec![SelectOption::new("s", "Small"), SelectOption::new("m", "Medium"), SelectOption::new("l", "Large")]
    }

    #[test]
    fn renders_a_named_radiogroup_of_radios_with_the_value_checked() {
        fn app() -> Element {
            rsx! { RadioGroup { label: "Size", options: sizes(), value: "m" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="radio-group" role="radiogroup" aria-label="Size""#), "{html}");
        assert_eq!(html.matches(r#"role="radio""#).count(), 3, "{html}");
        assert_eq!(html.matches(r#"aria-checked="true""#).count(), 1, "{html}");
        assert!(html.contains(r#"<span class="radio-label">Medium</span>"#), "{html}");
        assert!(html.contains(r#"<span class="radio-dot" aria-hidden="true"></span>"#), "{html}");
    }

    #[test]
    fn only_the_checked_radio_is_in_the_tab_order() {
        fn app() -> Element {
            rsx! { RadioGroup { label: "Size", options: sizes(), value: "l" } }
        }
        let html = render(app);
        assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"tabindex="-1""#).count(), 2, "{html}");
        let checked = html.find(r#"aria-checked="true""#).unwrap();
        let stop = html.find(r#"tabindex="0""#).unwrap();
        assert!(html[checked.min(stop)..checked.max(stop)].find("<button").is_none(), "same radio: {html}");
    }

    #[test]
    fn with_nothing_checked_the_first_radio_is_the_tab_stop() {
        assert_eq!(tab_stop(None), 0);
        assert_eq!(tab_stop(Some(2)), 2);
        fn app() -> Element {
            rsx! { RadioGroup { label: "Size", options: sizes(), disabled: true } }
        }
        let html = render(app);
        assert!(!html.contains(r#"aria-checked="true""#), "{html}");
        assert!(html.find(r#"tabindex="0""#).unwrap() < html.find(r#"tabindex="-1""#).unwrap(), "{html}");
        assert_eq!(html.matches("disabled").count(), 3, "{html}");
    }

    #[test]
    fn arrows_move_and_wrap_and_home_end_jump() {
        assert_eq!(radio_key("ArrowDown"), Some(RadioKey::Next));
        assert_eq!(radio_key("ArrowRight"), Some(RadioKey::Next));
        assert_eq!(radio_key("ArrowUp"), Some(RadioKey::Previous));
        assert_eq!(radio_key("ArrowLeft"), Some(RadioKey::Previous));
        assert_eq!(radio_key("Home"), Some(RadioKey::First));
        assert_eq!(radio_key("End"), Some(RadioKey::Last));
        assert_eq!(radio_key("Tab"), None);
        assert_eq!(next_index(0, 3, RadioKey::Next), 1);
        assert_eq!(next_index(2, 3, RadioKey::Next), 0, "wraps forward");
        assert_eq!(next_index(0, 3, RadioKey::Previous), 2, "wraps back");
        assert_eq!(next_index(1, 3, RadioKey::First), 0);
        assert_eq!(next_index(1, 3, RadioKey::Last), 2);
        assert_eq!(next_index(0, 0, RadioKey::Next), 0, "empty group");
    }

    #[test]
    fn focus_targets_follow_their_values_when_the_options_are_reordered() {
        // Mounted in the order s, m, l; then the options come back as l, s, m.
        let mut targets = HashMap::new();
        for v in ["s", "m", "l"] {
            targets.insert(v.to_string(), format!("node-{v}"));
        }
        let values: Vec<String> = ["l", "s", "m"].map(String::from).to_vec();
        let next = |current: &str, key| next_target(&values, &targets, current, key).map(|(v, t)| (v.to_string(), t.cloned()));
        assert_eq!(next("l", RadioKey::Next), Some(("s".into(), Some("node-s".into()))), "by value, not mount order");
        assert_eq!(next("s", RadioKey::Next), Some(("m".into(), Some("node-m".into()))));
        assert_eq!(next("m", RadioKey::Next), Some(("l".into(), Some("node-l".into()))), "wraps");
        assert_eq!(next("l", RadioKey::Previous), Some(("m".into(), Some("node-m".into()))));
        assert_eq!(next("s", RadioKey::Last), Some(("m".into(), Some("node-m".into()))));
        assert_eq!(next("gone", RadioKey::Next), None, "a value no longer in the options");
    }

    #[test]
    fn the_radios_are_drawn_from_tokens_with_a_44px_target() {
        let at = COMPONENTS_SRC.find("\n.radio {").expect(".radio rule");
        let radio = &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()];
        assert!(radio.contains("min-height: 44px"), "{radio}");
        assert!(COMPONENTS_SRC.contains(r#".radio[aria-checked="true"] .radio-dot"#));
        assert!(COMPONENTS_SRC.contains(".radio-dot") && COMPONENTS_SRC.contains("var(--color-accent)"));
    }
}
