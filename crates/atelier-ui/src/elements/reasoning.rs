use dioxus::prelude::*;

/// Whether the block shows: the `open` override wins, then the user's own choice, and otherwise it
/// follows `streaming` (open while the reply thinks, closed once it is done).
pub(crate) fn is_open(open: Option<bool>, chosen: Option<bool>, streaming: bool) -> bool {
    open.or(chosen).unwrap_or(streaming)
}

/// The button text when no `label` is given.
pub(crate) fn default_label(streaming: bool) -> &'static str {
    if streaming { "Thinking" } else { "Thought" }
}

/// The thinking behind a reply, in a block that opens while `streaming` is true and closes when
/// it turns false, such as `Reasoning { streaming: true, "Reading the thread..." }`.
///
/// Once the user toggles it, their choice sticks. `open: Some(..)` overrides both (then listen with
/// `ontoggle`). The toggle is a native button with `aria-expanded` and `aria-controls`, a 44px target;
/// the panel is a labelled region, `aria-busy` while streaming, and closed content is not focusable.
/// Colours come from tokens, so it follows the light and dark themes; reduced motion drops the
/// height animation and the pulse.
#[component]
pub fn Reasoning(
    #[props(default)] streaming: bool,
    #[props(default, into)] label: Option<String>,
    #[props(default)] open: Option<bool>,
    #[props(default)] ontoggle: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    let scope = dioxus::core::current_scope_id().0;
    let mut chosen = use_signal(|| None::<bool>);
    let shown = is_open(open, chosen(), streaming);
    let head_id = format!("reasoning-head-{scope}");
    let body_id = format!("reasoning-body-{scope}");
    let text = label.unwrap_or_else(|| default_label(streaming).to_string());
    let class = match (streaming, shown) {
        (true, true) => "reasoning reasoning--streaming open",
        (true, false) => "reasoning reasoning--streaming",
        (false, true) => "reasoning open",
        (false, false) => "reasoning",
    };
    rsx! {
        div { class,
            button {
                id: "{head_id}",
                class: "reasoning-head",
                r#type: "button",
                aria_expanded: "{shown}",
                aria_controls: "{body_id}",
                onclick: move |_| {
                    chosen.set(Some(!shown));
                    if let Some(handler) = ontoggle {
                        handler.call(!shown);
                    }
                },
                span { class: "reasoning-dot", aria_hidden: "true" }
                span { class: "reasoning-label", "{text}" }
                span { class: "reasoning-chevron", aria_hidden: "true" }
            }
            div {
                id: "{body_id}",
                class: "reasoning-body",
                role: "region",
                aria_labelledby: "{head_id}",
                aria_busy: "{streaming}",
                div { class: "reasoning-inner", {children} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    fn rule(selector: &str) -> &'static str {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("no {selector} rule"));
        &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()]
    }

    fn attr<'a>(html: &'a str, name: &str) -> &'a str {
        let at = html.find(&format!(r#"{name}=""#)).unwrap_or_else(|| panic!("{name} not found in {html}"));
        let start = at + name.len() + 2;
        &html[start..start + html[start..].find('"').unwrap()]
    }

    #[test]
    fn while_streaming_it_is_open_and_says_thinking() {
        fn app() -> Element {
            rsx! { Reasoning { streaming: true, "Reading the thread" } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="reasoning reasoning--streaming open""#), "{html}");
        assert!(html.contains(r#"<button"#) && html.contains(r#"type="button""#), "a native button: {html}");
        assert!(html.contains(r#"aria-expanded="true""#) && html.contains(">Thinking<"), "{html}");
        assert!(html.contains(r#"aria-busy="true""#), "{html}");
        assert!(html.contains("Reading the thread"), "{html}");
    }

    #[test]
    fn when_done_it_is_closed_and_says_thought() {
        fn app() -> Element {
            rsx! { Reasoning { "Reading the thread" } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="reasoning""#) && html.contains(r#"aria-expanded="false""#), "{html}");
        assert!(html.contains(">Thought<") && html.contains(r#"aria-busy="false""#), "{html}");
    }

    #[test]
    fn the_button_controls_a_labelled_region() {
        fn app() -> Element {
            rsx! { Reasoning { streaming: true, label: "Planning", "x" } }
        }
        let html = render(app);
        let controls = attr(&html, "aria-controls");
        let head = attr(&html, "id");
        assert!(html.contains(&format!(r#"id="{controls}""#)), "the panel id matches aria-controls: {html}");
        assert!(html.contains(&format!(r#"role="region" aria-labelledby="{head}""#)), "{html}");
        assert!(html.contains(">Planning<"), "a custom label: {html}");
    }

    #[test]
    fn it_opens_while_streaming_and_closes_when_done_unless_the_user_chose() {
        assert!(is_open(None, None, true));
        assert!(!is_open(None, None, false));
        assert!(is_open(None, Some(true), false), "the user opened it: it stays open when done");
        assert!(!is_open(None, Some(false), true), "the user closed it: it stays closed while streaming");
        assert!(is_open(Some(true), Some(false), false) && !is_open(Some(false), Some(true), true), "open overrides all");
        assert_eq!(default_label(true), "Thinking");
        assert_eq!(default_label(false), "Thought");
    }

    #[test]
    fn it_is_drawn_from_tokens_with_a_44px_target() {
        let head = rule(".reasoning-head");
        assert!(head.contains("min-height: 44px") && head.contains("var(--color-text-muted)"), "{head}");
        let body = rule(".reasoning-body");
        assert!(body.contains("grid-template-rows: 0fr"), "{body}");
        let inner = rule(".reasoning-inner");
        assert!(inner.contains("visibility: hidden"), "closed content is not focusable: {inner}");
        let start = COMPONENTS_SRC.find("/* Reasoning").expect("a Reasoning section");
        let end = start + COMPONENTS_SRC[start..].find("/* end Reasoning */").expect("its end");
        assert!(!COMPONENTS_SRC[start..end].contains('#'), "no raw colours");
    }

    #[test]
    fn it_skips_the_motion_for_reduced_motion() {
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .find(|b| b.contains(".reasoning-body"))
            .expect("a reduced-motion rule for reasoning");
        assert!(reduced.contains("transition: none") && reduced.contains("animation: none"), "{reduced}");
    }
}
