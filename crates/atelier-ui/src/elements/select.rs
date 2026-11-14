//! A drop-down drawn from the tokens, following the WAI-ARIA "select-only combobox" pattern: a button
//! that keeps focus and a listbox whose highlighted option it announces with `aria-activedescendant`.

use super::input::non_empty;
use dioxus::core::current_scope_id;
use dioxus::prelude::*;

/// One choice in a [`Select`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    /// The value `oninput` receives.
    pub value: String,
    /// What the reader sees, in the button and the list.
    pub label: String,
    /// A muted line under the label in the open list, if any ("Fast and capable").
    pub description: Option<String>,
}

impl SelectOption {
    /// A choice with `value` and `label` and no description.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into(), description: None }
    }

    /// Adds the line shown under the label in the open list.
    pub fn describe(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// What a key press means for the drop-down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DropdownKey {
    Open,
    Close,
    Next,
    Previous,
    First,
    Last,
    Choose,
    Type,
}

/// The meaning of `key` while the list is `open` or closed, or `None` to leave the key alone.
pub(crate) fn key_action(key: &str, open: bool) -> Option<DropdownKey> {
    let printable = key.chars().count() == 1 && key != " ";
    if open {
        match key {
            "ArrowDown" => Some(DropdownKey::Next),
            "ArrowUp" => Some(DropdownKey::Previous),
            "Home" => Some(DropdownKey::First),
            "End" => Some(DropdownKey::Last),
            "Enter" | " " => Some(DropdownKey::Choose),
            "Escape" | "Tab" => Some(DropdownKey::Close),
            _ if printable => Some(DropdownKey::Type),
            _ => None,
        }
    } else {
        match key {
            "ArrowDown" | "ArrowUp" | "Enter" | " " | "Home" | "End" => Some(DropdownKey::Open),
            _ if printable => Some(DropdownKey::Type),
            _ => None,
        }
    }
}

/// The highlighted option after `key`, never past either end.
pub(crate) fn step(current: usize, count: usize, key: DropdownKey) -> usize {
    if count == 0 {
        return 0;
    }
    match key {
        DropdownKey::Next => (current + 1).min(count - 1),
        DropdownKey::Previous => current.saturating_sub(1),
        DropdownKey::First => 0,
        DropdownKey::Last => count - 1,
        _ => current,
    }
}

/// The option to highlight after typing `buffer`: the next label that starts with it, searching from
/// `from` and wrapping. Typing one letter repeatedly cycles through the labels that start with it.
pub(crate) fn type_ahead(labels: &[&str], from: usize, buffer: &str) -> Option<usize> {
    let count = labels.len();
    let typed = buffer.to_lowercase();
    let first = typed.chars().next()?;
    let one_letter = typed.chars().all(|c| c == first);
    let (needle, skip_current) = if one_letter { (first.to_string(), 1) } else { (typed, 0) };
    (0..count)
        .map(|offset| (from + skip_current + offset) % count)
        .find(|&i| labels[i].to_lowercase().starts_with(&needle))
}

/// Milliseconds from a steady clock, for the type-ahead timeout and a drag's speed: `performance.now()` in wasm, and
/// natively (desktop, where keys and pointers arrive too) the time since the first call. Shared with DropdownMenu,
/// TreeView and Drawer.
pub(crate) fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.performance()).map(|p| p.now()).unwrap_or(0.0)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64() * 1000.0
    }
}

fn js_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

/// Open the list below the button, or above it when there is little room below, and keep the
/// highlighted option in view. Shared with Combobox.
pub(crate) fn place_list(button: &str, list: &str, active: &str) {
    let (b, l, a) = (js_str(button), js_str(list), js_str(active));
    document::eval(&format!(
        "(() => {{ const b = document.getElementById('{b}'), l = document.getElementById('{l}'); if (!b || !l) return; \
         const r = b.getBoundingClientRect(); l.dataset.placement = (innerHeight - r.bottom < 280 && r.top > innerHeight - r.bottom) ? 'top' : 'bottom'; \
         document.getElementById('{a}')?.scrollIntoView({{ block: 'nearest' }}); }})()"
    ));
}

