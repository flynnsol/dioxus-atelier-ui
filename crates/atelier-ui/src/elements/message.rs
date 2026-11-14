//! One turn of a conversation: a [`Message`] from the person or the reply, its text in a [`Bubble`].

use dioxus::prelude::*;

/// Who a [`Message`] or [`Bubble`] is from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageRole {
    /// The person using the app; their turns sit at the inline end in the accent colour.
    #[default]
    User,
    /// The reply; it sits at the inline start on a plain surface.
    Assistant,
    /// A note from the app about the conversation itself ("Model switched"): centred muted text, no bubble.
    System,
}

impl MessageRole {
    pub fn class(self) -> &'static str {
        match self {
            MessageRole::User => "message message--user",
            MessageRole::Assistant => "message message--assistant",
            MessageRole::System => "message message--system",
        }
    }

    pub fn bubble_class(self) -> &'static str {
        match self {
            MessageRole::User => "bubble bubble--user",
            MessageRole::Assistant => "bubble bubble--assistant",
            MessageRole::System => "bubble bubble--system",
        }
    }

    /// The name a turn is read out with when it has no `author`.
    pub fn label(self) -> &'static str {
        match self {
            MessageRole::User => "You",
            MessageRole::Assistant => "Assistant",
            MessageRole::System => "System",
        }
    }
}

/// The rounded box a turn's text sits in: the accent colour for the person, a plain surface for the reply.
#[component]
pub fn Bubble(#[props(default)] role: MessageRole, children: Element) -> Element {
    rsx! {
        div { class: role.bubble_class(), {children} }
    }
}

