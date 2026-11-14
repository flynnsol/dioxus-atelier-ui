use dioxus::prelude::*;

/// Which way a [`ButtonGroup`] lays out its buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// The class list for a button group.
pub fn button_group_class(orientation: ButtonGroupOrientation, attached: bool) -> String {
    let mut c = String::from("button-group");
    c.push_str(match orientation {
        ButtonGroupOrientation::Horizontal => " button-group--horizontal",
        ButtonGroupOrientation::Vertical => " button-group--vertical",
    });
    if attached {
        c.push_str(" button-group--attached");
    }
    c
}

/// A set of related buttons, such as `ButtonGroup { label: "Text alignment", Button { "Left" } Button { "Right" } }`.
///
/// It is a `role="group"` named by `label`, so a screen reader announces the set before its buttons.
/// The buttons stay native buttons, each its own tab stop. Lay them out in a row (the default) or a
/// column with `orientation`; `attached` joins them into one bar with shared borders. Each button keeps
/// its 44px touch target, and the colours come from tokens, so it follows the light and dark themes.
#[component]
pub fn ButtonGroup(
    #[props(into)] label: String,
    #[props(default)] orientation: ButtonGroupOrientation,
    #[props(default)] attached: bool,
    children: Element,
) -> Element {
    // An attached row may wrap; its id lets the script round the ends of every line, not only the first and last.
    // The effect follows `attached` and `orientation`: it starts the script when the row can wrap and stops it (the
    // observers disconnected, the marks removed) when it no longer can or the group goes away. Until the script's
    // first pass, the first and last child are rounded by CSS alone, so only a row that is already wrapped can show
    // square line ends, for the one frame before the effect runs.
    let wraps = attached && orientation == ButtonGroupOrientation::Horizontal;
    let base = use_hook(|| format!("button-group-{}", dioxus::core::current_scope_id().0));
    let id = wraps.then(|| base.clone());
    let key = base.clone();
    use_effect(use_reactive!(|wraps| {
        document::eval(&if wraps { line_ends_script(&key) } else { line_ends_stop_script(&key) });
    }));
    let gone = base.clone();
    use_drop(move || {
        document::eval(&line_ends_stop_script(&gone));
    });
    rsx! {
        div { class: button_group_class(orientation, attached), role: "group", aria_label: "{label}", id, {children} }
    }
}

/// Marks the first and last button of each line of the group `id` with `data-line-start` and `data-line-end`, again
/// whenever it resizes or its buttons change. A button starts a line when its centre is lower than the one before.
/// The observers are kept in `window.__atelierLines[id]` as a function that stops them, for [`line_ends_stop_script`].
fn line_ends_script(id: &str) -> String {
    format!(
        "(() => {{ const g = document.getElementById('{id}'), all = window.__atelierLines ??= {{}}; if (!g || all['{id}']?.g === g) return;
  all['{id}']?.();
  const mid = b => b.offsetTop + b.offsetHeight / 2;
  const mark = () => {{ const bs = [...g.children]; bs.forEach((b, i) => {{
    b.toggleAttribute('data-line-start', i === 0 || Math.abs(mid(bs[i - 1]) - mid(b)) > 4);
    b.toggleAttribute('data-line-end', i === bs.length - 1 || Math.abs(mid(bs[i + 1]) - mid(b)) > 4) }}) }};
  const ro = new ResizeObserver(mark), mo = new MutationObserver(mark); ro.observe(g); mo.observe(g, {{ childList: true }}); mark();
  const stop = () => {{ ro.disconnect(); mo.disconnect(); for (const b of g.children) {{ b.removeAttribute('data-line-start'); b.removeAttribute('data-line-end') }} }};
  stop.g = g; all['{id}'] = stop }})()"
    )
}

