//! The Elements pages: one module per component, each with its demo, its code example and its marker.

use super::{page, Page};
use dioxus::prelude::*;

pub mod alert;
pub mod alert_dialog;
pub mod area_chart;
pub mod aspect_ratio;
pub mod attachment;
pub mod attachments;
pub mod avatar;
pub mod avatar_group;
pub mod badge;
pub mod banner;
pub mod bar_chart;
pub mod breadcrumb;
pub mod bubble;
pub mod button;
pub mod button_group;
pub mod calendar;
pub mod card;
pub mod chain_of_thought;
pub mod chain_of_thought_step;
pub mod chat;
pub mod checkbox;
pub mod checkpoint;
pub mod code_block;
pub mod combobox;
pub mod command_palette;
pub mod confirmation;
pub mod context_menu;
pub mod context_meter;
pub mod copy_button;
pub mod data_table;
pub mod date_picker;
pub mod drawer;
pub mod dropdown_menu;
pub mod dropdown_menu_checkbox_item;
pub mod dropdown_menu_group;
pub mod dropdown_menu_item;
pub mod dropdown_menu_radio_item;
pub mod dropdown_menu_separator;
pub mod dropdown_menu_sub;
pub mod dropzone;
pub mod email_capture;
pub mod empty_state;
pub mod feature_grid;
pub mod field;
pub mod flow_chart;
pub mod footer;
pub mod hero;
pub mod hero_stats;
pub mod hover_card;
pub mod inline_citation;
pub mod input;
pub mod input_group;
pub mod item;
pub mod item_group;
pub mod kbd;
pub mod line_chart;
pub mod logo_strip;
pub mod marquee;
pub mod menubar;
pub mod message;
pub mod message_scroller;
pub mod model_selector;
pub mod nav;
pub mod navigation_item;
pub mod navigation_link_card;
pub mod navigation_menu;
pub mod navigation_panel;
pub mod navigation_trigger;
pub mod otp_input;
pub mod pagination;
pub mod palette_picker;
pub mod plan;
pub mod popover;
pub mod pricing_card;
pub mod progress;
pub mod prompt_input;
pub mod queue;
pub mod questionnaire;
pub mod radio_group;
pub mod rating;
pub mod reasoning;
pub mod resizable;
pub mod resizable_panel;
pub mod scroll_area;
pub mod section;
pub mod select;
pub mod separator;
pub mod sheet;
pub mod sidebar;
pub mod sidebar_item;
pub mod sidebar_section;
pub mod skeleton;
pub mod slider;
pub mod sources;
pub mod spinner;
pub mod stack_trace;
pub mod stat_tile;
pub mod stepper;
pub mod streaming;
pub mod subagent_run;
pub mod suggestion;
pub mod suggestions;
pub mod switch;
pub mod table;
pub mod task;
pub mod terminal;
pub mod test_results;
pub mod testimonial;
pub mod textarea;
pub mod theme_toggle;
pub mod timeline;
pub mod toast_region;
pub mod toggle;
pub mod toggle_group;
pub mod tool_call;
pub mod tooltip;
pub mod trace;
pub mod tree_view;
pub mod typography;

