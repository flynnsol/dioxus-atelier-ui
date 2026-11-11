use dioxus::prelude::*;

/// A small label. `Accent` draws attention; use it sparingly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeTone {
    #[default]
    Neutral,
    Accent,
}

impl BadgeTone {
    pub fn class(self) -> &'static str {
        match self {
            BadgeTone::Neutral => "pill",
            BadgeTone::Accent => "pill pill--accent",
        }
    }
}

/// How a [`Badge`] is filled. Each fill works with either tone and follows the light and dark themes.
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

fn badge_class(tone: BadgeTone, fill: BadgeFill) -> String {
    match fill.class() {
        Some(modifier) => format!("{} {modifier}", tone.class()),
        None => tone.class().to_string(),
    }
}

/// A pill-shaped label, such as a status or a section tag.
#[component]
pub fn Badge(#[props(default)] tone: BadgeTone, #[props(default)] fill: BadgeFill, children: Element) -> Element {
    rsx! { span { class: badge_class(tone, fill), {children} } }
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
        assert_eq!(badge_class(BadgeTone::Neutral, BadgeFill::Outline), "pill");
        assert_eq!(badge_class(BadgeTone::Accent, BadgeFill::Outline), "pill pill--accent");
        fn app() -> Element {
            rsx! { Badge { "Draft" } }
        }
        assert!(render(app).contains(r#"class="pill""#));
    }

    #[test]
    fn solid_and_soft_add_a_fill_modifier_after_the_tone() {
        assert_eq!(badge_class(BadgeTone::Neutral, BadgeFill::Solid), "pill pill--solid");
        assert_eq!(badge_class(BadgeTone::Accent, BadgeFill::Solid), "pill pill--accent pill--solid");
        assert_eq!(badge_class(BadgeTone::Neutral, BadgeFill::Soft), "pill pill--soft");
        assert_eq!(badge_class(BadgeTone::Accent, BadgeFill::Soft), "pill pill--accent pill--soft");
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
            (".pill--soft.pill--accent", &["var(--color-accent)", "color: var(--color-accent-text)"][..]),
        ] {
            let rule = declarations(sel);
            for needle in needles {
                assert!(rule.contains(needle), "{sel} missing {needle}: {rule}");
            }
            assert!(!rule.contains('#') && !rule.contains("rgb(") && !rule.contains("hsl("), "{sel} uses a raw colour: {rule}");
        }
    }
}
