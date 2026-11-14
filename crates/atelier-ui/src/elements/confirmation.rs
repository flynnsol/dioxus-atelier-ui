use dioxus::prelude::*;

use super::button::{button_class, ButtonSize, ButtonVariant};
use super::plan::title_element;

/// What the reader decided in a [`Confirmation`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmationDecision {
    /// Run the action this once.
    Approve,
    /// Run it, and do not ask again for actions like it (the caller remembers that).
    AlwaysAllow,
    /// Do not run it: the safe choice.
    Deny,
}

impl ConfirmationDecision {
    /// The `data-state` of a prompt with this decision.
    fn state(self) -> &'static str {
        match self {
            Self::Approve => "approved",
            Self::AlwaysAllow => "always",
            Self::Deny => "denied",
        }
    }
}

/// The state in words: waiting, or the decision.
pub(crate) fn decision_text(decision: Option<ConfirmationDecision>) -> &'static str {
    match decision {
        None => "Waiting for approval",
        Some(ConfirmationDecision::Approve) => "Approved",
        Some(ConfirmationDecision::AlwaysAllow) => "Always allowed",
        Some(ConfirmationDecision::Deny) => "Denied",
    }
}

/// What the live region says once a decision is made: "Denied: Run this command?".
pub(crate) fn decision_announcement(decision: ConfirmationDecision, title: &str) -> String {
    let text = decision_text(Some(decision));
    if title.is_empty() { text.to_string() } else { format!("{text}: {title}") }
}

/// The decision a key press inside the prompt makes. Escape always denies, the safe way out. Enter makes the
/// `default` decision, if there is one, but only when focus is not on a button (a focused button handles its own
/// Enter); with no default it does nothing, so a stray Enter never approves.
pub(crate) fn confirmation_key(key: &str, on_button: bool, default: Option<ConfirmationDecision>) -> Option<ConfirmationDecision> {
    match key {
        "Escape" => Some(ConfirmationDecision::Deny),
        "Enter" if !on_button => default,
        _ => None,
    }
}

/// The filled button: the default action's, else Approve, except that a destructive prompt with no default fills none.
pub(crate) fn filled_choice(default_action: Option<ConfirmationDecision>, destructive: bool) -> Option<ConfirmationDecision> {
    match (default_action, destructive) {
        (Some(d), _) => Some(d),
        (None, false) => Some(ConfirmationDecision::Approve),
        (None, true) => None,
    }
}