/// Every Elements page, in registry order. Its demo, snippet and marker come from the component's module.
pub const PAGES: &[Page] = &[
    page!("button", button),
    page!("badge", badge),
    page!("spinner", spinner),
    page!("checkbox", checkbox),
    page!("switch", switch),
    page!("skeleton", skeleton),
    page!("separator", separator),
    page!("radio-group", radio_group),
    page!("progress", progress),
    page!("slider", slider),
    page!("rating", rating),
    page!("empty-state", empty_state),
    page!("alert", alert),
    page!("banner", banner),
    page!("breadcrumb", breadcrumb),
    page!("avatar", avatar),
    page!("pagination", pagination),
    page!("stepper", stepper),
    page!("avatar-group", avatar_group),
    page!("toggle", toggle),
    page!("toggle-group", toggle_group),
    page!("button-group", button_group),
    page!("scroll-area", scroll_area),
    page!("table", table),
    page!("data-table", data_table),
    page!("bar-chart", bar_chart),
    page!("line-chart", line_chart),
    page!("area-chart", area_chart),
    page!("flow-chart", flow_chart),
    page!("calendar", calendar),
    page!("date-picker", date_picker),
    page!("item", item),
    page!("item-group", item_group),
    page!("tooltip", tooltip),
    page!("code-block", code_block),
    page!("copy-button", copy_button),
    page!("message", message),
    page!("bubble", bubble),
    page!("prompt-input", prompt_input),
    page!("suggestions", suggestions),
    page!("suggestion", suggestion),
    page!("attachments", attachments),
    page!("attachment", attachment),
    page!("reasoning", reasoning),
    page!("inline-citation", inline_citation),
    page!("sources", sources),
    page!("streaming", streaming),
    page!("popover", popover),
    page!("hover-card", hover_card),
    page!("dropdown-menu", dropdown_menu),
    page!("dropdown-menu-item", dropdown_menu_item),
    page!("dropdown-menu-checkbox-item", dropdown_menu_checkbox_item),
    page!("dropdown-menu-radio-item", dropdown_menu_radio_item),
    page!("dropdown-menu-separator", dropdown_menu_separator),
    page!("dropdown-menu-group", dropdown_menu_group),
    page!("dropdown-menu-sub", dropdown_menu_sub),
    page!("context-menu", context_menu),
    page!("tool-call", tool_call),
    page!("chain-of-thought", chain_of_thought),
    page!("chain-of-thought-step", chain_of_thought_step),
    page!("task", task),
    page!("queue", queue),
    page!("plan", plan),
    page!("subagent-run", subagent_run),
    page!("trace", trace),
    page!("questionnaire", questionnaire),
    page!("confirmation", confirmation),
    page!("terminal", terminal),
    page!("stack-trace", stack_trace),
    page!("test-results", test_results),
    page!("checkpoint", checkpoint),
    page!("context-meter", context_meter),
    page!("model-selector", model_selector),
    page!("toast-region", toast_region),
    page!("message-scroller", message_scroller),
    page!("chat", chat),
    page!("drawer", drawer),
    page!("sheet", sheet),
    page!("alert-dialog", alert_dialog),
    page!("aspect-ratio", aspect_ratio),
    page!("kbd", kbd),
    page!("field", field),
    page!("input", input),
    page!("input-group", input_group),
    page!("otp-input", otp_input),
    page!("textarea", textarea),
    page!("select", select),
    page!("theme-toggle", theme_toggle),
    page!("palette-picker", palette_picker),
    page!("combobox", combobox),
    page!("dropzone", dropzone),
    page!("hero", hero),
    page!("hero-stats", hero_stats),
    page!("logo-strip", logo_strip),
    page!("marquee", marquee),
    page!("email-capture", email_capture),
    page!("stat-tile", stat_tile),
    page!("pricing-card", pricing_card),
    page!("testimonial", testimonial),
    page!("feature-grid", feature_grid),
    page!("timeline", timeline),
    page!("card", card),
    page!("section", section),
    page!("nav", nav),
    page!("navigation-menu", navigation_menu),
    page!("navigation-item", navigation_item),
    page!("navigation-trigger", navigation_trigger),
    page!("navigation-panel", navigation_panel),
    page!("navigation-link-card", navigation_link_card),
    page!("menubar", menubar),
    page!("command-palette", command_palette),
    page!("sidebar", sidebar),
    page!("sidebar-section", sidebar_section),
    page!("sidebar-item", sidebar_item),
    page!("tree-view", tree_view),
    page!("resizable", resizable),
    page!("resizable-panel", resizable_panel),
    page!("footer", footer),
    page!("typography", typography),
];

