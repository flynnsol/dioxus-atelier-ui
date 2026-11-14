use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"aria-label="Teams that build with Atelier""#;

pub const SNIPPET: &str = r#"Marquee {
    label: "Teams that build with Atelier",   // names the region
    speed: MarqueeSpeed::Slow,                // one loop in 60s (--marquee-duration)
    direction: MarqueeDirection::Left,
    fade: true,                               // soft edges
    a { href: "/customers/northwind", "Northwind" }
    span { "Globex" }
    span { "Initech" }
}
// Pauses on hover, on focus inside and with its 44px Pause button; the looping copy is
// aria-hidden and inert; under reduced motion it holds still and the items wrap."#;

const TEAMS: [&str; 7] = ["Northwind", "Globex", "Initech", "Umbrella", "Soylent", "Hooli", "Vandelay"];

pub fn demo() -> Element {
    rsx! { MarqueeDemo {} }
}

/// Two marquees: customer names with one link, going left slowly with faded edges, and a row of tags going right.
#[component]
fn MarqueeDemo() -> Element {
    rsx! {
        div { style: "display: grid; gap: var(--space-6); min-width: 0;",
            div { id: "marquee-demo",
                Marquee { label: "Teams that build with Atelier", speed: MarqueeSpeed::Slow, fade: true,
                    a { class: "marquee-demo-name", href: "#marquee-demo", "Northwind" }
                    for team in TEAMS.iter().skip(1) {
                        span { class: "marquee-demo-name", "{team}" }
                    }
                }
            }
            div { id: "marquee-tags",
                Marquee { label: "Release highlights", speed: MarqueeSpeed::Fast, direction: MarqueeDirection::Right,
                    for tag in ["Dark mode", "Seven palettes", "44px targets", "Reduced motion", "Keyboard first"] {
                        Badge { "{tag}" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_two_marquees_each_with_a_hidden_copy_like_its_example() {
        let html = render_at("/elements/marquee");
        assert!(html.contains(r#"role="region" aria-label="Teams that build with Atelier" data-state="playing" data-direction="left" style="--marquee-duration: 60s;""#), "{html}");
        assert!(html.contains(r#"aria-label="Release highlights" data-state="playing" data-direction="right" style="--marquee-duration: 20s;""#), "{html}");
        assert_eq!(html.matches(r#"class="marquee-group" aria-hidden="true" inert="true""#).count(), 2, "{html}");
        assert_eq!(html.matches(">Northwind</a>").count(), 2, "the link and its inert copy: {html}");
        for text in ["Marquee {", "label:", "speed: MarqueeSpeed::", "direction: MarqueeDirection::", "fade: true"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
