use dioxus::prelude::*;

/// Where a tool call is: still running, done, or failed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolCallState {
    #[default]
    Running,
    Done,
    Failed,
}

impl ToolCallState {
    fn slug(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }
    /// The status text, so the state never rests on colour alone.
    pub fn label(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Done => "Done",
            Self::Failed => "Failed",
        }
    }
}

/// One tool call in a reply, from its input to its output, such as
/// `ToolCall { name: "search", state: ToolCallState::Done, input: "{..}", output: "3 results" }`.
///
/// The header is a native button (`aria-expanded`, `aria-controls`, a 44px target) that opens the
/// input and output, each in a labelled code region. The state shows as text and an icon in a
/// live status; running spins, and holds still under reduced motion. `open: Some(..)` overrides the
/// user's choice. Colours come from tokens, so it follows the light and dark themes.
#[component]
pub fn ToolCall(
    #[props(into)] name: String,
    #[props(default)] state: ToolCallState,
    #[props(default, into)] input: Option<String>,
    #[props(default, into)] output: Option<String>,
    #[props(default)] open: Option<bool>,
) -> Element {
    let scope = dioxus::core::current_scope_id().0;
    let mut chosen = use_signal(|| None::<bool>);
    let shown = open.or(chosen()).unwrap_or(false);
    let head_id = format!("tool-call-head-{scope}");
    let body_id = format!("tool-call-body-{scope}");
    let open_class = if shown { " open" } else { "" };
    let slug = state.slug();
    let parts = [("Input", input), ("Output", output)];
    rsx! {
        div { class: "tool-call tool-call--{slug}{open_class}",
            div { class: "tool-call-head",
                button {
                    id: "{head_id}",
                    class: "tool-call-toggle",
                    r#type: "button",
                    aria_expanded: "{shown}",
                    aria_controls: "{body_id}",
                    onclick: move |_| chosen.set(Some(!shown)),
                    span { class: "tool-call-chevron", aria_hidden: "true" }
                    code { class: "tool-call-name", "{name}" }
                }
                span { class: "tool-call-status", role: "status",
                    span { class: "tool-call-icon", aria_hidden: "true" }
                    "{state.label()}"
                }
            }
            div {
                id: "{body_id}",
                class: "tool-call-body",
                role: "region",
                aria_labelledby: "{head_id}",
                aria_busy: "{state == ToolCallState::Running}",
                div { class: "tool-call-inner",
                    for (label, text) in parts.into_iter().filter_map(|(l, t)| t.map(|t| (l, t))) {
                        div { key: "{label}", class: "tool-call-part", role: "region", aria_label: "{label}",
                            span { class: "tool-call-part-label", aria_hidden: "true", "{label}" }
                            pre { code { "{text}" } }
                        }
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
    use crate::styles::COMPONENTS_SRC;

    fn section() -> &'static str {
        let start = COMPONENTS_SRC.find("/* ToolCall").expect("a ToolCall section");
        let end = start + COMPONENTS_SRC[start..].find("/* end ToolCall */").expect("its end");
        &COMPONENTS_SRC[start..end]
    }

    #[test]
    fn it_renders_a_closed_native_button_header_with_a_status_text() {
        fn app() -> Element {
            rsx! { ToolCall { name: "search", input: "{{\"q\":\"rust\"}}" } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="tool-call tool-call--running""#), "{html}");
        assert!(html.contains("<button") && html.contains(r#"type="button""#), "{html}");
        assert!(html.contains(r#"aria-expanded="false""#) && html.contains(">search<"), "{html}");
        assert!(html.contains(r#"role="status""#) && html.contains("Running"), "{html}");
        assert!(html.contains(r#"aria-busy="true""#), "{html}");
    }

    #[test]
    fn open_shows_input_and_output_in_labelled_code_regions() {
        fn app() -> Element {
            rsx! { ToolCall { name: "fetch", state: ToolCallState::Done, input: "url", output: "200 OK", open: Some(true) } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="tool-call tool-call--done open""#), "{html}");
        assert!(html.contains(r#"aria-expanded="true""#) && html.contains(r#"aria-busy="false""#), "{html}");
        assert!(html.contains(r#"role="region" aria-label="Input""#), "{html}");
        assert!(html.contains(r#"role="region" aria-label="Output""#), "{html}");
        assert!(html.contains("<code>url</code>") && html.contains("<code>200 OK</code>"), "{html}");
        let at = html.find(r#"aria-controls=""#).unwrap() + 15;
        let controls = &html[at..at + html[at..].find('"').unwrap()];
        assert!(html.contains(&format!(r#"id="{controls}""#)), "{html}");
    }

    #[test]
    fn failed_says_so_in_text_and_leaves_out_a_missing_output() {
        fn app() -> Element {
            rsx! { ToolCall { name: "run", state: ToolCallState::Failed, input: "ls" } }
        }
        let html = render(app);
        assert!(html.contains("tool-call--failed") && html.contains("Failed"), "{html}");
        assert!(!html.contains(r#"aria-label="Output""#), "{html}");
        assert_eq!(ToolCallState::Done.label(), "Done");
    }

    #[test]
    fn it_is_drawn_from_tokens_with_a_44px_target_and_icons() {
        let css = section();
        assert!(css.contains("min-height: 44px") && !css.contains('#'), "tokens only");
        assert!(css.contains(".tool-call--done .tool-call-icon::before") && css.contains(".tool-call--failed .tool-call-icon::before"));
        assert!(css.contains("visibility: hidden"), "closed content is not focusable");
    }

    #[test]
    fn the_spinner_stops_for_reduced_motion() {
        let reduced = section()
            .split("@media (prefers-reduced-motion: reduce) {")
            .nth(1)
            .expect("a reduced-motion rule for tool calls");
        assert!(reduced.contains("animation: none") && reduced.contains("transition: none"), "{reduced}");
    }
}