/// An abstract landscape drawn for the demo (an SVG of a few KB), so the gallery needs no third-party image.
const HERO_IMAGE: Asset = asset!("/assets/hero-placeholder.svg");

/// The attachment demo preview: an inline SVG, so it needs no asset. It only ever lands in an img src.
const PREVIEW_SVG: &str = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 4 4'><rect width='4' height='4' fill='%236b8afd'/><circle cx='2' cy='2' r='1' fill='%23fff'/></svg>";

/// A grid that fits as many columns of labelled controls as the width allows, one on a phone.
const FORM_GRID: &str = "display: grid; gap: var(--space-4); align-items: start; grid-template-columns: repeat(auto-fill, minmax(min(100%, 14rem), 1fr));";

/// After a render, focuses the remove button at `index` among `#{list} .attachment-remove` (or the last one), or
/// the element with id `fallback` when there is none, so focus is not lost with the control that was pressed.
fn focus_after_render(list: &str, index: usize, fallback: &str) {
    document::eval(&format!(
        "requestAnimationFrame(() => {{ const b = document.querySelectorAll('#{list} .attachment-remove'); \
         const t = b[Math.min({index}, b.length - 1)] || document.getElementById('{fallback}'); if (t) t.focus(); }})"
    ));
}

/// A small decorative line icon for the menu's link cards.
fn menu_icon(d: &'static str) -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            path { d }
        }
    }
}

