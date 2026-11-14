use dioxus::prelude::*;

/// How fast a [`Marquee`] goes round: the time one full loop of its items takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarqueeSpeed {
    /// One loop in 60 seconds.
    Slow,
    /// One loop in 40 seconds.
    #[default]
    Normal,
    /// One loop in 20 seconds.
    Fast,
}

/// The `--marquee-duration` a speed writes: the time of one loop, in seconds.
pub fn marquee_duration(speed: MarqueeSpeed) -> &'static str {
    match speed {
        MarqueeSpeed::Slow => "60s",
        MarqueeSpeed::Normal => "40s",
        MarqueeSpeed::Fast => "20s",
    }
}

/// Which way a [`Marquee`]'s items travel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarqueeDirection {
    /// Towards the left edge, so new items come in on the right.
    #[default]
    Left,
    /// Towards the right edge.
    Right,
}

/// A looping row of items that scrolls by itself, such as
/// `Marquee { label: "Our customers", span { "Acme" } span { "Globex" } }`.
///
/// A region named by `label`. The items (its children) are drawn twice in one track that a CSS animation moves by
/// half its width, so the loop has no seam; each copy is at least as wide as the marquee. The second copy is
/// `aria-hidden` and `inert`, so a screen reader hears the items once and Tab never reaches a hidden link. Because
/// the children are rendered twice, they must not carry `id`s (each would appear twice in the page). It pauses while
/// the pointer is over the items, while an item has focus, and with its 44px Pause button (moving content needs a
/// way to stop it, WCAG 2.2.2), which then reads Play; hover and focus on the button itself do not pause it, so Play
/// takes effect at once. Under reduced motion the styles stop it outright: the copy and the button are gone and the
/// items wrap onto new lines. `speed` sets the time of one loop (`--marquee-duration`), `direction` the way it
/// travels, and `fade` softens both edges.
#[component]
pub fn Marquee(
    #[props(into)] label: String,
    children: Element,
    #[props(default)] speed: MarqueeSpeed,
    #[props(default)] direction: MarqueeDirection,
    #[props(default)] fade: bool,
) -> Element {
    let mut playing = use_signal(|| true);
    let direction = match direction {
        MarqueeDirection::Left => "left",
        MarqueeDirection::Right => "right",
    };
    rsx! {
        div {
            class: "marquee",
            role: "region",
            aria_label: "{label}",
            "data-state": if playing() { "playing" } else { "paused" },
            "data-direction": direction,
            style: "--marquee-duration: {marquee_duration(speed)};",
            div { class: "marquee-viewport", "data-fade": if fade { Some("true") } else { None },
                div { class: "marquee-track",
                    div { class: "marquee-group", {children.clone()} }
                    // The seamless loop's second copy: neither read nor reached by Tab.
                    div { class: "marquee-group", aria_hidden: "true", inert: "true", {children} }
                }
            }
            button { r#type: "button", class: "marquee-toggle", onclick: move |_| playing.toggle(),
                span { class: "marquee-toggle-icon", aria_hidden: "true", if playing() { "❚❚" } else { "▶" } }
                span { if playing() { "Pause" } else { "Play" } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::css;

    #[test]
    fn each_speed_is_the_time_of_one_loop() {
        assert_eq!([MarqueeSpeed::Slow, MarqueeSpeed::Normal, MarqueeSpeed::Fast].map(marquee_duration), ["60s", "40s", "20s"]);
        assert_eq!(MarqueeSpeed::default(), MarqueeSpeed::Normal);
        assert_eq!(MarqueeDirection::default(), MarqueeDirection::Left);
    }

    #[test]
    fn it_is_a_named_region_with_the_items_once_for_readers_and_a_pause_button() {
        fn app() -> Element {
            rsx! {
                Marquee { label: "Our customers",
                    a { href: "/acme", "Acme" }
                    span { "Globex" }
                }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<div class="marquee" role="region" aria-label="Our customers" data-state="playing" data-direction="left" style="--marquee-duration: 40s;">"#), "{html}");
        assert!(html.contains(r#"<div class="marquee-group"><a href="/acme">Acme</a><span>Globex</span></div>"#), "{html}");
        assert!(html.contains(r#"<div class="marquee-group" aria-hidden="true" inert="true"><a href="/acme">Acme</a><span>Globex</span></div>"#), "the copy: {html}");
        assert_eq!(html.matches(">Acme</a>").count(), 2, "{html}");
        assert!(html.contains(r#"<button type="button" class="marquee-toggle">"#), "{html}");
        assert!(html.contains(r#"<span class="marquee-toggle-icon" aria-hidden="true">"#) && html.contains(">Pause</span>"), "{html}");
    }

    #[test]
    fn direction_speed_and_fade_reach_the_markup() {
        fn app() -> Element {
            rsx! { Marquee { label: "News", speed: MarqueeSpeed::Fast, direction: MarqueeDirection::Right, fade: true, span { "One" } } }
        }
        let html = render(app);
        assert!(html.contains(r#"data-direction="right""#) && html.contains("--marquee-duration: 20s;"), "{html}");
        assert!(html.contains(r#"<div class="marquee-viewport" data-fade="true">"#), "{html}");
    }

    #[test]
    fn it_is_drawn_from_tokens_pauses_three_ways_and_holds_still_under_reduced_motion() {
        css::assert_tokens_only("Marquee", &OWN_LENGTHS);
        let s = css::section("Marquee");
        assert!(s.contains("@keyframes atelier-marquee"), "{s}");
        assert!(s.contains("animation: atelier-marquee var(--marquee-duration) linear infinite"), "{s}");
        for pause in [r#".marquee[data-state="paused"] .marquee-track"#, ".marquee-viewport:focus-within .marquee-track", ".marquee-viewport:hover .marquee-track"] {
            assert!(s.contains(pause), "pauses on {pause}: {s}");
        }
        // Over or on the button, Play must take effect: hover and focus pause only the items' viewport.
        assert!(!s.contains(".marquee:hover") && !s.contains(".marquee:focus-within"), "{s}");
        let reduced = s.split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion block");
        for rule in ["animation: none", "flex-wrap: wrap", r#".marquee-group[aria-hidden="true"]"#, ".marquee-toggle"] {
            assert!(reduced.contains(rule), "under reduced motion: {rule}: {reduced}");
        }
        assert!(s.contains("min-height: 44px") && s.contains("min-width: 44px"), "{s}");
    }

    /// The lengths the marquee writes itself, each with its reason.
    const OWN_LENGTHS: [&str; 6] = [
        "48rem", // from here the Pause button sits beside the items
        "1px",   // the Pause button's border
        "50%",   // the loop moves the track by one of its two copies
        "100%",  // the edge fade's far stop
        "2px",   // the focus ring
        "44px",  // the Pause button's touch target
    ];
}