/// An approve or deny prompt for an action before it runs, such as `Confirmation { title: "Run this command?",
/// ondecide: move |d| reply(d), code { "cargo clean" } }`.
///
/// A group named by `title` (shown as a heading with `heading_level: Some(2..=6)`, else a paragraph) and described
/// by its children: what the action will do, such as a command or a diff summary. Keep the children short, since
/// the whole description is read out with the group's name; put a long diff behind a link or a disclosure. Its state
/// shows as words ("Waiting for approval", "Approved", "Always allowed", "Denied") and as a coloured edge. The buttons
/// are Deny, Always allow (with `allow_always`) and Approve, in that order, so the safe choice comes first from the
/// keyboard; each is 44px.
///
/// Keys belong to the prompt only when focus is on the group itself or on its own buttons; keys in the children
/// (a link, a field) are left to them. There, Escape denies; Enter on a button presses that button, and Enter on
/// the group makes `default_action`, and nothing when there is none (the default), so a stray Enter never approves.
/// The default action's button is the filled one (Approve when there is none). For a destructive action set
/// `destructive`: Approve is drawn in the danger colour, not filled, and no button is filled unless `default_action`
/// says so (consider `default_action: Some(ConfirmationDecision::Deny)`). With `autofocus`, the default button (or
/// Deny) takes focus when the prompt appears: that moves the reader away from where they were, so use it only for a
/// prompt they are waiting on.
///
/// A decision calls `ondecide` once, then the buttons stay in the tab order but say `aria-disabled` and do nothing,
/// keys are no longer caught, and a polite live region announces it once ("Approved: Run this command?"). Pass
/// `decided` to show a decision already made (in a transcript, say), at first or later: it is shown, wins over one
/// made here, and is not announced. Colours come from tokens.
#[component]
pub fn Confirmation(
    #[props(into)] title: String,
    #[props(default)] heading_level: Option<u8>,
    #[props(default)] allow_always: bool,
    #[props(default)] default_action: Option<ConfirmationDecision>,
    #[props(default)] decided: Option<ConfirmationDecision>,
    #[props(default)] destructive: bool,
    #[props(default)] autofocus: bool,
    #[props(into, default = "Approve".to_string())] approve_label: String,
    #[props(into, default = "Deny".to_string())] deny_label: String,
    #[props(into, default = "Always allow".to_string())] always_label: String,
    #[props(default)] id: String,
    #[props(default)] ondecide: EventHandler<ConfirmationDecision>,
    children: Element,
) -> Element {
    let base = if id.is_empty() { format!("confirmation-{}", dioxus::core::current_scope_id().0) } else { id };
    let mut decision = use_signal(|| None::<ConfirmationDecision>);
    let mut announced = use_signal(String::new);
    // A decision passed in (now or later) wins over one made here.
    let current = decided.or(decision());
    let state = current.map_or("pending", ConfirmationDecision::state);
    let decide = {
        let title = title.clone();
        move |d: ConfirmationDecision| {
            if decided.is_none() && decision.peek().is_none() {
                decision.set(Some(d));
                announced.set(decision_announcement(d, &title));
                ondecide.call(d);
            }
        }
    };
    let filled = filled_choice(default_action, destructive);
    let focus_first = default_action.unwrap_or(ConfirmationDecision::Deny);
    let mut buttons = vec![(ConfirmationDecision::Deny, deny_label)];
    if allow_always {
        buttons.push((ConfirmationDecision::AlwaysAllow, always_label));
    }
    buttons.push((ConfirmationDecision::Approve, approve_label));
    rsx! {
        div {
            class: "confirmation",
            id: "{base}",
            role: "group",
            tabindex: "-1",
            aria_labelledby: "{base}-title",
            aria_describedby: "{base}-body",
            "data-state": state,
            // The children stop their keys and the buttons their own Enter (below), so a key that gets here came from
            // the group itself or, for Escape, from one of its buttons.
            onkeydown: {
                let mut decide = decide.clone();
                move |e: KeyboardEvent| {
                    if current.is_some() {
                        return;
                    }
                    if let Some(d) = confirmation_key(&e.key().to_string(), false, default_action) {
                        e.prevent_default();
                        decide(d);
                    }
                }
            },
            div { class: "confirmation-head",
                {title_element(heading_level, format!("{base}-title"), "confirmation-title", title.clone())}
                span { class: "confirmation-state", "{decision_text(current)}" }
            }
            div { class: "confirmation-body", id: "{base}-body", onkeydown: move |e: KeyboardEvent| e.stop_propagation(), {children} }
            div { class: "confirmation-actions",
                for (choice, text) in buttons {
                    button {
                        key: "{choice.state()}",
                        class: button_class(
                            if Some(choice) == filled { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                            ButtonSize::Medium,
                            if destructive && choice == ConfirmationDecision::Approve { "confirmation-button confirmation-button--danger" } else { "confirmation-button" },
                        ),
                        r#type: "button",
                        "data-default": if default_action == Some(choice) { Some("true") } else { None },
                        aria_disabled: if current.is_some() { Some("true") } else { None },
                        onmounted: move |e: MountedEvent| async move {
                            if autofocus && choice == focus_first && decision.peek().is_none() && decided.is_none() {
                                let _ = e.data().set_focus(true).await;
                            }
                        },
                        onkeydown: move |e: KeyboardEvent| {
                            if confirmation_key(&e.key().to_string(), true, default_action).is_none() {
                                e.stop_propagation();
                            }
                        },
                        onclick: {
                            let mut decide = decide.clone();
                            move |_| decide(choice)
                        },
                        "{text}"
                    }
                }
            }
            p { class: "sr-only", aria_live: "polite", "{announced}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ConfirmationDecision::*;
    use super::*;
    use crate::elements::render;

    #[test]
    fn each_state_reads_as_words() {
        assert_eq!(decision_text(None), "Waiting for approval");
        assert_eq!(decision_text(Some(Approve)), "Approved");
        assert_eq!(decision_text(Some(AlwaysAllow)), "Always allowed");
        assert_eq!(decision_text(Some(Deny)), "Denied");
        assert_eq!(decision_announcement(Deny, "Run this command?"), "Denied: Run this command?");
        assert_eq!(decision_announcement(Approve, ""), "Approved");
    }

    #[test]
    fn enter_off_a_button_takes_the_default_only_when_one_is_set_and_escape_denies() {
        assert_eq!(confirmation_key("Enter", false, None), None, "no default: Enter does nothing");
        assert_eq!(confirmation_key("Enter", false, Some(Approve)), Some(Approve));
        assert_eq!(confirmation_key("Enter", false, Some(Deny)), Some(Deny));
        assert_eq!(confirmation_key("Enter", true, Some(Approve)), None, "a focused button handles its own Enter");
        assert_eq!(confirmation_key("Escape", false, None), Some(Deny));
        assert_eq!(confirmation_key("Escape", true, Some(Approve)), Some(Deny), "Escape is always the safe way out");
        assert_eq!(confirmation_key(" ", false, Some(Approve)), None);
        assert_eq!(confirmation_key("a", false, Some(Approve)), None);
    }

    fn pending() -> Element {
        rsx! {
            Confirmation { id: "c", title: "Run this command?", heading_level: 3, allow_always: true,
                code { "cargo clean" }
            }
        }
    }

    #[test]
    fn a_pending_prompt_is_a_labelled_group_with_deny_first_and_an_empty_live_region() {
        let html = render(pending);
        assert!(html.contains(r#"<div class="confirmation" id="c" role="group" tabindex="-1" aria-labelledby="c-title" aria-describedby="c-body" data-state="pending""#), "{html}");
        assert!(html.contains(r#"<h3 id="c-title" class="confirmation-title">Run this command?</h3>"#), "{html}");
        assert!(html.contains(r#"<span class="confirmation-state">Waiting for approval</span>"#), "{html}");
        assert!(html.contains(r#"<div class="confirmation-body" id="c-body"><code>cargo clean</code></div>"#), "{html}");
        let deny = html.find(">Deny<").expect("Deny");
        let always = html.find(">Always allow<").expect("Always allow");
        let approve = html.find(">Approve<").expect("Approve");
        assert!(deny < always && always < approve, "the safe action comes first in the tab order: {html}");
        assert_eq!(html.matches("aria-disabled").count(), 0, "{html}");
        assert!(html.contains(r#"<p class="sr-only" aria-live="polite"></p>"#), "{html}");
        assert_eq!(html.matches("btn--primary").count(), 1, "with no default, Approve is the one filled button: {html}");
    }

    #[test]
    fn the_default_action_is_the_filled_button() {
        fn deny_default() -> Element {
            rsx! { Confirmation { title: "Delete the branch?", default_action: ConfirmationDecision::Deny, "x" } }
        }
        let html = render(deny_default);
        let filled = html.find("btn--primary").expect("one filled button");
        assert!(html[filled..].find(">Deny<").unwrap() < html[filled..].find(">Approve<").unwrap(), "{html}");
        assert!(html.contains(r#"data-default="true""#) && html.contains(r#"<p id="#), "a title without a level is a p: {html}");
        assert!(!html.contains(">Always allow<"), "{html}");
    }

    #[test]
    fn a_destructive_prompt_draws_approve_in_danger_and_fills_only_a_default() {
        assert_eq!(filled_choice(None, false), Some(Approve));
        assert_eq!(filled_choice(None, true), None);
        assert_eq!(filled_choice(Some(Deny), true), Some(Deny));
        fn app() -> Element {
            rsx! { Confirmation { title: "Drop the table?", destructive: true, "x" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<button class="btn confirmation-button confirmation-button--danger" type="button">Approve</button>"#), "{html}");
        assert!(!html.contains("btn--primary"), "{html}");
    }

    #[test]
    fn a_decision_passed_in_later_is_shown_without_being_announced() {
        use std::cell::Cell;
        thread_local!(static DECIDED: Cell<Option<ConfirmationDecision>> = const { Cell::new(None) });
        fn app() -> Element {
            rsx! { Confirmation { title: "Run it?", decided: DECIDED.with(Cell::get), "x" } }
        }
        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
        assert!(dioxus_ssr::render(&vdom).contains(r#"data-state="pending""#));
        DECIDED.with(|d| d.set(Some(Deny)));
        vdom.mark_dirty(ScopeId::APP);
        vdom.render_immediate(&mut dioxus::core::NoOpMutations);
        let html = dioxus_ssr::render(&vdom);
        assert!(html.contains(r#"data-state="denied""#) && html.contains(r#"<p class="sr-only" aria-live="polite"></p>"#), "{html}");
        assert_eq!(html.matches(r#"aria-disabled="true""#).count(), 2, "{html}");
    }

    #[test]
    fn a_decided_prompt_shows_its_decision_and_takes_no_more_input_but_does_not_announce_it() {
        fn decided() -> Element {
            rsx! { Confirmation { title: "Run this command?", decided: ConfirmationDecision::Approve, "x" } }
        }
        let html = render(decided);
        assert!(html.contains(r#"data-state="approved""#) && html.contains(r#"<span class="confirmation-state">Approved</span>"#), "{html}");
        assert_eq!(html.matches(r#"aria-disabled="true""#).count(), 2, "both buttons keep focus but do nothing: {html}");
        assert!(html.contains(r#"<p class="sr-only" aria-live="polite"></p>"#), "a past decision is not news: {html}");
    }

    /// The lengths the prompt may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 2] = [
        "1px", // the card's border
        "2px", // the group's focus ring (it takes focus for Enter), as wide as the page's own
    ];

    #[test]
    fn it_is_drawn_from_tokens_phone_first_and_a_decided_button_looks_inert() {
        let css = crate::styles::css_section("Confirmation");
        crate::styles::assert_tokens_only(css, &OWN_LENGTHS);
        for state in ["pending", "approved", "always", "denied"] {
            assert!(css.contains(&format!(r#".confirmation[data-state="{state}"]"#)), "{state}: {css}");
        }
        assert!(css.contains(r#"[aria-disabled="true"]"#), "{css}");
        let reduced = css.split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion rule");
        assert!(reduced.contains("transition: none"), "{reduced}");
    }
}
