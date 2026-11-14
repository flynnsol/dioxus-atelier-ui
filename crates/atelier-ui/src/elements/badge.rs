use dioxus::prelude::*;

/// A small label's colour. `Accent` draws attention; use it sparingly. The status tones use the
/// `--color-success`, `--color-warning`, `--color-danger` and `--color-info` tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeTone {
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
    Info,
}

impl BadgeTone {
    pub fn class(self) -> &'static str {
        match self {
            BadgeTone::Neutral => "pill",
            BadgeTone::Accent => "pill pill--accent",
            BadgeTone::Success => "pill pill--success",
            BadgeTone::Warning => "pill pill--warning",
            BadgeTone::Danger => "pill pill--danger",
            BadgeTone::Info => "pill pill--info",
        }
    }
}

/// How a [`Badge`] is filled. Each fill works with every tone and follows the light and dark themes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeFill {
    /// A border and no background: the original look.
    #[default]
    Outline,
    /// A full background in the tone's strongest colour.
    Solid,
    /// A faint background tint and no border.
    Soft,
}

impl BadgeFill {
    /// The modifier class added after the tone, if any.
    pub fn class(self) -> Option<&'static str> {
        match self {
            BadgeFill::Outline => None,
            BadgeFill::Solid => Some("pill--solid"),
            BadgeFill::Soft => Some("pill--soft"),
        }
    }
}

/// How big a [`Badge`] is. `Medium` is the original size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl BadgeSize {
    /// The modifier class added last, if any.
    pub fn class(self) -> Option<&'static str> {
        match self {
            BadgeSize::Small => Some("pill--sm"),
            BadgeSize::Medium => None,
            BadgeSize::Large => Some("pill--lg"),
        }
    }
}

fn badge_class(tone: BadgeTone, fill: BadgeFill, size: BadgeSize) -> String {
    [Some(tone.class()), fill.class(), size.class()].into_iter().flatten().collect::<Vec<_>>().join(" ")
}

/// [`badge_class`], then `pill--parts` when a dot, an icon or a remove button sits beside the text (it spaces them)
/// and `pill--removable` for the remove button. A plain badge keeps exactly its original classes.
fn badge_classes(tone: BadgeTone, fill: BadgeFill, size: BadgeSize, parts: bool, removable: bool) -> String {
    let mut class = badge_class(tone, fill, size);
    if parts || removable {
        class.push_str(" pill--parts");
    }
    if removable {
        class.push_str(" pill--removable");
    }
    class
}

