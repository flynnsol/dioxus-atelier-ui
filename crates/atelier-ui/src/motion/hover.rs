//! The hover and micro-interaction set (recipes 24 to 34) and the hover map.
//!
//! Give each kind of element its own effect and use the same one for the same role across a site;
//! aim for at least three different effects on a page, never one effect on everything. All
//! effects only apply on hover-capable devices, and anything that moves is off under reduced
//! motion (both guarded in the CSS and tested).

use dioxus::prelude::*;

/// One hover effect: its class, its role in the hover map, and how it behaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hover {
    /// 24: arrow nudges right. Primary action.
    Arrow,
    /// 25: underline draws in. Text and nav links.
    Underline,
    /// 26: label rolls up. Secondary button (use [`RollText`]).
    Roll,
    /// 27: image zooms inside its frame. Image or thumbnail.
    Zoom,
    /// 28: icon pops. Icon.
    IconPop,
    /// 29: border glows. Information card.
    Glow,
    /// 30: shine sweeps across. Primary action, alternative.
    Shine,
    /// 31: row highlight slides in. List or table row.
    Row,
    /// 32: soft glow follows the cursor. Feature card (needs `PointerVars`).
    Spotlight,
    /// 33: leans toward the pointer. Product shot, one per page (needs `PointerVars`).
    Tilt,
    /// 34: shifts toward the pointer. Small icon button (needs `PointerVars`).
    Magnet,
}

impl Hover {
    /// Every effect, in recipe order.
    pub const ALL: [Hover; 11] = [
        Hover::Arrow,
        Hover::Underline,
        Hover::Roll,
        Hover::Zoom,
        Hover::IconPop,
        Hover::Glow,
        Hover::Shine,
        Hover::Row,
        Hover::Spotlight,
        Hover::Tilt,
        Hover::Magnet,
    ];

    /// The recipe number in the Atelier motion catalogue.
    pub fn number(self) -> u8 {
        24 + Self::ALL.iter().position(|h| *h == self).unwrap() as u8
    }

    /// Class names to put on the element.
    pub fn class(self) -> &'static str {
        match self {
            Hover::Arrow => "btn btn--primary btn--arrow",
            Hover::Underline => "link-draw",
            Hover::Roll => "btn btn--roll",
            Hover::Zoom => "zoom-frame",
            Hover::IconPop => "icon-pop",
            Hover::Glow => "card glow",
            Hover::Shine => "btn btn--primary btn--shine",
            Hover::Row => "row-hover",
            Hover::Spotlight => "spotlight card",
            Hover::Tilt => "tilt",
            Hover::Magnet => "magnet",
        }
    }

    /// The element role this effect is meant for, from the hover map.
    pub fn role(self) -> &'static str {
        match self {
            Hover::Arrow => "Primary action",
            Hover::Underline => "Text and nav links",
            Hover::Roll => "Secondary button",
            Hover::Zoom => "Image or thumbnail",
            Hover::IconPop => "Icon",
            Hover::Glow => "Information card",
            Hover::Shine => "Primary action (alternative)",
            Hover::Row => "List or table row",
            Hover::Spotlight => "Feature card",
            Hover::Tilt => "Product shot (one per page)",
            Hover::Magnet => "Small icon button",
        }
    }

    /// Whether the effect follows the pointer, so it must sit in a `PointerVars` element.
    pub fn needs_pointer_vars(self) -> bool {
        matches!(self, Hover::Spotlight | Hover::Tilt | Hover::Magnet)
    }

    /// Whether the effect moves something (and is therefore off under reduced motion).
    pub fn moves(self) -> bool {
        !matches!(self, Hover::Underline | Hover::Glow | Hover::Spotlight)
    }
}

/// A label for [`Hover::Roll`] buttons: the text rolls up and a copy rolls in. The copy is hidden
/// from assistive technology, so the label is read once.
#[component]
pub fn RollText(text: String) -> Element {
    rsx! {
        span { class: "roll",
            span { class: "roll-a", "{text}" }
            span { class: "roll-b", aria_hidden: "true", "{text}" }
        }
    }
}

