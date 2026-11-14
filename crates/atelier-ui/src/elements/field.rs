use super::combobox::Combobox;
use super::input::{non_empty, Input, InputType};
use super::select::{Select, SelectOption};
use super::textarea::Textarea;
use dioxus::core::current_scope_id;
use dioxus::prelude::*;

/// Which control a [`Field`] wraps. More may be added, so a `match` on it needs a wildcard arm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldControl {
    /// A one-line text input (the default).
    #[default]
    Input,
    /// A multi-line text box.
    Textarea,
    /// The custom drop-down, [`Select`]; pass `options`.
    Select,
    /// A text input with a filtered list, [`Combobox`]; pass `options`. In a Field it is strict (only an option is
    /// a value) and says "No matches"; for free text or another empty message, use a `Combobox` with a `label`.
    Combobox,
}

/// What `maxlength` leaves of `value`, in the UTF-16 code units the browser's `maxlength` counts; below zero when
/// the page set a longer value.
pub(crate) fn remaining(maxlength: u32, value: &str) -> i64 {
    i64::from(maxlength) - value.encode_utf16().count() as i64
}

/// The visible count.
pub(crate) fn count_text(remaining: i64) -> String {
    match remaining {
        0 => "No characters left".to_string(),
        1 => "1 character left".to_string(),
        n if n < 0 => format!("{} characters over", -n),
        n => format!("{n} characters left"),
    }
}

/// How near the limit the count is: 1 at 20 left (when the limit is over 20), one more at none left. The count is
/// announced only when this rises, so a screen reader hears it at those thresholds and not at every key.
pub(crate) fn count_band(remaining: i64, maxlength: u32) -> u8 {
    u8::from(maxlength > 20 && remaining <= 20) + u8::from(remaining <= 0)
}

/// What the polite region says when the count's band goes from `before` to `now` with `left` characters left: the
/// count when it nears the limit, nothing (cleared, so the next crossing is said again) when it moves away, and `None`
/// to leave it, for no change or while an IME composition is in progress (its keys are not text yet).
pub(crate) fn count_announcement(before: u8, now: u8, composing: bool, left: i64) -> Option<String> {
    match now.cmp(&before) {
        _ if composing => None,
        std::cmp::Ordering::Greater => Some(count_text(left)),
        std::cmp::Ordering::Less => Some(String::new()),
        std::cmp::Ordering::Equal => None,
    }
}

