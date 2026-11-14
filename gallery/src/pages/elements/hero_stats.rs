use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<ul class="hero-stats" role="list" aria-label="Key figures">"#;

pub const SNIPPET: &str = r#"Hero {
    title: "Ship with confidence",
    footer: rsx! {                       // a full-width row under the hero's text and media
        HeroStats {
            label: "Key figures",        // the list's accessible name
            items: vec![
                HeroStat::counting(12500, "teams").suffix("+"),   // counts up as it scrolls into view
                HeroStat::counting(48, "countries"),
                HeroStat::new("99.9%", "uptime"),                // a fixed value
            ],
        }
    },
}"#;

pub fn demo() -> Element {
    rsx! { HeroStatsDemo {} }
}

/// HeroStats alone, on a surface band like the one a hero's footer sits on.
#[component]
fn HeroStatsDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "A named list of figures on a tinted glass surface. The counting ones run up as they scroll into view, and jump straight to the final number for reduced motion." }
            div { class: "demo-frame",
                div { class: "section section--surface",
                    div { class: "container",
                        HeroStats {
                            items: vec![
                                HeroStat::counting(12500, "teams").suffix("+"),
                                HeroStat::counting(48, "countries"),
                                HeroStat::new("99.9%", "uptime"),
                            ],
                        }
                    }
                }
            }
        }
    }
}
