use super::duration::format_duration;
use super::reasoning::{default_label, is_open};
use dioxus::prelude::*;

/// The button text when no `label` is given: Reasoning's words, with how long the thinking took once it is done.
pub(crate) fn chain_label(streaming: bool, duration_ms: Option<f64>) -> String {
    match (streaming, duration_ms) {
        (true, _) => format!("{}...", default_label(true)),
        (false, Some(ms)) => format!("{} for {}", default_label(false), format_duration(ms)),
        (false, None) => default_label(false).to_string(),
    }
}

/// The icon beside a step of a [`ChainOfThought`]. Decorative: the step's text says what happened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChainOfThoughtIcon {
    /// A plain dot, for a step of thinking.
    #[default]
    Dot,
    /// A magnifier, for a search.
    Search,
    /// A page, for reading a file or a source.
    Read,
    /// A pencil, for writing or editing.
    Write,
    /// A tick, for a check or a conclusion.
    Check,
}

impl ChainOfThoughtIcon {
    fn slug(self) -> &'static str {
        match self {
            Self::Dot => "dot",
            Self::Search => "search",
            Self::Read => "read",
            Self::Write => "write",
            Self::Check => "check",
        }
    }

    /// The outline drawn in a 24-unit box with the text colour.
    fn path(self) -> &'static str {
        match self {
            Self::Dot => "M12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6z",
            Self::Search => "M11 4a7 7 0 1 0 0 14a7 7 0 1 0 0-14zM20 20l-4-4",
            Self::Read => "M6 3h9l4 4v14H6zM14 3v5h5M9 13h7M9 17h7",
            Self::Write => "M4 20h4L19 9l-4-4L4 16zM13 7l4 4",
            Self::Check => "M5 12l4 4L19 7",
        }
    }
}

/// What a reply thought through: a summary that expands into the steps it took, such as
/// `ChainOfThought { duration_ms: 12_000.0, ChainOfThoughtStep { icon: ChainOfThoughtIcon::Search, "Searched the docs" } }`.
///
/// It is a [`Reasoning`](super::Reasoning) block whose body is a list of steps: the same open rules (open while
/// `streaming`, closed when done, the user's choice sticks, `open: Some(..)` overrides and `ontoggle` reports), the
/// same native 44px button with `aria-expanded` and `aria-controls`, and the same labelled region, `aria-busy` while
/// streaming. The button says "Thinking..." beside a spinner ring while it streams and "Thought for 12s" once done
/// (from `duration_ms`); `label` replaces both. The ring holds still and the height does not animate under reduced
/// motion. Colours come from tokens, so it follows the light and dark themes and every palette.
#[component]
pub fn ChainOfThought(
    #[props(default)] streaming: bool,
    #[props(default)] duration_ms: Option<f64>,
    #[props(default, into)] label: Option<String>,
    #[props(default)] open: Option<bool>,
    #[props(default)] ontoggle: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    let scope = dioxus::core::current_scope_id().0;
    let mut chosen = use_signal(|| None::<bool>);
    let shown = is_open(open, chosen(), streaming);
    let head_id = format!("chain-of-thought-head-{scope}");
    let body_id = format!("chain-of-thought-body-{scope}");
    let text = label.unwrap_or_else(|| chain_label(streaming, duration_ms));
    let streaming_class = if streaming { " chain-of-thought--streaming" } else { "" };
    let open_class = if shown { " open" } else { "" };
    rsx! {
        div { class: "reasoning chain-of-thought{streaming_class}{open_class}",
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
                if streaming {
                    span { class: "spinner chain-of-thought-spinner", aria_hidden: "true",
                        span { class: "spinner-ring" }
                    }
                } else {
                    span { class: "reasoning-dot", aria_hidden: "true" }
                }
                span { class: "reasoning-label", "{text}" }
                span { class: "reasoning-chevron", aria_hidden: "true" }
            }
            div {
                id: "{body_id}",
                class: "reasoning-body",
                role: "region",
                aria_labelledby: "{head_id}",
                aria_busy: "{streaming}",
                div { class: "reasoning-inner",
                    ol { class: "chain-of-thought-steps", {children} }
                }
            }
        }
    }
}

