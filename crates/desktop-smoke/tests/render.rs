//! Renders the smoke page natively (with the desktop feature on), the same tree the desktop window mounts.

use desktop_smoke::{Showcase, SECTIONS};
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
