//! Renders the smoke page natively (with the desktop feature on), the same tree the desktop window mounts.

use desktop_smoke::{check_script, Showcase, END_STATES, SECTIONS};
use dioxus::prelude::*;

fn render() -> String {
    let mut vdom = VirtualDom::new(Showcase);
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn every_section_renders_its_component() {
    let html = render();
    for (name, marker) in SECTIONS {
        assert!(html.contains(&format!(r#"data-smoke="{name}""#)), "no section for {name}");
        assert!(html.contains(marker), "{name} did not render {marker:?}");
    }
}

#[test]
fn the_page_carries_the_library_styles() {
    let html = render();
    // The tokens and the component styles are inlined, so the window is styled without a dx bundle.
    assert!(html.contains("--space-4"), "the tokens are missing");
    assert!(html.contains(".btn"), "the component styles are missing");
}

/// The end states docs/desktop-fallbacks.md says are checked in the window: the names in backticks right after
/// "window" (or "windows `a` and `b`", "windows `a`, `b` and `c`").
fn documented_end_states() -> Vec<&'static str> {
    let docs = include_str!("../../../docs/desktop-fallbacks.md");
    let mut names = Vec::new();
    // Not `split`: a name may hold "window" itself (`links-stay-in-window`).
    for (at, _) in docs.match_indices("indow") {
        let after = &docs[at + "indow".len()..];
        let mut rest = after.strip_prefix('s').unwrap_or(after);
        while let Some(name) = rest.strip_prefix(" `").and_then(|r| r.split_once('`')) {
            names.push(name.0);
            rest = name.1;
            rest = rest.strip_prefix(',').or_else(|| rest.strip_prefix(" and")).unwrap_or("");
            rest = rest.strip_prefix(" and").unwrap_or(rest);
        }
    }
    names.sort();
    names.dedup();
    names
}

#[test]
fn the_window_check_tests_every_desktop_fallback_end_state() {
    let script = check_script();
    // Every end state reaches the script, so a new one cannot be left out of the window check.
    for (name, test) in END_STATES {
        assert!(script.contains(&format!("[{name:?}, () => {test}]")), "{name} is not in the script");
    }
    let mut checked: Vec<&str> = END_STATES.iter().map(|(n, _)| *n).collect();
    assert!(!checked.is_empty());
    checked.sort();
    let all = checked.len();
    checked.dedup();
    assert_eq!(checked.len(), all, "an end state name is used twice");
    // Both ways: a documented window check that is gone, or an end state the docs do not name, fails here.
    assert_eq!(checked, documented_end_states(), "END_STATES and the window checks named in docs/desktop-fallbacks.md differ");
    let html = render();
    // Natively the counter shows its final number from the first render (no tween), and the Reveal starts hidden.
    assert!(html.contains(r#"<span aria-hidden="true">12,500</span>"#), "{html}");
    assert!(html.contains(r#"data-smoke="reveal""#) && html.contains(r#"class="reveal""#), "{html}");
}

#[test]
fn the_curated_set_covers_every_category() {
    let names: Vec<&str> = SECTIONS.iter().map(|(n, _)| *n).collect();
    for want in [
        "button", "badge", "tabs", "accordion", "modal", "popover", "dropdown-menu", "combobox", "select", "data-table",
        "calendar", "date-picker", "command-palette", "rating", "toast", "code-block", "copy-button", "dropzone",
        "marquee", "count-up", "stat-tile", "carousel", "sidebar", "tree-view",
    ] {
        assert!(names.contains(&want), "{want} is not on the smoke page");
    }
}