/// One step a [`ChainOfThought`] took, an item of its list: an icon (decorative, a dot by default), the text, and an
/// optional `detail` line under it, such as `ChainOfThoughtStep { icon: ChainOfThoughtIcon::Read, detail: "3 pages", "Read the guide" }`.
#[component]
pub fn ChainOfThoughtStep(
    #[props(default)] icon: ChainOfThoughtIcon,
    #[props(default, into)] detail: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        li { class: "chain-of-thought-step",
            span { class: "chain-of-thought-icon chain-of-thought-icon--{icon.slug()}", aria_hidden: "true",
                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                    path { d: icon.path() }
                }
            }
            span { class: "chain-of-thought-text",
                span { {children} }
                if let Some(detail) = detail {
                    span { class: "chain-of-thought-detail", "{detail}" }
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
        crate::styles::css_section("ChainOfThought")
    }

    fn attr<'a>(html: &'a str, name: &str) -> &'a str {
        let at = html.find(&format!(r#"{name}=""#)).unwrap_or_else(|| panic!("{name} not found in {html}"));
        let start = at + name.len() + 2;
        &html[start..start + html[start..].find('"').unwrap()]
    }

    #[test]
    fn the_label_says_thinking_then_how_long_it_thought() {
        assert_eq!(chain_label(true, Some(4_000.0)), "Thinking...");
        assert_eq!(chain_label(false, Some(12_000.0)), "Thought for 12s");
        assert_eq!(chain_label(false, None), "Thought");
    }

    #[test]
    fn while_streaming_it_is_open_busy_and_shows_a_spinner() {
        fn app() -> Element {
            rsx! {
                ChainOfThought { streaming: true,
                    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Search, "Searched the docs" }
                }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"class="reasoning chain-of-thought chain-of-thought--streaming open""#), "{html}");
        assert!(html.contains(r#"<button"#) && html.contains(r#"type="button""#) && html.contains(r#"aria-expanded="true""#), "{html}");
        assert!(html.contains(">Thinking...<") && html.contains(r#"aria-busy="true""#), "{html}");
        assert!(html.contains(r#"class="spinner-ring""#), "a spinner while streaming: {html}");
        assert!(!html.contains(r#"role="status""#), "no live status inside the button: {html}");
        assert!(html.contains(r#"<ol class="chain-of-thought-steps">"#), "{html}");
        assert!(html.contains(r#"class="chain-of-thought-icon chain-of-thought-icon--search" aria-hidden="true""#), "{html}");
        assert!(html.contains("Searched the docs"), "{html}");
    }

    #[test]
    fn when_done_it_is_closed_and_says_how_long_it_thought() {
        fn app() -> Element {
            rsx! {
                ChainOfThought { duration_ms: 12_000.0,
                    ChainOfThoughtStep { "Weighed the options" }
                    ChainOfThoughtStep { icon: ChainOfThoughtIcon::Check, detail: "2 of 3 agreed", "Counted the votes" }
                }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"class="reasoning chain-of-thought""#) && html.contains(r#"aria-expanded="false""#), "{html}");
        assert!(html.contains(">Thought for 12s<") && html.contains(r#"aria-busy="false""#), "{html}");
        assert!(!html.contains("spinner-ring") && html.contains(r#"class="reasoning-dot""#), "{html}");
        assert!(html.contains("chain-of-thought-icon--dot") && html.contains("chain-of-thought-icon--check"), "{html}");
        assert!(html.contains(r#"<span class="chain-of-thought-detail">2 of 3 agreed</span>"#), "{html}");
        assert_eq!(html.matches(r#"<li class="chain-of-thought-step">"#).count(), 2, "{html}");
    }

    #[test]
    fn the_button_controls_a_labelled_region_and_a_label_or_open_overrides() {
        fn app() -> Element {
            rsx! { ChainOfThought { label: "Planned the move", open: Some(true), ChainOfThoughtStep { "x" } } }
        }
        let html = render(app);
        let controls = attr(&html, "aria-controls");
        let head = attr(&html, "id");
        assert!(html.contains(&format!(r#"id="{controls}""#)), "the panel id matches aria-controls: {html}");
        assert!(html.contains(&format!(r#"role="region" aria-labelledby="{head}""#)), "{html}");
        assert!(html.contains(">Planned the move<") && html.contains(r#"aria-expanded="true""#), "{html}");
    }

    /// The lengths the steps may write themselves, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 1] = [
        "1px", // the rail between the icons
    ];

    #[test]
    fn it_builds_on_the_reasoning_styles_and_its_own_are_drawn_from_tokens() {
        crate::styles::assert_tokens_only(section(), &OWN_LENGTHS);
        // The head (a 44px target), the height animation and their reduced-motion rules are Reasoning's.
        assert!(COMPONENTS_SRC.contains(".reasoning-head {") && COMPONENTS_SRC.contains(".reasoning.open .reasoning-body"));
    }

    #[test]
    fn its_motion_stops_for_reduced_motion() {
        let reduced: Vec<&str> = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .collect();
        assert!(reduced.iter().any(|b| b.contains(".reasoning-body") && b.contains("transition: none")), "the height animation");
        assert!(reduced.iter().any(|b| b.contains(".spinner-ring { animation: none; }")), "the spinner");
    }
}