/// Stops what [`line_ends_script`] started for `id`, if anything: disconnects its observers and removes its marks.
fn line_ends_stop_script(id: &str) -> String {
    format!("(() => {{ const all = window.__atelierLines; if (all && all['{id}']) {{ all['{id}'](); delete all['{id}'] }} }})()")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::{render, Button};
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn it_is_a_named_group_around_its_buttons() {
        fn app() -> Element {
            rsx! { ButtonGroup { label: "Text alignment", Button { "Left" } Button { "Right" } } }
        }
        let html = render(app);
        let open = &html[..html.find('>').expect("an opening tag")];
        assert!(open.starts_with("<div"), "{html}");
        assert!(open.contains(r#"class="button-group button-group--horizontal""#), "{open}");
        assert!(open.contains(r#"role="group""#) && open.contains(r#"aria-label="Text alignment""#), "{open}");
        // The buttons stay native buttons, each in the tab order.
        assert_eq!(html.matches("<button").count(), 2, "{html}");
        assert!(!html.contains("tabindex"), "{html}");
    }

    #[test]
    fn orientation_and_attached_change_only_the_class() {
        assert_eq!(button_group_class(ButtonGroupOrientation::Horizontal, false), "button-group button-group--horizontal");
        assert_eq!(button_group_class(ButtonGroupOrientation::Vertical, false), "button-group button-group--vertical");
        assert_eq!(
            button_group_class(ButtonGroupOrientation::Horizontal, true),
            "button-group button-group--horizontal button-group--attached"
        );
        fn app() -> Element {
            rsx! { ButtonGroup { label: "Zoom", orientation: ButtonGroupOrientation::Vertical, attached: true, Button { "In" } } }
        }
        assert!(render(app).contains(r#"class="button-group button-group--vertical button-group--attached""#));
    }

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn attached_buttons_share_borders_without_shrinking_the_touch_target() {
        assert!(declarations(".button-group--vertical").contains("flex-direction: column"));
        let attached = declarations(".button-group--attached > .btn");
        assert!(attached.contains("border-radius: 0"), "{attached}");
        for rule in [".button-group", ".button-group--attached > .btn", ".button-group--attached > .btn:focus-visible"] {
            let body = declarations(rule);
            assert!(!body.contains('#') && !body.contains("min-height") && !body.contains("height:"), "{rule}: {body}");
        }
        assert!(declarations(".button-group--attached > .btn:focus-visible").contains("z-index"), "focus ring on top");
    }

    #[test]
    fn a_wrapped_attached_row_rounds_the_ends_of_every_line() {
        // CSS cannot see where a row wraps, so a script marks the first and last button of each line, and the CSS
        // rounds those as it rounds the first and last child (DAU-185).
        fn app() -> Element {
            rsx! {
                ButtonGroup { label: "Sizes", attached: true, Button { "S" } }
                ButtonGroup { label: "Plain", Button { "A" } }
            }
        }
        let html = render(app);
        assert_eq!(html.matches(r#"id="button-group-"#).count(), 1, "only an attached row needs it: {html}");
        let script = line_ends_script("g1");
        assert!(script.contains("getElementById('g1')") && script.contains("ResizeObserver") && script.contains("MutationObserver"), "{script}");
        assert!(script.contains("data-line-start") && script.contains("data-line-end"), "{script}");
        // It can be stopped: when the row can no longer wrap or the group unmounts, the observers go and so do the marks.
        assert!(script.contains("ro.disconnect(); mo.disconnect()") && script.contains("removeAttribute('data-line-end')"), "{script}");
        let stop = line_ends_stop_script("g1");
        assert!(stop.contains("all['g1']()") && stop.contains("delete all['g1']"), "{stop}");
        let start = declarations(".button-group--horizontal.button-group--attached > .btn[data-line-start]");
        assert!(start.contains("border-start-start-radius: var(--radius-pill)") && start.contains("border-end-start-radius: var(--radius-pill)"), "{start}");
        let end = declarations(".button-group--horizontal.button-group--attached > .btn[data-line-end]");
        assert!(end.contains("border-start-end-radius: var(--radius-pill)") && end.contains("border-end-end-radius: var(--radius-pill)"), "{end}");
    }
}
