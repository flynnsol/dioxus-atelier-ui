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

/// A pill-shaped label, such as a status or a section tag.
#[component]
pub fn Badge(#[props(default)] tone: BadgeTone, children: Element) -> Element {
    rsx! { span { class: tone.class(), {children} } }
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
}