/// One turn of a conversation: an `<article>` named by `author` (or "You" / "Assistant"), its body in a
/// [`Bubble`]. `time` shows a `<time>` (with `datetime` if given); `avatar` shows a small [`Avatar`]
/// (`""` for initials) that is hidden from screen readers, since the name is already read. `actions`
/// sit after the bubble in a `role="group"` named by `actions_label`; each is at least 44px square.
/// A new turn eases in, and holds still for prefers-reduced-motion. A [`MessageRole::System`] turn is a
/// `role="note"` of centred muted text (and its `time`), with no bubble, avatar or actions.
///
/// [`Avatar`]: crate::elements::Avatar
#[component]
pub fn Message(
    #[props(default)] role: MessageRole,
    #[props(default, into)] author: String,
    #[props(into)] avatar: Option<String>,
    #[props(default, into)] time: String,
    #[props(default, into)] datetime: String,
    #[props(default = "Message actions".to_string(), into)] actions_label: String,
    #[props(default)] actions: Option<Element>,
    children: Element,
) -> Element {
    let name = if author.is_empty() { role.label().to_string() } else { author.clone() };
    let datetime = (!datetime.is_empty()).then_some(datetime);
    if role == MessageRole::System {
        return rsx! {
            div { class: role.class(), role: "note", aria_label: "{name}",
                Bubble { role, {children} }
                if !time.is_empty() {
                    time { class: "message-time", datetime, "{time}" }
                }
            }
        };
    }
    rsx! {
        article { class: role.class(), aria_label: "{name}",
            if let Some(src) = avatar {
                span { class: "message-avatar", aria_hidden: "true",
                    crate::elements::Avatar { name: name.clone(), src: (!src.is_empty()).then_some(src), size: crate::elements::AvatarSize::Small }
                }
            }
            div { class: "message-body",
                if !author.is_empty() || !time.is_empty() {
                    p { class: "message-meta",
                        if !author.is_empty() {
                            span { class: "message-author", "{author}" }
                        }
                        if !time.is_empty() {
                            time { class: "message-time", datetime, "{time}" }
                        }
                    }
                }
                Bubble { role, {children} }
                if let Some(actions) = actions {
                    div { class: "message-actions", role: "group", aria_label: "{actions_label}", {actions} }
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

    #[test]
    fn a_bubble_is_styled_by_its_role() {
        assert_eq!(MessageRole::User.bubble_class(), "bubble bubble--user");
        assert_eq!(MessageRole::Assistant.bubble_class(), "bubble bubble--assistant");
        fn app() -> Element {
            rsx! { Bubble { role: MessageRole::Assistant, "Hello there." } }
        }
        assert_eq!(render(app), r#"<div class="bubble bubble--assistant">Hello there.</div>"#);
    }

    #[test]
    fn a_message_is_an_article_named_by_its_author_or_role() {
        fn mine() -> Element {
            rsx! { Message { "Can you help?" } }
        }
        let html = render(mine);
        assert!(html.starts_with(r#"<article class="message message--user" aria-label="You">"#), "{html}");
        assert!(html.contains(r#"<div class="bubble bubble--user">Can you help?</div>"#), "{html}");
        for absent in ["message-meta", "message-avatar", "message-actions", "<time"] {
            assert!(!html.contains(absent), "nothing optional by default ({absent}): {html}");
        }
        fn reply() -> Element {
            rsx! { Message { role: MessageRole::Assistant, "Of course." } }
        }
        assert!(render(reply).contains(r#"aria-label="Assistant""#));
    }

    #[test]
    fn author_time_and_avatar_are_shown_when_given() {
        fn app() -> Element {
            rsx! {
                Message { role: MessageRole::Assistant, author: "Atelier", time: "09:41", datetime: "2026-11-11T09:41",
                    avatar: "", "Of course."
                }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"aria-label="Atelier""#), "{html}");
        assert!(html.contains(r#"<span class="message-author">Atelier</span>"#), "{html}");
        assert!(html.contains(r#"<time class="message-time" datetime="2026-11-11T09:41">09:41</time>"#), "{html}");
        // The author is already read out, so the picture is hidden rather than named twice.
        assert!(html.contains(r#"<span class="message-avatar" aria-hidden="true"><span class="avatar avatar--sm""#), "{html}");
    }

    #[test]
    fn actions_are_a_named_group_after_the_bubble() {
        fn app() -> Element {
            rsx! { Message { role: MessageRole::Assistant, actions: rsx! { button { "Copy" } }, "Done." } }
        }
        let html = render(app);
        let group = html.find(r#"<div class="message-actions" role="group" aria-label="Message actions"><button>Copy</button></div>"#);
        assert!(group.expect(&html) > html.find("bubble").unwrap(), "actions follow the text: {html}");
        fn labelled() -> Element {
            rsx! { Message { actions_label: "Reply actions", actions: rsx! { button { "Copy" } }, "Done." } }
        }
        assert!(render(labelled).contains(r#"aria-label="Reply actions""#));
    }

    #[test]
    fn a_system_turn_is_a_named_note_without_bubble_avatar_or_actions() {
        assert_eq!(MessageRole::System.class(), "message message--system");
        assert_eq!(MessageRole::System.bubble_class(), "bubble bubble--system");
        assert_eq!(MessageRole::System.label(), "System");
        fn app() -> Element {
            rsx! {
                Message { role: MessageRole::System, avatar: "", actions: rsx! { button { "Copy" } }, "Atelier joined the conversation." }
            }
        }
        assert_eq!(
            render(app),
            r#"<div class="message message--system" role="note" aria-label="System"><div class="bubble bubble--system">Atelier joined the conversation.</div></div>"#
        );
        fn timed() -> Element {
            rsx! { Message { role: MessageRole::System, time: "09:42", datetime: "2026-11-11T09:42", "Model switched." } }
        }
        let html = render(timed);
        assert!(html.ends_with(r#"Model switched.</div><time class="message-time" datetime="2026-11-11T09:42">09:42</time></div>"#), "{html}");
    }

    #[test]
    fn a_system_note_is_centred_and_muted_with_no_bubble_box() {
        let note = declarations(".message--system");
        assert!(note.contains("margin-inline: auto") && note.contains("justify-content: center"), "{note}");
        let text = declarations(".bubble--system");
        assert!(text.contains("color: var(--color-text-muted)"), "{text}");
        assert!(text.contains("background: none") && text.contains("padding: 0"), "{text}");
        assert!(!text.contains('#'), "colours come from tokens: {text}");
    }

    #[test]
    fn the_avatar_sits_beside_the_bubble_level_with_its_first_line() {
        // The body's parts join the message's grid, so the avatar shares the bubble's row (not the name's or the
        // actions'), and is pushed down to centre on the bubble's first line: its padding plus half a 1.5 line.
        assert!(declarations(".message-body").contains("display: contents"));
        let avatar = declarations(".message-avatar");
        assert!(avatar.contains("grid-row: 2"), "{avatar}");
        assert!(avatar.contains("margin-block-start: calc(var(--space-3) + 0.75em - var(--space-4))"), "{avatar}");
        assert!(declarations(".message-body > .bubble").contains("grid-row: 2"));
    }

    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn colours_come_from_tokens_and_actions_are_44px_targets() {
        assert!(declarations(".bubble--user").contains("var(--color-accent)"));
        assert!(declarations(".bubble--assistant").contains("var(--color-surface)"));
        for rule in [".message", ".bubble", ".bubble--user", ".bubble--assistant", ".message-meta", ".message-actions > *"] {
            assert!(!declarations(rule).contains('#'), "colours come from tokens in {rule}");
        }
        let target = declarations(".message-actions > *");
        assert!(target.contains("min-width: 44px") && target.contains("min-height: 44px"), "{target}");
    }

    #[test]
    fn it_eases_in_but_holds_still_for_reduced_motion() {
        assert!(declarations(".message").contains("animation: message-in"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .find(|b| b.contains(".message"))
            .expect("a reduced-motion rule for the message");
        assert!(reduced.contains("animation: none"), "{reduced}");
    }
}
