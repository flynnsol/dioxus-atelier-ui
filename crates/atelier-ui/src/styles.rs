//! Stylesheets shipped with the crate.
//!
//! Plain CSS: `atelier-tokens.css` defines the design variables and `atelier-ui.css` styles the
//! components using only those variables. Override them in your own stylesheet, linked before or
//! after them: the library's CSS sits in `atelier.*` cascade layers, which unlayered CSS beats.

use dioxus::prelude::*;

/// Design tokens, as a bundled asset.
///
/// `with_static_head(true)` makes `dx` write a `<link rel="stylesheet">` into the page's `<head>` at build
/// time, so the stylesheet loads before the first paint instead of being added by the app after it starts.
/// The tags are written in source-path order, which is why the two files are named so that tokens sort
/// before the component styles (a test guards this).
pub const TOKENS_CSS: Asset = asset!("/assets/atelier-tokens.css", AssetOptions::css().with_static_head(true));
/// Component styles, as a bundled asset (linked in the head like [`TOKENS_CSS`]).
pub const COMPONENTS_CSS: Asset = asset!("/assets/atelier-ui.css", AssetOptions::css().with_static_head(true));

/// The seven Atelier palettes, selected with `data-palette` on `<html>` (see [`crate::theme::Palette`]). Linked in
/// the head like the other stylesheets; it sorts between the fonts and the tokens.
pub const PALETTES_CSS: Asset = asset!("/assets/atelier-palettes.css", AssetOptions::css().with_static_head(true));

/// Raw CSS sources, for tests and for consumers who inline styles.
pub const TOKENS_SRC: &str = include_str!("../assets/atelier-tokens.css");
pub const COMPONENTS_SRC: &str = include_str!("../assets/atelier-ui.css");
pub const PALETTES_SRC: &str = include_str!("../assets/atelier-palettes.css");

/// Loads the palettes, the tokens, then the component styles, in the order of the static head links. Render it once
/// near the app root, with [`crate::fonts::Fonts`] for the fonts.
#[component]
pub fn Styles() -> Element {
    rsx! {
        document::Stylesheet { href: PALETTES_CSS }
        document::Stylesheet { href: TOKENS_CSS }
        document::Stylesheet { href: COMPONENTS_CSS }
    }
}

/// The text of a component's CSS section, from `/* {name}` to `/* end {name} */`.
#[cfg(test)]
pub(crate) fn css_section(name: &str) -> &'static str {
    let start = COMPONENTS_SRC.find(&format!("/* {name}")).unwrap_or_else(|| panic!("a {name} section"));
    let end = start + COMPONENTS_SRC[start..].find(&format!("/* end {name} */")).unwrap_or_else(|| panic!("the end of {name}"));
    &COMPONENTS_SRC[start..end]
}

/// Asserts a component's CSS is drawn from the tokens: no raw colour, no length (px, em, rem, vw, vh, ch or %)
/// except the ones in `own` (each listed with its reason by the caller), radii from `--radius-*`, type sizes from
/// `--text-*`, and media queries that only grow from the phone.
#[cfg(test)]
pub(crate) fn assert_tokens_only(css: &str, own: &[&str]) {
    assert!(!css.contains('#'), "raw colour in {css}");
    for word in css.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '%')) {
        // A number, or a fraction such as .5em; not a class such as .item, which also ends in "em".
        let number = word.trim_start_matches('.').starts_with(|c: char| c.is_ascii_digit());
        let is_length = number && ["px", "em", "rem", "vw", "vh", "ch", "%"].iter().any(|u| word.ends_with(u));
        assert!(!is_length || own.contains(&word), "raw length {word} in {css}");
    }
    for (property, token) in [("border-radius:", "var(--radius-"), ("font-size:", "var(--text-")] {
        for (at, _) in css.match_indices(property) {
            let rest = &css[at + property.len()..];
            assert!(rest.trim_start().starts_with(token), "{}", &rest[..rest.len().min(40)]);
        }
    }
    for shrink in ["@media (max-width", "width <", "height <"] {
        assert!(!css.contains(shrink), "a media query that undoes a wider layout: {shrink}");
    }
}

/// The shared helpers above by section name, with a rule finder, for the tests of the Calendar, DatePicker and Item
/// blocks.
#[cfg(test)]
pub(crate) mod css {
    /// The block of `atelier-ui.css` from its `/* {name}` comment to `/* end {name} */`.
    pub(crate) fn section(name: &str) -> &'static str {
        super::css_section(name)
    }

    /// The declarations of the first rule in `css` whose selector, at the start of a line, is exactly `selector`.
    pub(crate) fn rule(css: &'static str, selector: &str) -> &'static str {
        let at = css.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &css[at..];
        &body[body.find('{').unwrap() + 1..body.find('}').unwrap()]
    }

    /// [`super::assert_tokens_only`] on the block `name`, plus balanced braces and, when it moves, a reduced-motion
    /// block that turns its transitions off outright (the global reduced-motion rule only shortens them to near zero).
    pub(crate) fn assert_tokens_only(name: &str, own: &[&str]) {
        let css = section(name);
        super::assert_tokens_only(css, own);
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{name} braces");
        if css.contains("transition:") {
            let reduced = css.split("@media (prefers-reduced-motion: reduce) {").nth(1).unwrap_or_else(|| panic!("{name} moves but has no reduced-motion block"));
            assert!(reduced.contains("transition: none !important"), "{name}: {reduced}");
        }
    }
}

/// The shared helpers by component name for the overlay components (AlertDialog, HoverCard, Combobox): [`css`]'s
/// section and rule finders, the base [`assert_tokens_only`], and a reduced-motion lookup. Their reduced-motion rules
/// keep the popover's and citation's form (`transition: visibility 0s linear`), so they are checked by their own
/// tests rather than by [`css::assert_tokens_only`]'s `transition: none !important`.
#[cfg(test)]
pub(crate) mod css_guard {
    pub(crate) use super::css::{rule, section};

