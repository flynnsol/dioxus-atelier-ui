use crate::registry::{self, Category};
use crate::routes::Route;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// "1 component" or "N components", counted from the registry.
fn count_label(category: Category) -> String {
    let n = registry::all().iter().filter(|e| e.category == category).count();
    format!("{n} component{}", if n == 1 { "" } else { "s" })
}

/// Overview: a centred hero that says what the library is, one card per category with its component count,
/// and a closing call to action. Both actions lead to the components section.
#[component]
pub fn Home() -> Element {
    rsx! {
        Hero {
            tag: "Dioxus component library",
            title: "Motion, widgets and tokens for Dioxus",
            lede: "Plain-CSS design tokens, light and dark themes, and animated components, built from the Atelier recipes.",
            actions: rsx! {
                Link { class: "btn btn--primary btn--arrow", to: Route::Components {},
                    "Browse components"
                    span { class: "arrow", aria_hidden: "true", "→" }
                }
            },
        }
        Section { tone: SectionTone::Surface, tag: "In this library", title: "What's inside",
            div { class: "grid-3",
                for category in Category::ALL {
                    Card { key: "{category.slug()}", class: "home-category",
                        h3 { "{category.label()}" }
                        p { class: "muted", "{count_label(category)}" }
                    }
                }
            }
        }
        Section { tone: SectionTone::Accent, title: "See it move", lede: "Every component has its own page with a live demo and its code: try the keyboard, the reduced-motion switch and the theme toggle.",
            div { class: "hero-actions",
                Link { class: "btn", to: Route::Components {}, "Open the components" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::{all, Category};
    use crate::testing::render_at;

    #[test]
    fn home_is_an_overview_with_each_category_counted_from_the_registry() {
        let html = render_at("/");
        let main = html.split("<main").nth(1).expect("main");
        assert!(main.contains(r#"href="/components" class="btn btn--primary btn--arrow""#), "a primary link to Components: {main}");
        let cards: Vec<&str> = main.split(r#"class="card home-category""#).skip(1).collect();
        assert_eq!(cards.len(), Category::ALL.len(), "{main}");
        for (category, card) in Category::ALL.iter().zip(cards) {
            let n = all().iter().filter(|e| e.category == *category).count();
            let unit = if n == 1 { "component" } else { "components" };
            assert!(card.contains(&format!(">{}</h3>", category.label())), "{card}");
            assert!(card.contains(&format!(">{n} {unit}</p>")), "{}: {card}", category.label());
        }
    }
}