/// A labelled control (a text input, a textarea, a drop-down or a combobox) with an optional hint and error, wired for assistive technology: the label's
/// `for` points at the input, `aria-describedby` lists the hint and the error that are present, and
/// `aria-invalid` is set while there is an error.
///
/// The error message sits in a polite live region that is always in the page, empty until there is an
/// error, so screen readers announce it when it appears. Ids come from `id`, or from the component's
/// scope (the same on the server and in the browser) when none is given.
///
/// `maxlength` sets the native attribute on an input or a textarea (not on a Select or a Combobox, which take no
/// typed value of their own). With `show_count`, a muted line under it says how many characters are left. That line
/// is not live, since it changes at every key; it describes the control, so it is read on focus, and a polite
/// announcement says it once when 20 are left (for a limit over 20) and once when none are, waiting for an IME
/// composition to end. A Select or a Combobox field ignores `show_count`.
#[component]
pub fn Field(
    label: String,
    #[props(default)] id: String,
    #[props(default)] name: String,
    #[props(default)] control: FieldControl,
    #[props(default)] input_type: InputType,
    #[props(default = 4)] rows: u32,
    #[props(default)] options: Vec<SelectOption>,
    #[props(default)] value: String,
    #[props(default)] placeholder: String,
    #[props(default)] autocomplete: String,
    #[props(default)] hint: String,
    #[props(default)] error: String,
    #[props(default)] required: bool,
    #[props(default)] disabled: bool,
    /// Ids of more elements that describe the control, after the hint and error (such as an error shown elsewhere).
    #[props(default)]
    describedby: String,
    /// Marks the control `aria-invalid` without an error of its own (one shown elsewhere, named in `describedby`).
    #[props(default)]
    invalid: bool,
    /// The native `maxlength` of an input or a textarea.
    #[props(default, into)]
    maxlength: Option<u32>,
    /// Shows the characters left under the control (needs `maxlength`).
    #[props(default)]
    show_count: bool,
    #[props(default)] oninput: EventHandler<String>,
) -> Element {
    let base = if id.is_empty() { format!("field-{}", current_scope_id().0) } else { id };
    let hint_id = format!("{base}-hint");
    let error_id = format!("{base}-error");
    let count_id = format!("{base}-count");
    // Only a text control has a count: a Select or a Combobox takes no maxlength.
    let typed = matches!(control, FieldControl::Input | FieldControl::Textarea);
    let left = maxlength.filter(|_| show_count && typed).map(|max| remaining(max, &value));
    // The polite announcement, set only when the count crosses a threshold toward the limit, and not mid-composition.
    let band = left.zip(maxlength).map_or(0, |(l, max)| count_band(l, max));
    let mut last_band = use_signal(|| band);
    let mut spoken = use_signal(String::new);
    let mut composing = use_signal(|| false);
    let is_composing = composing();
    use_effect(use_reactive!(|band, left, is_composing| {
        let before = *last_band.peek();
        if let Some(say) = count_announcement(before, band, is_composing, left.unwrap_or_default()) {
            last_band.set(band);
            spoken.set(say);
        }
    }));
    let mut described = Vec::new();
    if !hint.is_empty() {
        described.push(hint_id.clone());
    }
    if left.is_some() {
        described.push(count_id.clone());
    }
    if !error.is_empty() {
        described.push(error_id.clone());
    }
    described.extend(describedby.split_whitespace().map(String::from));
    let invalid = invalid || !error.is_empty();
    rsx! {
        div {
            class: "field",
            // Composition events bubble from the control; while one runs, the count's announcement waits.
            oncompositionstart: move |_| composing.set(true),
            oncompositionend: move |_| composing.set(false),
            label { class: "field-label", r#for: "{base}", id: "{base}-label",
                "{label}"
                if required {
                    span { class: "field-required", aria_hidden: "true", "*" }
                }
            }
            match control {
                FieldControl::Input => rsx! {
                    Input {
                        id: base.clone(),
                        name,
                        input_type,
                        value,
                        placeholder,
                        autocomplete,
                        required,
                        disabled,
                        invalid,
                        describedby: described.join(" "),
                        maxlength,
                        oninput,
                    }
                },
                FieldControl::Textarea => rsx! {
                    Textarea {
                        id: base.clone(),
                        name,
                        value,
                        placeholder,
                        rows,
                        required,
                        disabled,
                        invalid,
                        describedby: described.join(" "),
                        maxlength,
                        oninput,
                    }
                },
                FieldControl::Select => rsx! {
                    Select {
                        id: base.clone(),
                        name,
                        options,
                        value,
                        placeholder,
                        required,
                        disabled,
                        invalid,
                        describedby: described.join(" "),
                        oninput,
                    }
                },
                FieldControl::Combobox => rsx! {
                    Combobox {
                        id: base.clone(),
                        label_id: format!("{base}-label"),
                        name,
                        options,
                        value,
                        placeholder,
                        required,
                        disabled,
                        invalid,
                        describedby: described.join(" "),
                        oninput,
                    }
                },
            }
            if let Some(hint) = non_empty(&hint) {
                p { class: "field-hint", id: "{hint_id}", "{hint}" }
            }
            if let Some(left) = left {
                p { class: "field-hint field-count", id: "{count_id}", "{count_text(left)}" }
                span { class: "sr-only", aria_live: "polite", "{spoken}" }
            }
            p { class: "field-error", id: "{error_id}", aria_live: "polite",
                if invalid {
                    span { aria_hidden: "true", "!" }
                    span { "{error}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    fn attr<'a>(html: &'a str, name: &str) -> &'a str {
        let at = html.find(&format!(r#"{name}=""#)).unwrap_or_else(|| panic!("{name} missing: {html}"));
        let start = at + name.len() + 2;
        &html[start..start + html[start..].find('"').unwrap()]
    }

    #[test]
    fn the_label_points_at_the_input() {
        fn app() -> Element {
            rsx! { Field { label: "Email" } }
        }
        let html = render(app);
        let for_id = attr(&html, "for");
        assert!(html.contains(&format!(r#"<input id="{for_id}""#)) || html.contains(&format!(r#"id="{for_id}""#)), "{html}");
        assert!(html.contains("<label") && html.contains("Email"), "{html}");
    }

    #[test]
    fn an_explicit_id_is_used_for_the_input_and_its_hint_and_error() {
        fn app() -> Element {
            rsx! { Field { id: "email", label: "Email", hint: "We never share it.", error: "Enter a valid email." } }
        }
        let html = render(app);
        assert!(html.contains(r#"id="email""#) && html.contains(r#"for="email""#), "{html}");
        assert!(html.contains(r#"id="email-hint""#) && html.contains("We never share it."), "{html}");
        assert!(html.contains(r#"id="email-error""#) && html.contains("Enter a valid email."), "{html}");
        assert!(html.contains(r#"aria-describedby="email-hint email-error""#), "{html}");
        assert!(html.contains(r#"aria-invalid="true""#));
    }

    #[test]
    fn without_an_error_the_field_is_valid_and_the_live_region_is_present_but_empty() {
        fn app() -> Element {
            rsx! { Field { id: "n", label: "Name", hint: "As on your card." } }
        }
        let html = render(app);
        assert!(!html.contains("aria-invalid"), "{html}");
        assert!(html.contains(r#"aria-describedby="n-hint""#), "{html}");
        // The live region exists before an error appears, so screen readers announce it when it does.
        assert!(html.contains(r#"id="n-error""#) && html.contains(r#"aria-live="polite""#), "{html}");
        assert!(!html.contains("Enter"), "{html}");
    }

    #[test]
    fn no_hint_and_no_error_means_nothing_to_describe_it() {
        fn app() -> Element {
            rsx! { Field { id: "p", label: "Plain" } }
        }
        assert!(!render(app).contains("aria-describedby"));
    }

    #[test]
    fn required_is_marked_for_everyone() {
        fn app() -> Element {
            rsx! { Field { id: "r", label: "Email", required: true } }
        }
        let html = render(app);
        assert!(html.contains("required"), "{html}");
        assert!(html.contains(r#"class="field-required" aria-hidden="true""#), "the asterisk is decorative: {html}");
    }

    #[test]
    fn two_fields_never_share_ids() {
        fn app() -> Element {
            rsx! {
                Field { label: "One", hint: "a" }
                Field { label: "Two", hint: "b" }
            }
        }
        let html = render(app);
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len(), "duplicate ids: {ids:?}");
    }

    #[test]
    fn a_textarea_field_is_wired_like_an_input_field() {
        fn app() -> Element {
            rsx! { Field { id: "msg", label: "Message", control: FieldControl::Textarea, hint: "Be kind.", error: "Too short.", rows: 6 } }
        }
        let html = render(app);
        assert!(html.contains("<textarea") && !html.contains("<input"), "{html}");
        assert!(html.contains(r#"for="msg""#) && html.contains(r#"id="msg""#) && html.contains(r#"rows="6""#), "{html}");
        assert!(html.contains(r#"aria-describedby="msg-hint msg-error""#) && html.contains(r#"aria-invalid="true""#), "{html}");
    }

    #[test]
    fn a_select_field_is_wired_like_an_input_field() {
        fn app() -> Element {
            rsx! {
                Field {
                    id: "plan",
                    label: "Plan",
                    control: FieldControl::Select,
                    options: vec![SelectOption::new("free", "Free"), SelectOption::new("pro", "Pro")],
                    placeholder: "Choose a plan",
                    required: true,
                    error: "Pick one.",
                }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"role="combobox""#) && !html.contains("<textarea"), "{html}");
        assert!(html.contains(r#"for="plan""#) && html.contains(r#"id="plan""#) && html.contains("Choose a plan"), "{html}");
        assert!(html.contains(r#"aria-describedby="plan-error""#) && html.contains(r#"aria-invalid="true""#) && html.contains(r#"aria-required="true""#), "{html}");
        assert!(html.contains(r#"role="option""#) && html.contains("Pro"), "{html}");
    }

    #[test]
    fn a_combobox_field_labels_its_input_and_describes_it_with_the_hint_and_error() {
        fn app() -> Element {
            rsx! {
                Field {
                    label: "City",
                    id: "city",
                    control: FieldControl::Combobox,
                    options: vec![SelectOption::new("lisbon", "Lisbon"), SelectOption::new("porto", "Porto")],
                    hint: "Type to narrow the list.",
                    error: "Pick a city.",
                    required: true,
                }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<label class="field-label" for="city" id="city-label">"#), "{html}");
        assert!(html.contains(r#"role="listbox" aria-labelledby="city-label""#), "the label names the list too: {html}");
        let input = &html[html.find(r#"<input class="input combobox-input" id="city""#).expect("the combobox input takes the id")..];
        let input = &input[..input.find('>').unwrap()];
        assert!(input.contains(r#"role="combobox""#) && input.contains(r#"aria-describedby="city-hint city-error""#), "{input}");
        assert!(input.contains(r#"aria-invalid="true""#) && input.contains(r#"aria-required="true""#), "{input}");
        assert_eq!(html.matches(r#"role="option""#).count(), 2, "{html}");
    }

    #[test]
    fn the_count_says_what_is_left_in_the_units_the_browser_counts() {
        assert_eq!(remaining(10, "abc"), 7);
        assert_eq!(remaining(4, "a😀b"), 0, "maxlength counts UTF-16 code units, so an emoji takes two");
        assert_eq!(remaining(2, "abcd"), -2, "a value set by the page can be longer");
        assert_eq!(count_text(12), "12 characters left");
        assert_eq!(count_text(1), "1 character left");
        assert_eq!(count_text(0), "No characters left");
        assert_eq!(count_text(-3), "3 characters over");
    }

    #[test]
    fn the_count_is_announced_only_on_crossing_20_left_and_none_left() {
        assert_eq!(count_band(21, 100), 0);
        assert_eq!(count_band(20, 100), 1);
        assert_eq!(count_band(5, 100), 1, "no new announcement between the thresholds");
        assert_eq!(count_band(0, 100), 2);
        assert_eq!(count_band(-1, 100), 2);
        assert_eq!(count_band(15, 15), 0, "a limit of 20 or less only speaks at none left");
        assert_eq!(count_band(0, 15), 1);
        assert_eq!(count_announcement(0, 1, false, 20).as_deref(), Some("20 characters left"), "toward the limit: said");
        assert_eq!(count_announcement(2, 1, false, 5).as_deref(), Some(""), "away from it: cleared, to be said again");
        assert_eq!(count_announcement(1, 1, false, 5), None, "the same band: left alone");
        assert_eq!(count_announcement(0, 1, true, 20), None, "mid IME composition the keys are not text yet: wait");
    }

    #[test]
    fn a_select_or_combobox_field_takes_no_count() {
        fn app() -> Element {
            let options = vec![SelectOption::new("a", "A")];
            rsx! {
                Field { id: "s", label: "S", control: FieldControl::Select, options: options.clone(), maxlength: 4u32, show_count: true }
                Field { id: "c", label: "C", control: FieldControl::Combobox, options, maxlength: 4u32, show_count: true }
            }
        }
        let html = render(app);
        assert!(!html.contains("field-count") && !html.contains("-count") && !html.contains("maxlength"), "{html}");
        assert!(!html.contains(r#"<span class="sr-only" aria-live="polite">"#), "no count announcement either: {html}");
    }

    #[test]
    fn maxlength_reaches_the_input_and_the_textarea_and_the_count_describes_it() {
        fn app() -> Element {
            rsx! {
                Field { id: "nick", label: "Nickname", hint: "Optional.", value: "Ada", maxlength: 24u32, show_count: true }
                Field { id: "bio", label: "Bio", control: FieldControl::Textarea, maxlength: 280u32 }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"maxlength="24""#) && html.contains(r#"maxlength="280""#), "{html}");
        assert!(html.contains(r#"aria-describedby="nick-hint nick-count""#), "read on focus: {html}");
        assert!(html.contains(r#"<p class="field-hint field-count" id="nick-count">21 characters left</p>"#), "not live: {html}");
        assert!(html.contains(r#"<span class="sr-only" aria-live="polite"></span>"#), "silent until a threshold: {html}");
        assert_eq!(html.matches("field-count").count(), 1, "no count unless asked: {html}");
        fn plain() -> Element {
            rsx! { Field { id: "p", label: "Plain", show_count: true } }
        }
        let html = render(plain);
        assert!(!html.contains("maxlength") && !html.contains("field-count"), "a count needs a limit: {html}");
    }

    #[test]
    fn the_default_control_is_still_an_input() {
        fn app() -> Element {
            rsx! { Field { label: "Name" } }
        }
        let html = render(app);
        assert!(html.contains("<input") && !html.contains("<textarea") && !html.contains("<select"), "{html}");
    }
}
