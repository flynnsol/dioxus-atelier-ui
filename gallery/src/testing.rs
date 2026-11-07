//! Test harness: render a route to HTML on the host, no browser needed.

use crate::routes::Route;
use atelier_ui::prelude::*;
use dioxus::history::{History, MemoryHistory};
use dioxus::prelude::*;
use std::rc::Rc;

#[component]
fn Harness() -> Element {
    rsx! {
        ThemeProvider {
            Router::<Route> {}
        }
    }
}

/// Renders the whole app at `path` and returns the HTML.
pub fn render_at(path: &str) -> String {
    let mut vdom = VirtualDom::new(Harness);
    vdom.provide_root_context(Rc::new(MemoryHistory::with_initial_path(path)) as Rc<dyn History>);
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::foundations::COLOR_TOKENS;

    fn count(html: &str, needle: &str) -> usize {
        html.matches(needle).count()
    }

    #[test]
    fn home_has_one_h1_one_main_and_a_skip_link() {
        let html = render_at("/");
        assert_eq!(count(&html, "<h1"), 1, "one h1");
        assert_eq!(count(&html, "<main"), 1, "one main landmark");
        assert!(
            html.contains(r##"href="#main""##) && html.contains(r#"id="main""#),
            "skip link target"
        );
        assert!(html.contains(r#"aria-label="Primary""#), "labelled nav");
    }

    #[test]
    fn home_is_a_centred_hero_then_a_surface_section_then_one_accent_call_to_action() {
        let html = render_at("/");
        assert_eq!(count(&html, "hero--centered"), 1);
        assert_eq!(count(&html, "section--surface"), 1);
        assert_eq!(count(&html, "section--accent"), 1, "one accent section per page");
        // The primary action is in the hero only: the closing section uses a different weight.
        assert_eq!(count(&html, "btn--primary"), 1, "one primary action: {html}");
        assert!(html.find("hero--centered").unwrap() < html.find("section--surface").unwrap());
        assert!(html.find("section--surface").unwrap() < html.find("section--accent").unwrap());
    }

    #[test]
    fn elements_page_shows_a_split_hero_with_a_second_level_headline() {
        let html = render_at("/elements");
        assert_eq!(count(&html, "<h1"), 1, "still one h1");
        assert_eq!(count(&html, "hero--split"), 1);
        assert!(html.contains("hero-media"));
    }

    #[test]
    fn home_call_to_action_goes_to_foundations() {
        let html = render_at("/");
        assert!(html.contains("btn--primary") && html.contains(r#"href="/foundations""#));
    }

    #[test]
    fn home_uses_at_least_three_different_hover_effects() {
        let html = render_at("/");
        let effects = ["btn--arrow", "link-draw", "card", "icon-pop"];
        let used = effects.iter().filter(|e| html.contains(*e)).count();
        assert!(used >= 3, "only {used} hover effects on the page");
    }

    #[test]
    fn nav_marks_only_the_current_page() {
        let html = render_at("/foundations");
        assert_eq!(count(&html, r#"aria-current="page""#), 1);
        assert!(html.contains(r#"aria-current="page""#) && html.contains("Foundations"));
    }

    #[test]
    fn foundations_shows_every_colour_token_that_tokens_css_defines() {
        // Defined in the light block (the dark block repeats the same names).
        let light = atelier_ui::styles::TOKENS_SRC.split(":root[data-theme=\"dark\"]").next().unwrap();
        let defined: Vec<&str> = light.lines().filter_map(|l| l.trim_start().strip_prefix("--color-")).filter_map(|l| l.split(':').next()).collect();
        assert!(defined.len() >= 10, "{defined:?}");
        let html = render_at("/foundations");
        for name in defined {
            assert!(html.contains(&format!("--color-{name}")), "the Foundations page is missing --color-{name}");
        }
    }

    #[test]
    fn foundations_shows_every_colour_token_and_each_exists() {
        let html = render_at("/foundations");
        for t in COLOR_TOKENS {
            assert!(html.contains(t), "page is missing {t}");
            assert!(
                atelier_ui::styles::TOKENS_SRC.contains(t),
                "{t} is not defined in atelier-tokens.css"
            );
        }
    }

    #[test]
    fn unknown_paths_get_a_not_found_page() {
        let html = render_at("/nope/nothing");
        assert!(html.contains("Page not found"));
    }

    #[test]
    fn gallery_css_uses_tokens_not_raw_colours() {
        let css = include_str!("../assets/gallery.css");
        let raw = css
            .lines()
            .filter(|l| !l.trim_start().starts_with("/*"))
            .any(|l| l.contains('#') && l.contains(':') && !l.contains("var("));
        assert!(!raw, "gallery.css contains a raw hex colour");
    }

    #[test]
    fn motion_page_shows_stats_and_staggered_reveals() {
        let html = render_at("/motion");
        assert_eq!(count(&html, "data-target"), 3, "three count-up stats");
        assert!(count(&html, r#"class="reveal""#) >= 3, "revealed cards");
        for i in 0..3 {
            assert!(html.contains(&format!("--i: {i}")), "stagger index {i}");
        }
        assert_eq!(count(&html, "<h1"), 1);
    }

    #[test]
    fn motion_page_demos_the_pointer_effects() {
        let html = render_at("/motion");
        for class in ["spotlight", "pointer-zone", "tilt", "magnet"] {
            assert!(html.contains(class), "missing {class}");
        }
        // Count live elements, not the word: the code example under them mentions it too.
        assert_eq!(count(&html, r#"class="tilt card""#), 1, "one tilt per page");
    }

    #[test]
    fn hover_page_demos_every_effect_with_its_role() {
        use atelier_ui::prelude::Hover;
        let html = render_at("/hover");
        for h in Hover::ALL {
            for class in h.class().split_whitespace() {
                assert!(html.contains(class), "{h:?} demo is missing class {class}");
            }
            assert!(html.contains(h.role()), "{h:?} role not shown");
        }
        assert!(html.contains("row-list"), "the Row demo is a spaced list");
        assert_eq!(count(&html, "<h1"), 1);
    }

    #[test]
    fn motion_page_has_a_replay_button_in_each_animated_section_and_says_whether_reduced_motion_is_on() {
        let html = render_at("/motion");
        // One per animated section, named for what it replays; none in the page intro.
        assert_eq!(count(&html, r#"aria-label="Replay the count-up""#), 1, "{html}");
        assert_eq!(count(&html, r#"aria-label="Replay the reveal""#), 1, "{html}");
        assert_eq!(count(&html, ">Replay<"), 2, "two buttons in all");
        let count_up = html.find("Count-up").unwrap();
        let reveal = html.find(r#"class="section-title">Reveal"#).unwrap();
        let first = html.find(r#"aria-label="Replay the count-up""#).unwrap();
        let second = html.find(r#"aria-label="Replay the reveal""#).unwrap();
        assert!(count_up < first && first < reveal, "the count-up button sits in the count-up section");
        assert!(reveal < second, "the reveal button sits in the reveal section");
        assert!(html.contains("Reduced motion: off"), "status line");
        assert_eq!(count(&html, r#"data-testid="motion-status""#), 1);
    }

    #[test]
    fn motion_page_compares_slow_normal_and_fast_reveals() {
        let html = render_at("/motion");
        assert_eq!(count(&html, "reveal--slow"), 3, "three slow cards");
        assert_eq!(count(&html, "reveal--fast"), 3, "three fast cards");
        assert_eq!(count(&html, r#"class="reveal""#), 3, "three normal cards");
        for label in ["Slow", "Normal", "Fast"] {
            assert!(html.contains(label), "{label} label");
        }
    }

    #[test]
    fn widgets_page_shows_accordions_with_one_open() {
        let html = render_at("/widgets");
        assert_eq!(count(&html, "<h1"), 1);
        // Only the page content: the nav's menu button also says aria-expanded.
        let html = html.split("<main").nth(1).expect("main");
        assert_eq!(count(html, r#"role="region""#), 3, "three accordion panels");
        assert_eq!(count(html, r#"aria-expanded="true""#), 1, "one starts open");
        assert_eq!(count(html, r#"aria-expanded="false""#), 2);
        assert_eq!(count(html, "accordion-group"), 1, "the demo is one exclusive group");
    }

    #[test]
    fn widgets_page_shows_a_tab_set() {
        let html = render_at("/widgets");
        assert_eq!(count(&html, r#"role="tablist""#), 1);
        assert_eq!(count(&html, r#"role="tab""#), 3);
        assert_eq!(count(&html, r#"role="tabpanel""#), 3);
    }

    #[test]
    fn widgets_page_has_a_modal_with_an_opener() {
        let html = render_at("/widgets");
        assert_eq!(count(&html, "<dialog"), 1);
        assert!(html.contains("Open modal"));
        assert!(!html.contains("<dialog open"), "closed on first render");
    }

    #[test]
    fn widgets_page_has_a_carousel_of_five_slides() {
        let html = render_at("/widgets");
        assert_eq!(count(&html, r#"aria-roledescription="carousel""#), 1);
        assert_eq!(count(&html, r#"aria-roledescription="slide""#), 5);
        assert!(html.contains("Slide 1 of 5"));
    }

    #[test]
    fn motion_controls_have_space_above_them() {
        // The status pill used to sit directly under the intro paragraph (0px).
        let css = include_str!("../assets/gallery.css");
        let at = css.find(".motion-controls {").expect("rule");
        let rule = &css[at..at + css[at..].find('}').unwrap()];
        assert!(rule.contains("margin-top: var(--space-6)"), "{rule}");
    }

    #[test]
    fn a_section_heading_and_its_replay_button_sit_in_a_wrapping_row_with_a_gap() {
        let css = include_str!("../assets/gallery.css");
        let at = css.find(".demo-head {").expect("rule");
        let rule = &css[at..at + css[at..].find('}').unwrap()];
        assert!(rule.contains("justify-content: space-between") && rule.contains("flex-wrap: wrap") && rule.contains("gap: var(--space-4)"), "{rule}");
    }

    #[test]
    fn elements_page_shows_buttons_badges_and_one_highlighted_card() {
        let html = render_at("/elements");
        assert_eq!(count(&html, "<h1"), 1);
        for class in ["btn btn--primary", "btn btn--ghost", "btn--sm", "btn--lg"] {
            assert!(html.contains(class), "missing {class}");
        }
        assert!(html.contains("pill pill--accent"));
        assert_eq!(count(&html, "card--highlight"), 1, "one accent card per page");
        assert!(html.contains("Clicked 0 times"));
    }

    #[test]
    fn the_nav_lists_elements() {
        assert!(render_at("/").contains(r#"href="/elements""#));
    }

    #[test]
    fn elements_page_form_has_a_message_textarea_and_a_topic_select_with_labels() {
        let html = render_at("/elements");
        assert!(html.contains(r#"for="message""#) && html.contains("<textarea"), "{html}");
        assert!(html.contains(r#"for="topic""#) && html.contains(r#"role="combobox""#) && html.contains(r#"role="listbox""#), "{html}");
        assert!(html.contains("A bug") && html.contains("Choose a topic"), "{html}");
    }

    #[test]
    fn elements_page_has_a_sign_up_form_with_labelled_fields() {
        let html = render_at("/elements");
        assert_eq!(count(&html, "<form"), 1);
        assert!(html.contains(r#"for="email""#) && html.contains("We never share it."));
        assert!(html.contains(r#"id="email-error""#), "the live region for the error is in the page from the start");
        assert!(!html.contains("aria-invalid"), "valid until submitted");
        assert!(html.contains("Sign up"));
    }

    #[test]
    fn the_page_head_applies_the_stored_theme_and_palette_before_the_app_starts() {
        // Reading the choice only after the app starts flashes the default colours first. The script in index.html
        // runs in the head, so it must use the library's own storage keys and set both attributes.
        let html = include_str!("../index.html");
        assert!(html.contains(&format!("\"{}\"", atelier_ui::theme::STORAGE_KEY)), "the theme key");
        assert!(html.contains(&format!("\"{}\"", atelier_ui::theme::PALETTE_STORAGE_KEY)), "the palette key");
        assert!(html.contains("dataset.palette") && html.contains("dataset.theme"), "sets both attributes");
        assert!(html.contains("prefers-color-scheme: dark"), "a system choice follows the operating system");
        let head = html.split("</head>").next().unwrap();
        assert!(head.contains("dataset.palette"), "in the head, before the first paint");
    }

    #[test]
    fn the_header_has_a_palette_picker_named_palette_with_all_seven_options() {
        let html = render_at("/");
        let header = html.split("</header>").next().unwrap();
        assert!(header.contains(r#"aria-label="Palette""#) && header.contains(r#"role="combobox""#), "{header}");
        for label in ["Olive Mist", "Ember Night", "Meadow Cream", "Emerald Lab", "Ink and Coral", "Ocean Glass", "Plum Dusk"] {
            assert!(header.contains(label), "missing {label}");
        }
        assert_eq!(count(header, r#"role="option""#), 7);
        // Emerald Lab is current to begin with, and its swatch is drawn before the label.
        assert!(header.contains(r#"<span class="dropdown-label">Emerald Lab</span>"#), "{header}");
        assert!(header.contains("palette-swatch"), "{header}");
    }

    #[test]
    fn the_palette_picker_is_a_swatch_on_a_phone_and_shows_its_name_from_64rem() {
        let css = include_str!("../assets/gallery.css");
        let rule = |sel: &str| -> String {
            let at = css.find(sel).unwrap_or_else(|| panic!("{sel} missing"));
            css[at..at + css[at..].find('}').unwrap()].to_string()
        };
        assert!(rule(".palette-swatch {").contains("background: var(--color-accent)"), "the swatch shows the current accent");
        // Phone first: the label is visually hidden (still read aloud) until there is room for it.
        let hidden = rule(".palette-picker .dropdown-label {");
        assert!(hidden.contains("position: absolute") && hidden.contains("clip"), "{hidden}");
        assert!(!css.contains("@media (max-width"), "phone first: only min-width queries");
        let wide = css.split("@media (min-width: 64rem) {").nth(1).expect("a 64rem block").split("\n}").next().unwrap();
        assert!(wide.contains(".palette-picker .dropdown-label"), "{wide}");
        // From tablet up the open list is wider than the compact button.
        let tablet = css.split("@media (min-width: 48rem) {").nth(1).expect("a 48rem block").split("\n}").next().unwrap();
        assert!(tablet.contains(".palette-picker .dropdown-list") && tablet.contains("min-width"), "{tablet}");
    }

    /// Every `#[component] pub fn Name` in the library, read from its source so a new component cannot be forgotten.
    fn public_components() -> Vec<String> {
        fn walk(dir: &std::path::Path, names: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, names);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    for chunk in text.split("#[component]\n").skip(1) {
                        if let Some(rest) = chunk.strip_prefix("pub fn ") {
                            names.push(rest.split(|c: char| c == '(' || c == '<').next().unwrap().to_string());
                        }
                    }
                }
            }
        }
        let mut names = Vec::new();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/atelier-ui/src"), &mut names);
        names.sort();
        names.dedup();
        names
    }

    #[test]
    fn every_public_component_has_a_code_example_in_the_gallery() {
        let components = public_components();
        assert!(components.len() >= 24, "the scan found only {components:?}");
        let examples = crate::snippets::ALL.join("\n");
        let missing: Vec<&String> = components.iter().filter(|name| !examples.contains(&format!("{name} {{"))).collect();
        assert!(missing.is_empty(), "no code example for {missing:?}");
    }

    #[test]
    fn code_examples_are_keyboard_scrollable_regions_on_every_demo_page() {
        for (path, at_least) in [("/foundations", 1), ("/motion", 3), ("/hover", 1), ("/widgets", 4), ("/elements", 11)] {
            let html = render_at(path);
            let found = count(&html, r#"<pre class="code" tabindex="0" aria-label="Code example">"#);
            assert!(found >= at_least, "{path} has {found} code examples, expected at least {at_least}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_section_tones_a_nav_and_a_footer() {
        let html = render_at("/elements");
        for tone in ["section--base", "section--surface", "section--accent"] {
            assert_eq!(count(&html, tone), 1, "one {tone} demo");
        }
        assert_eq!(count(&html, r#"aria-label="Example navigation""#), 1, "a demo nav");
        assert_eq!(count(&html, r#"<footer class="footer">"#), 2, "the page footer and a demo footer");
    }

    #[test]
    fn the_foundations_page_says_how_to_set_the_library_up() {
        let html = render_at("/foundations");
        assert!(html.contains("Setup") && html.contains("ThemeProvider"), "{html}");
    }
}
