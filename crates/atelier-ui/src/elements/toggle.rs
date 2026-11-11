use dioxus::prelude::*;
use std::rc::Rc;

use super::input::non_empty;
use super::radio_group::{next_index, radio_key};
use super::select::SelectOption;

/// The values after `value` is clicked: a multiple group adds or removes it; a single group picks it,
/// or clears it when it was already the one pressed.
pub(crate) fn toggled(values: &[String], value: &str, multiple: bool) -> Vec<String> {
    let on = values.iter().any(|v| v == value);
    match (multiple, on) {
        (true, true) => values.iter().filter(|v| *v != value).cloned().collect(),
        (true, false) => values.iter().cloned().chain([value.to_string()]).collect(),
        (false, true) => Vec::new(),
        (false, false) => vec![value.to_string()],
    }
}

/// A button that stays pressed, such as Bold in a toolbar. Controlled: pass `pressed` and update it from
/// `onchange`, which receives the new state.
///
/// It is a native `<button>` with `aria-pressed`, so Space and Enter toggle it. The children are its visible
/// content; give `label` as well when they are only an icon, and it becomes the `aria-label`. 44px square at least.
#[component]
pub fn Toggle(
    pressed: bool,
    #[props(default, into)] label: String,
    #[props(default)] id: String,
    #[props(default)] disabled: bool,
    #[props(default)] onchange: EventHandler<bool>,
    children: Element,
) -> Element {
    rsx! {
        button {
            class: "toggle",
            r#type: "button",
            aria_pressed: "{pressed}",
            aria_label: non_empty(&label),
            id: non_empty(&id),
            disabled: if disabled { Some("true") } else { None },
            onclick: move |_| onchange.call(!pressed),
            {children}
        }
    }
}

/// A row of toggles named by `label`. Controlled: `value` holds the pressed options' values and `onchange`
/// receives the new list. A single group (the default) presses at most one; `multiple` presses any number.
///
/// One toggle is in the tab order (the first pressed, or the first); the arrow keys move focus between them,
/// wrapping, and Home/End jump to the ends. Space or Enter presses the focused one.
#[component]
pub fn ToggleGroup(
    #[props(into)] label: String,
    options: Vec<SelectOption>,
    #[props(default)] value: Vec<String>,
    #[props(default)] multiple: bool,
    #[props(default)] disabled: bool,
    #[props(default)] id: String,
    #[props(default)] onchange: EventHandler<Vec<String>>,
) -> Element {
    let count = options.len();
    let mut focused = use_signal(|| None::<usize>);
    let pressed_first = options.iter().position(|o| value.contains(&o.value));
    let stop = focused().filter(|&i| i < count).or(pressed_first).unwrap_or(0);
    let mut mounted: Signal<Vec<Option<Rc<MountedData>>>> = use_signal(|| vec![None; count]);
    rsx! {
        div { class: "toggle-group", role: "group", aria_label: "{label}", id: non_empty(&id),
            for (i, option) in options.into_iter().enumerate() {
                button {
                    key: "{option.value}",
                    class: "toggle",
                    r#type: "button",
                    aria_pressed: "{value.contains(&option.value)}",
                    tabindex: if i == stop { "0" } else { "-1" },
                    disabled: if disabled { Some("true") } else { None },
                    onmounted: move |e: MountedEvent| {
                        let mut m = mounted.write();
                        if m.len() <= i {
                            m.resize(i + 1, None);
                        }
                        m[i] = Some(e.data());
                    },
                    onfocus: move |_| focused.set(Some(i)),
                    onclick: {
                        let (values, v) = (value.clone(), option.value.clone());
                        move |_| onchange.call(toggled(&values, &v, multiple))
                    },
                    onkeydown: move |e: KeyboardEvent| {
                        if let Some(key) = radio_key(&e.key().to_string()) {
                            e.prevent_default();
                            if let Some(target) = mounted.read().get(next_index(i, count, key)).cloned().flatten() {
                                spawn(async move {
                                    let _ = target.set_focus(true).await;
                                });
                            }
                        }
                    },
                    "{option.label}"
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

    fn v(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_toggle_is_a_non_submitting_button_that_says_whether_it_is_pressed() {
        fn off() -> Element {
            rsx! { Toggle { pressed: false, "Bold" } }
        }
        fn on() -> Element {
            rsx! { Toggle { pressed: true, label: "Bold", id: "b", disabled: true, "B" } }
        }
        let (off, on) = (render(off), render(on));
        assert!(off.starts_with(r#"<button class="toggle" type="button" aria-pressed="false""#), "{off}");
        assert!(off.contains(">Bold</button>") && !off.contains("aria-label") && !off.contains("id="), "{off}");
        assert!(on.contains(r#"aria-pressed="true""#) && on.contains(r#"aria-label="Bold""#), "{on}");
        assert!(on.contains(r#"id="b""#) && on.contains("disabled"), "{on}");
    }

    #[test]
    fn a_single_group_picks_one_or_none_and_a_multiple_group_adds_and_removes() {
        assert_eq!(toggled(&v(&["l"]), "c", false), v(&["c"]));
        assert_eq!(toggled(&v(&["c"]), "c", false), v(&[]), "clicking the pressed one clears it");
        assert_eq!(toggled(&v(&["b"]), "i", true), v(&["b", "i"]));
        assert_eq!(toggled(&v(&["b", "i"]), "b", true), v(&["i"]));
    }

    #[test]
    fn a_group_is_named_and_only_one_toggle_is_a_tab_stop() {
        fn app() -> Element {
            let options = vec![SelectOption::new("b", "Bold"), SelectOption::new("i", "Italic"), SelectOption::new("u", "Underline")];
            rsx! { ToggleGroup { label: "Text style", options, value: vec!["i".into(), "u".into()], multiple: true } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="toggle-group" role="group" aria-label="Text style""#), "{html}");
        assert_eq!(html.matches(r#"aria-pressed="true""#).count(), 2, "{html}");
        assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"tabindex="-1""#).count(), 2, "{html}");
        // The tab stop is the first pressed toggle, Italic.
        let stop = html.find(r#"tabindex="0""#).unwrap();
        assert!(html[stop..].find(">Italic<").unwrap() < html[stop..].find("<button").unwrap_or(usize::MAX), "{html}");
    }

    #[test]
    fn toggles_are_44px_targets_drawn_from_tokens_that_hold_still_for_reduced_motion() {
        let at = COMPONENTS_SRC.find("\n.toggle {").expect(".toggle rule");
        let toggle = &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()];
        assert!(toggle.contains("min-height: 44px") && toggle.contains("min-width: 44px"), "{toggle}");
        assert!(toggle.contains("var(--color-border)") && !toggle.contains('#'), "{toggle}");
        assert!(COMPONENTS_SRC.contains(r#".toggle[aria-pressed="true"] {"#));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .any(|b| b.contains(".toggle { transition: none; }"));
        assert!(reduced, "a reduced-motion rule for the toggle");
    }
}
