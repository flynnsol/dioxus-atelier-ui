use dioxus::prelude::*;

/// An on/off switch. Controlled: pass `checked` and update it from `onchange`, which receives the new state.
///
/// It is a native `<button role="switch">`, so it is in the tab order and the browser turns Space and Enter
/// into a click: the keyboard toggles it with no key handling of our own. `aria-checked` carries the state,
/// and the visible `label` inside the button is its accessible name. The whole row is at least 44px tall.
/// The thumb slides between states, and holds still for prefers-reduced-motion.
#[component]
pub fn Switch(
    checked: bool,
    #[props(into)] label: String,
    #[props(default)] id: String,
    #[props(default)] disabled: bool,
    #[props(default)] onchange: EventHandler<bool>,
) -> Element {
    rsx! {
        button {
            id: if id.is_empty() { None } else { Some(id.clone()) },
            class: "switch",
            r#type: "button",
            role: "switch",
            aria_checked: "{checked}",
            disabled: if disabled { Some("true") } else { None },
            onclick: move |_| onchange.call(!checked),
            span { class: "switch-track", aria_hidden: "true",
                span { class: "switch-thumb" }
            }
            span { class: "switch-label", "{label}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn renders_a_switch_button_with_its_visible_label() {
        fn app() -> Element {
            rsx! { Switch { checked: false, label: "Email me updates" } }
        }
        let html = render(app);
        assert!(html.starts_with("<button") && html.contains(r#"class="switch""#), "{html}");
        assert!(html.contains(r#"<span class="switch-label">Email me updates</span>"#), "{html}");
        assert!(html.contains(r#"class="switch-track" aria-hidden="true""#), "the track is decorative: {html}");
    }

    #[test]
    fn says_it_is_a_switch_and_whether_it_is_on() {
        fn off() -> Element {
            rsx! { Switch { checked: false, label: "Wi-Fi" } }
        }
        fn on() -> Element {
            rsx! { Switch { checked: true, label: "Wi-Fi" } }
        }
        let (off, on) = (render(off), render(on));
        assert!(off.contains(r#"role="switch""#) && off.contains(r#"aria-checked="false""#), "{off}");
        assert!(on.contains(r#"role="switch""#) && on.contains(r#"aria-checked="true""#), "{on}");
        // Named by its text: no aria-label to drift from what is shown.
        assert!(!on.contains("aria-label"), "{on}");
    }

    #[test]
    fn space_and_enter_toggle_it_because_it_is_a_native_non_submitting_button() {
        // A <button> is focusable, and the browser turns Space and Enter into the click that calls onchange.
        // type="button" stops Enter from also submitting a surrounding form.
        fn app() -> Element {
            rsx! { Switch { checked: false, label: "Dark mode" } }
        }
        let html = render(app);
        let open = &html[..html.find('>').unwrap()];
        assert!(open.starts_with("<button") && open.contains(r#"type="button""#), "{open}");
        assert!(!open.contains("tabindex") && !open.contains("disabled"), "it stays in the tab order: {open}");
    }

    #[test]
    fn a_disabled_switch_is_a_really_disabled_button_and_an_id_is_written_only_when_given() {
        fn app() -> Element {
            rsx! { Switch { checked: true, label: "Locked", id: "lock", disabled: true } }
        }
        let html = render(app);
        assert!(html.contains("disabled") && html.contains(r#"id="lock""#), "{html}");
        fn plain() -> Element {
            rsx! { Switch { checked: true, label: "Plain" } }
        }
        assert!(!render(plain).contains("id="));
    }

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn it_is_a_44px_target_drawn_from_tokens() {
        assert!(declarations(".switch").contains("min-height: 44px"));
        let track = declarations(".switch-track");
        assert!(track.contains("var(--color-border)") && track.contains("var(--color-surface-alt)"), "{track}");
        let on = declarations(r#".switch[aria-checked="true"] .switch-track"#);
        assert!(on.contains("var(--color-accent)"), "{on}");
        for rule in [".switch", ".switch-track", ".switch-thumb"] {
            assert!(!declarations(rule).contains('#'), "colours come from tokens in {rule}");
        }
    }

    #[test]
    fn the_thumb_slides_but_holds_still_for_reduced_motion() {
        assert!(declarations(".switch-thumb").contains("transition: transform"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .find(|b| b.contains(".switch-thumb"))
            .expect("a reduced-motion rule for the switch");
        assert!(reduced.contains("transition: none") && !reduced.contains(".kbd"), "{reduced}");
    }
}
