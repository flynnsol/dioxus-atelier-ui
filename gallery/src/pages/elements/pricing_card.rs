use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<ul class="pricing-card-grid" role="list" id="pricing-plans" aria-label="Plans">"#;

pub const SNIPPET: &str = r#"// One column on a phone; side by side, at equal heights, when there is room.
ul { class: "pricing-card-grid", role: "list", id: "pricing-plans", aria_label: "Plans",
    li {
        PricingCard {
            name: "Starter",
            price: "Free",
            description: "For trying things out on your own.",
            features: vec![
                PricingFeature::included("3 projects"),
                PricingFeature::excluded("Shared workspaces"),   // a cross and a hidden "Not included"
            ],
            cta: rsx! { Button { "Start free" } },                 // fills the card's width, at its foot
        }
    }
    li {
        PricingCard {
            name: "Pro",
            price: "$29",
            period: "per month",
            highlighted: true,                                  // an accent ring and a shadow
            badge: "Most popular",                              // says it in words
            heading_level: 3,                                   // h3 by default
            features: vec![PricingFeature::included("Unlimited projects"), PricingFeature::included("Shared workspaces")],
            cta: rsx! { Button { variant: ButtonVariant::Primary, "Choose Pro" } },
        }
    }
}"#;

pub fn demo() -> Element {
    rsx! { PricingCardDemo {} }
}

/// Three plans side by side, the middle one highlighted, with lists of different lengths so the equal heights show.
#[component]
fn PricingCardDemo() -> Element {
    rsx! {
        div { style: "display: grid; gap: var(--space-6);",
            p { class: "muted", "Each plan is an article named by its heading. Features say Included or Not included to screen readers, the highlighted plan says Most popular in words, and the buttons line up at the foot." }
            ul { class: "pricing-card-grid", role: "list", id: "pricing-plans", aria_label: "Plans",
                li {
                    PricingCard {
                        name: "Starter",
                        price: "Free",
                        description: "For trying things out on your own.",
                        features: vec![
                            PricingFeature::included("3 projects"),
                            PricingFeature::included("Community support"),
                            PricingFeature::excluded("Shared workspaces"),
                            PricingFeature::excluded("Single sign-on"),
                        ],
                        cta: rsx! { Button { "Start free" } },
                    }
                }
                li {
                    PricingCard {
                        name: "Pro",
                        price: "$29",
                        period: "per month",
                        description: "For small teams shipping every week.",
                        highlighted: true,
                        badge: "Most popular",
                        features: vec![
                            PricingFeature::included("Unlimited projects"),
                            PricingFeature::included("Shared workspaces"),
                            PricingFeature::included("Email support within a day"),
                            PricingFeature::excluded("Single sign-on"),
                        ],
                        cta: rsx! { Button { variant: ButtonVariant::Primary, "Choose Pro" } },
                    }
                }
                li {
                    PricingCard {
                        name: "Enterprise",
                        price: "$79",
                        period: "per seat, per month",
                        description: "For organisations with security reviews.",
                        features: vec![
                            PricingFeature::included("Everything in Pro"),
                            PricingFeature::included("Single sign-on"),
                        ],
                        cta: rsx! { Button { "Talk to sales" } },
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
    fn its_page_shows_three_plans_one_highlighted_with_a_badge_that_match_their_example() {
        let html = render_at("/elements/pricing-card");
        assert_eq!(html.matches(r#"<article class="pricing-card"#).count(), 3, "{html}");
        assert_eq!(html.matches("pricing-card--highlighted").count(), 1, "{html}");
        assert!(html.contains(">Most popular</span>") && html.contains(r#"<span class="sr-only">Not included: </span>"#), "{html}");
        assert_eq!(html.matches(r#"<div class="pricing-card-cta">"#).count(), 3, "{html}");
        for text in ["PricingCard {", "pricing-card-grid", "PricingFeature::included(", "PricingFeature::excluded(", "period:", "description:", "highlighted: true", "badge:", "heading_level:", "cta:", "Most popular"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
