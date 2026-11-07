use dioxus::prelude::*;

/// How fast a [`Reveal`] plays, for its fade and for the stagger between siblings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RevealSpeed {
    /// 1100ms, easing in and out, with a 160ms stagger.
    Slow,
    /// 700ms with an 80ms stagger. It looks finished after about 230ms: the easing front-loads the motion.
    #[default]
    Normal,
    /// 300ms with a 40ms stagger. It looks finished after about 100ms.
    Fast,
}

impl RevealSpeed {
    /// The modifier class, if any (`Normal` is the base style).
    pub fn class(self) -> Option<&'static str> {
        match self {
            RevealSpeed::Slow => Some("reveal--slow"),
            RevealSpeed::Normal => None,
            RevealSpeed::Fast => Some("reveal--fast"),
        }
    }
}

/// Fades and rises once when scrolled into view. `index` staggers siblings through `--i`, and
/// `speed` picks the timing.
///
/// Starts hidden (`.reveal`) and gains `.in` on the `onvisible` event; `atelier-tokens.css` shows
/// everything at once under reduced motion, whatever the speed.
#[component]
pub fn Reveal(
    #[props(default = 0)] index: u32,
    #[props(default)] speed: RevealSpeed,
    children: Element,
) -> Element {
    let mut shown = use_signal(|| false);
    let class = {
        let mut c = String::from("reveal");
        if let Some(m) = speed.class() {
            c.push(' ');
            c.push_str(m);
        }
        if shown() {
            c.push_str(" in");
        }
        c
    };
    rsx! {
        div {
            class: "{class}",
            style: "--i: {index}",
            onvisible: move |_| shown.set(true),
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::render;

    #[test]
    fn renders_children_with_the_stagger_index() {
        fn app() -> Element {
            rsx! { Reveal { index: 3, p { "hello" } } }
        }
        let html = render(app);
        assert!(html.contains("--i: 3"), "{html}");
        assert!(html.contains("<p>hello</p>"));
    }

    #[test]
    fn starts_hidden_until_visible() {
        fn app() -> Element {
            rsx! { Reveal { "x" } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="reveal""#), "{html}");
        assert!(!html.contains("reveal in"));
    }

    #[test]
    fn speed_adds_a_modifier_class_and_normal_adds_none() {
        fn slow() -> Element {
            rsx! { Reveal { speed: RevealSpeed::Slow, "x" } }
        }
        fn fast() -> Element {
            rsx! { Reveal { speed: RevealSpeed::Fast, "x" } }
        }
        fn normal() -> Element {
            rsx! { Reveal { speed: RevealSpeed::Normal, "x" } }
        }
        assert!(render(slow).contains(r#"class="reveal reveal--slow""#));
        assert!(render(fast).contains(r#"class="reveal reveal--fast""#));
        assert!(render(normal).contains(r#"class="reveal""#));
    }

    #[test]
    fn normal_is_the_default_speed() {
        assert_eq!(RevealSpeed::default(), RevealSpeed::Normal);
    }
}