    /// [`super::assert_tokens_only`] on the component's block.
    pub(crate) fn assert_tokens_only(name: &str, own: &[&str]) {
        super::assert_tokens_only(section(name), own)
    }

    /// The component's reduced-motion block.
    pub(crate) fn reduced_motion(name: &str) -> &'static str {
        let block = section(name).split("@media (prefers-reduced-motion: reduce) {").nth(1).unwrap_or_else(|| panic!("no reduced-motion block for {name}"));
        &block[..block.find("\n}").unwrap()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_links_the_palettes_then_the_tokens_then_the_components() {
        use dioxus::document::{Document, Eval, LinkProps, NoOpDocument};
        use std::{cell::RefCell, rc::Rc};
        // SSR renders no head, so a document that records the links it is asked to add stands in for one.
        #[derive(Default)]
        struct Links(RefCell<Vec<String>>);
        impl Document for Links {
            fn eval(&self, js: String) -> Eval {
                NoOpDocument.eval(js)
            }
            fn create_link(&self, props: LinkProps) {
                self.0.borrow_mut().push(props.href.unwrap_or_default());
            }
        }
        let links = Rc::new(Links::default());
        let mut vdom = VirtualDom::new(Styles);
        vdom.provide_root_context(links.clone() as Rc<dyn Document>);
        vdom.rebuild_in_place();
        let expected: Vec<String> = [PALETTES_CSS, TOKENS_CSS, COMPONENTS_CSS].iter().map(|a| a.to_string()).collect();
        assert_eq!(*links.0.borrow(), expected, "palettes, tokens, then the component styles");
    }

    #[test]
    fn the_tokens_only_guard_lets_tokens_and_listed_lengths_through_and_catches_the_rest() {
        assert_tokens_only(".a { width: var(--space-4); border: 1px solid var(--color-border); font-size: var(--text-small); }", &["1px"]);
        assert_tokens_only(".item .system { width: var(--space-4); }", &[]);   // class names ending in "em" are not lengths
        for bad in [".a { width: .5em; }", ".a { width: 3px; }", ".a { width: 2rem; }", ".a { width: 50%; }", ".a { width: 10vw; }", ".a { color: #fff; }", ".a { font-size: 1rem; }", "@media (max-width: 4rem) {}"] {
            assert!(std::panic::catch_unwind(|| assert_tokens_only(bad, &["4rem", "1rem"])).is_err(), "{bad} got through");
        }
    }

    #[test]
    fn tokens_define_core_variables_for_light_and_dark() {
        for var in ["--color-bg", "--color-text", "--color-accent", "--radius-card"] {
            assert!(TOKENS_SRC.contains(var), "missing {var}");
        }
        assert!(TOKENS_SRC.contains(r#":root[data-theme="dark"]"#));
    }

    #[test]
    fn default_look_is_emerald_lab_with_space_grotesk() {
        assert!(TOKENS_SRC.contains("--color-accent: #0fb58a;"), "light accent");
        assert!(TOKENS_SRC.contains("--color-accent: #2fe0b0;"), "dark accent");
        assert!(TOKENS_SRC.contains(r#"--font-display: "Space Grotesk""#));
        assert!(!TOKENS_SRC.contains("Playfair"));
    }

    #[test]
    fn components_use_variables_not_raw_colours() {
        let raw = COMPONENTS_SRC
            .lines()
            .filter(|l| !l.trim_start().starts_with("/*"))
            .any(|l| l.contains('#') && l.contains(':') && !l.contains("var("));
        assert!(!raw, "atelier-ui.css contains a raw hex colour");
    }

    /// Value of a `--name: #rrggbb;` line inside the block that starts at `block`.
    fn colour(block: &str, name: &str) -> (f64, f64, f64) {
        let start = TOKENS_SRC.find(block).expect("block");
        let body = &TOKENS_SRC[start..start + TOKENS_SRC[start..].find('}').unwrap()];
        let line = body.lines().find(|l| l.trim_start().starts_with(name)).unwrap_or_else(|| panic!("{name} in {block}"));
        let hex = line.split('#').nth(1).unwrap().trim_end_matches(';').trim();
        let n = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap() as f64;
        (n(0), n(2), n(4))
    }

    fn luminance((r, g, b): (f64, f64, f64)) -> f64 {
        let f = |c: f64| {
            let c = c / 255.0;
            if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
    }

    fn contrast(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn accent_text_meets_contrast_on_the_page_background_in_both_themes() {
        for block in [":root {", r#":root[data-theme="dark"] {"#] {
            let ratio = contrast(colour(block, "--color-accent-text"), colour(block, "--color-bg"));
            assert!(ratio >= 4.5, "{block} accent-text contrast {ratio:.2}");
        }
    }

    #[test]
    fn stat_numbers_use_the_accent_text_token() {
        let stat = COMPONENTS_SRC.split(".stat-number {").nth(1).unwrap().split('}').next().unwrap();
        assert!(stat.contains("var(--color-accent-text)"), "{stat}");
    }

    #[test]
    fn reveal_has_slow_normal_and_fast_timings_from_the_duration_tokens() {
        let rule = |sel: &str| -> String {
            let at = TOKENS_SRC.find(sel).unwrap_or_else(|| panic!("{sel} missing"));
            TOKENS_SRC[at..at + TOKENS_SRC[at..].find('}').unwrap()].to_string()
        };
        assert!(rule(".reveal {").contains("var(--reveal-dur, var(--dur-slow))"));
        assert!(rule(".reveal {").contains("var(--reveal-ease, var(--ease-out))"));
        assert!(rule(".reveal {").contains("var(--reveal-step, var(--stagger-step))"));
        assert!(rule(".reveal--slow {").contains("--reveal-dur: var(--dur-slower)"));
        assert!(rule(".reveal--slow {").contains("--reveal-ease: var(--ease-in-out)"), "slow spreads out over its time");
        assert!(TOKENS_SRC.contains("--dur-slower: 1100ms"));
        assert!(rule(".reveal--fast {").contains("--reveal-dur: var(--dur-base)"));
    }

    #[test]
    fn current_page_link_is_underlined_without_animating() {
        // Applied as a transition on first paint, the underline draws in (and in Firefox sits along
        // the top edge for a moment). The current page's underline must simply be there.
        let at = COMPONENTS_SRC.find(r#".link-draw[aria-current="page"] {"#).expect("current-page rule");
        let rule = &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()];
        assert!(rule.contains("background-size: 100% 2px"), "{rule}");
        assert!(rule.contains("background-position: 0 100%"), "{rule}");
        assert!(rule.contains("transition: none"), "{rule}");
    }

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(css: &str, selector: &str) -> String {
        let at = css.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &css[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn carousel_controls_have_space_above_them() {
        // They used to sit flush against the bottom of the cards (0px).
        let d = declarations(COMPONENTS_SRC, ".carousel-controls");
        assert!(d.contains("margin-top: var(--space-6)"), "{d}");
    }

    #[test]
    fn lists_of_rows_are_spaced_apart() {
        // Rows used to stack with no gap, reading as one block of text.
        let d = declarations(COMPONENTS_SRC, ".row-list");
        assert!(d.contains("list-style: none") && d.contains("display: grid"), "{d}");
        assert!(d.contains("gap: var(--space-2)"), "{d}");
    }

    #[test]
    fn carousel_arch_radii_fit_the_card_so_the_base_keeps_its_corners() {
        // `999px 999px 24px 24px` does not fit a 240px-wide card, so the browser scales ALL four radii
        // by the same factor (about 0.12): the 24px base corners become about 3px and look square.
        let d = declarations(COMPONENTS_SRC, ".carousel-card");
        let radius = d.lines().find(|l| l.contains("border-radius")).expect("border-radius");
        assert!(!radius.contains("999px"), "{radius}");
        assert!(radius.contains("calc(var(--card-w) / 2)") && radius.contains("var(--radius-card)"), "{radius}");
    }

    #[test]
    fn swiping_the_carousel_does_not_select_text() {
        // Dragging across card text selected it while swiping (and a drag that started on a link began a
        // native link drag, which cancelled the swipe: the Rust side stops that with ondragstart).
        let d = declarations(COMPONENTS_SRC, ".carousel-track");
        assert!(d.contains("user-select: none"), "{d}");
    }

    #[test]
    fn button_sizes_never_shrink_the_touch_target() {
        // The base keeps 44px. The small size only trims padding and text, so it must not set its own
        // min-height; the large one may only make it bigger.
        assert!(TOKENS_SRC.split(".btn {").nth(1).unwrap().split('}').next().unwrap().contains("min-height: 44px"));
        assert!(!declarations(COMPONENTS_SRC, ".btn--sm").contains("min-height"));
        assert!(declarations(COMPONENTS_SRC, ".btn--lg").contains("min-height: 52px"));
    }

    #[test]
    fn element_variants_exist() {
        for (sel, needle) in [
            (".btn--ghost", "background: transparent"),
            (".pill--accent", "color: var(--color-accent-text)"),
            (".card--highlight", "background: var(--color-accent)"),
        ] {
            assert!(declarations(COMPONENTS_SRC, sel).contains(needle), "{sel}");
        }
        // The general disabled rule (the carousel controls have their own, earlier in the file).
        let disabled = COMPONENTS_SRC.split(".btn:disabled,\n.btn[aria-disabled=\"true\"] {").nth(1).expect("disabled rule");
        assert!(disabled.split('}').next().unwrap().contains("cursor: not-allowed"));
    }

    #[test]
    fn the_focus_ring_meets_the_3_to_1_contrast_for_focus_indicators() {
        // The accent itself is only about 2.4:1 on the light page, so the ring uses the text-safe accent.
        assert!(TOKENS_SRC.contains(":focus-visible { outline: 2px solid var(--color-accent-text);"));
        for block in [":root {", r#":root[data-theme="dark"] {"#] {
            let ratio = contrast(colour(block, "--color-accent-text"), colour(block, "--color-bg"));
            assert!(ratio >= 3.0, "{block} focus ring contrast {ratio:.2}");
        }
    }

    #[test]
    fn the_danger_colour_is_readable_as_text_in_both_themes() {
        for block in [":root {", r#":root[data-theme="dark"] {"#] {
            let ratio = contrast(colour(block, "--color-danger"), colour(block, "--color-bg"));
            assert!(ratio >= 4.5, "{block} danger contrast {ratio:.2}");
        }
    }

    #[test]
    fn form_fields_are_styled_from_tokens_with_a_44px_target_and_an_error_state() {
        let input = declarations(COMPONENTS_SRC, ".input");
        assert!(input.contains("min-height: 44px"), "{input}");
        assert!(declarations(COMPONENTS_SRC, r#".input[aria-invalid="true"]"#).contains("var(--color-danger)"));
        assert!(declarations(COMPONENTS_SRC, ".field-error").contains("color: var(--color-danger)"));
        assert!(declarations(COMPONENTS_SRC, ".field-error:empty").contains("display: none"), "an empty live region takes no space");
    }

    // ---- Mobile first (the plugin's mobile.md): phone styles are the base, min-width queries enlarge them.

    #[test]
    fn media_queries_only_grow_from_the_phone_never_undo_a_desktop_layout() {
        for (name, css) in [("atelier-tokens.css", TOKENS_SRC), ("atelier-ui.css", COMPONENTS_SRC)] {
            // Range syntax too: `width <` covers `width <=`.
            for shrink in ["@media (max-width", "width <", "height <"] {
                assert!(!css.contains(shrink), "{name} has a shrinking query: {shrink}");
            }
        }
        assert!(COMPONENTS_SRC.contains("@media (min-width: 48rem)"), "the nav goes inline from 48rem");
    }

    #[test]
    fn the_nav_menu_button_is_the_phone_default_and_hides_from_48rem() {
        assert!(declarations(COMPONENTS_SRC, ".nav-toggle").contains("display: inline-flex"));
        let from_tablet = COMPONENTS_SRC.split("@media (min-width: 48rem) {\n  .nav-inner").nth(1).expect("the nav's 48rem block");
        assert!(from_tablet.split("\n}").next().unwrap().contains(".nav-toggle { display: none; }"));
    }

    #[test]
    fn sections_are_56px_on_a_phone_and_96px_from_tablet() {
        assert!(declarations(TOKENS_SRC, ".section").contains("padding-block: calc(var(--space-12) + var(--space-1) * 2)"));
        assert!(TOKENS_SRC.contains("@media (min-width: 48rem) { .section { padding-block: var(--space-24); } }"));
    }

    #[test]
    fn the_container_clears_the_notch_in_landscape() {
        let c = declarations(TOKENS_SRC, ".container");
        assert!(c.contains("env(safe-area-inset-left)") && c.contains("env(safe-area-inset-right)"), "{c}");
    }

    #[test]
    fn the_base_stops_text_inflation_long_words_and_wide_media() {
        assert!(TOKENS_SRC.contains("text-size-adjust: 100%"));
        assert!(declarations(TOKENS_SRC, "body").contains("overflow-wrap: break-word"));
        assert!(declarations(TOKENS_SRC, "img, video, svg").contains("max-width: 100%"));
    }

    #[test]
    fn full_height_layers_use_the_dynamic_viewport_with_a_fallback_before_it() {
        let pin = declarations(COMPONENTS_SRC, ".pin-bg");
        assert!(pin.find("height: 100vh").unwrap() < pin.find("height: 100dvh").unwrap(), "{pin}");
    }

    #[test]
    fn the_stagger_step_is_60ms_on_a_phone_and_80ms_from_tablet() {
        assert!(TOKENS_SRC.contains("--stagger-step: 60ms;"));
        assert!(TOKENS_SRC.contains("@media (min-width: 48rem) { :root { --stagger-step: 80ms; } }"));
    }

    // ---- Hero and Section

    #[test]
    fn the_split_hero_is_stacked_on_a_phone_and_two_columns_from_tablet() {
        let (before, after) = COMPONENTS_SRC.split_once("@media (min-width: 48rem) {\n  .hero {").expect("the hero's 48rem block");
        assert!(!before.contains(".hero--split {"), "no columns before the media query: stacked by default");
        let wide = after.split("\n}").next().unwrap();
        assert!(wide.contains(".hero--split { grid-template-columns"), "{wide}");
    }

    #[test]
    fn an_empty_actions_row_takes_no_space_and_hero_media_can_shrink() {
        assert!(declarations(COMPONENTS_SRC, ".hero-actions:empty").contains("display: none"));
        assert!(declarations(COMPONENTS_SRC, ".hero-media").contains("min-width: 0"));
    }

    #[test]
    fn section_tones_use_tokens_and_the_accent_one_uses_the_contrast_text_colour() {
        assert!(declarations(COMPONENTS_SRC, ".section--surface").contains("background: var(--color-surface)"));
        let accent = declarations(COMPONENTS_SRC, ".section--accent");
        assert!(accent.contains("background: var(--color-accent)") && accent.contains("color: var(--color-accent-contrast)"), "{accent}");
        // The tag and the lede must not fall back to the muted or accent-text colours on the accent fill.
        assert!(COMPONENTS_SRC.contains(".section--accent .section-lede"), "the lede inherits the contrast colour");
        assert!(COMPONENTS_SRC.contains(".section--accent .pill"), "the tag inherits the contrast colour");
    }

    #[test]
    fn the_textarea_resizes_vertically_and_the_dropdown_button_is_an_input_that_holds_a_chevron() {
        let ta = declarations(COMPONENTS_SRC, ".input--textarea");
        assert!(ta.contains("resize: vertical") && ta.contains("min-height"), "{ta}");
        assert!(declarations(COMPONENTS_SRC, ".dropdown").contains("position: relative"));
        let button = declarations(COMPONENTS_SRC, ".dropdown-button");
        assert!(button.contains("justify-content: space-between") && button.contains("text-align: start"), "{button}");
        // The chevron sits inside the button and must not swallow the click that opens the list.
        assert!(declarations(COMPONENTS_SRC, ".select-chevron").contains("pointer-events: none"));
        assert!(COMPONENTS_SRC.contains(r#".dropdown-button[aria-expanded="true"] .select-chevron"#), "it turns over when open");
        assert!(declarations(COMPONENTS_SRC, ".dropdown-label.is-placeholder").contains("color: var(--color-text-muted)"));
    }

    #[test]
    fn the_dropdown_list_is_drawn_from_the_tokens_hidden_when_closed_and_a_sheet_on_a_phone() {
        let list = declarations(COMPONENTS_SRC, ".dropdown-list");
        for needle in ["background: var(--color-surface)", "border: 1px solid var(--color-border)", "border-radius", "box-shadow", "visibility: hidden", "z-index: 20"] {
            assert!(list.contains(needle), "{needle} in {list}");
        }
        assert!(list.contains("position: fixed") && list.contains("env(safe-area-inset-bottom)") && list.contains("60dvh"), "a bottom sheet by default: {list}");
        assert!(declarations(COMPONENTS_SRC, ".dropdown-list.is-open").contains("visibility: visible"));
        // A closed list stops taking the pointer at once, while its opacity still fades out.
        assert!(list.contains("pointer-events: none") && list.contains("transition: opacity"), "{list}");
        assert!(declarations(COMPONENTS_SRC, ".dropdown-list.is-open").contains("pointer-events: auto"));
        let (_, wide) = COMPONENTS_SRC.split_once("@media (min-width: 48rem) {\n  .dropdown-list").expect("a 48rem block for the list");
        let wide = wide.split("\n}").next().unwrap();
        assert!(wide.contains("position: absolute"), "below the button from tablet up: {wide}");
        assert!(wide.contains(r#".dropdown-list[data-placement="top"]"#), "it can open upward: {wide}");
        let opt = declarations(COMPONENTS_SRC, ".dropdown-option");
        assert!(opt.contains("min-height: 44px"), "{opt}");
        assert!(declarations(COMPONENTS_SRC, ".dropdown-option.is-active").contains("background: var(--color-surface-alt)"));
        assert!(declarations(COMPONENTS_SRC, r#".dropdown-option[aria-selected="true"]"#).contains("color: var(--color-accent-text)"));
        assert!(!COMPONENTS_SRC.contains("base-select"), "no browser-specific select styling is left");
    }

    #[test]
    fn the_page_transition_leaves_no_transform_behind_so_fixed_children_stay_fixed_to_the_screen() {
        let page = declarations(COMPONENTS_SRC, ".page");
        assert!(page.contains("backwards") && !page.contains("both") && !page.contains("forwards"), "{page}");
    }

    #[test]
    fn the_primary_hover_fill_has_more_contrast_with_the_button_text_than_the_accent_in_both_themes() {
        // Atelier 1.2.2: every palette defines --color-accent-hover. Blending the accent toward the text
        // colour (the old hover) lowered the contrast with the button's text.
        for block in [":root {", r#":root[data-theme="dark"] {"#] {
            let text = colour(block, "--color-accent-contrast");
            let (rest, hover) = (contrast(colour(block, "--color-accent"), text), contrast(colour(block, "--color-accent-hover"), text));
            assert!(hover > rest, "{block}: hover {hover:.2} must beat the accent's {rest:.2}");
            assert!(hover >= 4.5, "{block}: hover {hover:.2}");
        }
        let hover = declarations(TOKENS_SRC, "  .btn--primary:hover");
        assert!(hover.contains("background: var(--color-accent-hover)"), "{hover}");
        assert!(!hover.contains("color-mix"), "{hover}");
    }

    #[test]
    fn the_stylesheet_files_sort_in_cascade_order_because_dx_links_them_in_path_order() {
        // `with_static_head` writes the <link> tags into the page head sorted by source path. The tokens hold
        // the base rules that the component rules override, so they must come first.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let mut css: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.ends_with(".css"))
            .collect();
        css.sort();
        assert_eq!(css, ["atelier-fonts.css", "atelier-palettes.css", "atelier-tokens.css", "atelier-ui.css"], "fonts, palettes, tokens, then the component styles");
    }

    /// The value of `--name: <value>;` in the tokens (the first definition).
    fn token_value(name: &str) -> String {
        let line = TOKENS_SRC.lines().find(|l| l.trim_start().starts_with(&format!("{name}:"))).unwrap_or_else(|| panic!("{name} missing"));
        line.split_once(':').unwrap().1.split(';').next().unwrap().trim().to_string()
    }

    fn milliseconds(v: &str) -> f64 {
        v.trim().trim_end_matches("ms").parse().unwrap_or_else(|_| panic!("not a duration: {v}"))
    }

    /// Progress (0 to 1) of a CSS cubic-bezier easing at normalised time `x`.
    fn bezier_progress(curve: &str, x: f64) -> f64 {
        let n: Vec<f64> = curve.trim_start_matches("cubic-bezier(").trim_end_matches(')').split(',').map(|v| v.trim().parse().unwrap()).collect();
        let b = |t: f64, a: f64, c: f64| 3.0 * (1.0 - t).powi(2) * t * a + 3.0 * (1.0 - t) * t * t * c + t.powi(3);
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if b(mid, n[0], n[2]) < x { lo = mid } else { hi = mid }
        }
        b((lo + hi) / 2.0, n[1], n[3])
    }

    /// When a speed's last of three cards looks finished: 90% of the way there. The easings are so front-loaded
    /// that the last tenth of a transition is invisible, so the CSS duration alone says little about how fast it feels.
    fn looks_finished_ms(duration: &str, ease: &str, step_ms: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if bezier_progress(ease, mid) < 0.9 { lo = mid } else { hi = mid }
        }
        milliseconds(duration) * lo + 2.0 * step_ms
    }

    #[test]
    fn the_three_reveal_speeds_look_clearly_different_not_just_have_different_durations() {
        let rule = |sel: &str| -> String {
            let at = TOKENS_SRC.find(sel).unwrap_or_else(|| panic!("{sel} missing"));
            TOKENS_SRC[at..at + TOKENS_SRC[at..].find('}').unwrap()].to_string()
        };
        let normal = rule(".reveal {");
        // Read each speed's duration token, easing token and stagger step straight from the rules.
        let dur_of = |text: &str, default: &str| -> String {
            match text.find("--reveal-dur:") {
                Some(at) => token_value(&format!("--{}", text[at..].split("var(--").nth(1).unwrap().split(')').next().unwrap())),
                None => token_value(&format!("--{default}")),
            }
        };
        let ease_of = |text: &str| -> String {
            match text.find("--reveal-ease:") {
                Some(at) => token_value(&format!("--{}", text[at..].split("var(--").nth(1).unwrap().split(')').next().unwrap())),
                None => token_value("--ease-out"),
            }
        };
        let step_of = |text: &str| -> f64 {
            match text.find("--reveal-step:") {
                Some(at) => milliseconds(text[at..].split(':').nth(1).unwrap().split(';').next().unwrap()),
                None => 80.0, // --stagger-step from tablet up
            }
        };
        let default_dur = normal.split("opacity var(--reveal-dur, var(--").nth(1).unwrap().split(')').next().unwrap().to_string();
        let (slow, fast) = (rule(".reveal--slow {"), rule(".reveal--fast {"));
        let finished = |text: &str| looks_finished_ms(&dur_of(text, &default_dur), &ease_of(text), step_of(text));
        let (f, n, sl) = (finished(&fast), finished(&normal), finished(&slow));
        assert!(n - f >= 150.0, "fast looks done at {f:.0}ms and normal at {n:.0}ms: too close to tell apart");
        assert!(sl - n >= 400.0, "normal looks done at {n:.0}ms and slow at {sl:.0}ms: too close to tell apart");
    }

    /// OKLCH lightness (0 to 1) of an sRGB colour, the measure Atelier 1.3 uses for the hover shift.
    fn oklch_lightness((r, g, b): (f64, f64, f64)) -> f64 {
        let lin = |c: f64| {
            let c = c / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        let (r, g, b) = (lin(r), lin(g), lin(b));
        let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
        let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
        let sh = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * sh
    }

    #[test]
    fn the_hover_fill_differs_from_the_accent_by_at_least_12_points_of_oklch_lightness() {
        // Atelier 1.3.0: a hover that is only a few points lighter is hard to see. 0.12 on the 0 to 1 scale.
        for block in [":root {", r#":root[data-theme="dark"] {"#] {
            let shift = (oklch_lightness(colour(block, "--color-accent-hover")) - oklch_lightness(colour(block, "--color-accent"))).abs();
            assert!(shift >= 0.12, "{block}: the hover moves lightness by only {shift:.3}");
        }
    }

    #[test]
    fn the_alternate_surface_is_called_surface_alt_everywhere() {
        // Atelier 1.3.0 renamed --color-surface-2.
        let gallery_css = include_str!("../../../gallery/assets/gallery.css");
        for (name, css) in [("atelier-tokens.css", TOKENS_SRC), ("atelier-ui.css", COMPONENTS_SRC), ("gallery.css", gallery_css)] {
            assert!(!css.contains("surface-2"), "{name} still uses the old name");
        }
        for block in [":root {", r#":root[data-theme="dark"] {"#] {
            colour(block, "--color-surface-alt");
        }
    }

    // ---- The seven palettes

    const PALETTES: [(&str, &str); 7] = [
        ("olive-mist", "Olive Mist"),
        ("ember-night", "Ember Night"),
        ("meadow-cream", "Meadow Cream"),
        ("emerald-lab", "Emerald Lab"),
        ("ink-and-coral", "Ink and Coral"),
        ("ocean-glass", "Ocean Glass"),
        ("plum-dusk", "Plum Dusk"),
    ];

    /// The selector for a palette's light or dark block. The light one excludes dark so that neither block depends on
    /// the order the stylesheets are linked in: both are more specific than the tokens' own blocks.
    fn palette_selector(slug: &str, dark: bool) -> String {
        if dark {
            format!(r#":root[data-palette="{slug}"][data-theme="dark"]"#)
        } else {
            format!(r#":root[data-palette="{slug}"]:not([data-theme="dark"])"#)
        }
    }

    /// The `--name: value` pairs of the block that starts with `selector {` in `css`.
    fn block_vars(css: &str, selector: &str) -> std::collections::HashMap<String, String> {
        let at = css.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} missing"));
        let body = &css[at..at + css[at..].find('}').unwrap()];
        body.lines()
            .filter_map(|l| l.trim().strip_prefix("--"))
            .filter_map(|l| l.split_once(':'))
            .map(|(k, v)| (format!("--{k}"), v.split(';').next().unwrap().trim().to_string()))
            .collect()
    }

    fn hex((_, v): (&String, &String)) -> (f64, f64, f64) {
        let h = v.trim_start_matches('#');
        let n = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap() as f64;
        (n(0), n(2), n(4))
    }

    fn get(vars: &std::collections::HashMap<String, String>, name: &str) -> (f64, f64, f64) {
        let v = vars.get(name).unwrap_or_else(|| panic!("{name} is not defined"));
        hex((&name.to_string(), v))
    }

    #[test]
    fn there_are_seven_palettes_each_with_a_light_and_a_dark_block_of_every_role() {
        let roles = ["--color-bg", "--color-surface", "--color-surface-alt", "--color-text", "--color-text-muted", "--color-border",
            "--color-accent", "--color-accent-hover", "--color-accent-text", "--color-accent-contrast"];
        for (slug, label) in PALETTES {
            for dark in [false, true] {
                let vars = block_vars(PALETTES_SRC, &palette_selector(slug, dark));
                for role in roles {
                    assert!(vars.contains_key(role), "{label} {} is missing {role}", if dark { "dark" } else { "light" });
                }
            }
        }
    }

    #[test]
    fn every_palette_meets_contrast_in_light_and_dark() {
        for (slug, label) in PALETTES {
            for dark in [false, true] {
                let mode = if dark { "dark" } else { "light" };
                let v = block_vars(PALETTES_SRC, &palette_selector(slug, dark));
                let (bg, surface, alt) = (get(&v, "--color-bg"), get(&v, "--color-surface"), get(&v, "--color-surface-alt"));
                let check = |what: &str, fg: (f64, f64, f64), on: (f64, f64, f64), min: f64| {
                    let c = contrast(fg, on);
                    assert!(c >= min, "{label} {mode}: {what} is {c:.2}:1, needs {min}");
                };
                check("text on the page", get(&v, "--color-text"), bg, 4.5);
                check("text on a surface", get(&v, "--color-text"), surface, 4.5);
                check("muted text on the page", get(&v, "--color-text-muted"), bg, 4.5);
                check("button text on the accent", get(&v, "--color-accent-contrast"), get(&v, "--color-accent"), 4.5);
                // The text-safe accent (large accent text, badges, the focus ring, the chosen option in a list).
                for (on_name, on) in [("the page", bg), ("a surface", surface), ("the alternate surface", alt)] {
                    check(&format!("accent text on {on_name}"), get(&v, "--color-accent-text"), on, 4.5);
                }
                // Errors use the tokens' danger colours for this mode.
                let tokens = if dark { block_vars(TOKENS_SRC, r#":root[data-theme="dark"]"#) } else { block_vars(TOKENS_SRC, ":root") };
                check("error text on the page", get(&tokens, "--color-danger"), bg, 4.5);
                // The hover fill (Atelier 1.3.0): clearly lighter or darker than the accent, and still readable.
                let shift = (oklch_lightness(get(&v, "--color-accent-hover")) - oklch_lightness(get(&v, "--color-accent"))).abs();
                assert!(shift >= 0.12, "{label} {mode}: hover moves lightness by only {shift:.3}");
                check("button text on the hover fill", get(&v, "--color-accent-contrast"), get(&v, "--color-accent-hover"), 4.5);
            }
        }
    }

    #[test]
    fn muted_and_accent_text_stay_readable_on_the_alternate_surface_and_the_soft_accent_fill() {
        // DAU-162: in some light palettes muted text on the alternate surface (a soft badge, an input group's addon) and
        // accent text on a soft accent badge fell to 4.1-4.49:1. The soft fill is the accent mixed into a surface, where
        // the badges sit, or into the page itself, where Emerald Lab's plain accent text was 4.26:1 (DAU-185); so the
        // badge's text is the accent text with a share of the text colour mixed in, which moves it away from any fill.
        let soft = declarations(COMPONENTS_SRC, ".pill--soft.pill--accent");
        let percent = |head: &str, tail: &str| -> f64 {
            let p = soft.split(head).nth(1).and_then(|s| s.split(tail).next()).and_then(|p| p.parse::<f64>().ok());
            p.unwrap_or_else(|| panic!("{head}N{tail} in {soft}")) / 100.0
        };
        let (fill, ink) = (percent("color-mix(in srgb, var(--color-accent) ", "%, transparent)"), percent("var(--color-accent-text) ", "%, var(--color-text))"));
        let mix = |a: (f64, f64, f64), b: (f64, f64, f64), share: f64| {
            (a.0 * share + b.0 * (1.0 - share), a.1 * share + b.1 * (1.0 - share), a.2 * share + b.2 * (1.0 - share))
        };
        for (slug, label) in PALETTES {
            for dark in [false, true] {
                let mode = if dark { "dark" } else { "light" };
                let v = block_vars(PALETTES_SRC, &palette_selector(slug, dark));
                let (bg, surface, alt, accent) = (get(&v, "--color-bg"), get(&v, "--color-surface"), get(&v, "--color-surface-alt"), get(&v, "--color-accent"));
                let badge = mix(get(&v, "--color-accent-text"), get(&v, "--color-text"), ink);
                let checks = [
                    ("muted text", "the page", get(&v, "--color-text-muted"), bg),
                    ("muted text", "a surface", get(&v, "--color-text-muted"), surface),
                    ("muted text", "the alternate surface", get(&v, "--color-text-muted"), alt),
                    ("accent text", "the page", get(&v, "--color-accent-text"), bg),
                    ("accent text", "a surface", get(&v, "--color-accent-text"), surface),
                    ("soft badge text", "the soft accent fill on a surface", badge, mix(accent, surface, fill)),
                    ("soft badge text", "the soft accent fill on the page", badge, mix(accent, bg, fill)),
                    ("soft badge text", "the soft accent fill on the alternate surface", badge, mix(accent, alt, fill)),
                ];
                for (what, on_name, fg, on) in checks {
                    let c = contrast(fg, on);
                    assert!(c >= 4.5, "{label} {mode}: {what} on {on_name} is {c:.2}:1, needs 4.5");
                }
            }
        }
    }

    #[test]
    fn emerald_lab_in_the_palettes_matches_the_defaults_in_the_tokens() {
        for dark in [false, true] {
            let palette = block_vars(PALETTES_SRC, &palette_selector("emerald-lab", dark));
            let tokens = block_vars(TOKENS_SRC, if dark { r#":root[data-theme="dark"]"# } else { ":root" });
            for (name, value) in &palette {
                assert_eq!(tokens.get(name), Some(value), "{name} ({})", if dark { "dark" } else { "light" });
            }
        }
    }

    #[test]
    fn a_leading_element_stays_with_the_label_instead_of_spreading_across_the_button() {
        assert!(declarations(COMPONENTS_SRC, ".dropdown-leading").contains("flex: none"));
        assert!(declarations(COMPONENTS_SRC, ".dropdown-leading + .dropdown-label").contains("margin-inline-end: auto"));
    }

    #[test]
    fn the_nav_creates_no_containing_block_so_fixed_children_such_as_the_phone_sheet_stay_fixed_to_the_screen() {
        // backdrop-filter, filter, transform, perspective, will-change and contain on an ancestor make it the containing
        // block for position: fixed descendants. The glass blur lives on a pseudo-element instead.
        let nav = declarations(COMPONENTS_SRC, ".nav");
        for property in ["backdrop-filter", "filter:", "transform", "perspective", "will-change", "contain:"] {
            assert!(!nav.contains(property), ".nav must not set {property}: {nav}");
        }
        assert!(declarations(COMPONENTS_SRC, ".nav::before").contains("backdrop-filter: blur(12px)"), "the blur is on ::before");
    }

    /// The Typography block of the component styles, between its opening and closing comments.
    fn typography() -> &'static str {
        let start = COMPONENTS_SRC.find("/* ---------- Typography").expect("Typography section missing");
        let end = start + COMPONENTS_SRC[start..].find("/* end Typography */").expect("end of Typography missing");
        &COMPONENTS_SRC[start..end]
    }

    #[test]
    fn typography_offers_heading_lead_and_muted_classes_drawn_from_the_type_tokens() {
        let css = typography();
        assert!(declarations(css, ".h1").contains("font-size: var(--text-display)"));
        assert!(declarations(css, ".h2").contains("font-size: var(--text-h2)"));
        for selector in [".h3", ".h4", ".lead"] {
            assert!(declarations(css, selector).contains("font-size:"), "{selector} sets a size");
        }
        assert!(css.contains("font-family: var(--font-display)"), "headings use the display face");
        assert!(declarations(css, ".lead").contains("color: var(--color-text-muted)"));
        assert!(declarations(css, ".muted").contains("color: var(--color-text-muted)"));
    }

    #[test]
    fn prose_styles_headings_paragraphs_lists_quotes_code_links_and_rules() {
        let css = typography();
        assert!(declarations(css, ".prose").contains("max-width:"), "a readable measure");
        for selector in ["h1", "h2", "h3", "h4", "ul", "ol", "li", "blockquote", "code", "pre", "a", "hr"] {
            assert!(css.contains(&format!(".prose {selector}")), ".prose {selector} is styled");
        }
        // Links read as links: the accent that passes 4.5:1 as text, and an underline (colour alone is not enough).
        let link = declarations(css, ".prose a");
        assert!(link.contains("color: var(--color-accent-text)") && link.contains("text-decoration: underline"), "{link}");
        let code = declarations(css, ".prose :not(pre) > code");
        assert!(code.contains("background: var(--color-surface-alt)") && code.contains("border-radius:"), "{code}");
        assert!(declarations(css, ".prose blockquote").contains("border-inline-start:"));
        assert!(declarations(css, ".prose hr").contains("var(--color-border)"));
    }

    #[test]
    fn typography_uses_only_tokens_never_moves_and_keeps_its_braces_balanced() {
        let css = typography();
        assert!(!css.contains('#'), "no raw hex colours in Typography");
        // Static, so there is nothing for reduced motion to switch off.
        assert!(!css.contains("transition") && !css.contains("animation"), "Typography does not animate");
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "Typography braces");
        // On the accent fill the muted and accent-text colours are too faint.
        assert!(css.contains(".section--accent"), "Typography follows the accent section");
    }

    #[test]
    fn every_stylesheet_keeps_its_braces_balanced() {
        // An unclosed block would swallow every rule after it into a media query.
        for (name, css) in [("atelier-tokens.css", TOKENS_SRC), ("atelier-ui.css", COMPONENTS_SRC), ("atelier-palettes.css", PALETTES_SRC)] {
            assert_eq!(css.matches('{').count(), css.matches('}').count(), "unbalanced braces in {name}");
        }
    }

    /// `css` with its comments blanked out, so braces inside them are not counted.
    fn without_comments(css: &str) -> String {
        let mut out = String::new();
        let mut rest = css;
        while let Some(at) = rest.find("/*") {
            out.push_str(&rest[..at]);
            rest = &rest[at + rest[at..].find("*/").expect("an unclosed comment") + 2..];
        }
        out + rest
    }

    #[test]
    fn every_library_sheet_fixes_the_layer_order_and_keeps_all_its_rules_in_its_own_layer() {
        // dx links static-head sheets in source-path order, so an app's own sheet can come first; in layers, unlayered
        // app CSS wins anyway. Tokens come before palettes so a chosen palette still beats the default colours.
        let order = "@layer atelier.fonts, atelier.tokens, atelier.palettes, atelier.components;\n";
        for (name, layer, css) in [
            ("atelier-fonts.css", "atelier.fonts", crate::fonts::FONTS_SRC),
            ("atelier-palettes.css", "atelier.palettes", PALETTES_SRC),
            ("atelier-tokens.css", "atelier.tokens", TOKENS_SRC),
            ("atelier-ui.css", "atelier.components", COMPONENTS_SRC),
        ] {
            assert!(css.starts_with(order), "{name} must start with the layer order");
            let code = without_comments(&css[order.len()..]);
            let body = code.trim().strip_prefix(&format!("@layer {layer} {{")).unwrap_or_else(|| panic!("{name}: everything sits in @layer {layer}"));
            // The layer's own brace closes only at the very end: nothing outside it.
            let mut depth = 1;
            for (at, c) in body.char_indices() {
                depth += match c { '{' => 1, '}' => -1, _ => 0 };
                if depth == 0 {
                    assert_eq!(at, body.len() - 1, "{name}: a rule after the end of @layer {layer}");
                }
            }
            assert_eq!(depth, 0, "{name}: @layer {layer} is not closed");
        }
    }

    #[test]
    fn footer_links_keep_their_own_height_so_an_underline_sits_under_the_words() {
        // As flex items they stretched to the height of the brand beside them, and a .link-draw underline (drawn at the
        // bottom of the element) ended up far below the text.
        let links = declarations(COMPONENTS_SRC, ".footer-links");
        assert!(links.contains("align-items: flex-start") && links.contains("align-content: flex-start"), "{links}");
    }
}
