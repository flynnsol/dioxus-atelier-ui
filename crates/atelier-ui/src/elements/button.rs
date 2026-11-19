use super::navigation_menu::plain_click;
use dioxus::prelude::*;

/// Visual weight. Use one `Primary` per view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The main action: filled with the accent.
    Primary,
    /// A normal button with a border.
    #[default]
    Secondary,
    /// No border or fill until hovered; for quiet actions.
    Ghost,
}

/// Padding and text size. The touch target is at least 44px tall at every size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// The class list for a button: the base, the variant, the size, then any extras (such as a hover
/// effect like `btn--arrow`).
pub fn button_class(variant: ButtonVariant, size: ButtonSize, extra: &str) -> String {
    let mut c = String::from("btn");
    match variant {
        ButtonVariant::Primary => c.push_str(" btn--primary"),
        ButtonVariant::Ghost => c.push_str(" btn--ghost"),
        ButtonVariant::Secondary => {}
    }
    match size {
        ButtonSize::Small => c.push_str(" btn--sm"),
        ButtonSize::Large => c.push_str(" btn--lg"),
        ButtonSize::Medium => {}
    }
    if !extra.is_empty() {
        c.push(' ');
        c.push_str(extra);
    }
    c
}

/// Whether a link's click is a plain one for `onnavigate`: lock keys (Caps Lock, Num Lock) are not held modifiers.
fn plain(button: Option<dioxus::html::input_data::MouseButton>, modifiers: Modifiers) -> bool {
    plain_click(button, modifiers & (Modifiers::CONTROL | Modifiers::SHIFT | Modifiers::ALT | Modifiers::META))
}

/// What a link click does. When both `navigate` and `onclick` are set, `onnavigate` runs first.
#[derive(Debug, PartialEq, Eq)]
struct LinkClick {
    prevent_default: bool,
    navigate: bool,
    onclick: bool,
}

fn link_click(disabled: bool, has_onnavigate: bool, button: Option<dioxus::html::input_data::MouseButton>, modifiers: Modifiers) -> LinkClick {
    if disabled {
        return LinkClick { prevent_default: true, navigate: false, onclick: false };
    }
    let navigate = has_onnavigate && plain(button, modifiers);
    LinkClick { prevent_default: navigate, navigate, onclick: true }
}

