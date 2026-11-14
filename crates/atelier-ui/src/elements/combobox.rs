//! Combobox: a text input with a filtered listbox, following the WAI-ARIA 1.2 editable combobox pattern with list
//! autocomplete. Focus stays in the input; the highlighted option is announced with `aria-activedescendant`. It
//! reuses the Select's drop-down list styles (`.dropdown-list`, `.dropdown-option`), including its `tabindex="-1"`.

use std::cell::Cell;
use std::rc::Rc;

use super::input::non_empty;
use super::popover::js_str;
use super::select::{place_list, reveal, SelectOption};
use dioxus::core::{current_scope_id, Task};
use dioxus::prelude::*;

/// The most matches the list draws at once. The Combobox is meant for lists of up to a few hundred options; past
/// this many matches the reader narrows them by typing, and the status says how many there are.
pub(crate) const MAX_SHOWN: usize = 100;

/// How long the polite result count waits for typing to pause, so a screen reader is not interrupted at every key.
pub(crate) const STATUS_DELAY_MS: u32 = 400;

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

/// The meaning of `key` with the list `open` or closed, the highlight moved by an arrow key (`navigated`), an option
/// `highlighted` (by an arrow or by typing) and text `typed`; `None` leaves the key to the input (typing, Tab, and
/// Home and End moving the caret, unless an arrow key has moved the highlight).
pub(crate) fn combo_key(key: &str, open: bool, navigated: bool, highlighted: bool, typed: bool) -> Option<ComboKey> {
    use ComboKey::*;
    match (key, open) {
        ("ArrowDown", false) => Some(OpenFirst),
        ("ArrowUp", false) => Some(OpenLast),
        ("ArrowDown", true) => Some(Next),
        ("ArrowUp", true) => Some(Previous),
        ("Home", true) if navigated => Some(First),
        ("End", true) if navigated => Some(Last),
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

/// The polite status for `count` matches, of which the list draws at most [`MAX_SHOWN`].
pub(crate) fn status_text(count: usize, empty_label: &str) -> String {
    match count {
        0 => empty_label.to_string(),
        1 => "1 result".to_string(),
        n if n > MAX_SHOWN => format!("{n} results, the first {MAX_SHOWN} shown"),
        n => format!("{n} results"),
    }
}

/// What typed text comes to when the input is left or Enter is pressed with nothing highlighted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Settle {
    /// The text is an option's label (ignoring case): take that option.
    Pick(usize),
    /// Free text is allowed: the text is the value.
    Text,
    /// The input was emptied: there is no value.
    Clear,
    /// Back to the current value's label.
    Revert,
}

pub(crate) fn settle(labels: &[&str], query: &str, free_text: bool) -> Settle {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Settle::Clear;
    }
    match labels.iter().position(|l| l.to_lowercase() == q) {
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

/// The values after picking `value` with `multiple`: added at the end, or taken out when already chosen.
pub(crate) fn toggle_value(values: &[String], value: &str) -> Vec<String> {
    if values.iter().any(|v| v == value) {
        values.iter().filter(|v| *v != value).cloned().collect()
    } else {
        values.iter().cloned().chain([value.to_string()]).collect()
    }
}

/// `values` with each value once, the first of each kept in order: a value is a chip's key and a toggle's target, so
/// a repeat is dropped rather than drawn twice.
pub(crate) fn unique_values(values: &[String]) -> Vec<String> {
    let mut seen = Vec::with_capacity(values.len());
    for v in values {
        if !seen.contains(v) {
            seen.push(v.clone());
        }
    }
    seen
}

/// Whether `key` removes the last chip: Backspace in an empty input, with a chip to remove.
pub(crate) fn removes_last(key: &str, query: &str, count: usize) -> bool {
    key == "Backspace" && query.is_empty() && count > 0
}

/// The polite note when a chip comes or goes.
pub(crate) fn change_note(label: &str, added: bool) -> String {
    format!("{label} {}", if added { "added" } else { "removed" })
}

/// A text input with a list of options that narrows as you type, such as
/// `Combobox { id: "city", options, value: city(), oninput: move |v| city.set(v) }`.
///
/// It follows the WAI-ARIA 1.2 combobox pattern: the input is `role="combobox"` with `aria-autocomplete="list"`,
/// `aria-expanded` and `aria-controls`, and the highlighted option is `aria-activedescendant`. Typing filters the
/// options (any part of a label, ignoring case), opens the list and highlights the first match (not with
/// `free_text`); ArrowDown and ArrowUp open it and move through the matches; once they have, Home and End jump to
/// the first and last (before that they move the caret); Enter takes the highlighted option; Escape closes the list,
/// and on a closed list empties the input. With nothing matching, the list says `empty_label` ("No matches").
/// A polite status announces the count once typing pauses (not during IME composition). Leaving the input, or Enter
/// with nothing highlighted, settles the text: emptied, the value is cleared; a label typed in full picks its option;
/// otherwise, with `free_text`, the text itself is the value, and without it the input goes back to the current
/// value. `oninput` receives the chosen option's value, the free text, or `""` when cleared.
///
/// Name it with a `<label for>` on `id`; `label_id` (that label's id) also names the list, else `aria_label` names
/// both. Meant for up to a few hundred options: at most 100 matches are drawn at once. It drops below the input
/// (above it when there is no room below), on a phone too, where a sheet at the bottom would sit under the on-screen
/// keyboard. The list is never a Tab stop. Colours come from tokens; for reduced motion it opens without the fade.
///
/// With `multiple`, `values` are the chosen values and `onchange` receives the new list (`value` and `oninput` are
/// unused). The list is `aria-multiselectable`: Enter or a click adds or removes the highlighted option, empties the
/// typed text and keeps the list open; Enter on typed text adds the option it names in full (or, with `free_text`,
/// the text). Each value shows above the input as a [`super::Badge`] chip in a wrapping row, with a remove button
/// named "{remove_label} {label}" that hands focus back to the input; Backspace in an empty input removes the last.
/// Each change is announced politely ("Lisbon added", "Lisbon removed"), and `name` sends one hidden input a value.
/// Values are unique: a repeat in `values` is drawn once, and the next `onchange` drops it. The chips' list is named
/// "Selected" followed by the combobox's label.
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
    /// The id of the visible label, which also names the list.
    #[props(default)] label_id: String,
    /// The accessible name when there is no visible label.
    #[props(default)] aria_label: String,
    #[props(default = "No matches".to_string(), into)] empty_label: String,
    #[props(default)] oninput: EventHandler<String>,
    /// Chooses any number of options, shown as chips; see `values` and `onchange`.
    #[props(default)]
    multiple: bool,
    #[props(default)] values: Vec<String>,
    #[props(default)] onchange: EventHandler<Vec<String>>,
    /// The start of each chip's remove button name, before the option's label.
    #[props(default = "Remove".to_string(), into)]
    remove_label: String,
) -> Element {
    let base = if id.is_empty() { format!("combobox-{}", current_scope_id().0) } else { id };
    let values = unique_values(&values);
    let list_id = format!("{base}-list");
    let option_id = {
        let base = base.clone();
        move |i: usize| format!("{base}-option-{i}")
    };
    // With `multiple` the input holds only what is being typed; the values are chips.
    let shown = if multiple { String::new() } else { text_for(&options, &value, free_text) };
    let mut query = use_signal(|| shown.clone());
    let mut open = use_signal(|| false);
    let mut active = use_signal(|| None::<usize>);
    // Whether an arrow key has moved the highlight since the last typing: only then do Home and End leave the caret.
    let mut navigated = use_signal(|| false);
    // Whether the list follows the typed text; opening it by a click or an arrow shows every option.
    let mut filtering = use_signal(|| false);
    let mut composing = use_signal(|| false);
    // A new value from the owner shows in the input.
    use_effect(use_reactive!(|shown| query.set(shown)));

    let labels: Vec<String> = options.iter().map(|o| o.label.clone()).collect();
    let matches: Vec<usize> = {
        let l: Vec<&str> = labels.iter().map(String::as_str).collect();
        if filtering() { filter_options(&l, &query()) } else { (0..l.len()).collect() }
    };
    let count = matches.len();
    let drawn: Vec<usize> = matches.iter().copied().take(MAX_SHOWN).collect();
    let selected = if multiple { None } else { options.iter().position(|o| o.value == value) };
    let chosen: Vec<bool> = options.iter().enumerate().map(|(i, o)| if multiple { values.contains(&o.value) } else { selected == Some(i) }).collect();
    let mut note = use_signal(String::new);
    let is_open = open() && !disabled;

    // The status waits for typing to pause; it is empty while closed or composing.
    let mut announced = use_signal(String::new);
    let wanted = if is_open && !composing() { status_text(count, &empty_label) } else { String::new() };
    let status_timer = use_hook(|| Rc::new(Cell::new(None::<Task>)));
    let timer = status_timer.clone();
    use_effect(use_reactive!(|wanted| {
        if let Some(t) = timer.take() {
            t.cancel();
        }
        if wanted.is_empty() {
            announced.set(wanted);
            return;
        }
        timer.set(Some(spawn(async move {
            let mut wait = document::eval(&format!("await new Promise((r) => setTimeout(r, {STATUS_DELAY_MS})); dioxus.send(true);"));
            if wait.recv::<bool>().await.is_ok() {
                announced.set(wanted);
            }
        })));
    }));
    use_drop(move || {
        if let Some(t) = status_timer.take() {
            t.cancel();
        }
    });

    let mut reset = move || {
        open.set(false);
        active.set(None);
        navigated.set(false);
        filtering.set(false);
    };
    let take = {
        let (options, values) = (options.clone(), values.clone());
        move |i: usize| {
            match options.get(i) {
                Some(o) if multiple => {
                    let added = !values.contains(&o.value);
                    onchange.call(toggle_value(&values, &o.value));
                    note.set(change_note(&o.label, added));
                    // The list stays open on every option, with the one just picked still highlighted.
                    query.set(String::new());
                    filtering.set(false);
                    active.set((i < MAX_SHOWN).then_some(i));
                    return;
                }
                Some(o) => {
                    query.set(o.label.clone());
                    oninput.call(o.value.clone());
                }
                None => {}
            }
            reset();
        }
    };
    let settle_text = {
        let (labels, value_text) = (labels.clone(), shown.clone());
        let (options, values) = (options.clone(), values.clone());
        let mut take = take.clone();
        move || {
            let l: Vec<&str> = labels.iter().map(String::as_str).collect();
            let text = query.peek().clone();
            if multiple {
                // Enter on typed text adds what it names; an unknown name in a strict list stays to be corrected.
                match settle(&l, &text, free_text) {
                    Settle::Pick(i) if !values.contains(&options[i].value) => take(i),
                    Settle::Text if !values.iter().any(|v| v == text.trim()) => {
                        onchange.call(toggle_value(&values, text.trim()));
                        note.set(change_note(text.trim(), true));
                        query.set(String::new());
                        filtering.set(false);
                    }
                    Settle::Pick(_) | Settle::Text => {
                        query.set(String::new());
                        filtering.set(false);
                    }
                    Settle::Clear | Settle::Revert => {}
                }
                return;
            }
            match settle(&l, &text, free_text) {
                Settle::Pick(i) => take(i),
                Settle::Text if text.trim() != value_text => oninput.call(text.trim().to_string()),
                Settle::Text => {}
                Settle::Clear => {
                    query.set(String::new());
                    if !value_text.is_empty() {
                        oninput.call(String::new());
                    }
                }
                Settle::Revert => query.set(value_text.clone()),
            }
            reset();
        }
    };
    let mut blur_settle = settle_text.clone();
    let remove = {
        let (options, values) = (options.clone(), values.clone());
        move |v: &str| {
            onchange.call(toggle_value(&values, v));
            note.set(change_note(&text_for(&options, v, true), false));
        }
    };
    let mut key_remove = remove.clone();
    let (last, value_count) = (values.last().cloned(), values.len());
    let key_matches = matches.clone();
    let mut key_take = take.clone();
    let mut key_settle = settle_text.clone();
    let (key_base, key_list, key_option_id) = (base.clone(), list_id.clone(), option_id.clone());
    let (click_base, click_list, click_option_id) = (base.clone(), list_id.clone(), option_id.clone());
    let (input_base, input_list) = (base.clone(), list_id.clone());
    let wrapper = if is_open { "dropdown combobox is-open" } else { "dropdown combobox" };
    let (list_labelledby, list_label) = match (non_empty(&label_id), non_empty(&aria_label)) {
        (Some(by), _) => (Some(by), None),
        (None, label) => (None, label),
    };

    let field = rsx! {
        div { class: wrapper,
            if !name.is_empty() && !multiple {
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
                aria_activedescendant: if is_open { active().filter(|&i| i < drawn.len()).map(|i| option_id(drawn[i])) } else { None },
                aria_label: non_empty(&aria_label),
                aria_required: if required { Some("true") } else { None },
                aria_invalid: if invalid { Some("true") } else { None },
                aria_describedby: non_empty(&describedby),
                placeholder: non_empty(&placeholder),
                disabled: if disabled { Some("true") } else { None },
                value: "{query}",
                oncompositionstart: move |_| composing.set(true),
                oncompositionend: move |_| composing.set(false),
                oninput: move |e| {
                    let text = e.value();
                    let l: Vec<&str> = labels.iter().map(String::as_str).collect();
                    let found = filter_options(&l, &text);
                    query.set(text);
                    filtering.set(true);
                    navigated.set(false);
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
                onblur: move |_| {
                    if multiple {
                        // Leaving drops unfinished typing; only Enter or a click adds a value.
                        query.set(String::new());
                        reset();
                    } else {
                        blur_settle();
                    }
                },
                onkeydown: move |e: KeyboardEvent| {
                    let m = e.modifiers();
                    // Keys that confirm or move an IME composition belong to it.
                    if e.is_composing() || m.ctrl() || m.meta() || m.alt() {
                        return;
                    }
                    let key = e.key().to_string();
                    if let Some(v) = last.as_deref().filter(|_| multiple && removes_last(&key, &query.peek(), value_count)) {
                        e.prevent_default();
                        key_remove(v);
                        return;
                    }
                    let Some(action) = combo_key(&key, open(), navigated(), active().is_some(), !query.peek().is_empty()) else { return };
                    e.prevent_default();
                    let shown_count = key_matches.len().min(MAX_SHOWN);
                    match action {
                        ComboKey::Choose => match active() {
                            Some(i) if i < shown_count => key_take(key_matches[i]),
                            _ => key_settle(),
                        },
                        ComboKey::Close => {
                            // Escape must not also close a dialog around the input.
                            e.stop_propagation();
                            open.set(false);
                            active.set(None);
                            navigated.set(false);
                        }
                        ComboKey::Clear => {
                            e.stop_propagation();
                            query.set(String::new());
                            if !multiple {
                                oninput.call(String::new());
                            }
                        }
                        _ => {
                            let i = combo_step(active(), shown_count, action);
                            active.set(i);
                            navigated.set(true);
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
                aria_labelledby: list_labelledby,
                aria_label: list_label,
                aria_multiselectable: if multiple { Some("true") } else { None },
                tabindex: "-1",
                // Pressing an option must not take focus from the input, or it would settle first.
                onmousedown: move |e| e.prevent_default(),
                for (n, i) in drawn.iter().copied().enumerate() {
                    li {
                        key: "{options[i].value}",
                        id: option_id(i),
                        class: if is_open && active() == Some(n) { "dropdown-option is-active" } else { "dropdown-option" },
                        role: "option",
                        aria_selected: "{chosen[i]}",
                        onmouseenter: move |_| active.set(Some(n)),
                        onclick: {
                            let mut take = take.clone();
                            move |_| take(i)
                        },
                        span { class: "dropdown-option-label", "{options[i].label}" }
                        span { class: "dropdown-check", aria_hidden: "true" }
                    }
                }
                // Not an option: the status says it to a screen reader.
                if count == 0 {
                    li { class: "combobox-empty", role: "presentation", aria_hidden: "true", "{empty_label}" }
                }
            }
            span { class: "sr-only", role: "status", aria_live: "polite", "{announced}" }
        }
    };
    if !multiple {
        return field;
    }
    let chips: Vec<(String, String)> = values.iter().map(|v| (v.clone(), text_for(&options, v, true))).collect();
    // The chips' list is named "Selected" and the combobox's name, from its visible label when there is one.
    let selected_id = format!("{base}-selected");
    let (chips_by, chips_label) = match (non_empty(&label_id), non_empty(&aria_label)) {
        (Some(by), _) => (Some(format!("{selected_id} {by}")), None),
        (None, Some(name)) => (None, Some(format!("Selected {name}"))),
        (None, None) => (None, Some("Selected".to_string())),
    };
    rsx! {
        div { class: "combobox-multi",
            if !name.is_empty() {
                for v in values.iter() {
                    input { r#type: "hidden", name: "{name}", value: "{v}" }
                }
            }
            if !chips.is_empty() {
                if chips_by.is_some() {
                    span { id: "{selected_id}", hidden: "true", "Selected" }
                }
                ul { class: "combobox-chips", role: "list", aria_labelledby: chips_by, aria_label: chips_label,
                    for (v, label) in chips {
                        li { key: "{v}",
                            super::Badge {
                                removable: true,
                                remove_label: format!("{remove_label} {label}"),
                                onremove: {
                                    let (mut remove, base) = (remove.clone(), base.clone());
                                    move |_| {
                                        remove(&v);
                                        // The button goes with its chip: focus goes back to the input.
                                        document::eval(&format!("document.getElementById('{}')?.focus()", js_str(&base)));
                                    }
                                },
                                "{label}"
                            }
                        }
                    }
                }
            }
            {field}
            span { class: "sr-only combobox-changes", aria_live: "polite", "{note}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::css_guard;
    use ComboKey::*;

    fn cities() -> Vec<SelectOption> {
        ["Lisbon", "London", "Paris", "Porto"].iter().map(|c| SelectOption::new(c.to_lowercase(), *c)).collect()
    }

    #[test]
    fn closed_the_arrows_open_the_list_and_escape_empties_typed_text() {
        assert_eq!(combo_key("ArrowDown", false, false, false, false), Some(OpenFirst));
        assert_eq!(combo_key("ArrowUp", false, false, false, true), Some(OpenLast));
        assert_eq!(combo_key("Escape", false, false, false, true), Some(Clear));
        assert_eq!(combo_key("Escape", false, false, false, false), None, "nothing to clear: let a surrounding dialog have it");
        for key in ["a", " ", "Tab", "Home", "End", "ArrowLeft", "Backspace"] {
            assert_eq!(combo_key(key, false, false, false, true), None, "{key} is the input's");
        }
    }

    #[test]
    fn open_the_arrows_move_enter_chooses_and_escape_closes() {
        assert_eq!(combo_key("ArrowDown", true, false, false, true), Some(Next));
        assert_eq!(combo_key("ArrowUp", true, true, true, true), Some(Previous));
        assert_eq!(combo_key("Enter", true, false, true, false), Some(Choose));
        assert_eq!(combo_key("Enter", true, false, false, true), Some(Choose), "settles the typed text");
        assert_eq!(combo_key("Enter", true, false, false, false), None, "nothing to take: a form may submit");
        assert_eq!(combo_key("Escape", true, true, true, true), Some(Close));
        assert_eq!(combo_key("Tab", true, true, true, true), None, "Tab moves on; leaving settles the text");
    }

    #[test]
    fn home_and_end_move_the_caret_until_an_arrow_has_moved_the_highlight() {
        // Typing highlights the first match, but Home and End still edit the text (APG).
        assert_eq!(combo_key("Home", true, false, true, true), None);
        assert_eq!(combo_key("End", true, false, true, true), None);
        assert_eq!(combo_key("Home", true, true, true, true), Some(First));
        assert_eq!(combo_key("End", true, true, true, true), Some(Last));
        assert_eq!(combo_key("End", false, true, true, true), None, "closed, they are the caret's");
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
    fn the_status_counts_the_matches_and_says_when_only_some_are_drawn() {
        assert_eq!(status_text(0, "No cities"), "No cities");
        assert_eq!(status_text(1, "x"), "1 result");
        assert_eq!(status_text(12, "x"), "12 results");
        assert_eq!(status_text(250, "x"), "250 results, the first 100 shown");
    }

    #[test]
    fn leaving_picks_a_label_typed_in_full_clears_when_emptied_keeps_free_text_or_reverts() {
        let labels = ["Lisbon", "London"];
        assert_eq!(settle(&labels, " london ", false), Settle::Pick(1));
        assert_eq!(settle(&labels, "Lond", false), Settle::Revert);
        assert_eq!(settle(&labels, "Lond", true), Settle::Text);
        assert_eq!(settle(&labels, "", false), Settle::Clear, "an emptied input clears the value, strict or not");
        assert_eq!(settle(&labels, "  ", true), Settle::Clear);
        let options = cities();
        assert_eq!(text_for(&options, "paris", false), "Paris");
        assert_eq!(text_for(&options, "Oslo", true), "Oslo", "free text shows as typed");
        assert_eq!(text_for(&options, "Oslo", false), "");
    }

    fn tag<'a>(html: &'a str, open: &str) -> &'a str {
        let rest = &html[html.find(open).unwrap_or_else(|| panic!("no {open}: {html}"))..];
        &rest[..rest.find('>').unwrap()]
    }

    #[test]
    fn it_is_a_closed_combobox_input_that_controls_a_listbox_named_by_its_label() {
        fn app() -> Element {
            rsx! { Combobox { id: "city", label_id: "city-label", options: cities(), value: "paris", placeholder: "Pick a city" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="dropdown combobox">"#), "{html}");
        let input = tag(&html, "<input");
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
        let list = tag(&html, "<ul");
        assert!(list.contains(r#"class="dropdown-list combobox-list""#) && list.contains(r#"role="listbox""#) && list.contains(r#"tabindex="-1""#), "{list}");
        assert!(list.contains(r#"aria-labelledby="city-label""#) && !list.contains("aria-label="), "named by the visible label, not the input's text: {list}");
        assert_eq!(html.matches(r#"role="option""#).count(), 4, "closed, it holds every option: {html}");
        assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1, "{html}");
        assert!(html.contains(r#"id="city-option-2" class="dropdown-option" role="option" aria-selected="true""#), "{html}");
        assert!(html.contains(r#"<span class="sr-only" role="status" aria-live="polite"></span>"#), "the count is only spoken while open: {html}");
    }

    #[test]
    fn without_a_label_id_the_list_takes_the_aria_label_or_no_name() {
        fn named() -> Element {
            rsx! { Combobox { aria_label: "Tag", options: cities() } }
        }
        let list = render(named);
        let list = tag(&list, "<ul");
        assert!(list.contains(r#"aria-label="Tag""#) && !list.contains("aria-labelledby"), "{list}");
        fn plain() -> Element {
            rsx! { Combobox { options: cities() } }
        }
        let html = render(plain);
        let list = tag(&html, "<ul");
        assert!(!list.contains("aria-label"), "never named by the input's own text: {list}");
    }

    #[test]
    fn with_no_options_the_list_says_so_and_state_attributes_appear_only_when_they_apply() {
        fn app() -> Element {
            rsx! { Combobox { id: "c", options: vec![], disabled: true, required: true, invalid: true, describedby: "c-error", name: "city", empty_label: "No cities" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<li class="combobox-empty" role="presentation" aria-hidden="true">No cities</li>"#), "not an option: {html}");
        assert!(!html.contains(r#"role="option""#), "{html}");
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

    #[test]
    fn multiple_picks_toggle_backspace_in_an_empty_input_takes_the_last_and_changes_are_put_in_words() {
        let v = |s: &[&str]| s.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(toggle_value(&v(&["lisbon"]), "porto"), v(&["lisbon", "porto"]), "added at the end");
        assert_eq!(toggle_value(&v(&["lisbon", "porto"]), "lisbon"), v(&["porto"]), "a chosen one is taken out");
        assert!(removes_last("Backspace", "", 2));
        assert!(!removes_last("Backspace", "li", 2), "Backspace edits typed text first");
        assert!(!removes_last("Backspace", "", 0), "nothing to remove");
        assert!(!removes_last("Delete", "", 2));
        assert_eq!(change_note("Lisbon", true), "Lisbon added");
        assert_eq!(change_note("Lisbon", false), "Lisbon removed");
        assert_eq!(unique_values(&v(&["a", "b", "a", "b", "c"])), v(&["a", "b", "c"]), "the first of each, in order");
    }

    #[test]
    fn a_value_given_twice_is_one_chip() {
        fn app() -> Element {
            rsx! { Combobox { id: "d", name: "d", options: cities(), multiple: true, values: vec!["porto".into(), "porto".into()] } }
        }
        let html = render(app);
        assert_eq!(html.matches(r#"aria-label="Remove Porto""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"type="hidden""#).count(), 1, "{html}");
    }

    #[test]
    fn multiple_shows_each_value_as_a_removable_chip_over_a_multiselectable_list() {
        fn app() -> Element {
            rsx! { Combobox { id: "cities", label_id: "cities-label", name: "cities", options: cities(), multiple: true, values: vec!["porto".into(), "lisbon".into()] } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="combobox-multi">"#), "{html}");
        assert!(html.contains(r#"<input type="hidden" name="cities" value="porto"/><input type="hidden" name="cities" value="lisbon"/>"#), "one hidden input a value: {html}");
        let chips = &html[html.find(r#"<ul class="combobox-chips""#).expect("chips")..];
        let chips = &chips[..chips.find("</ul>").unwrap()];
        assert!(chips.find("Porto").unwrap() < chips.find("Lisbon").unwrap(), "in the order chosen: {chips}");
        assert!(chips.contains(r#"aria-label="Remove Porto""#) && chips.contains(r#"aria-label="Remove Lisbon""#), "{chips}");
        let list = tag(&html, "<ul class=\"dropdown-list");
        assert!(list.contains(r#"aria-multiselectable="true""#), "{list}");
        assert_eq!(html.matches(r#"aria-selected="true""#).count(), 2, "{html}");
        assert_eq!(html.matches(r#"aria-selected="false""#).count(), 2, "{html}");
        assert!(tag(&html, "<input class").contains(r#"value="""#), "the input holds only the typed text: {html}");
        assert!(html.contains(r#"<span class="sr-only combobox-changes" aria-live="polite"></span>"#), "{html}");
        let chips_tag = tag(&html, r#"<ul class="combobox-chips""#);
        assert!(chips_tag.contains(r#"aria-labelledby="cities-selected cities-label""#), "a named list: {chips_tag}");
        assert!(html.contains(r#"<span id="cities-selected" hidden="true">Selected</span>"#), "{html}");
        fn named() -> Element {
            rsx! { Combobox { aria_label: "Cities", options: cities(), multiple: true, values: vec!["porto".into()] } }
        }
        let html = render(named);
        assert!(tag(&html, r#"<ul class="combobox-chips""#).contains(r#"aria-label="Selected Cities""#), "{html}");
        fn none() -> Element {
            rsx! { Combobox { options: cities(), multiple: true } }
        }
        let html = render(none);
        assert!(!html.contains("combobox-chips") && !html.contains(r#"type="hidden""#), "{html}");
        fn single() -> Element {
            rsx! { Combobox { options: cities() } }
        }
        let html = render(single);
        assert!(!html.contains("aria-multiselectable") && !html.contains("combobox-multi") && !html.contains("combobox-changes"), "{html}");
    }

    #[test]
    fn a_long_list_draws_at_most_a_hundred_options() {
        fn app() -> Element {
            let many: Vec<SelectOption> = (0..150).map(|i| SelectOption::new(format!("v{i}"), format!("Option {i}"))).collect();
            rsx! { Combobox { options: many } }
        }
        assert_eq!(render(app).matches(r#"role="option""#).count(), MAX_SHOWN);
    }

    #[test]
    fn it_reuses_the_dropdown_list_drops_below_the_input_on_a_phone_and_uses_tokens_only() {
        css_guard::assert_tokens_only(
            "Combobox",
            &[
                "18rem", // the list's height, the same as the Select's from 48rem
                "40dvh", // or less on a short screen, so it fits below a mid-screen input
                "100%",  // the list's distance from the input: the input's own height; a chip's widest
                "50%",   // the chevron sits halfway down the input
                "25%",   // the open chevron's turn, as the Select's
            ],
        );
        let css = css_guard::section("Combobox");
        let chips = css_guard::rule(css, ".combobox-chips");
        assert!(chips.contains("flex-wrap: wrap") && chips.contains("list-style: none"), "chips wrap on a phone: {chips}");
        let list = css_guard::rule(css, ".combobox .dropdown-list");
        assert!(list.contains("position: absolute") && list.contains("top: calc(100% + var(--space-1))") && list.contains("bottom: auto"), "{list}");
        assert!(css.contains(r#".combobox .dropdown-list[data-placement="top"]"#), "it opens upward when there is no room");
        assert!(css_guard::rule(css, ".combobox-empty").contains("var(--color-text-muted)"), "{css}");
        // The chevron's turn is the Select's .select-chevron, which already stops for reduced motion.
        assert!(!css.contains("prefers-reduced-motion"), "{css}");
        assert!(crate::styles::COMPONENTS_SRC.contains(".dropdown-list, .dropdown-list.is-open, .select-chevron { transition: none; }"));
    }
}
