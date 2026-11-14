use super::chain_of_thought::format_duration;
use super::reasoning::is_open;
use super::task::{chevron, task_icon};
use super::ToolCallState;
use dioxus::prelude::*;

/// How many levels a run's steps are indented; a run nested deeper keeps its parent's indent, so a deep tree
/// still fits a phone.
pub const SUBAGENT_MAX_INDENT: usize = 3;

/// The indent level of a run nested `depth` levels down (0 is the top): its depth, capped at [`SUBAGENT_MAX_INDENT`].
pub fn subagent_indent(depth: usize) -> usize {
    depth.min(SUBAGENT_MAX_INDENT)
}

/// How deep the run being rendered is, passed down to the runs nested inside it.
#[derive(Clone, Copy)]
struct SubagentDepth(usize);

/// A run handed to a subagent: its own tool calls and steps, then its result, in a card that folds away, such as
/// `SubagentRun { name: "researcher", task: "Find the flaky test", state: ToolCallState::Done, result: "...", ToolCall { .. } }`.
///
/// Built on [`ToolCall`](super::ToolCall) and [`Task`](super::Task): it takes a `ToolCallState` (running, done or
/// failed), shows it with the Task icon and in words, and its children are the run's `ToolCall`s, `Task`s or nested
/// `SubagentRun`s. The header is a native 44px button with `aria-expanded` and `aria-controls`; like Reasoning it is
/// open while running and closes when done, unless the user chose (`open: Some(..)` overrides). The body is a
/// labelled region, `aria-busy` while running, and the `result` sits in a region named Result. Each level of nesting
/// indents the steps by a rail, up to [`SUBAGENT_MAX_INDENT`] levels. Colours come from tokens; the icon holds still
/// and the body does not animate under reduced motion.
#[component]
pub fn SubagentRun(
    #[props(into)] name: String,
    #[props(default, into)] task: Option<String>,
    #[props(default)] state: ToolCallState,
    #[props(default, into)] result: Option<String>,
    #[props(default)] duration_ms: Option<f64>,
    #[props(default)] open: Option<bool>,
    children: Element,
) -> Element {
    let depth = try_use_context::<SubagentDepth>().map_or(0, |d| d.0 + 1);
    use_context_provider(|| SubagentDepth(depth));
    let scope = dioxus::core::current_scope_id().0;
    let mut chosen = use_signal(|| None::<bool>);
    let running = state == ToolCallState::Running;
    let shown = is_open(open, chosen(), running);
    let head_id = format!("subagent-head-{scope}");
    let body_id = format!("subagent-body-{scope}");
    let deep = if depth >= SUBAGENT_MAX_INDENT { " subagent--deep" } else { "" };
    let open_class = if shown { " open" } else { "" };
    let slug = match state {
        ToolCallState::Running => "running",
        ToolCallState::Done => "done",
        ToolCallState::Failed => "failed",
    };
    rsx! {
        div { class: "subagent subagent--{slug}{deep}{open_class}", "data-depth": "{subagent_indent(depth)}",
            div { class: "subagent-head",
                button {
                    id: "{head_id}",
                    class: "subagent-toggle",
                    r#type: "button",
                    aria_expanded: "{shown}",
                    aria_controls: "{body_id}",
                    onclick: move |_| chosen.set(Some(!shown)),
                    {chevron("subagent-chevron")}
                    span { class: "subagent-title",
                        span { class: "subagent-name", "{name}" }
                        if let Some(task) = task {
                            span { class: "subagent-task", "{task}" }
                        }
                    }
                }
                span { class: "subagent-status",
                    {task_icon(state.into())}
                    "{state.label()}"
                    if let Some(ms) = duration_ms {
                        span { class: "subagent-duration", "{format_duration(ms)}" }
                    }
                }
            }
            div {
                id: "{body_id}",
                class: "subagent-body",
                role: "region",
                aria_labelledby: "{head_id}",
                aria_busy: "{running}",
                div { class: "subagent-inner",
                    div { class: "subagent-content",
                        div { class: "subagent-steps", {children} }
                        if let Some(result) = result {
                            div { class: "subagent-result", role: "region", aria_label: "Result",
                                span { class: "subagent-result-label", aria_hidden: "true", "Result" }
                                p { "{result}" }
                            }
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
    use crate::elements::{render, ToolCall};
    use crate::styles::COMPONENTS_SRC;

    fn section() -> &'static str {
        let start = COMPONENTS_SRC.find("/* SubagentRun").expect("a SubagentRun section");
        let end = start + COMPONENTS_SRC[start..].find("/* end SubagentRun */").expect("its end");
        &COMPONENTS_SRC[start..end]
    }

    fn attr<'a>(html: &'a str, name: &str) -> &'a str {
        let at = html.find(&format!(r#"{name}=""#)).unwrap_or_else(|| panic!("{name} not found in {html}"));
        let start = at + name.len() + 2;
        &html[start..start + html[start..].find('"').unwrap()]
    }

    #[test]
    fn the_indent_stops_growing_at_the_limit() {
        assert_eq!((0..6).map(subagent_indent).collect::<Vec<_>>(), [0, 1, 2, 3, 3, 3]);
        assert_eq!(subagent_indent(usize::MAX), SUBAGENT_MAX_INDENT);
    }

    #[test]
    fn a_running_run_is_open_and_busy_with_its_tool_calls_inside() {
        fn app() -> Element {
            rsx! {
                SubagentRun { name: "researcher", task: "Find the flaky test",
                    ToolCall { name: "grep", state: ToolCallState::Done }
                }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"class="subagent subagent--running open" data-depth="0""#), "{html}");
        assert!(html.contains(r#"<button"#) && html.contains(r#"type="button""#) && html.contains(r#"aria-expanded="true""#), "{html}");
        assert!(html.contains(">researcher<") && html.contains(">Find the flaky test<"), "{html}");
        assert!(html.contains("task-icon task-icon--running") && html.contains("Running"), "{html}");
        assert!(html.contains(r#"aria-busy="true""#) && html.contains("tool-call tool-call--done"), "{html}");
        let controls = attr(&html, "aria-controls");
        let head = attr(&html, "id");
        assert!(html.contains(&format!(r#"id="{controls}" class="subagent-body" role="region" aria-labelledby="{head}""#)), "{html}");
    }

    #[test]
    fn a_finished_run_is_closed_and_shows_its_result_and_time() {
        fn app() -> Element {
            rsx! { SubagentRun { name: "fixer", state: ToolCallState::Failed, result: "The patch did not apply", duration_ms: 12_000.0 } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="subagent subagent--failed""#) && html.contains(r#"aria-expanded="false""#), "{html}");
        assert!(html.contains("task-icon--failed") && html.contains("Failed") && html.contains(r#"<span class="subagent-duration">12s</span>"#), "{html}");
        assert!(html.contains(r#"role="region" aria-label="Result""#) && html.contains("<p>The patch did not apply</p>"), "{html}");
    }

    #[test]
    fn nested_runs_know_their_depth_and_stop_indenting_past_the_limit() {
        fn app() -> Element {
            rsx! {
                SubagentRun { name: "a", open: Some(true),
                    SubagentRun { name: "b", state: ToolCallState::Done,
                        SubagentRun { name: "c", state: ToolCallState::Done,
                            SubagentRun { name: "d", state: ToolCallState::Done,
                                SubagentRun { name: "e", state: ToolCallState::Done }
                            }
                        }
                    }
                }
            }
        }
        let html = render(app);
        for (depth, deep) in [(0, ""), (1, ""), (2, ""), (3, " subagent--deep")] {
            assert!(html.contains(&format!(r#"subagent--{}{deep}"#, if depth == 0 { "running" } else { "done" })), "{depth}: {html}");
        }
        assert_eq!(html.matches(r#"data-depth="3""#).count(), 2, "d and e both sit at the last indent: {html}");
        assert_eq!(html.matches("subagent--deep").count(), 2, "{html}");
        let ids: Vec<&str> = html.split(r#"id=""#).skip(1).map(|p| p.split('"').next().unwrap()).collect();
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(ids.len(), unique.len(), "unique ids: {ids:?}");
    }

    /// The lengths the run may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 2] = [
        "1px",  // borders and the nesting rail
        "44px", // the header button, a touch target
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_a_44px_header() {
        let css = section();
        assert!(!css.contains('#'), "raw colour in {css}");
        for word in css.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
            let is_length = word.starts_with(|c: char| c.is_ascii_digit() || c == '.') && ["px", "em"].iter().any(|u| word.ends_with(u));
            assert!(!is_length || OWN_LENGTHS.contains(&word), "raw length {word} in the SubagentRun CSS");
        }
        for (property, token) in [("border-radius:", "var(--radius-"), ("font-size:", "var(--text-")] {
            for (at, _) in css.match_indices(property) {
                assert!(css[at + property.len()..].trim_start().starts_with(token), "{}", &css[at..at + 40]);
            }
        }
        assert!(css.contains("min-height: 44px") && css.contains("visibility: hidden"), "{css}");
        assert!(css.contains(".subagent--deep > .subagent-body .subagent-steps"), "the indent stops: {css}");
        assert!(!css.contains("@media (max-width") && !css.contains("width <"), "phone first");
    }

    #[test]
    fn it_holds_still_for_reduced_motion() {
        let reduced = section().split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion rule");
        assert!(reduced.contains("transition: none"), "{reduced}");
    }
}