/// The demo part of an element's page: between the demo slot and the code section.
#[cfg(test)]
pub fn demo_html(slug: &str) -> String {
    let html = crate::testing::render_at(&format!("/elements/{slug}"));
    let demo = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{slug} has no demo: {html}"));
    demo.split(r#"class="component-page-code""#).next().unwrap().to_string()
}

#[cfg(test)]
mod tests {
    use super::demo_html;
    use crate::registry;
    use crate::testing::render_at;

    /// The marker of the page at `slug`: what only its demo renders.
    fn marker_of(slug: &str) -> &'static str {
        super::PAGES.iter().find(|p| p.slug == slug).unwrap_or_else(|| panic!("no page {slug}")).marker
    }

    /// The navigation pages: each demo shows its own block in its own look. Their markers are a centred Nav, the
    /// underline menu, an item badge, a trigger count, a mega panel open from the start and a feature card.
    const NAV_SLUGS: [&str; 6] = ["nav", "navigation-menu", "navigation-item", "navigation-trigger", "navigation-panel", "navigation-link-card"];

    #[test]
    fn each_navigation_page_has_its_own_demo_marker_and_snippet() {
        let demos: Vec<String> = NAV_SLUGS.iter().map(|s| demo_html(s)).collect();
        for (i, slug) in NAV_SLUGS.iter().enumerate() {
            for (j, other) in NAV_SLUGS.iter().enumerate() {
                assert_eq!(demos[j].contains(marker_of(slug)), i == j, "{slug}'s marker on the {other} page is {}", i != j);
            }
        }
        // Every demo with a panel keeps it inside the demo: its wrapper is the panels' region.
        for (slug, demo) in NAV_SLUGS.iter().zip(&demos) {
            assert_eq!(demo.contains(r#"data-navigation-bounds="true""#), demo.contains("navigation-menu-panel"), "{slug}");
        }
        let mut snippets: Vec<&str> = NAV_SLUGS.iter().map(|s| crate::snippets::snippet(s).unwrap()).collect();
        snippets.sort();
        snippets.dedup();
        assert_eq!(snippets.len(), NAV_SLUGS.len(), "a navigation snippet is shared");
    }

    #[test]
    fn the_item_trigger_panel_and_card_pages_show_their_own_states() {
        let item = demo_html("navigation-item");
        assert!(item.contains("navigation-menu navigation-menu--pill") && item.contains(r#"class="navigation-menu-link-icon""#), "{item}");
        assert!(item.contains(r#"aria-current="page""#), "{item}");
        let trigger = demo_html("navigation-trigger");
        assert!(trigger.contains("navigation-menu navigation-menu--segmented") && trigger.contains("navigation-menu-trigger navigation-menu-trigger--icon"), "{trigger}");
        assert!(trigger.matches(r#"<button class="navigation-menu-trigger""#).count() >= 2, "a text trigger and a counted one: {trigger}");
        let panel = demo_html("navigation-panel");
        assert!(panel.contains(r#"class="navigation-menu-panel navigation-menu-panel--compact" id="panel-menu-panel-1" data-state="closed""#), "{panel}");
        assert!(panel.contains(r#"class="navigation-menu-featured""#), "{panel}");
        let card = demo_html("navigation-link-card");
        assert!(card.contains("navigation-link-card navigation-link-card--compact") && card.contains(r#"<a class="navigation-link-card" href="#), "{card}");
        for (code, texts) in [
            (super::navigation_item::SNIPPET, &["NavigationItem {", "current: true", "icon:", "badge:"][..]),
            (super::navigation_trigger::SNIPPET, &["NavigationTrigger {", "icon_only: true", "count:"][..]),
            (super::navigation_panel::SNIPPET, &["NavigationPanel {", "NavigationPanelLayout::Mega", "NavigationPanelLayout::Compact", "featured:", "navigation-menu-group", "default_open:"][..]),
            (super::navigation_link_card::SNIPPET, &["NavigationLinkCard {", "NavigationLinkCardStyle::Feature", "NavigationLinkCardStyle::Compact", "description:", "icon:", "current:", "onnavigate:"][..]),
        ] {
            for text in texts {
                assert!(code.contains(text), "the example leaves out {text:?}: {code}");
            }
            assert!(crate::snippets::all().contains(&code));
        }
    }

    /// The demo subheadings sit straight under the page h1, so they are h2s.
    #[test]
    fn the_demo_subheadings_are_second_level() {
        for (path, text) in [("/elements/button", "In use"), ("/elements/kbd", "Combinations"), ("/elements/spinner", "In a button")] {
            let html = render_at(path);
            assert!(html.contains(&format!(r#"<h2 class="element-subtitle">{text}</h2>"#)), "{path}: {html}");
        }
    }

    /// The four pairs below used to share a demo and a snippet (DAU-167). Each page now shows its own component,
    /// so its marker is missing from its partner's page and the two examples differ.
    #[test]
    fn attachments_citation_drawer_and_message_pairs_each_have_a_demo_and_snippet_of_their_own() {
        let marker = marker_of;
        for (a, b) in [("attachments", "attachment"), ("inline-citation", "sources"), ("drawer", "sheet"), ("message", "bubble")] {
            let (da, db) = (demo_html(a), demo_html(b));
            assert_ne!(da, db, "{a} and {b} show the same demo");
            assert!(!db.contains(marker(a)), "the {b} page shows {a}'s {}: {db}", marker(a));
            assert!(!da.contains(marker(b)), "the {a} page shows {b}'s {}: {da}", marker(b));
            assert_ne!(crate::snippets::snippet(a), crate::snippets::snippet(b), "{a} and {b} show the same code");
        }
        assert!(!super::attachment::SNIPPET.contains("Attachments {"));
        assert!(!super::inline_citation::SNIPPET.contains("Sources {") && !super::sources::SNIPPET.contains("InlineCitation {"));
        assert!(!super::drawer::SNIPPET.contains("Sheet {") && !super::sheet::SNIPPET.contains("Drawer {"));
        assert!(!super::message::SNIPPET.contains("Bubble {") && !super::bubble::SNIPPET.contains("Message {"));
    }

    /// Avatar and AvatarGroup, and Suggestions and Suggestion, used to share a demo and a snippet (DAU-172).
    #[test]
    fn avatar_and_suggestion_pairs_each_have_a_demo_and_snippet_of_their_own() {
        let marker = marker_of;
        for (a, b) in [("avatar", "avatar-group"), ("suggestions", "suggestion")] {
            let (da, db) = (demo_html(a), demo_html(b));
            assert!(!db.contains(marker(a)), "the {b} page shows {a}'s {}: {db}", marker(a));
            assert!(!da.contains(marker(b)), "the {a} page shows {b}'s {}: {da}", marker(b));
            assert_ne!(crate::snippets::snippet(a), crate::snippets::snippet(b), "{a} and {b} show the same code");
        }
        assert!(!super::suggestion::SNIPPET.contains("Suggestions {") && !super::suggestions::SNIPPET.contains("Suggestion {"));
    }

    /// Spinner and Kbd, and Toggle and ToggleGroup, used to share a demo and a snippet (DAU-166). Each page now
    /// shows its own component only, so its marker is missing from its partner's page.
    #[test]
    fn spinner_kbd_toggle_and_toggle_group_each_have_a_demo_and_snippet_of_their_own() {
        let marker = marker_of;
        for (a, b) in [("spinner", "kbd"), ("toggle", "toggle-group")] {
            let (da, db) = (demo_html(a), demo_html(b));
            assert_ne!(da, db, "{a} and {b} show the same demo");
            assert!(!db.contains(marker(a)), "the {b} page shows {a}'s {}: {db}", marker(a));
            assert!(!da.contains(marker(b)), "the {a} page shows {b}'s {}: {da}", marker(b));
            assert_ne!(crate::snippets::snippet(a), crate::snippets::snippet(b), "{a} and {b} show the same code");
        }
        assert!(!super::toggle::SNIPPET.contains("ToggleGroup"), "the Toggle example shows a group: {}", super::toggle::SNIPPET);
        assert!(!super::spinner::SNIPPET.contains("Kbd") && !super::kbd::SNIPPET.contains("Spinner"));
    }

    /// Field, Input, Textarea and Select used to share one sign-up form (DAU-169). Each page now shows its own
    /// component: its marker is on its page only, and the four demos and examples all differ.
    const FORM_SLUGS: [&str; 4] = ["field", "input", "textarea", "select"];

    #[test]
    fn field_input_textarea_and_select_each_have_a_demo_and_snippet_of_their_own() {
        let marker = marker_of;
        let demos: Vec<String> = FORM_SLUGS.iter().map(|s| demo_html(s)).collect();
        for (i, a) in FORM_SLUGS.iter().enumerate() {
            for (j, b) in FORM_SLUGS.iter().enumerate() {
                assert_eq!(demos[j].contains(marker(a)), i == j, "{a}'s marker {} on the {b} page", marker(a));
                if i < j {
                    assert_ne!(demos[i], demos[j], "{a} and {b} show the same demo");
                    assert_ne!(crate::snippets::snippet(a), crate::snippets::snippet(b), "{a} and {b} show the same code");
                }
            }
        }
    }

    /// The custom Select is the only drop-down (DAU-169): the browser-select component, its page and its example are gone.
    #[test]
    fn the_custom_select_is_the_only_drop_down_with_a_page_entry_or_example() {
        let slug = ["native", "select"].join("-");
        assert!(registry::find("elements", &slug).is_none());
        assert!(registry::all().iter().all(|e| !e.slug.contains("native")));
        assert!(render_at(&format!("/elements/{slug}")).contains("Page not found"));
        assert!(crate::snippets::snippet(&slug).is_none());
        assert!(crate::snippets::all().iter().all(|code| !code.contains("<select") && !code.contains(&["Native", "Select"].concat())));
        for css in [include_str!("../../../../crates/atelier-ui/assets/atelier-ui.css"), include_str!("../../../assets/gallery.css")] {
            assert!(!css.contains(&slug), "a stylesheet still styles the browser-select component");
        }
    }
}