/// A button, or a link that looks like one when `href` is set.
///
/// A disabled button is a real `disabled` button. A disabled link has no `href` (so it cannot be
/// followed) and says `aria-disabled` (with `role="link"`; a `role` or `aria_disabled` you pass wins, and is written once). The `disabled` attribute is only written when it applies,
/// because the browser treats the presence of a boolean attribute as true.
///
/// Any global attribute (`aria_haspopup`, `aria_expanded`, `aria_keyshortcuts`, `title`...) is passed through to the
/// element.
#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] href: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] submit: bool,
    #[props(default)] id: String,
    #[props(default)] class: String,
    #[props(default)] onclick: EventHandler<MouseEvent>,
    // With `href`: takes over a plain left click, without a reload, and gets `href` (to push a router route, say).
    // Clicks with a modifier key or another button are left to the browser (a new tab, a download).
    // It runs before `onclick`, so `onclick` cannot cancel the navigation.
    #[props(default)] onnavigate: Option<EventHandler<String>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let class = button_class(variant, size, &class);
    match href {
        Some(href) => {
            let given = |name: &str| attributes.iter().any(|a| a.name == name);
            rsx! {
            a {
                id: if id.is_empty() { None } else { Some(id.clone()) },
                class: "{class}",
                href: if disabled { None } else { Some(href.clone()) },
                role: if disabled && !given("role") { Some("link") } else { None },
                aria_disabled: if disabled && !given("aria-disabled") { Some("true") } else { None },
                onclick: move |e: MouseEvent| {
                    let c = link_click(disabled, onnavigate.is_some(), e.trigger_button(), e.modifiers());
                    if c.prevent_default {
                        e.prevent_default();
                    }
                    if let (true, Some(go)) = (c.navigate, &onnavigate) {
                        go.call(href.clone());
                    }
                    if c.onclick {
                        onclick.call(e);
                    }
                },
                ..attributes,
                {children}
            }
            }
        }
        None => rsx! {
            button {
                id: if id.is_empty() { None } else { Some(id.clone()) },
                class: "{class}",
                r#type: if submit { "submit" } else { "button" },
                disabled: if disabled { Some("true") } else { None },
                onclick: move |e| onclick.call(e),
                ..attributes,
                {children}
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn classes_compose_from_variant_size_and_extras() {
        assert_eq!(button_class(ButtonVariant::Secondary, ButtonSize::Medium, ""), "btn");
        assert_eq!(button_class(ButtonVariant::Primary, ButtonSize::Medium, ""), "btn btn--primary");
        assert_eq!(button_class(ButtonVariant::Ghost, ButtonSize::Small, ""), "btn btn--ghost btn--sm");
        assert_eq!(button_class(ButtonVariant::Primary, ButtonSize::Large, "btn--arrow"), "btn btn--primary btn--lg btn--arrow");
    }

    #[test]
    fn defaults_are_a_plain_button_that_does_not_submit() {
        fn app() -> Element {
            rsx! { Button { "Save" } }
        }
        let html = render(app);
        assert!(html.contains("<button") && html.contains(r#"class="btn""#) && html.contains(r#"type="button""#), "{html}");
        assert!(!html.contains("disabled"), "an enabled button must not carry a disabled attribute at all: {html}");
        assert!(html.contains("Save"));
    }

    #[test]
    fn can_be_a_submit_button() {
        fn app() -> Element {
            rsx! { Button { submit: true, "Go" } }
        }
        assert!(render(app).contains(r#"type="submit""#));
    }

    #[test]
    fn disabled_buttons_say_so() {
        fn app() -> Element {
            rsx! { Button { disabled: true, "No" } }
        }
        assert!(render(app).contains("disabled"));
    }

    #[test]
    fn with_an_href_it_is_a_link() {
        fn app() -> Element {
            rsx! { Button { href: "/docs", variant: ButtonVariant::Primary, "Docs" } }
        }
        let html = render(app);
        assert!(html.contains("<a ") && html.contains(r#"href="/docs""#) && html.contains("btn btn--primary"), "{html}");
        assert!(!html.contains("<button"));
    }

    #[test]
    fn a_disabled_link_cannot_be_followed() {
        fn app() -> Element {
            rsx! { Button { href: "/docs", disabled: true, "Docs" } }
        }
        let html = render(app);
        assert!(!html.contains("href="), "no href, so it cannot navigate: {html}");
        assert!(html.contains(r#"aria-disabled="true""#), "{html}");
    }

    #[test]
    fn an_id_is_written_only_when_given() {
        fn with() -> Element {
            rsx! { Button { id: "save", "x" } }
        }
        fn without() -> Element {
            rsx! { Button { "x" } }
        }
        assert!(render(with).contains(r#"id="save""#));
        assert!(!render(without).contains("id="));
    }

    #[test]
    fn aria_attributes_pass_through_to_the_button_and_the_link() {
        fn button() -> Element {
            rsx! { Button { aria_haspopup: "dialog", aria_expanded: "false", aria_keyshortcuts: "Control+K Meta+K", "Search" } }
        }
        fn link() -> Element {
            rsx! { Button { href: "/docs", aria_label: "Read the docs", "Docs" } }
        }
        let html = render(button);
        for attr in [r#"aria-haspopup="dialog""#, r#"aria-expanded="false""#, r#"aria-keyshortcuts="Control+K Meta+K""#, r#"type="button""#] {
            assert!(html.contains(attr), "{attr}: {html}");
        }
        let html = render(link);
        assert!(html.contains(r#"aria-label="Read the docs""#) && html.contains(r#"href="/docs""#), "{html}");
    }

    #[test]
    fn onnavigate_takes_plain_clicks_only_and_lock_keys_are_not_held() {
        use dioxus::html::input_data::MouseButton;
        assert!(plain(Some(MouseButton::Primary), Modifiers::empty()));
        assert!(plain(None, Modifiers::empty()), "a keyboard Enter has no button");
        assert!(plain(Some(MouseButton::Primary), Modifiers::CAPS_LOCK | Modifiers::NUM_LOCK));
        for m in [Modifiers::CONTROL, Modifiers::META, Modifiers::SHIFT, Modifiers::ALT, Modifiers::CAPS_LOCK | Modifiers::CONTROL] {
            assert!(!plain(Some(MouseButton::Primary), m), "{m:?} opens a tab, a window or a download");
        }
        assert!(!plain(Some(MouseButton::Auxiliary), Modifiers::empty()), "a middle click opens a tab");
    }

    #[test]
    fn a_link_with_onnavigate_still_has_its_href() {
        fn app() -> Element {
            rsx! { Button { href: "/docs", onnavigate: move |_: String| {}, "Docs" } }
        }
        assert!(render(app).contains(r#"href="/docs""#));
    }

    // A real click cannot be dispatched in a test: the event data needs a global platform converter that only a
    // renderer installs. So the handler's decision is a pure function, tested here.
    #[test]
    fn a_disabled_link_calls_neither_onnavigate_nor_onclick() {
        use dioxus::html::input_data::MouseButton;
        let c = link_click(true, true, Some(MouseButton::Primary), Modifiers::empty());
        assert_eq!(c, LinkClick { prevent_default: true, navigate: false, onclick: false });
    }

    #[test]
    fn a_plain_click_navigates_once_and_then_runs_onclick() {
        use dioxus::html::input_data::MouseButton;
        let c = link_click(false, true, Some(MouseButton::Primary), Modifiers::empty());
        assert_eq!(c, LinkClick { prevent_default: true, navigate: true, onclick: true });
        let c = link_click(false, true, Some(MouseButton::Primary), Modifiers::CONTROL);
        assert_eq!(c, LinkClick { prevent_default: false, navigate: false, onclick: true }, "a modifier click is the browser's");
        let c = link_click(false, false, Some(MouseButton::Primary), Modifiers::empty());
        assert_eq!(c, LinkClick { prevent_default: false, navigate: false, onclick: true }, "no onnavigate: the browser follows the href");
    }

    #[test]
    fn a_caller_role_or_aria_disabled_on_a_disabled_link_is_written_once() {
        fn app() -> Element {
            rsx! { Button { href: "/docs", disabled: true, role: "button", aria_disabled: "true", "Docs" } }
        }
        let html = render(app);
        assert_eq!(html.matches("role=").count(), 1, "{html}");
        assert_eq!(html.matches("aria-disabled=").count(), 1, "{html}");
    }
}