pub(crate) fn reveal(active: &str) {
    document::eval(&format!("document.getElementById('{}')?.scrollIntoView({{ block: 'nearest' }})", js_str(active)));
}

/// A drop-down list, drawn from the tokens rather than the browser's own widget, so it looks the same
/// everywhere. It follows the WAI-ARIA select-only combobox pattern: the button keeps focus, the
/// highlighted option is announced with `aria-activedescendant`, and a hidden input (when `name` is
/// set) carries the value for a form.
///
/// Keys: Enter, Space and the arrows open the list; the arrows, Home and End move; Enter or Space
/// chooses; Escape, Tab and clicking elsewhere close it; typing jumps to a matching label. On a phone
/// the open list becomes a sheet at the bottom of the screen.
///
/// An option's `description`, when it has one, is a muted line under its label in the list (not in the button); the
/// option is then named by its label alone (`aria-labelledby`) and described by it (`aria-describedby`).
///
/// Controlled: pass `value` and update it from `oninput`. A non-empty `placeholder` shows while
/// `value` is empty. State attributes are written only when they apply, because the browser treats the
/// presence of a boolean attribute as true.
#[component]
pub fn Select(
    options: Vec<SelectOption>,
    #[props(default)] id: String,
    #[props(default)] name: String,
    #[props(default)] value: String,
    #[props(default)] placeholder: String,
    #[props(default)] required: bool,
    #[props(default)] disabled: bool,
    #[props(default)] invalid: bool,
    #[props(default)] describedby: String,
    /// Extra classes for the wrapper, for laying the drop-down out in a toolbar.
    #[props(default)] class: String,
    /// The accessible name when there is no `<label for>` (a drop-down in a toolbar).
    #[props(default)] aria_label: String,
    /// Shown before the current label inside the button (a colour swatch, an icon). Decorative.
    #[props(default)] leading: Option<Element>,
    /// Shown before each option's label in the list, given the option's index (a swatch, an icon). Decorative.
    #[props(default)] option_leading: Option<Callback<usize, Element>>,
    #[props(default)] oninput: EventHandler<String>,
) -> Element {
    let base = if id.is_empty() { format!("dropdown-{}", current_scope_id().0) } else { id };
    let list_id = format!("{base}-list");
    let option_id = {
        let base = base.clone();
        move |i: usize| format!("{base}-option-{i}")
    };
    let mut open = use_signal(|| false);
    let mut active = use_signal(|| 0usize);
    let mut typed = use_signal(|| (String::new(), 0.0f64));
    let count = options.len();
    let selected = options.iter().position(|o| o.value == value);
    let (label, is_placeholder) = match selected {
        Some(i) => (options[i].label.clone(), false),
        None if !placeholder.is_empty() => (placeholder.clone(), true),
        None => ("\u{a0}".to_string(), false),
    };
    let label_class = if is_placeholder { "dropdown-label is-placeholder" } else { "dropdown-label" };
    let list_class = if open() { "dropdown-list is-open" } else { "dropdown-list" };
    let wrapper_class = if class.is_empty() { "dropdown".to_string() } else { format!("dropdown {class}") };

    let key_options = options.clone();
    let key_base = base.clone();
    let key_list = list_id.clone();
    let key_option_id = option_id.clone();
    let click_base = base.clone();
    let click_list = list_id.clone();
    let click_option_id = option_id.clone();

    rsx! {
        div { class: "{wrapper_class}",
            if !name.is_empty() {
                input { r#type: "hidden", name: "{name}", value: "{value}" }
            }
            button {
                class: "input dropdown-button",
                id: "{base}",
                r#type: "button",
                role: "combobox",
                aria_label: non_empty(&aria_label),
                aria_haspopup: "listbox",
                aria_expanded: "{open()}",
                aria_controls: "{list_id}",
                aria_activedescendant: if open() && count > 0 { Some(option_id(active())) } else { None },
                aria_required: if required { Some("true") } else { None },
                aria_invalid: if invalid { Some("true") } else { None },
                aria_describedby: non_empty(&describedby),
                disabled: if disabled { Some("true") } else { None },
                onclick: move |_| {
                    if open() {
                        open.set(false);
                    } else {
                        active.set(selected.unwrap_or(0));
                        open.set(true);
                        place_list(&click_base, &click_list, &click_option_id(selected.unwrap_or(0)));
                    }
                },
                onblur: move |_| open.set(false),
                onkeyup: move |evt: KeyboardEvent| {
                    // Space activates a button when it is released: keep that from toggling the list again.
                    if evt.key().to_string() == " " {
                        evt.prevent_default();
                    }
                },
                onkeydown: move |evt: KeyboardEvent| {
                    let m = evt.modifiers();
                    if m.ctrl() || m.meta() || m.alt() {
                        return;
                    }
                    let key = evt.key().to_string();
                    let Some(action) = key_action(&key, open()) else { return };
                    match action {
                        DropdownKey::Open => {
                            evt.prevent_default();
                            let start = match key.as_str() {
                                "Home" => 0,
                                "End" => count.saturating_sub(1),
                                _ => selected.unwrap_or(0),
                            };
                            active.set(start);
                            open.set(true);
                            place_list(&key_base, &key_list, &key_option_id(start));
                        }
                        DropdownKey::Close => {
                            // Tab moves on as usual; Escape must not also close a dialog around the list.
                            if key == "Escape" {
                                evt.prevent_default();
                                evt.stop_propagation();
                            }
                            open.set(false);
                        }
                        DropdownKey::Choose => {
                            evt.prevent_default();
                            if let Some(o) = key_options.get(active()) {
                                oninput.call(o.value.clone());
                            }
                            open.set(false);
                        }
                        DropdownKey::Type => {
                            let now = now_ms();
                            let (so_far, at) = typed();
                            let mut buffer = if now - at > 700.0 { String::new() } else { so_far };
                            buffer.push_str(&key);
                            typed.set((buffer.clone(), now));
                            let labels: Vec<&str> = key_options.iter().map(|o| o.label.as_str()).collect();
                            if let Some(i) = type_ahead(&labels, active(), &buffer) {
                                evt.prevent_default();
                                active.set(i);
                                if !open() {
                                    open.set(true);
                                    place_list(&key_base, &key_list, &key_option_id(i));
                                } else {
                                    reveal(&key_option_id(i));
                                }
                            }
                        }
                        DropdownKey::Next | DropdownKey::Previous | DropdownKey::First | DropdownKey::Last => {
                            evt.prevent_default();
                            let i = step(active(), count, action);
                            active.set(i);
                            reveal(&key_option_id(i));
                        }
                    }
                },
                if let Some(leading) = &leading {
                    span { class: "dropdown-leading", aria_hidden: "true", {leading.clone()} }
                }
                span { class: "{label_class}", "{label}" }
                span { class: "select-chevron", aria_hidden: "true" }
            }
            ul {
                class: "{list_class}",
                id: "{list_id}",
                role: "listbox",
                aria_labelledby: "{base}",
                // A list long enough to scroll would be a Tab stop; the button operates it, so it never is one.
                tabindex: "-1",
                // Pressing an option must not take focus from the button, or the list would close first.
                onmousedown: move |evt| evt.prevent_default(),
                for (i, option) in options.iter().enumerate() {
                    li {
                        key: "{option.value}",
                        id: option_id(i),
                        class: if open() && active() == i { "dropdown-option is-active" } else { "dropdown-option" },
                        role: "option",
                        aria_selected: "{selected == Some(i)}",
                        // With a description, the option is named by its label alone and described by the rest.
                        aria_labelledby: option.description.as_ref().map(|_| format!("{}-label", option_id(i))),
                        aria_describedby: option.description.as_ref().map(|_| format!("{}-description", option_id(i))),
                        onmouseenter: move |_| active.set(i),
                        onclick: {
                            let value = option.value.clone();
                            move |_| {
                                oninput.call(value.clone());
                                open.set(false);
                            }
                        },
                        if let Some(lead) = option_leading {
                            span { class: "dropdown-option-leading", aria_hidden: "true", {lead.call(i)} }
                        }
                        if let Some(description) = &option.description {
                            span { class: "dropdown-option-text",
                                span { class: "dropdown-option-label", id: "{option_id(i)}-label", "{option.label}" }
                                span { class: "dropdown-option-description", id: "{option_id(i)}-description", "{description}" }
                            }
                        } else {
                            span { class: "dropdown-option-label", "{option.label}" }
                        }
                        span { class: "dropdown-check", aria_hidden: "true" }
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

    #[test]
    fn off_the_browser_the_clock_still_runs_so_type_ahead_forgets_old_keys() {
        // Desktop delivers keys too: a stopped clock would keep every key ever typed in the buffer.
        let start = now_ms();
        std::thread::sleep(std::time::Duration::from_millis(30));
        let later = now_ms();
        assert!(later - start >= 30.0, "{start} then {later}");
    }

    fn plans() -> Vec<SelectOption> {
        vec![SelectOption::new("free", "Free"), SelectOption::new("pro", "Pro"), SelectOption::new("team", "Team")]
    }

    fn attr<'a>(html: &'a str, name: &str) -> &'a str {
        let at = html.find(&format!(r#" {name}=""#)).unwrap_or_else(|| panic!("{name} missing: {html}"));
        let start = at + name.len() + 3;
        &html[start..start + html[start..].find('"').unwrap()]
    }

    #[test]
    fn an_option_with_a_description_shows_it_under_its_label() {
        fn app() -> Element {
            rsx! { Select { id: "m", options: vec![SelectOption::new("a", "Opus").describe("Most capable"), SelectOption::new("b", "Haiku")], value: "a" } }
        }
        let html = render(app);
        assert!(
            html.contains(r#"<li id="m-option-0" class="dropdown-option" role="option" aria-selected="true" aria-labelledby="m-option-0-label" aria-describedby="m-option-0-description">"#),
            "named by its label only, described by its description: {html}"
        );
        assert!(
            html.contains(r#"<span class="dropdown-option-text"><span class="dropdown-option-label" id="m-option-0-label">Opus</span><span class="dropdown-option-description" id="m-option-0-description">Most capable</span></span>"#),
            "{html}"
        );
        assert!(!html.contains("m-option-1-label") && !html.contains("m-option-1-description"), "an option without one keeps its plain markup: {html}");
        assert!(html.contains(r#"aria-selected="false"><span class="dropdown-option-label">Haiku</span><span class="dropdown-check""#), "{html}");
        assert!(html.contains(r#"<span class="dropdown-label">Opus</span>"#), "the button shows the label only: {html}");
    }

    // ---- behaviour that does not need a browser

    #[test]
    fn closed_the_arrows_enter_and_space_open_the_list_and_letters_search() {
        for k in ["ArrowDown", "ArrowUp", "Enter", " ", "Home", "End"] {
            assert_eq!(key_action(k, false), Some(DropdownKey::Open), "{k}");
        }
        assert_eq!(key_action("p", false), Some(DropdownKey::Type));
        assert_eq!(key_action("Escape", false), None, "nothing to close: let a surrounding dialog have it");
        assert_eq!(key_action("Tab", false), None);
    }

    #[test]
    fn open_the_keys_move_choose_close_and_search() {
        assert_eq!(key_action("ArrowDown", true), Some(DropdownKey::Next));
        assert_eq!(key_action("ArrowUp", true), Some(DropdownKey::Previous));
        assert_eq!(key_action("Home", true), Some(DropdownKey::First));
        assert_eq!(key_action("End", true), Some(DropdownKey::Last));
        assert_eq!(key_action("Enter", true), Some(DropdownKey::Choose));
        assert_eq!(key_action(" ", true), Some(DropdownKey::Choose));
        assert_eq!(key_action("Escape", true), Some(DropdownKey::Close));
        assert_eq!(key_action("Tab", true), Some(DropdownKey::Close));
        assert_eq!(key_action("t", true), Some(DropdownKey::Type));
        assert_eq!(key_action("F5", true), None, "other keys are left alone");
        assert_eq!(key_action("Shift", true), None);
    }

    #[test]
    fn moving_stops_at_the_ends() {
        assert_eq!(step(0, 3, DropdownKey::Next), 1);
        assert_eq!(step(2, 3, DropdownKey::Next), 2, "no wrap past the last");
        assert_eq!(step(1, 3, DropdownKey::Previous), 0);
        assert_eq!(step(0, 3, DropdownKey::Previous), 0, "no wrap past the first");
        assert_eq!(step(1, 3, DropdownKey::First), 0);
        assert_eq!(step(1, 3, DropdownKey::Last), 2);
        assert_eq!(step(0, 0, DropdownKey::Last), 0, "an empty list stays at 0");
    }

    #[test]
    fn typing_finds_the_next_label_that_starts_with_it() {
        let labels = ["Apple", "Apricot", "Banana", "Blueberry"];
        assert_eq!(type_ahead(&labels, 0, "b"), Some(2));
        assert_eq!(type_ahead(&labels, 2, "b"), Some(3), "the same letter again cycles on");
        assert_eq!(type_ahead(&labels, 3, "b"), Some(2), "and wraps");
        assert_eq!(type_ahead(&labels, 0, "bl"), Some(3), "a longer word narrows it");
        assert_eq!(type_ahead(&labels, 0, "AP"), Some(0), "case is ignored");
        assert_eq!(type_ahead(&labels, 0, "z"), None);
        assert_eq!(type_ahead(&labels, 0, ""), None);
        assert_eq!(type_ahead(&[], 0, "a"), None);
    }

    // ---- markup

    #[test]
    fn it_is_a_button_that_controls_a_listbox_and_starts_closed() {
        fn app() -> Element {
            rsx! { Select { id: "plan", options: plans(), value: "pro" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<button"#) && html.contains(r#"role="combobox""#), "{html}");
        assert!(html.contains(r#"aria-haspopup="listbox""#) && html.contains(r#"aria-expanded="false""#), "{html}");
        assert_eq!(attr(&html, "id"), "plan", "the button takes the id so a label's for reaches it: {html}");
        let list = attr(&html, "aria-controls");
        assert!(html.contains(&format!(r#"id="{list}""#)) && html.contains(r#"role="listbox""#), "{html}");
        assert!(!html.contains("aria-activedescendant"), "nothing is highlighted while closed: {html}");
        assert!(!html.contains("is-open"), "{html}");
    }

    #[test]
    fn the_list_is_never_a_tab_stop_even_when_long_enough_to_scroll() {
        fn app() -> Element {
            rsx! { Select { id: "plan", options: plans(), value: "pro" } }
        }
        let html = render(app);
        let list = &html[html.find("<ul").unwrap()..];
        let list = &list[..list.find('>').unwrap()];
        assert!(list.contains(r#"tabindex="-1""#), "a scrollable region is a Tab stop unless told otherwise: {list}");
    }

    #[test]
    fn the_listbox_has_one_option_per_choice_and_marks_only_the_current_one() {
        fn app() -> Element {
            rsx! { Select { id: "plan", options: plans(), value: "pro" } }
        }
        let html = render(app);
        assert_eq!(html.matches(r#"role="option""#).count(), 3, "{html}");
        assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"aria-selected="false""#).count(), 2, "{html}");
        assert!(html.contains("Free") && html.contains("Pro") && html.contains("Team"), "{html}");
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let mut s = ids.clone();
        s.sort();
        s.dedup();
        assert_eq!(s.len(), ids.len(), "duplicate ids: {ids:?}");
    }

    #[test]
    fn the_button_shows_the_current_label_or_the_placeholder_when_empty() {
        fn chosen() -> Element {
            rsx! { Select { id: "a", options: plans(), value: "team", placeholder: "Choose a plan" } }
        }
        fn empty() -> Element {
            rsx! { Select { id: "b", options: plans(), placeholder: "Choose a plan" } }
        }
        let html = render(chosen);
        assert!(html.contains(r#"<span class="dropdown-label">Team</span>"#), "{html}");
        let html = render(empty);
        assert!(html.contains(r#"<span class="dropdown-label is-placeholder">Choose a plan</span>"#), "{html}");
        assert_eq!(html.matches("aria-selected=\"true\"").count(), 0, "nothing is selected: {html}");
    }

    #[test]
    fn a_form_gets_the_value_from_a_hidden_input_only_when_named() {
        fn named() -> Element {
            rsx! { Select { id: "a", name: "plan", options: plans(), value: "pro" } }
        }
        fn anonymous() -> Element {
            rsx! { Select { id: "b", options: plans(), value: "pro" } }
        }
        let html = render(named);
        assert!(html.contains(r#"type="hidden""#) && html.contains(r#"name="plan""#) && html.contains(r#"value="pro""#), "{html}");
        assert!(!render(anonymous).contains(r#"type="hidden""#));
    }

    #[test]
    fn state_is_written_only_when_it_applies_and_the_chevron_is_decorative() {
        fn plain() -> Element {
            rsx! { Select { options: plans() } }
        }
        let html = render(plain);
        for attr in ["disabled", "aria-invalid", "aria-describedby", "aria-required", "aria-activedescendant"] {
            assert!(!html.contains(attr), "{attr} must be absent: {html}");
        }
        assert!(html.contains(r#"class="select-chevron" aria-hidden="true""#), "{html}");
        fn all() -> Element {
            rsx! { Select { id: "s", options: plans(), required: true, disabled: true, invalid: true, describedby: "s-error" } }
        }
        let html = render(all);
        assert!(html.contains("disabled") && html.contains(r#"aria-required="true""#), "{html}");
        assert!(html.contains(r#"aria-invalid="true""#) && html.contains(r#"aria-describedby="s-error""#), "{html}");
    }

    #[test]
    fn two_drop_downs_never_share_ids() {
        fn app() -> Element {
            rsx! {
                Select { options: plans() }
                Select { options: plans() }
            }
        }
        let html = render(app);
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let mut s = ids.clone();
        s.sort();
        s.dedup();
        assert_eq!(s.len(), ids.len(), "duplicate ids: {ids:?}");
    }

    #[test]
    fn extra_classes_go_on_the_wrapper_and_a_toolbar_drop_down_can_be_named() {
        fn app() -> Element {
            rsx! { Select { id: "p", options: plans(), class: "toolbar-pick", aria_label: "Plan" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<div class="dropdown toolbar-pick">"#), "{html}");
        assert!(html.contains(r#"aria-label="Plan""#), "{html}");
        fn plain() -> Element {
            rsx! { Select { options: plans() } }
        }
        let html = render(plain);
        assert!(html.contains(r#"<div class="dropdown">"#) && !html.contains(r#" aria-label=""#), "no empty class or name: {html}");
    }

    #[test]
    fn a_leading_element_sits_inside_the_button_before_the_label_and_is_hidden_from_assistive_technology() {
        fn app() -> Element {
            rsx! { Select { id: "p", options: plans(), value: "pro", leading: rsx! { span { id: "swatch" } } } }
        }
        let html = render(app);
        let button = &html[html.find("<button").unwrap()..html.find("</button>").unwrap()];
        assert!(button.contains(r#"<span class="dropdown-leading" aria-hidden="true"><span id="swatch"></span></span>"#), "{button}");
        assert!(button.find("dropdown-leading").unwrap() < button.find("dropdown-label").unwrap(), "{button}");
        fn plain() -> Element {
            rsx! { Select { options: plans() } }
        }
        assert!(!render(plain).contains("dropdown-leading"), "nothing is drawn without one");
    }

    #[test]
    fn an_option_leading_element_sits_before_each_option_label_and_is_hidden_from_assistive_technology() {
        fn app() -> Element {
            let lead = use_callback(|i: usize| rsx! { i { "{i}" } });
            rsx! { Select { id: "p", options: plans(), value: "pro", option_leading: lead } }
        }
        let html = render(app);
        assert!(html.contains(r#"<span class="dropdown-option-leading" aria-hidden="true"><i>1</i></span><span class="dropdown-option-label">"#), "{html}");
        assert_eq!(html.matches("dropdown-option-leading").count(), plans().len(), "{html}");
        fn plain() -> Element {
            rsx! { Select { options: plans(), value: "pro" } }
        }
        assert!(!render(plain).contains("dropdown-option-leading"), "nothing is drawn without one");
    }

    #[test]
    fn an_option_with_a_leading_element_and_a_description_keeps_its_text_at_the_start() {
        // The label and description share .dropdown-option-text; without the auto margin that a bare label gets, the
        // text block drifted with the space between it and the check (DAU-185).
        let css = crate::styles::COMPONENTS_SRC;
        assert!(css.contains("\n.dropdown-option-leading + .dropdown-option-text { margin-inline-end: auto; }"));
    }
}
