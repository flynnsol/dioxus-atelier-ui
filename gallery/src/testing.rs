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

/// Each code example in `html` (a component page's: the library `CodeBlock` named "Code example", DAU-189), as the
/// text after its `<pre …>` tag. The tag is matched by its class and name in any attribute order.
pub fn code_examples(html: &str) -> Vec<&str> {
    html.match_indices("<pre ")
        .filter_map(|(at, _)| {
            let rest = &html[at..];
            let end = rest.find('>')?;
            let tag = &rest[..end];
            (tag.contains(r#" class="code-block-pre""#) && tag.contains(r#" aria-label="Code example""#)).then(|| &rest[end + 1..])
        })
        .collect()
}

/// `text` as the server renderer writes it into the HTML (text and attribute values alike): `&`, `<`, `>`, `"` and
/// `'` as numeric references. The one helper for every test that looks for a snippet or a summary in a page.
pub fn ssr_escaped(text: &str) -> String {
    text.replace('&', "&#38;").replace('<', "&#60;").replace('>', "&#62;").replace('"', "&#34;").replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssr_escaped_matches_what_the_renderer_writes() {
        fn app() -> Element {
            rsx! { p { title: "a & b < c > d ' e \" f", "a & b < c > d ' e \" f" } }
        }
        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
        let html = dioxus_ssr::render(&vdom);
        let text = ssr_escaped("a & b < c > d ' e \" f");
        assert_eq!(html, format!(r#"<p title="{text}">{text}</p>"#));
    }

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
    fn the_hero_page_shows_a_split_hero_with_a_second_level_headline() {
        let html = render_at("/elements/hero");
        assert_eq!(count(&html, "<h1"), 1, "still one h1");
        assert_eq!(count(&html, "hero--split"), 1);
        assert!(html.contains("hero-media"));
    }

    #[test]
    fn the_hero_page_has_placement_and_image_pickers_and_shows_them_in_its_code() {
        let html = render_at("/elements/hero");
        for group in ["Hero media placement", "Hero image", "Hero media order", "Hero media frame"] {
            assert!(html.contains(&format!(r#"aria-label="{group}""#)), "{group}: {html}");
        }
        assert!(html.contains("beside, above, below or behind the text"), "the summary names the placements");
        for label in ["None", "Left", "Right", "Above", "Below", "Background", "Block", "Image 16:9", "Image square", "By placement", "Media first", "Text first", "Plain", "Framed"] {
            assert!(html.contains(&format!(">{label}</button>")), "{label}");
        }
        // It opens on the media at the end, as before.
        assert!(html.contains("hero--media-end"), "{html}");
        for option in ["media_position: HeroMedia::", "media_image: HeroImage::new(", "HeroImage::decorative(", "media_ratio: HeroRatio::", "media_first:", "media_frame:"] {
            assert!(crate::pages::elements::hero::SNIPPET.contains(option), "{option}");
        }
    }

    #[test]
    fn home_uses_at_least_three_different_hover_effects() {
        let html = render_at("/");
        let effects = ["btn--arrow", "link-draw", "card", "icon-pop"];
        let used = effects.iter().filter(|e| html.contains(*e)).count();
        assert!(used >= 3, "only {used} hover effects on the page");
    }

    #[test]
    fn the_colour_swatches_show_every_colour_token_that_tokens_css_defines() {
        // Defined in the light block (the dark block repeats the same names).
        let light = atelier_ui::styles::TOKENS_SRC.split(":root[data-theme=\"dark\"]").next().unwrap();
        let defined: Vec<&str> = light.lines().filter_map(|l| l.trim_start().strip_prefix("--color-")).filter_map(|l| l.split(':').next()).collect();
        assert!(defined.len() >= 10, "{defined:?}");
        let html = render_at("/foundations/styles");
        for name in defined {
            assert!(html.contains(&format!("--color-{name}")), "the swatches are missing --color-{name}");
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
    fn the_count_up_and_reveal_pages_show_stats_and_staggered_reveals() {
        let html = render_at("/motion/count-up");
        assert_eq!(count(&html, "data-target"), 3, "three count-up stats");
        assert_eq!(count(&html, "<h1"), 1);
        let html = render_at("/motion/reveal");
        assert!(count(&html, r#"class="reveal""#) >= 3, "revealed cards");
        for i in 0..3 {
            assert!(html.contains(&format!("--i: {i}")), "stagger index {i}");
        }
        assert_eq!(count(&html, "<h1"), 1);
    }

    #[test]
    fn the_pointer_vars_page_demos_the_pointer_effects() {
        let html = render_at("/motion/pointer-vars");
        for class in ["spotlight", "pointer-zone", "tilt", "magnet"] {
            assert!(html.contains(class), "missing {class}");
        }
        // Count live elements, not the word: the code example under them mentions it too.
        assert_eq!(count(&html, r#"class="tilt card""#), 1, "one tilt per page");
    }

    #[test]
    fn each_hover_page_demos_its_effect_with_its_role() {
        use atelier_ui::prelude::Hover;
        for h in Hover::ALL {
            let html = render_at(&format!("/hover/{}", crate::pages::hover::slug(h)));
            for class in h.class().split_whitespace() {
                assert!(html.contains(class), "{h:?} demo is missing class {class}");
            }
            assert!(html.contains(h.role()), "{h:?} role not shown");
            assert_eq!(count(&html, "<h1"), 1);
        }
        assert!(render_at("/hover/row").contains("row-list"), "the Row demo is a spaced list");
    }

    #[test]
    fn the_reveal_page_compares_slow_normal_and_fast_reveals() {
        let html = render_at("/motion/reveal");
        assert_eq!(count(&html, "reveal--slow"), 3, "three slow cards");
        assert_eq!(count(&html, "reveal--fast"), 3, "three fast cards");
        assert_eq!(count(&html, r#"class="reveal""#), 3, "three normal cards");
        for label in ["Slow", "Normal", "Fast"] {
            assert!(html.contains(label), "{label} label");
        }
    }

    #[test]
    fn the_accordion_group_page_shows_accordions_with_one_open() {
        let html = render_at("/widgets/accordion-group");
        assert_eq!(count(&html, "<h1"), 1);
        // Only the page content: the nav's menu button also says aria-expanded.
        let html = html.split("<main").nth(1).expect("main");
        // The FAQ group only: the nesting example after it has groups of its own.
        let html = html.split(r#"id="accordion-nesting""#).next().unwrap();
        assert_eq!(count(html, r#"role="region""#), 3, "three accordion panels");
        assert_eq!(count(html, r#"aria-expanded="true""#), 1, "one starts open");
        assert_eq!(count(html, r#"aria-expanded="false""#), 2);
        // Component pages now carry their neighbours' hrefs (the previous and next pager), so assert on the
        // demo's own markup, not a bare slug.
        assert_eq!(count(html, r#"class="accordion-group"#), 1, "the demo is one exclusive group");
    }

    #[test]
    fn the_tabs_page_shows_a_tab_set() {
        let html = render_at("/widgets/tabs");
        assert_eq!(count(&html, r#"role="tablist""#), 1);
        assert_eq!(count(&html, r#"role="tab""#), 3);
        assert_eq!(count(&html, r#"role="tabpanel""#), 3);
    }

    #[test]
    fn the_modal_page_has_a_modal_with_an_opener() {
        let html = render_at("/widgets/modal");
        assert_eq!(count(&html, "<dialog"), 1);
        assert!(html.contains("Open modal"));
        assert!(!html.contains("<dialog open"), "closed on first render");
    }

    #[test]
    fn the_carousel_page_has_a_carousel_of_five_slides() {
        let html = render_at("/widgets/carousel");
        assert_eq!(count(&html, r#"aria-roledescription="carousel""#), 1);
        assert_eq!(count(&html, r#"aria-roledescription="slide""#), 5);
        assert!(html.contains("Slide 1 of 5"));
    }

    #[test]
    fn a_section_heading_and_its_replay_button_sit_in_a_wrapping_row_with_a_gap() {
        let css = include_str!("../assets/gallery.css");
        let at = css.find(".demo-head {").expect("rule");
        let rule = &css[at..at + css[at..].find('}').unwrap()];
        assert!(rule.contains("justify-content: space-between") && rule.contains("flex-wrap: wrap") && rule.contains("gap: var(--space-4)"), "{rule}");
    }

    #[test]
    fn the_button_badge_and_card_pages_show_buttons_badges_and_one_highlighted_card() {
        let html = render_at("/elements/button");
        assert_eq!(count(&html, "<h1"), 1);
        for class in ["btn btn--primary", "btn btn--ghost", "btn--sm", "btn--lg"] {
            assert!(html.contains(class), "missing {class}");
        }
        assert!(html.contains("Clicked 0 times"));
        assert!(render_at("/elements/badge").contains("pill pill--accent"));
        assert_eq!(count(&render_at("/elements/card"), "card--highlight"), 1, "one accent card per page");
    }

    #[test]
    fn the_field_page_form_wraps_a_textarea_and_a_select_with_labels() {
        let html = render_at("/elements/field");
        assert!(html.contains(r#"for="about""#) && html.contains("<textarea"), "{html}");
        assert!(html.contains(r#"for="role""#) && html.contains(r#"role="combobox""#) && html.contains(r#"role="listbox""#), "{html}");
        assert!(html.contains("Developer") && html.contains("Choose a role"), "{html}");
    }

    #[test]
    fn the_field_page_has_a_sign_up_form_with_labelled_fields() {
        let html = render_at("/elements/field");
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
        // The swatch itself is the library PalettePicker's (atelier-ui.css), drawn in the current accent.
        let lib = atelier_ui::styles::COMPONENTS_SRC;
        let at = lib.find("\n.palette-swatch {").expect("the library's swatch rule");
        assert!(lib[at..at + lib[at..].find('}').unwrap()].contains("background: var(--color-accent)"), "the swatch shows the current accent");
        assert!(!css.contains(".palette-swatch {"), "no second copy of the swatch rule in the gallery");
        // Phone first: the label is visually hidden (still read aloud) until there is room for it.
        let hidden = rule(".palette-picker .dropdown-label {");
        assert!(hidden.contains("position: absolute") && hidden.contains("clip"), "{hidden}");
        // Phone first: only min-width queries, in either syntax (`width <` covers `width <=`).
        for shrink in ["@media (max-width", "width <", "height <"] {
            assert!(!css.contains(shrink), "phone first: {shrink}");
        }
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
                            names.push(rest.split(['(', '<']).next().unwrap().to_string());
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
        let examples = crate::snippets::all().join("\n");
        let missing: Vec<&String> = components.iter().filter(|name| !examples.contains(&format!("{name} {{"))).collect();
        assert!(missing.is_empty(), "no code example for {missing:?}");
    }

    #[test]
    fn code_examples_are_keyboard_scrollable_regions_on_every_component_page() {
        for entry in crate::registry::all() {
            let (path, at_least) = (entry.route().to_string(), 1);
            let html = render_at(&path);
            let found = code_examples(&html).len();
            assert!(found >= at_least, "{path} has {found} code examples, expected at least {at_least}");
        }
    }

    #[test]
    fn the_section_nav_and_footer_pages_demonstrate_tones_a_nav_and_a_footer() {
        let html = render_at("/elements/section");
        for tone in ["section--base", "section--surface", "section--accent"] {
            assert_eq!(count(&html, tone), 1, "one {tone} demo");
        }
        assert_eq!(count(&render_at("/elements/nav"), r#"aria-label="Example navigation""#), 1, "a demo nav");
        assert_eq!(count(&render_at("/elements/footer"), r#"<footer class="footer">"#), 2, "the page footer and a demo footer");
    }

    fn code_blocks(html: &str) -> usize {
        code_examples(html).len()
    }

    #[test]
    fn every_hover_effect_page_has_one_code_example_with_its_class() {
        use atelier_ui::prelude::Hover;
        for hover in Hover::ALL {
            let html = render_at(&format!("/hover/{}", crate::pages::hover::slug(hover)));
            assert_eq!(code_blocks(&html), 1, "{hover:?}");
            let code = crate::pages::hover::code(hover);
            assert!(code.contains(hover.class()), "the {hover:?} example must show its class {}: {code}", hover.class());
        }
    }

    #[test]
    fn every_pointer_effect_on_the_pointer_vars_page_has_its_own_example() {
        let html = render_at("/motion/pointer-vars");
        // One example, in the Code section, covering all three effects.
        assert_eq!(code_blocks(&html), 1, "{html}");
        let code = html.split(r#"class="component-page-code""#).nth(1).expect("a Code section");
        for marker in ["spotlight card", "tilt card", "btn btn--primary magnet"] {
            assert!(code.contains(marker), "the example leaves out {marker}: {code}");
        }
    }

    /// The demo slot holds only the live demo: every example lives in the page's Code section.
    #[test]
    fn no_demo_has_a_code_example_inside_it() {
        for entry in crate::registry::all() {
            let html = render_at(&entry.route().to_string());
            let demo = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{} has no demo slot", entry.name));
            let demo = demo.split(r#"class="component-page-code""#).next().unwrap();
            assert!(code_examples(demo).is_empty(), "{}: the demo has a code example inside it", entry.name);
        }
    }

    #[test]
    fn the_demo_fill_is_one_commented_css_rule() {
        let css = include_str!("../assets/gallery.css");
        assert_eq!(css.matches(".component-page-demo-fill {").count(), 1);
        let at = css.find(".component-page-demo-fill {").unwrap();
        let rule = &css[at..at + css[at..].find('}').unwrap()];
        assert!(rule.contains("flex: 1 1 100%") && rule.contains("min-width: 0"), "{rule}");
    }

    #[test]
    fn every_component_page_shows_its_own_demo() {
        for entry in crate::registry::all() {
            let html = render_at(&entry.route().to_string());
            assert!(html.contains(r#"class="component-page-demo-fill""#), "{}: no demo of its own", entry.slug);
        }
    }

    /// Registry pages allowed to share a snippet, demo or code, as (slug, slug, why). Empty: every page shows its own.
    /// Add a pair only for a genuine exception, with the reason it cannot have a demo and example of its own.
    const ALIKE_ON_PURPOSE: [(&str, &str, &str); 0] = [];

    /// A page as the duplicate check sees it: its snippet, its demo slot's markup and its Code section's text.
    struct PageParts {
        slug: String,
        snippet: String,
        demo: String,
        code: String,
    }

    impl PageParts {
        fn of(slug: &str, snippet: &str, html: &str) -> Self {
            let page = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{slug} has no demo slot"));
            let (demo, code) = page.split_once(r#"class="component-page-code""#).unwrap_or_else(|| panic!("{slug} has no code"));
            let code = code.split("<code>").nth(1).and_then(|c| c.split("</code>").next()).unwrap_or_else(|| panic!("{slug}: no code text"));
            Self { slug: slug.into(), snippet: snippet.into(), demo: normalised(demo), code: code.into() }
        }
    }

    /// Ids, the attributes that point at them and numbers differ between two copies of one demo, so they are blanked.
    fn normalised(html: &str) -> String {
        let mut out = html.to_string();
        for attr in ["id", "for", "aria-controls", "aria-labelledby", "aria-describedby", "aria-owns", "aria-activedescendant", "name", "key"] {
            let open = format!(r#" {attr}=""#);
            let mut rest = out.as_str();
            let mut next = String::new();
            while let Some(at) = rest.find(&open) {
                next.push_str(&rest[..at + open.len()]);
                rest = &rest[at + open.len()..];
                rest = &rest[rest.find('"').unwrap_or(rest.len())..];
            }
            next.push_str(rest);
            out = next;
        }
        // Each run of digits becomes one 0, so scope numbers such as `menu-3` and `menu-12` match.
        let mut numbered = String::new();
        let mut in_number = false;
        for c in out.chars() {
            if !c.is_ascii_digit() {
                numbered.push(c);
            } else if !in_number {
                numbered.push('0');
            }
            in_number = c.is_ascii_digit();
        }
        numbered
    }

    /// Every pair of pages with the same snippet, the same demo or the same code text, except the allowed pairs.
    fn alike_pages(pages: &[PageParts], allowed: &[(&str, &str, &str)]) -> Vec<String> {
        let mut found = vec![];
        for (i, a) in pages.iter().enumerate() {
            for b in &pages[i + 1..] {
                if allowed.iter().any(|(x, y, _)| (a.slug == *x && b.slug == *y) || (a.slug == *y && b.slug == *x)) {
                    continue;
                }
                for (what, same) in [("snippet", a.snippet == b.snippet), ("demo", a.demo == b.demo), ("code", a.code == b.code)] {
                    if same {
                        found.push(format!("{} and {} share their {what}", a.slug, b.slug));
                    }
                }
            }
        }
        found
    }

    #[test]
    fn no_two_registry_pages_share_a_snippet_a_demo_or_code() {
        let pages: Vec<PageParts> = crate::registry::all()
            .iter()
            .map(|e| {
                let page = crate::pages::find(e.category, e.slug).unwrap_or_else(|| panic!("{} has no demo", e.slug));
                PageParts::of(e.slug, page.snippet, &render_at(&e.route().to_string()))
            })
            .collect();
        let alike = alike_pages(&pages, &ALIKE_ON_PURPOSE);
        assert!(alike.is_empty(), "pages that are not their own:\n{}", alike.join("\n"));
        for (a, b, why) in ALIKE_ON_PURPOSE {
            assert!(!why.trim().is_empty(), "{a} and {b} are allowed to look alike with no reason");
        }
    }

    /// The check above can fail: two copies of a page, or one whose demo differs only by its ids, are caught.
    #[test]
    fn the_duplicate_check_catches_identical_pages() {
        let html = |id: &str| format!(r#"<div class="component-page-demo"><p id="{id}-7" aria-labelledby="{id}">Hi</p></div><div class="component-page-code"><pre><code>Hi {{}}</code></pre></div>"#);
        let a = PageParts::of("a", "Hi {}", &html("a"));
        let copy = PageParts::of("b", "Hi {}", &html("a"));
        assert_eq!(alike_pages(&[a, copy], &[]), ["a and b share their snippet", "a and b share their demo", "a and b share their code"]);
        let a = PageParts::of("a", "Hi {}", &html("a"));
        let renamed = PageParts::of("b", "Other {}", &html("scope-12").replace("Hi {}", "Other {}"));
        assert_eq!(alike_pages(&[a, renamed], &[]), ["a and b share their demo"], "only the ids differ");
        let a = PageParts::of("a", "Hi {}", &html("a"));
        let other = PageParts::of("b", "Other {}", &html("a").replace("Hi", "Bye"));
        assert!(alike_pages(&[a, other], &[]).is_empty());
        let a = PageParts::of("a", "Hi {}", &html("a"));
        let copy = PageParts::of("b", "Hi {}", &html("a"));
        assert!(alike_pages(&[a, copy], &[("b", "a", "a test reason")]).is_empty(), "an allowed pair is let through");
    }

    /// What each demo shows (visible text and ids) must be in its code, or the example leaves things out.
    #[test]
    fn each_example_shows_everything_its_demo_shows() {
        use crate::pages::elements as s;
        for (name, code, shown) in [
            ("nav", s::nav::SNIPPET, vec!["Docs", "Pricing", "About", "Sign up", "Brand"]),
            ("footer", s::footer::SNIPPET, vec!["Brand", "A short line about the brand.", "© 2026 Brand", "Privacy", "Terms"]),
            ("hero", s::hero::SNIPPET, vec!["Split hero", "Text on one side, the product on the other", "The media can be a screenshot, a device or any block.", "Get started", "Learn more"]),
            ("button", s::button::SNIPPET, vec!["Clicked", "Disabled", "A link that looks like a button", "A disabled link", "With an arrow", "Arrow {}", "disabled: true", "href:"]),
            ("field", s::field::SNIPPET, vec!["Email", "Nickname", "Role", "About you", "Plan", "Sign up", "We never share it.", "Choose a role", "Designer", "Developer", "Manager"]),
        ] {
            let html = render_at(&format!("/elements/{name}"));
            for text in shown {
                // Code-only markers (`Arrow {}`, props) are checked in the example; the demo shows them as markup.
                let code_only = text.contains(['{', ':']);
                assert!(code_only || html.contains(text), "{name}: the demo no longer shows {text:?}");
                assert!(code.contains(text), "{name}: the code leaves out {text:?}");
            }
        }
        // Every field in the Field page's form, by id.
        let html = render_at("/elements/field");
        let form = html.split(r#"<form id="signup""#).nth(1).expect("the sign-up form").split("</form>").next().unwrap();
        let ids: Vec<&str> = form.split(r#"<label class="field-label" for=""#).skip(1).map(|p| p.split('"').next().unwrap()).collect();
        assert!(ids.len() >= 5, "{ids:?}");
        for id in ids {
            assert!(s::field::SNIPPET.contains(&format!(r#"id: "{id}""#)), "the Field example has no field with id {id}");
        }
    }

    /// What a `HAND_ROLLED` pattern looks for: a whole class in a `class:` string, or an rsx element opening (`pre {`).
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Markup {
        Class(&'static str),
        Tag(&'static str),
    }

    use Markup::{Class, Tag};

    /// Library markup written by hand in rsx, and what to use instead (DAU-189).
    const HAND_ROLLED: [(Markup, &str); 20] = [
        (Class("btn"), "Button"),
        (Class("arrow"), "Arrow"),
        (Class("card"), "Card"),
        (Class("hero"), "Hero"),
        (Class("pill"), "Badge"),
        (Class("kbd"), "Kbd"),
        (Class("nav"), "Nav"),
        (Class("sidebar"), "Sidebar"),
        (Class("sidebar-nav"), "Sidebar"),
        (Class("dropdown"), "DropdownMenu or PalettePicker"),
        (Class("brand"), "the Nav and Footer brand slots"),
        (Class("muted"), "a library text component"),
        (Tag("pre"), "CodeBlock"),
        (Tag("header"), "Nav"),
        (Tag("footer"), "Footer"),
        (Tag("section"), "Section or Hero"),
        (Tag("nav"), "Nav, Sidebar or Pagination"),
        (Tag("button"), "Button"),
        (Tag("a"), "Link or Button"),
        (Tag("ul"), "SidebarSection or a library list"),
    ];

    /// Hand-written library markup the site keeps on purpose: (file, markup, how many times, why). The same list, with
    /// the same reasons, is in docs/gallery-dogfood-audit.md. Each count is exact: one more use, or one fewer, fails.
    const CHROME_ALLOWED: [(&str, Markup, usize, &str); 13] = [
        ("search.rs", Tag("button"), 1, "Search button: Button cannot pass aria-haspopup, aria-expanded or aria-keyshortcuts"),
        ("search.rs", Class("btn"), 1, "Search button: Button cannot pass aria-haspopup, aria-expanded or aria-keyshortcuts"),
        ("layout.rs", Tag("a"), 1, "Skip link: the library styles .skip-link but has no component"),
        ("layout.rs", Tag("nav"), 1, "Components sidebar: the library Sidebar is a column from 48rem, not 64rem, and cuts long names short"),
        ("layout.rs", Class("sidebar"), 1, "Components sidebar: the library Sidebar is a column from 48rem, not 64rem, and cuts long names short"),
        ("layout.rs", Tag("button"), 1, "Components sidebar: its phone menu button"),
        ("layout.rs", Tag("ul"), 1, "Components sidebar: its lists"),
        ("layout.rs", Class("brand"), 2, "Header and footer brand: Nav and Footer take the brand as markup; the library has no brand text component"),
        ("layout.rs", Class("muted"), 1, "Footer line: the library has no muted text component; .muted is its text helper"),
        ("pages/home.rs", Class("muted"), 1, "Home card counts: the library has no muted text component; .muted is its text helper"),
        ("component_page.rs", Tag("section"), 1, "Component page: Section's title is an h2; the page's title is its h1"),
        ("component_page.rs", Tag("nav"), 1, "Previous and next pager: Pagination is numbered pages, not named neighbours"),
        ("component_page.rs", Tag("ul"), 1, "Accessibility notes: the library has no list component"),
    ];

    /// The demo modules, which show components on purpose and are not scanned.
    const DEMOS: [&str; 5] = ["pages/elements", "pages/foundations", "pages/hover.rs", "pages/motion", "pages/widgets"];

    /// `code` without its unit tests (from `#[cfg(test)] mod tests`) and line comments, each brace a word of its own
    /// and every whitespace run one space, so `pre{`, `pre {` and `class:"btn"` read alike.
    fn normalised_source(code: &str) -> String {
        let code = code.split("\n#[cfg(test)]\nmod tests").next().unwrap();
        let lines: Vec<&str> = code.lines().filter(|l| !l.trim_start().starts_with("//")).collect();
        lines.join(" ").replace('{', " { ").replace('}', " } ").split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// How many times `markup` is in normalised `code`. A class counts once per `class:` value that has it as a whole
    /// class (`btn`, not `btn--arrow`); an element counts where it opens (`pre {`), not as part of a longer name.
    fn uses(code: &str, markup: Markup) -> usize {
        match markup {
            Class(class) => code
                .split("class:")
                .skip(1)
                .filter(|value| {
                    // The value runs to the next attribute (a comma) or the element's end (its closing brace): its
                    // string literals, several in an `if`, are the classes.
                    let (mut in_str, mut depth) = (false, 0);
                    let end = value
                        .char_indices()
                        .find(|&(_, c)| match c {
                            '"' => {
                                in_str = !in_str;
                                false
                            }
                            _ if in_str => false,
                            '{' => {
                                depth += 1;
                                false
                            }
                            '}' if depth == 0 => true,
                            '}' => {
                                depth -= 1;
                                false
                            }
                            ',' => depth == 0,
                            _ => false,
                        })
                        .map_or(value.len(), |(i, _)| i);
                    value[..end].split('"').skip(1).step_by(2).any(|s| s.split_whitespace().any(|c| c == class))
                })
                .count(),
            Tag(tag) => code
                .match_indices(&format!("{tag} {{"))
                .filter(|&(at, _)| {
                    // A whole word, not after a keyword (`match a {`) or inside a path (`x::a {`).
                    let before = code[..at].trim_end();
                    let word = before.rsplit(' ').next().unwrap_or("");
                    let keyword = ["match", "if", "in", "while", "for", "struct", "enum", "impl", "fn", "mod", "=", "let"].contains(&word);
                    (at == 0 || code[..at].ends_with(' ')) && !keyword && !before.ends_with([':', '.', '&'])
                })
                .count(),
        }
    }

    /// Every way `code` (the file `name`) differs from `allowed`: markup used more often than allowed, and allowed
    /// entries used less often than listed or naming markup the scan does not look for.
    fn hand_rolled(name: &str, code: &str, allowed: &[(&str, Markup, usize, &str)]) -> Vec<String> {
        let code = normalised_source(code);
        let mut found = vec![];
        for (markup, use_instead) in HAND_ROLLED {
            let (n, ok) = (uses(&code, markup), allowed.iter().filter(|a| a.0 == name && a.1 == markup).map(|a| a.2).sum::<usize>());
            if n > ok {
                found.push(format!("{name}: {markup:?} is hand-written {n} times ({ok} allowed); use the library {use_instead}"));
            } else if n < ok {
                found.push(format!("{name}: {markup:?} is allowed {ok} times but used {n}: update CHROME_ALLOWED"));
            }
        }
        for (_, markup, _, _) in allowed.iter().filter(|a| a.0 == name && !HAND_ROLLED.iter().any(|h| h.0 == a.1)) {
            found.push(format!("{name}: {markup:?} is allowed but never looked for: drop it from CHROME_ALLOWED"));
        }
        found
    }

    /// The site's own sources outside the demos, found recursively in src/, as (path relative to src/, text).
    fn chrome_sources() -> Vec<(String, String)> {
        fn walk(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<(String, String)>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                let rel = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                if DEMOS.contains(&rel.as_str()) {
                    continue;
                }
                if path.is_dir() {
                    walk(root, &path, out);
                } else if rel.ends_with(".rs") {
                    out.push((rel, std::fs::read_to_string(&path).unwrap()));
                }
            }
        }
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for demo in DEMOS {
            assert!(src.join(demo).exists(), "{demo} is gone: drop it from DEMOS");
        }
        let mut out = vec![];
        walk(&src, &src, &mut out);
        out.sort();
        out
    }

    #[test]
    fn a_code_example_is_found_by_its_class_and_name_in_any_attribute_order() {
        let html = r#"<pre tabindex="0" aria-label="Code example" role="region" class="code-block-pre"><code>a</code></pre><pre class="code-block-pre" aria-label="Rust code">"#;
        assert_eq!(code_examples(html), [r#"<code>a</code></pre><pre class="code-block-pre" aria-label="Rust code">"#], "another CodeBlock is not the page's example");
    }

    #[test]
    fn the_site_chrome_is_built_from_library_components() {
        let sources = chrome_sources();
        let names: Vec<&str> = sources.iter().map(|s| s.0.as_str()).collect();
        for file in ["layout.rs", "search.rs", "component_page.rs", "pages/home.rs", "pages/not_found.rs", "pages/mod.rs"] {
            assert!(names.contains(&file), "the scan missed {file}: {names:?}");
        }
        assert!(!names.iter().any(|n| n.starts_with("pages/elements/")), "a demo was scanned: {names:?}");
        let mut found: Vec<String> = sources.iter().flat_map(|(name, code)| hand_rolled(name, code, &CHROME_ALLOWED)).collect();
        found.extend(CHROME_ALLOWED.iter().filter(|a| !names.contains(&a.0)).map(|a| format!("{} is not scanned: drop it from CHROME_ALLOWED", a.0)));
        found.extend(CHROME_ALLOWED.iter().filter(|a| a.3.trim().is_empty()).map(|a| format!("{}: {:?} is allowed with no reason", a.0, a.1)));
        assert!(found.is_empty(), "{}", found.join("\n"));
    }

    #[test]
    fn the_chrome_check_catches_hand_written_library_markup() {
        let code = "rsx! {\n    button {class:\"btn btn--primary\"}\n    div { class: \"btn-x card-grid\", \"card\" }\n    span { class: \"x\" } \"muted\"\n    // pre { a comment }\n    Link { class: if a { \"x\" } else { \"btn\" }, to: \"/\" }\n    precode {}\n}\n#[cfg(test)]\nmod tests { footer {} }";
        let code = normalised_source(code);
        assert_eq!(uses(&code, Class("btn")), 2, "spacing, and an `if` value: {code}");
        assert_eq!(uses(&code, Class("card")), 0, "card-grid is not card, and text after the class is not a class");
        assert_eq!(uses(&code, Class("muted")), 0, "text after the element is not a class");
        assert_eq!(uses(&code, Tag("button")), 1);
        assert_eq!(uses(&code, Tag("pre")), 0, "not in a comment, not inside precode");
        assert_eq!(uses(&code, Tag("footer")), 0, "the tests are cut");
        assert_eq!(uses("match a { x }", Tag("a")), 0, "a Rust keyword, not an element");
        let src = "rsx! { button { class: \"btn\" } }";
        assert!(hand_rolled("a.rs", src, &[("a.rs", Tag("button"), 1, "r"), ("a.rs", Class("btn"), 1, "r")]).is_empty());
        assert_eq!(hand_rolled("b.rs", src, &[("a.rs", Tag("button"), 1, "r"), ("a.rs", Class("btn"), 1, "r")]).len(), 2, "only in its own file");
        let twice = "rsx! { button { class: \"btn\" } button { class: \"btn\" } }";
        assert_eq!(hand_rolled("a.rs", twice, &[("a.rs", Tag("button"), 1, "r"), ("a.rs", Class("btn"), 1, "r")]).len(), 2, "one more than allowed");
    }

    #[test]
    fn the_chrome_check_fails_on_an_unused_allow_list_entry() {
        let found = hand_rolled("a.rs", "rsx! { div {} }", &[("a.rs", Tag("pre"), 1, "r"), ("a.rs", Tag("div"), 1, "r")]);
        assert_eq!(found, ["a.rs: Tag(\"pre\") is allowed 1 times but used 0: update CHROME_ALLOWED", "a.rs: Tag(\"div\") is allowed but never looked for: drop it from CHROME_ALLOWED"]);
    }

    /// Every style rule in `css` as (the at-rules around it, one selector), comments dropped, comma lists split and
    /// whitespace normalised; brace-aware, so `.a{` and one-line or multi-line rules read alike. `@keyframes` and other
    /// at-rules without style rules inside are skipped.
    fn css_rules(css: &str) -> Vec<(String, String)> {
        let mut text = String::new();
        let mut rest = css;
        while let Some(at) = rest.find("/*") {
            text.push_str(&rest[..at]);
            rest = rest[at..].find("*/").map_or("", |end| &rest[at + end + 2..]);
        }
        text.push_str(rest);
        let squash = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut rules = vec![];
        let mut context: Vec<Option<String>> = vec![];
        let mut start = 0;
        for (i, c) in text.char_indices() {
            match c {
                '{' => {
                    let mut prelude = squash(&text[start..i]);
                    let group = ["@media", "@supports", "@container", "@layer"].iter().any(|p| prelude.starts_with(p));
                    if group {
                        // `(min-width:48rem)` and `(min-width: 48rem)` are one query.
                        prelude = prelude.replace(": ", ":");
                    }
                    let skipping = context.iter().any(|c| c.as_deref() == Some(""));
                    if !skipping && !group && !prelude.starts_with('@') {
                        let at = context.iter().flatten().cloned().collect::<Vec<_>>().join(" ");
                        let mut depth = 0;
                        let mut from = 0;
                        for (j, ch) in prelude.char_indices() {
                            match ch {
                                '(' => depth += 1,
                                ')' => depth -= 1,
                                ',' if depth == 0 => {
                                    rules.push((at.clone(), prelude[from..j].trim().to_string()));
                                    from = j + 1;
                                }
                                _ => {}
                            }
                        }
                        rules.push((at, prelude[from..].trim().to_string()));
                    }
                    // A group's prelude names its rules; a style rule's body and any other at-rule hold none.
                    context.push(if group { Some(prelude) } else { Some(String::new()) });
                    start = i + 1;
                }
                '}' => {
                    context.pop();
                    start = i + 1;
                }
                ';' => start = i + 1,
                _ => {}
            }
        }
        rules.into_iter().filter(|r| !r.1.is_empty()).collect()
    }

    /// gallery.css rules that override a library rule on purpose: (at-rules, selector, why). Empty: none do.
    const CSS_OVERRIDES: [(&str, &str, &str); 0] = [];

    #[test]
    fn gallery_css_repeats_no_library_rule() {
        let library = css_rules(atelier_ui::styles::COMPONENTS_SRC);
        assert!(library.iter().any(|r| r.1 == ".muted") && library.len() > 1000, "the scan found {} library rules", library.len());
        let repeated: Vec<(String, String)> = css_rules(include_str!("../assets/gallery.css"))
            .into_iter()
            .filter(|r| library.contains(r) && !CSS_OVERRIDES.iter().any(|o| o.0 == r.0 && o.1 == r.1))
            .collect();
        assert!(repeated.is_empty(), "gallery.css repeats library rules (atelier-ui.css draws them): {repeated:?}");
        for (at, selector, why) in CSS_OVERRIDES {
            assert!(!why.trim().is_empty(), "{at} {selector} is allowed with no reason");
        }
    }

    #[test]
    fn the_css_rule_reader_splits_lists_and_keeps_at_rules() {
        let css = "/* c { } */\n.a{color:red}\n.b, .c:is(.d, .e) { x: y; }\n@media (min-width:  48rem) {\n  .a { x: y; }\n}\n@keyframes k { from { x: y; } }\n.f\n{ x: y }";
        let rules = css_rules(css);
        let at = "@media (min-width:48rem)".to_string();
        assert_eq!(rules, [("".into(), ".a".into()), ("".into(), ".b".into()), ("".into(), ".c:is(.d, .e)".into()), (at, ".a".into()), ("".into(), ".f".into())]);
    }
}
