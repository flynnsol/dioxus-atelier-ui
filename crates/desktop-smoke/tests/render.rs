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

#[test]
fn the_window_check_tests_every_desktop_fallback_end_state() {
    let script = check_script();
    // Every end state reaches the script, so a new one cannot be left out of the window check.
    for (name, test) in END_STATES {
        assert!(script.contains(&format!("[{name:?}, () => {test}]")), "{name} is not in the script");
    }
    // And none of the fixed ones may go missing from the list.
    for want in [
        "count-up-final", "reveal-shown", "marquee-visible", "carousel-active", "modal-opens", "theme-applied", "calendar-local-today",
        "palette-ime-enter", "copy-button-stub", "links-stay-in-window",
    ] {
        assert!(END_STATES.iter().any(|(n, _)| *n == want), "{want} is not checked in the window");
    }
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
