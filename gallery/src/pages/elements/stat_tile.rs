use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="stat-tiles""#;

pub const SNIPPET: &str = r#"div { id: "stat-tiles", style: "display: grid; gap: var(--space-4); grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-32) * 1.75)), 1fr));",
    StatTile {
        label: "Revenue",
        value: 48200,                          // counts up as it scrolls into view; jumps for reduced motion
        prefix: "$",
        trend: Trend::up("12% vs last week"),  // an arrow, and read as "Up 12% vs last week"
        helper: "Last 7 days",
        icon: rsx! { svg { /* a decorative icon */ } },
    }
    StatTile {
        label: "Error rate",
        value: 3,
        suffix: "%",
        trend: Trend::down("0.4 points vs yesterday"),
        good_when: GoodWhen::Down,             // a fall is good here, so it is drawn in the success colour
    }
    StatTile { label: "Active sessions", value: 1284, trend: Trend::flat("same as last hour") }
}"#;

pub fn demo() -> Element {
    rsx! { StatTileDemo {} }
}

/// A small line icon for a tile's corner. Decorative: the tile hides it.
fn tile_icon(d: &'static str) -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            path { d }
        }
    }
}

/// A dashboard row: revenue going up (good), an error rate going down (also good) and a flat count.
#[component]
fn StatTileDemo() -> Element {
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            p { class: "muted", "Each tile is a group named by its label. The figure counts up once it is on screen, and the trend is an arrow and words; its colour says whether the move is good, so a falling error rate is green." }
            div { id: "stat-tiles", style: "display: grid; gap: var(--space-4); grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-32) * 1.75)), 1fr));",
                StatTile {
                    label: "Revenue",
                    value: 48200,
                    prefix: "$",
                    trend: Trend::up("12% vs last week"),
                    helper: "Last 7 days",
                    icon: tile_icon("M4 17l5-5 4 4 7-7M14 9h6v6"),
                }
                StatTile {
                    label: "Error rate",
                    value: 3,
                    suffix: "%",
                    trend: Trend::down("0.4 points vs yesterday"),
                    good_when: GoodWhen::Down,
                    helper: "Of all requests today",
                    icon: tile_icon("M12 4l9 16H3zM12 10v4M12 17v.5"),
                }
                StatTile {
                    label: "Active sessions",
                    value: 1284,
                    trend: Trend::flat("same as last hour"),
                    icon: tile_icon("M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 20a6 6 0 0 1 12 0M16 5a3 3 0 0 1 0 6M18 14a6 6 0 0 1 4 6"),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_a_good_rise_a_good_fall_and_a_flat_trend_that_match_their_example() {
        let html = render_at("/elements/stat-tile");
        assert_eq!(html.matches(r#"class="stat-tile" id="#).count(), 3, "{html}");
        assert_eq!(html.matches("stat-tile-trend--good").count(), 2, "the rise and the fall are both good: {html}");
        assert_eq!(html.matches("stat-tile-trend--neutral").count(), 1, "{html}");
        assert!(html.contains(r#"<span class="sr-only">48,200</span>"#) && html.contains(r#"<span class="stat-tile-affix">$</span>"#), "{html}");
        for text in ["StatTile {", "prefix:", "suffix:", "Trend::up(", "Trend::down(", "Trend::flat(", "good_when: GoodWhen::Down", "helper:", "icon:", "Revenue", "Error rate", "Active sessions"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(!super::SNIPPET.contains("rem)"), "widths come from the tokens");
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