/// A pill-shaped label, such as a status or a section tag.
///
/// It can lead with a `dot` or an `icon`, both decoration hidden from screen readers: the text says the status, so
/// it never rests on colour alone. `removable` adds a native remove button after the text (Enter and Space press
/// it), named by `remove_label` (say which badge, such as "Remove Rust"), with a small cross and a 44px hit area;
/// `onremove` is called when it is pressed. Without these props a badge renders exactly as before.
#[component]
pub fn Badge(
    #[props(default)] tone: BadgeTone,
    #[props(default)] fill: BadgeFill,
    #[props(default)] size: BadgeSize,
    /// A small leading dot in the badge's colour.
    #[props(default)]
    dot: bool,
    /// A leading icon, as tall as the text.
    #[props(default)]
    icon: Option<Element>,
    /// Adds a remove button.
    #[props(default)]
    removable: bool,
    /// The remove button's accessible name.
    #[props(default = "Remove".to_string(), into)]
    remove_label: String,
    /// Called when the remove button is pressed.
    #[props(default)]
    onremove: EventHandler<()>,
    children: Element,
) -> Element {
    let class = badge_classes(tone, fill, size, dot || icon.is_some(), removable);
    rsx! {
        span { class,
            if dot {
                span { class: "pill-dot", aria_hidden: "true" }
            }
            if let Some(icon) = icon {
                span { class: "pill-icon", aria_hidden: "true", {icon} }
            }
            {children}
            if removable {
                button {
                    class: "pill-remove",
                    r#type: "button",
                    aria_label: "{remove_label}",
                    onclick: move |_| onremove.call(()),
                    svg { view_box: "0 0 16 16", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", "aria-hidden": "true", "focusable": "false",
                        path { d: "M4 4l8 8M12 4l-8 8" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn neutral_is_the_base_pill_and_accent_adds_a_modifier() {
        assert_eq!(BadgeTone::Neutral.class(), "pill");
        assert_eq!(BadgeTone::Accent.class(), "pill pill--accent");
    }

    #[test]
    fn renders_its_text_in_a_span() {
        fn app() -> Element {
            rsx! { Badge { tone: BadgeTone::Accent, "New" } }
        }
        let html = render(app);
        assert!(html.contains("<span") && html.contains("pill pill--accent") && html.contains("New"), "{html}");
    }

    #[test]
    fn outline_is_the_default_fill_and_keeps_the_original_classes() {
        assert_eq!(BadgeFill::default(), BadgeFill::Outline);
        assert_eq!(badge_class(BadgeTone::Neutral, BadgeFill::Outline, BadgeSize::Medium), "pill");
        assert_eq!(badge_class(BadgeTone::Accent, BadgeFill::Outline, BadgeSize::Medium), "pill pill--accent");
        fn app() -> Element {
            rsx! { Badge { "Draft" } }
        }
        assert!(render(app).contains(r#"class="pill""#));
    }

    #[test]
    fn solid_and_soft_add_a_fill_modifier_after_the_tone() {
        let m = BadgeSize::Medium;
        assert_eq!(badge_class(BadgeTone::Neutral, BadgeFill::Solid, m), "pill pill--solid");
        assert_eq!(badge_class(BadgeTone::Accent, BadgeFill::Solid, m), "pill pill--accent pill--solid");
        assert_eq!(badge_class(BadgeTone::Neutral, BadgeFill::Soft, m), "pill pill--soft");
        assert_eq!(badge_class(BadgeTone::Accent, BadgeFill::Soft, m), "pill pill--accent pill--soft");
        fn app() -> Element {
            rsx! { Badge { tone: BadgeTone::Accent, fill: BadgeFill::Soft, "Beta" } }
        }
        let html = render(app);
        assert!(html.contains("pill pill--accent pill--soft") && html.contains("Beta"), "{html}");
    }

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let css = crate::styles::COMPONENTS_SRC;
        let at = css.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &css[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn every_fill_is_styled_only_from_theme_tokens() {
        // The tokens switch with the theme, so each fill follows light and dark without its own dark rule.
        for (sel, needles) in [
            (".pill--solid", &["background: var(--color-text)", "color: var(--color-bg)"][..]),
            (".pill--solid.pill--accent", &["background: var(--color-accent)", "color: var(--color-accent-contrast)"][..]),
            (".pill--soft", &["background: var(--color-surface-alt)", "border-color: transparent"][..]),
            (".pill--soft.pill--accent", &["var(--color-accent)", "color: color-mix(in srgb, var(--color-accent-text) 85%, var(--color-text))"][..]),
        ] {
            let rule = declarations(sel);
            for needle in needles {
                assert!(rule.contains(needle), "{sel} missing {needle}: {rule}");
            }
            assert!(!rule.contains('#') && !rule.contains("rgb(") && !rule.contains("hsl("), "{sel} uses a raw colour: {rule}");
        }
    }

    const STATUS: [(BadgeTone, &str); 4] = [
        (BadgeTone::Success, "success"),
        (BadgeTone::Warning, "warning"),
        (BadgeTone::Danger, "danger"),
        (BadgeTone::Info, "info"),
    ];

    #[test]
    fn medium_is_the_default_size_and_small_and_large_add_a_modifier_last() {
        assert_eq!(BadgeSize::default(), BadgeSize::Medium);
        assert_eq!(badge_class(BadgeTone::Neutral, BadgeFill::Outline, BadgeSize::Medium), "pill");
        assert_eq!(badge_class(BadgeTone::Neutral, BadgeFill::Outline, BadgeSize::Small), "pill pill--sm");
        assert_eq!(badge_class(BadgeTone::Accent, BadgeFill::Solid, BadgeSize::Large), "pill pill--accent pill--solid pill--lg");
        fn app() -> Element {
            rsx! { Badge { size: BadgeSize::Small, "Tiny" } }
        }
        assert!(render(app).contains(r#"class="pill pill--sm""#));
        assert!(declarations(".pill--sm").contains("font-size"));
        assert!(declarations(".pill--lg").contains("font-size"));
    }

    #[test]
    fn status_tones_add_their_modifier_and_are_styled_for_every_fill_from_tokens() {
        for (tone, name) in STATUS {
            assert_eq!(tone.class(), format!("pill pill--{name}"));
            assert_eq!(badge_class(tone, BadgeFill::Soft, BadgeSize::Medium), format!("pill pill--{name} pill--soft"));
            let token = format!("var(--color-{name})");
            for sel in [format!(".pill--{name}"), format!(".pill--solid.pill--{name}"), format!(".pill--soft.pill--{name}")] {
                let rule = declarations(&sel);
                assert!(rule.contains(&token), "{sel} does not use {token}: {rule}");
                assert!(!rule.contains('#'), "{sel} uses a raw colour: {rule}");
            }
            assert!(declarations(&format!(".pill--solid.pill--{name}")).contains("color: var(--color-bg)"));
        }
    }

    #[test]
    fn a_plain_badge_renders_exactly_as_before() {
        fn app() -> Element {
            rsx! { Badge { tone: BadgeTone::Success, fill: BadgeFill::Soft, "Paid" } }
        }
        assert_eq!(render(app), r#"<span class="pill pill--success pill--soft">Paid</span>"#);
        assert_eq!(badge_classes(BadgeTone::Neutral, BadgeFill::Outline, BadgeSize::Medium, false, false), "pill");
    }

    #[test]
    fn parts_add_one_modifier_and_removable_another() {
        let (t, f, s) = (BadgeTone::Info, BadgeFill::Soft, BadgeSize::Small);
        assert_eq!(badge_classes(t, f, s, true, false), "pill pill--info pill--soft pill--sm pill--parts");
        assert_eq!(badge_classes(t, f, s, true, true), "pill pill--info pill--soft pill--sm pill--parts pill--removable");
        assert_eq!(badge_classes(BadgeTone::Neutral, BadgeFill::Outline, BadgeSize::Medium, false, true), "pill pill--parts pill--removable");
    }

    #[test]
    fn a_dot_and_an_icon_lead_the_text_hidden_from_screen_readers() {
        fn app() -> Element {
            rsx! {
                Badge { tone: BadgeTone::Success, dot: true, "Online" }
                Badge { icon: rsx! { svg { class: "probe" } }, "Pinned" }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<span class="pill pill--success pill--parts"><span class="pill-dot" aria-hidden="true"></span>Online</span>"#), "{html}");
        assert!(html.contains(r#"<span class="pill pill--parts"><span class="pill-icon" aria-hidden="true"><svg class="probe"></svg></span>Pinned</span>"#), "{html}");
    }

    #[test]
    fn removable_adds_a_named_native_button_after_the_text() {
        fn app() -> Element {
            rsx! {
                Badge { removable: true, remove_label: "Remove Rust", "Rust" }
                Badge { removable: true, "Go" }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<span class="pill pill--parts pill--removable">Rust<button class="pill-remove" type="button" aria-label="Remove Rust"><svg"#), "{html}");
        assert!(html.contains(r#"aria-label="Remove""#), "a default name: {html}");
        assert_eq!(html.matches(r#"aria-hidden="true""#).count(), 2, "the cross is decoration: {html}");
    }

    /// The lengths the badge parts may write themselves, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 4] = [
        "44px", // the remove button's hit area, a touch target, while the cross stays small
        "2px",  // the focus ring, as wide as the page's own
        "1em",  // an icon is as tall as the badge's text
        "16%",  // the hover tint, the badge's own colour mixed in as the soft accent badge mixes its accent
    ];

    #[test]
    fn parts_are_drawn_from_tokens_with_a_44px_remove_target_that_holds_still_for_reduced_motion() {
        crate::styles::css::assert_tokens_only("Badge parts", &OWN_LENGTHS);
        let css = crate::styles::css::section("Badge parts");
        let rule = |s| crate::styles::css::rule(css, s);
        let hit = rule(".pill-remove::after");
        assert!(hit.contains("inset: calc((var(--space-4) - 44px) / 2)"), "{hit}");
        assert!(rule(".pill-remove").contains("width: var(--space-4)") && rule(".pill-remove").contains("height: var(--space-4)"), "{css}");
        assert!(rule(".pill-remove:focus-visible").contains("outline: 2px solid"), "{css}");
        assert!(rule(".pill-dot").contains("background: currentColor"), "{css}");
    }

    fn hex(v: &str) -> [f64; 3] {
        let h = v.trim().trim_start_matches('#');
        [0, 2, 4].map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap() as f64)
    }

    fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
        let lum = |c: [f64; 3]| {
            let f = |v: f64| {
                let v = v / 255.0;
                if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
        };
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    /// The hex value of `--name` in the first block of `css` whose selector is exactly `selector`.
    fn token(css: &str, selector: &str, name: &str) -> [f64; 3] {
        let at = css.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} missing"));
        let body = &css[at..at + css[at..].find('}').unwrap()];
        let line = body.lines().find(|l| l.trim_start().starts_with(&format!("{name}:"))).unwrap_or_else(|| panic!("{name} in {selector}"));
        hex(line.split(':').nth(1).unwrap().split(';').next().unwrap())
    }

    #[test]
    fn status_text_is_4_5_to_1_on_the_page_surface_and_soft_tint_of_every_palette_in_both_themes() {
        // Status colours live in the tokens only, so each palette's light or dark page uses the tokens' light or dark set.
        // Solid uses the page colour as text on the status fill, which is the same pair as status text on the page.
        let (tokens, palettes) = (crate::styles::TOKENS_SRC, crate::styles::PALETTES_SRC);
        let tint = declarations(".pill--soft.pill--success");
        assert!(tint.contains("12%"), "the tint below assumes 12%: {tint}");
        let slugs = ["olive-mist", "ember-night", "meadow-cream", "emerald-lab", "ink-and-coral", "ocean-glass", "plum-dusk"];
        for dark in [false, true] {
            let root = if dark { r#":root[data-theme="dark"]"# } else { ":root" };
            for slug in slugs {
                let sel = if dark {
                    format!(r#":root[data-palette="{slug}"][data-theme="dark"]"#)
                } else {
                    format!(r#":root[data-palette="{slug}"]:not([data-theme="dark"])"#)
                };
                for on in ["--color-bg", "--color-surface"] {
                    let bg = token(palettes, &sel, on);
                    for (_, name) in STATUS {
                        let fg = token(tokens, root, &format!("--color-{name}"));
                        let soft = [0, 1, 2].map(|i| fg[i] * 0.12 + bg[i] * 0.88);
                        for (what, back) in [(on, bg), ("soft tint", soft)] {
                            let c = contrast(fg, back);
                            assert!(c >= 4.5, "{slug} dark={dark}: {name} on {what} is {c:.2}:1");
                        }
                    }
                }
            }
        }
    }
}
