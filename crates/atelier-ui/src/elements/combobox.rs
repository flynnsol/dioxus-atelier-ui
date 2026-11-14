//! Combobox: a text input with a filtered listbox, following the WAI-ARIA 1.2 editable combobox pattern with list
//! autocomplete. Focus stays in the input; the highlighted option is announced with `aria-activedescendant`. It
//! reuses the Select's drop-down list styles (`.dropdown-list`, `.dropdown-option`), including its `tabindex="-1"`.

use super::input::non_empty;
use super::select::{place_list, reveal, SelectOption};
use dioxus::core::current_scope_id;
use dioxus::prelude::*;

/// What a key press means in the input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ComboKey {
    /// Open the list with the first (`ArrowDown`) or the last (`ArrowUp`) match highlighted.
    OpenFirst,
    OpenLast,
    Next,
    Previous,
    First,
    Last,
    /// Take the highlighted option, or settle the typed text.
    Choose,
    Close,
    /// Escape on a closed list: empty the input.
    Clear,
}

/// The meaning of `key` with the list `open` or closed, an option `highlighted` or not, and text `typed` or not;
/// `None` leaves the key to the input (typing, moving the caret, Tab). Home and End move the caret unless an option
/// is highlighted.
pub(crate) fn combo_key(key: &str, open: bool, highlighted: bool, typed: bool) -> Option<ComboKey> {
    use ComboKey::*;
    match (key, open) {
        ("ArrowDown", false) => Some(OpenFirst),
        ("ArrowUp", false) => Some(OpenLast),
        ("ArrowDown", true) => Some(Next),
        ("ArrowUp", true) => Some(Previous),
        ("Home", true) if highlighted => Some(First),
        ("End", true) if highlighted => Some(Last),
        ("Enter", _) if highlighted || typed => Some(Choose),
        ("Escape", true) => Some(Close),
        ("Escape", false) if typed => Some(Clear),
        _ => None,
    }
}

/// The highlighted match after `key`, among `count` matches: the arrows stop at the ends, and from nothing
/// highlighted Down goes to the first and Up to the last.
pub(crate) fn combo_step(current: Option<usize>, count: usize, key: ComboKey) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let last = count - 1;
    match (key, current) {
        (ComboKey::OpenFirst | ComboKey::First, _) | (ComboKey::Next, None) => Some(0),
        (ComboKey::OpenLast | ComboKey::Last, _) | (ComboKey::Previous, None) => Some(last),
        (ComboKey::Next, Some(i)) => Some((i + 1).min(last)),
        (ComboKey::Previous, Some(i)) => Some(i.saturating_sub(1)),
        (_, current) => current.filter(|&i| i <= last),
    }
}

/// The options whose label contains `query`, ignoring case and the spaces around it, in their own order. An empty
/// query matches every option.
pub(crate) fn filter_options(labels: &[&str], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    labels.iter().enumerate().filter(|(_, l)| q.is_empty() || l.to_lowercase().contains(&q)).map(|(i, _)| i).collect()
}

/// What typed text comes to when the input is left or Enter is pressed with nothing highlighted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Settle {
    /// The text is an option's label (ignoring case): take that option.
    Pick(usize),
    /// Free text is allowed: the text is the value.
    Text,
    /// Back to the current value's label.
    Revert,
}

pub(crate) fn settle(labels: &[&str], query: &str, free_text: bool) -> Settle {
    let q = query.trim().to_lowercase();
    match labels.iter().position(|l| !q.is_empty() && l.to_lowercase() == q) {
        Some(i) => Settle::Pick(i),
        None if free_text => Settle::Text,
        None => Settle::Revert,
    }
}

/// The text the input shows for `value`: its option's label, the value itself when it is free text, else nothing.
pub(crate) fn text_for(options: &[SelectOption], value: &str, free_text: bool) -> String {
    match options.iter().find(|o| o.value == value) {
        Some(o) => o.label.clone(),
        None if free_text => value.to_string(),
        None => String::new(),
    }
}