/// The decorative arrow for [`Hover::Arrow`] buttons.
#[component]
pub fn Arrow() -> Element {
    rsx! { span { class: "arrow", aria_hidden: "true", "→" } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::render;
    use crate::styles::{COMPONENTS_SRC, TOKENS_SRC};

    #[test]
    fn there_are_eleven_effects_numbered_24_to_34() {
        let nums: Vec<u8> = Hover::ALL.iter().map(|h| h.number()).collect();
        assert_eq!(nums, (24..=34).collect::<Vec<u8>>());
    }

    #[test]
    fn every_effect_class_is_defined_in_the_stylesheets() {
        for h in Hover::ALL {
            for class in h.class().split_whitespace() {
                let sel = format!(".{class}");
                assert!(COMPONENTS_SRC.contains(&sel) || TOKENS_SRC.contains(&sel), "{h:?}: {sel} is not defined");
            }
        }
    }

    #[test]
    fn effects_that_follow_the_pointer_are_exactly_the_pointer_ones() {
        let pointer: Vec<_> = Hover::ALL.iter().filter(|h| h.needs_pointer_vars()).collect();
        assert_eq!(pointer, [&Hover::Spotlight, &Hover::Tilt, &Hover::Magnet]);
    }

    #[test]
    fn quiet_effects_do_not_move() {
        for h in [Hover::Underline, Hover::Glow, Hover::Spotlight] {
            assert!(!h.moves(), "{h:?}");
        }
        for h in [Hover::Arrow, Hover::Roll, Hover::Zoom, Hover::IconPop, Hover::Shine, Hover::Row, Hover::Tilt, Hover::Magnet] {
            assert!(h.moves(), "{h:?}");
        }
    }

    #[test]
    fn every_effect_names_its_role() {
        for h in Hover::ALL {
            assert!(!h.role().is_empty(), "{h:?}");
        }
        assert_eq!(Hover::Underline.role(), "Text and nav links");
    }

    fn strip_comments(css: &str) -> String {
        let mut out = String::new();
        let mut rest = css;
        while let Some(i) = rest.find("/*") {
            out.push_str(&rest[..i]);
            let after = &rest[i + 2..];
            rest = after.find("*/").map_or("", |j| &after[j + 2..]);
        }
        out.push_str(rest);
        out
    }

    /// The media queries enclosing each `:hover` occurrence, with the rule body that follows.
    fn hover_rules(css: &str) -> Vec<(Vec<String>, String)> {
        let css = strip_comments(css);
        let mut out = vec![];
        let mut stack: Vec<Option<String>> = vec![];
        let mut head = String::new();
        let bytes: Vec<char> = css.chars().collect();
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                '{' => {
                    let h = head.trim().to_string();
                    if h.contains(":hover") {
                        let end = bytes[i..].iter().position(|c| *c == '}').unwrap() + i;
                        let body: String = bytes[i + 1..end].iter().collect();
                        let media = stack.iter().flatten().cloned().collect();
                        out.push((media, body));
                    }
                    stack.push(h.starts_with("@media").then_some(h));
                    head.clear();
                }
                '}' => {
                    stack.pop();
                    head.clear();
                }
                c => head.push(c),
            }
            i += 1;
        }
        out
    }

    #[test]
    fn every_hover_rule_only_applies_on_hover_capable_devices() {
        for css in [COMPONENTS_SRC, TOKENS_SRC] {
            for (media, body) in hover_rules(css) {
                assert!(media.iter().any(|m| m.contains("hover: hover")), "unguarded hover rule: {body}");
            }
        }
    }

    #[test]
    fn hover_movement_is_off_under_reduced_motion() {
        for css in [COMPONENTS_SRC, TOKENS_SRC] {
            for (media, body) in hover_rules(css) {
                // `scaleX(1)` reveals a fill (row highlight, sweep). With transitions cut by the
                // global reduced-motion rule it is an instant colour change, not movement.
                let reveals_fill = body.replace(' ', "").contains("transform:scaleX(1)");
                if body.contains("transform") && !reveals_fill {
                    assert!(media.iter().any(|m| m.contains("prefers-reduced-motion: no-preference")), "moves under reduced motion: {body}");
                }
            }
        }
    }

    #[test]
    fn reduced_motion_cuts_all_transitions_so_fill_reveals_are_instant() {
        // The global rule closes the components' layer: in the tokens' earlier layer its !important would win.
        let css = strip_comments(COMPONENTS_SRC);
        let at = css.rfind("@media (prefers-reduced-motion: reduce) {\n  *, *::before, *::after {").expect("reduced-motion block");
        let block = &css[at..];
        assert!(block.contains("transition-duration: 0.01ms !important"), "{block}");
        assert!(block.contains("transition-delay: 0ms !important"));
    }

    #[test]
    fn roll_text_shows_the_label_once_to_assistive_tech() {
        fn app() -> Element {
            rsx! { RollText { text: "Join" } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="roll""#) && html.contains("roll-a") && html.contains("roll-b"), "{html}");
        assert_eq!(html.matches("Join").count(), 2);
        assert!(html.contains(r#"class="roll-b" aria-hidden="true""#), "{html}");
    }

    #[test]
    fn arrow_is_decorative() {
        fn app() -> Element {
            rsx! { Arrow {} }
        }
        let html = render(app);
        assert!(html.contains(r#"class="arrow""#) && html.contains(r#"aria-hidden="true""#), "{html}");
    }
}
