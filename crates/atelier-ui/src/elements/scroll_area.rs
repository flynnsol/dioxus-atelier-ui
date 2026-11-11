use dioxus::prelude::*;

use super::input::non_empty;

/// Which way a [`ScrollArea`] scrolls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollAreaOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// A styled scroll container, such as `ScrollArea { label: "Changelog", max_height: "16rem", ... }`.
///
/// It is a `role="region"` named by `label` and a tab stop, so a keyboard user can focus it (with a visible
/// ring) and scroll it with the arrow keys, Page Up/Down, Home and End. A soft shadow shows at an edge only
/// while there is more to scroll that way; it is pure CSS, so it needs no script. `orientation` picks the
/// axis; `max_height` caps a vertical area (20rem by default). Colours come from tokens, so it follows the
/// light and dark themes; set `--scroll-area-bg` when it sits on something other than the page background.
#[component]
pub fn ScrollArea(
    #[props(into)] label: String,
    #[props(default)] orientation: ScrollAreaOrientation,
    #[props(default, into)] max_height: String,
    #[props(default)] id: String,
    children: Element,
) -> Element {
    let class = match orientation {
        ScrollAreaOrientation::Vertical => "scroll-area scroll-area--vertical",
        ScrollAreaOrientation::Horizontal => "scroll-area scroll-area--horizontal",
    };
    let style = (!max_height.is_empty()).then(|| format!("--scroll-area-max: {max_height};"));
    rsx! {
        div { class, role: "region", aria_label: "{label}", tabindex: "0", id: non_empty(&id), style, {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::styles::COMPONENTS_SRC;
    use crate::elements::render;

    /// The declarations of the first rule that starts with `selector {` on its own line.
    fn rule(selector: &str) -> &'static str {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("no {selector} rule"));
        &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()]
    }

    #[test]
    fn it_is_a_named_focusable_region_around_its_children() {
        fn app() -> Element {
            rsx! { ScrollArea { label: "Changelog", p { "Line" } } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="scroll-area scroll-area--vertical" role="region" aria-label="Changelog" tabindex="0""#), "{html}");
        assert!(html.contains("<p>Line</p></div>") && !html.contains("id=") && !html.contains("style="), "{html}");
    }

    #[test]
    fn it_scrolls_sideways_and_takes_a_height_and_an_id() {
        fn app() -> Element {
            rsx! { ScrollArea { label: "Tags", orientation: ScrollAreaOrientation::Horizontal, max_height: "12rem", id: "tags", "x" } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="scroll-area scroll-area--horizontal""#), "{html}");
        assert!(html.contains(r#"id="tags""#) && html.contains(r#"style="--scroll-area-max: 12rem;""#), "{html}");
    }

    #[test]
    fn it_shows_a_focus_ring_and_edge_shadows_drawn_from_tokens() {
        let area = rule(".scroll-area");
        assert!(area.contains("min-height: 44px") && area.contains("var(--color-text)") && !area.contains('#'), "{area}");
        assert!(rule(".scroll-area:focus-visible").contains("outline: 2px solid var(--color-accent-text)"));
        for orientation in [".scroll-area--vertical", ".scroll-area--horizontal"] {
            let r = rule(orientation);
            assert!(r.contains("background-attachment: local, local, scroll, scroll") && !r.contains('#'), "{r}");
        }
    }

    #[test]
    fn it_jumps_instead_of_gliding_for_reduced_motion() {
        assert!(rule(".scroll-area").contains("scroll-behavior: smooth"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .any(|b| b.contains(".scroll-area { scroll-behavior: auto; }"));
        assert!(reduced, "a reduced-motion rule for the scroll area");
    }
}
