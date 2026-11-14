//! The Widgets pages: one module per component, each with its demo, its code example and its marker.

use super::{page, Page};

pub mod accordion;
pub mod accordion_group;
pub mod carousel;
pub mod modal;
pub mod tab_panel;
pub mod tabs;

/// Every Widgets page, in registry order. Its demo, snippet and marker come from the component's module.
pub const PAGES: &[Page] = &[
    page!("accordion-group", accordion_group),
    page!("accordion", accordion),
    page!("tabs", tabs),
    page!("tab-panel", tab_panel),
    page!("modal", modal),
    page!("carousel", carousel),
];

#[cfg(test)]
mod tests {
    use crate::snippets;
    use crate::testing::render_at;

    /// The paired widget pages (AccordionGroup and Accordion, Tabs and TabPanel): each slug, its marker (what only
    /// its own demo renders), and the pair it must differ from.
    const PAIRS: [(&str, &str, &str); 4] = [
        ("accordion-group", super::accordion_group::MARKER, "accordion"),
        ("accordion", super::accordion::MARKER, "accordion-group"),
        ("tabs", super::tabs::MARKER, "tab-panel"),
        ("tab-panel", super::tab_panel::MARKER, "tabs"),
    ];

    /// The demo slot and the code slot of a widget page.
    fn slots(slug: &str) -> (String, String) {
        let html = render_at(&format!("/widgets/{slug}"));
        let page = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{slug} has no demo"));
        let (demo, code) = page.split_once(r#"class="component-page-code""#).unwrap_or_else(|| panic!("{slug} has no code"));
        (demo.to_string(), code.to_string())
    }

    fn escaped(snippet: &str) -> String {
        snippet.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
    }

    #[test]
    fn each_paired_widget_page_has_its_own_demo_marker_and_its_own_snippet() {
        for (slug, marker, pair) in PAIRS {
            let (demo, code) = slots(slug);
            let (pair_demo, _) = slots(pair);
            assert!(demo.contains(marker), "{slug}: the demo has no {marker}: {demo}");
            assert!(!pair_demo.contains(marker), "{pair}: shows {slug}'s marker {marker}, so the two demos are the same");
            let own = snippets::snippet(slug).unwrap();
            assert_ne!(Some(own), snippets::snippet(pair), "{slug} and {pair} share a snippet");
            assert!(code.contains(&format!("<code>{}</code>", escaped(own))), "{slug}: the code is not its own snippet: {code}");
            assert!(!demo.contains(r#"<pre class="code""#), "{slug}: code inside the demo");
        }
    }

    #[test]
    fn the_accordion_page_shows_one_standalone_item_and_the_group_page_three_grouped() {
        let (demo, _) = slots("accordion");
        assert_eq!(demo.matches(r#"role="region""#).count(), 1, "{demo}");
        assert!(!demo.contains("accordion-group"), "{demo}");
        let (group, _) = slots("accordion-group");
        let (group, nesting) = group.split_once(r#"id="accordion-nesting""#).expect("the nesting example follows the FAQ");
        assert_eq!(group.matches(r#"role="region""#).count(), 3, "{group}");
        assert_eq!(nesting.matches(r#"class="accordion-group""#).count(), 2, "a group inside a group: {nesting}");
        assert_eq!(group.matches(r#"aria-expanded="true""#).count(), 1, "one starts open");
    }

    #[test]
    fn the_group_page_switches_between_exclusive_and_multiple_and_the_item_page_is_controlled_with_a_rich_header() {
        let (group, group_code) = slots("accordion-group");
        assert!(group.contains(r#"role="switch""#) && group.contains(r#"data-multiple="false""#), "{group}");
        assert!(group.contains("Up and Down") && group_code.contains("multiple"), "{group}");
        let (item, item_code) = slots("accordion");
        assert_eq!(item.matches("<button").count(), 2, "the external toggle and the header: {item}");
        assert!(item.contains("Hide the order") && item.contains(r#"class="accordion-meta""#), "{item}");
        assert!(item.contains("aria-labelledby") && item_code.contains("onchange"), "{item}");
    }

    #[test]
    fn the_rich_header_slot_holds_nothing_interactive() {
        // It renders inside the header's button, where a nested control is invalid and cannot be reached.
        let (item, _) = slots("accordion");
        let meta = item.split(r#"class="accordion-meta">"#).nth(1).expect("a rich header").split("</button>").next().unwrap();
        for tag in ["<a ", "<a>", "<button", "<input", "<select", "<textarea", "<details", "tabindex", "contenteditable"] {
            assert!(!meta.contains(tag), "the header slot has {tag}: {meta}");
        }
        assert!(meta.contains("Shipped"), "{meta}");
    }

    #[test]
    fn the_tabs_page_starts_on_its_second_tab_and_the_tab_panel_page_pairs_two_panels() {
        let (tabs, _) = slots("tabs");
        let selected: Vec<&str> = tabs.split(r#"role="tab" aria-selected=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        assert_eq!(selected, ["false", "true", "false"], "initial picks the second tab: {tabs}");
        let (panel, _) = slots("tab-panel");
        assert_eq!(panel.matches(r#"role="tabpanel""#).count(), 2, "{panel}");
    }
}