/// A text input with a list of options that narrows as you type, such as
/// `Combobox { id: "city", options, value: city(), oninput: move |v| city.set(v) }`.
///
/// It follows the WAI-ARIA 1.2 combobox pattern: the input is `role="combobox"` with `aria-autocomplete="list"`,
/// `aria-expanded` and `aria-controls`, and the highlighted option is `aria-activedescendant`. Typing filters the
/// options (any part of a label, ignoring case) and opens the list; ArrowDown and ArrowUp open it and move through
/// the matches; Home and End jump to the first and last once one is highlighted; Enter takes the highlighted option;
/// Escape closes the list, and on a closed list empties the input. With nothing matching, the list says
/// `empty_label` ("No matches") and a polite status announces the count. Leaving the input settles the text: a
/// label typed in full picks its option; otherwise, with `free_text`, the text itself is the value, and without it
/// the input goes back to the current value. `oninput` receives the chosen option's value (or the free text).
///
/// It drops below the input (above it when there is no room below), on a phone too, where a sheet at the bottom
/// would sit under the on-screen keyboard. The list is never a Tab stop. Colours come from tokens; for reduced
/// motion it opens without the fade.
#[component]
pub fn Combobox(
    options: Vec<SelectOption>,
    #[props(default)] id: String,
    #[props(default)] name: String,
    #[props(default)] value: String,
    #[props(default)] placeholder: String,
    #[props(default)] free_text: bool,
    #[props(default)] required: bool,
    #[props(default)] disabled: bool,
    #[props(default)] invalid: bool,
    #[props(default)] describedby: String,
    /// The accessible name when there is no `<label for>`.
    #[props(default)] aria_label: String,
    #[props(default = "No matches".to_string(), into)] empty_label: String,
    #[props(default)] oninput: EventHandler<String>,
) -> Element {
    let base = if id.is_empty() { format!("combobox-{}", current_scope_id().0) } else { id };
    let list_id = format!("{base}-list");
    let option_id = {
        let base = base.clone();
        move |i: usize| format!("{base}-option-{i}")
    };
    let shown = text_for(&options, &value, free_text);
    let mut query = use_signal(|| shown.clone());
    let mut open = use_signal(|| false);
    let mut active = use_signal(|| None::<usize>);
    // Whether the list follows the typed text; opening it by a click or an arrow shows every option.
    let mut filtering = use_signal(|| false);
    // A new value from the owner shows in the input.
    use_effect(use_reactive!(|shown| query.set(shown)));

    let labels: Vec<String> = options.iter().map(|o| o.label.clone()).collect();
    let matches = {
        let l: Vec<&str> = labels.iter().map(String::as_str).collect();
        if filtering() { filter_options(&l, &query()) } else { (0..l.len()).collect() }
    };
    let count = matches.len();
    let selected = options.iter().position(|o| o.value == value);
    let is_open = open() && !disabled;
    let status = match count {
        0 => empty_label.clone(),
        1 => "1 result".to_string(),
        n => format!("{n} results"),
    };

    let take = {
        let options = options.clone();
        move |i: usize| {
            if let Some(o) = options.get(i) {
                query.set(o.label.clone());
                oninput.call(o.value.clone());
            }
            open.set(false);
            active.set(None);
            filtering.set(false);
        }
    };
    let settle_text = {
        let (labels, value_text) = (labels.clone(), shown.clone());
        let mut take = take.clone();
        move || {
            let l: Vec<&str> = labels.iter().map(String::as_str).collect();
            let text = query.peek().clone();
            match settle(&l, &text, free_text) {
                Settle::Pick(i) => take(i),
                Settle::Text => {
                    if text != value_text {
                        oninput.call(text.trim().to_string());
                    }
                }
                Settle::Revert => query.set(value_text.clone()),
            }
            open.set(false);
            active.set(None);
            filtering.set(false);
        }
    };
    let mut blur_settle = settle_text.clone();
    let key_matches = matches.clone();
    let mut key_take = take.clone();
    let mut key_settle = settle_text.clone();
    let (key_base, key_list, key_option_id) = (base.clone(), list_id.clone(), option_id.clone());
    let (click_base, click_list, click_option_id) = (base.clone(), list_id.clone(), option_id.clone());
    let (input_base, input_list) = (base.clone(), list_id.clone());
    let wrapper = if is_open { "dropdown combobox is-open" } else { "dropdown combobox" };

    rsx! {
        div { class: wrapper,
            if !name.is_empty() {
                input { r#type: "hidden", name: "{name}", value: "{value}" }
            }
            input {
                class: "input combobox-input",
                id: "{base}",
                r#type: "text",
                role: "combobox",
                autocomplete: "off",
                aria_autocomplete: "list",
                aria_expanded: "{is_open}",
                aria_controls: "{list_id}",
                aria_activedescendant: if is_open { active().filter(|&i| i < count).map(|i| option_id(matches[i])) } else { None },
                aria_label: non_empty(&aria_label),
                aria_required: if required { Some("true") } else { None },
                aria_invalid: if invalid { Some("true") } else { None },
                aria_describedby: non_empty(&describedby),
                placeholder: non_empty(&placeholder),
                disabled: if disabled { Some("true") } else { None },
                value: "{query}",
                oninput: move |e| {
                    let text = e.value();
                    let l: Vec<&str> = labels.iter().map(String::as_str).collect();
                    let found = filter_options(&l, &text);
                    query.set(text);
                    filtering.set(true);
                    // With free text, Enter keeps what was typed until an option is highlighted; otherwise the first
                    // match is highlighted, so Enter takes it.
                    active.set(if free_text || found.is_empty() { None } else { Some(0) });
                    if !open() {
                        open.set(true);
                        place_list(&input_base, &input_list, "");
                    }
                },
                onclick: move |_| {
                    if !open() {
                        active.set(None);
                        open.set(true);
                        place_list(&click_base, &click_list, &click_option_id(selected.unwrap_or(0)));
                    }
                },
                onblur: move |_| blur_settle(),
                onkeydown: move |e: KeyboardEvent| {
                    let m = e.modifiers();
                    if m.ctrl() || m.meta() || m.alt() {
                        return;
                    }
                    let key = e.key().to_string();
                    let Some(action) = combo_key(&key, open(), active().is_some(), !query.peek().is_empty()) else { return };
                    e.prevent_default();
                    match action {
                        ComboKey::Choose => match active() {
                            Some(i) if i < key_matches.len() => key_take(key_matches[i]),
                            _ => key_settle(),
                        },
                        ComboKey::Close => {
                            // Escape must not also close a dialog around the input.
                            e.stop_propagation();
                            open.set(false);
                            active.set(None);
                        }
                        ComboKey::Clear => {
                            e.stop_propagation();
                            query.set(String::new());
                            oninput.call(String::new());
                        }
                        _ => {
                            let i = combo_step(active(), key_matches.len(), action);
                            active.set(i);
                            let target = key_option_id(i.map(|i| key_matches[i]).unwrap_or(0));
                            if !open() {
                                open.set(true);
                                place_list(&key_base, &key_list, &target);
                            } else {
                                reveal(&target);
                            }
                        }
                    }
                },
            }
            span { class: "select-chevron combobox-chevron", aria_hidden: "true" }
            ul {
                class: if is_open { "dropdown-list combobox-list is-open" } else { "dropdown-list combobox-list" },
                id: "{list_id}",
                role: "listbox",
                aria_labelledby: "{base}",
                tabindex: "-1",
                // Pressing an option must not take focus from the input, or it would settle first.
                onmousedown: move |e| e.prevent_default(),
                for (n, i) in matches.iter().copied().enumerate() {
                    li {
                        key: "{options[i].value}",
                        id: option_id(i),
                        class: if is_open && active() == Some(n) { "dropdown-option is-active" } else { "dropdown-option" },
                        role: "option",
                        aria_selected: "{selected == Some(i)}",
                        onmouseenter: move |_| active.set(Some(n)),
                        onclick: {
                            let mut take = take.clone();
                            move |_| take(i)
                        },
                        span { class: "dropdown-option-label", "{options[i].label}" }
                        span { class: "dropdown-check", aria_hidden: "true" }
                    }
                }
                if count == 0 {
                    li { class: "combobox-empty", role: "option", aria_disabled: "true", aria_selected: "false", "{empty_label}" }
                }
            }
            span { class: "sr-only", role: "status", aria_live: "polite", if is_open { "{status}" } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;
    use ComboKey::*;

    fn cities() -> Vec<SelectOption> {
        ["Lisbon", "London", "Paris", "Porto"].iter().map(|c| SelectOption::new(c.to_lowercase(), *c)).collect()
    }

    #[test]
    fn closed_the_arrows_open_the_list_and_escape_empties_typed_text() {
        assert_eq!(combo_key("ArrowDown", false, false, false), Some(OpenFirst));
        assert_eq!(combo_key("ArrowUp", false, false, true), Some(OpenLast));
        assert_eq!(combo_key("Escape", false, false, true), Some(Clear));
        assert_eq!(combo_key("Escape", false, false, false), None, "nothing to clear: let a surrounding dialog have it");
        for key in ["a", " ", "Tab", "Home", "End", "ArrowLeft", "Backspace"] {
            assert_eq!(combo_key(key, false, false, true), None, "{key} is the input's");
        }
    }

    #[test]
    fn open_the_arrows_move_enter_chooses_and_escape_closes() {
        assert_eq!(combo_key("ArrowDown", true, false, true), Some(Next));
        assert_eq!(combo_key("ArrowUp", true, true, true), Some(Previous));
        assert_eq!(combo_key("Home", true, true, true), Some(First));
        assert_eq!(combo_key("End", true, true, true), Some(Last));
        assert_eq!(combo_key("Home", true, false, true), None, "with nothing highlighted Home and End move the caret");
        assert_eq!(combo_key("Enter", true, true, false), Some(Choose));
        assert_eq!(combo_key("Enter", true, false, true), Some(Choose), "settles the typed text");
        assert_eq!(combo_key("Enter", true, false, false), None, "nothing to take: a form may submit");
        assert_eq!(combo_key("Escape", true, true, true), Some(Close));
        assert_eq!(combo_key("Tab", true, true, true), None, "Tab moves on; leaving settles the text");
    }

    #[test]
    fn moving_stops_at_the_ends_and_starts_from_either_end() {
        assert_eq!(combo_step(None, 3, OpenFirst), Some(0));
        assert_eq!(combo_step(None, 3, OpenLast), Some(2));
        assert_eq!(combo_step(None, 3, Next), Some(0));
        assert_eq!(combo_step(None, 3, Previous), Some(2));
        assert_eq!(combo_step(Some(1), 3, Next), Some(2));
        assert_eq!(combo_step(Some(2), 3, Next), Some(2), "no wrap past the last");
        assert_eq!(combo_step(Some(0), 3, Previous), Some(0), "no wrap past the first");
        assert_eq!(combo_step(Some(1), 3, First), Some(0));
        assert_eq!(combo_step(Some(1), 3, Last), Some(2));
        assert_eq!(combo_step(Some(1), 0, Next), None, "nothing matches");
        assert_eq!(combo_step(Some(5), 3, Choose), None, "a highlight past a shorter list is dropped");
    }

    #[test]
    fn typing_filters_by_any_part_of_a_label_ignoring_case() {
        let labels = ["Lisbon", "London", "Paris", "Porto"];
        assert_eq!(filter_options(&labels, ""), [0, 1, 2, 3]);
        assert_eq!(filter_options(&labels, "  "), [0, 1, 2, 3]);
        assert_eq!(filter_options(&labels, "l"), [0, 1]);
        assert_eq!(filter_options(&labels, "DON"), [1], "case is ignored");
        assert_eq!(filter_options(&labels, "r"), [2, 3], "any part, in the options' order");
        assert!(filter_options(&labels, "x").is_empty());
    }

    #[test]
    fn leaving_picks_a_label_typed_in_full_keeps_free_text_or_reverts() {
        let labels = ["Lisbon", "London"];
        assert_eq!(settle(&labels, " london ", false), Settle::Pick(1));
        assert_eq!(settle(&labels, "Lond", false), Settle::Revert);
        assert_eq!(settle(&labels, "Lond", true), Settle::Text);
        assert_eq!(settle(&labels, "", false), Settle::Revert);
        let options = cities();
        assert_eq!(text_for(&options, "paris", false), "Paris");
        assert_eq!(text_for(&options, "Oslo", true), "Oslo", "free text shows as typed");
        assert_eq!(text_for(&options, "Oslo", false), "");
    }

    fn attr<'a>(html: &'a str, name: &str) -> &'a str {
        let at = html.find(&format!(r#" {name}=""#)).unwrap_or_else(|| panic!("{name} missing: {html}"));
        let start = at + name.len() + 3;
        &html[start..start + html[start..].find('"').unwrap()]
    }

    #[test]
    fn it_is_a_closed_combobox_input_that_controls_a_listbox() {
        fn app() -> Element {
            rsx! { Combobox { id: "city", options: cities(), value: "paris", placeholder: "Pick a city" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="dropdown combobox">"#), "{html}");
        let input = &html[html.find("<input").unwrap()..];
        let input = &input[..input.find('>').unwrap()];
        for want in [
            r#"id="city""#,
            r#"type="text""#,
            r#"role="combobox""#,
            r#"autocomplete="off""#,
            r#"aria-autocomplete="list""#,
            r#"aria-expanded="false""#,
            r#"aria-controls="city-list""#,
            r#"placeholder="Pick a city""#,
            r#"value="Paris""#,
        ] {
            assert!(input.contains(want), "{want}: {input}");
        }
        assert!(!input.contains("aria-activedescendant") && !input.contains("disabled"), "{input}");
        let list = &html[html.find("<ul").unwrap()..];
        let list = &list[..list.find('>').unwrap()];
        assert!(list.contains(r#"class="dropdown-list combobox-list""#) && list.contains(r#"role="listbox""#) && list.contains(r#"tabindex="-1""#), "{list}");
        assert_eq!(attr(list, "aria-labelledby"), "city");
        assert_eq!(html.matches(r#"role="option""#).count(), 4, "closed, it holds every option: {html}");
        assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1, "{html}");
        assert!(html.contains(r#"id="city-option-2" class="dropdown-option" role="option" aria-selected="true""#), "{html}");
        assert!(html.contains(r#"<span class="sr-only" role="status" aria-live="polite"></span>"#), "the count is only spoken while open: {html}");
    }

    #[test]
    fn with_no_options_the_list_says_so_and_state_attributes_appear_only_when_they_apply() {
        fn app() -> Element {
            rsx! { Combobox { id: "c", options: vec![], disabled: true, required: true, invalid: true, describedby: "c-error", name: "city", empty_label: "No cities" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<li class="combobox-empty" role="option" aria-disabled="true" aria-selected="false">No cities</li>"#), "{html}");
        for want in [r#"aria-required="true""#, r#"aria-invalid="true""#, r#"aria-describedby="c-error""#, "disabled", r#"type="hidden" name="city""#] {
            assert!(html.contains(want), "{want}: {html}");
        }
        fn plain() -> Element {
            rsx! { Combobox { options: cities() } }
        }
        let html = render(plain);
        for absent in ["aria-required", "aria-invalid", "aria-describedby", "disabled", "placeholder", r#"type="hidden""#, "combobox-empty", " aria-label="] {
            assert!(!html.contains(absent), "{absent} must be absent: {html}");
        }
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "duplicate ids: {ids:?}");
    }

    fn section() -> &'static str {
        let start = COMPONENTS_SRC.find("/* Combobox").expect("Combobox section");
        let end = start + COMPONENTS_SRC[start..].find("/* end Combobox */").expect("end of Combobox");
        &COMPONENTS_SRC[start..end]
    }

    #[test]
    fn it_reuses_the_dropdown_list_drops_below_the_input_on_a_phone_and_uses_tokens_only() {
        let css = section();
        assert!(!css.contains('#') && !css.contains("rgb(") && !css.contains("hsl("), "raw colour in {css}");
        for word in css.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
            let is_length = word.starts_with(|c: char| c.is_ascii_digit() || c == '.') && ["px", "em"].iter().any(|u| word.ends_with(u));
            // 18rem: the list's height, the same as the Select's from 48rem.
            assert!(!is_length || ["18rem"].contains(&word), "raw length {word} in the Combobox CSS");
        }
        let list = css.split(".combobox .dropdown-list {").nth(1).expect("a combobox list rule").split('}').next().unwrap();
        assert!(list.contains("position: absolute") && list.contains("top: calc(100% + var(--space-1))") && list.contains("bottom: auto"), "{list}");
        assert!(css.contains(r#".combobox .dropdown-list[data-placement="top"]"#), "it opens upward when there is no room");
        assert!(css.contains(".combobox-empty {") && css.contains("var(--color-text-muted)"), "{css}");
        assert!(css.contains("@media (prefers-reduced-motion: reduce) {\n  .combobox-chevron { transition: none; }"), "{css}");
    }
}
