use crate::registry::{self, Category};
use crate::routes::Route;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// How many registry entries are in `category`.
fn count(category: Category) -> usize {
    registry::all().iter().filter(|e| e.category == category).count()
}

/// "1 component" or "N components".
fn count_label(n: usize) -> String {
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
                Button { variant: ButtonVariant::Primary, class: "btn--arrow", href: Route::components().to_string(), onnavigate: move |_| { navigator().push(Route::components()); },
                    "Browse components"
                    Arrow {}
                }
            },
        }
        Section { tone: SectionTone::Surface, tag: "In this library", title: "What's inside",
            div { class: "grid-3",
                for category in Category::ALL {
                    Card { key: "{category.slug()}",
                        h3 { "{category.label()}" }
                        p { class: "muted", "{count_label(count(category))}" }
                    }
                }
            }
        }
        Section { tone: SectionTone::Accent, title: "See it move", lede: "Every component has its own page with a live demo and its code: try the keyboard, the reduced-motion switch and the theme toggle.",
            div { class: "hero-actions",
                Button { href: Route::components().to_string(), onnavigate: move |_| { navigator().push(Route::components()); }, "Open the components" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::count_label;
    use crate::registry::{all, Category};
    use crate::routes::Route;
    use crate::testing::render_at;

    #[test]
    fn the_count_label_is_singular_for_one() {
        assert_eq!(count_label(1), "1 component");
        assert_eq!(count_label(2), "2 components");
    }

    #[test]
    fn home_is_an_overview_with_each_category_counted_from_the_registry() {
        let html = render_at("/");
        let main = html.split("<main").nth(1).expect("main");
        let cta = main.split("<a").find(|a| a.contains("btn--primary")).unwrap_or_else(|| panic!("no primary link: {main}"));
        assert!(cta.contains(&format!(r#"href="{}""#, Route::components())), "the primary link goes to Components: {cta}");
        // The category cards are the cards in the surface section.
        let surface = main.split("section--surface").nth(1).expect("a surface section").split("</section>").next().unwrap();
        let cards: Vec<&str> = surface.split(r#"class="card""#).skip(1).collect();
        assert_eq!(cards.len(), Category::ALL.len(), "{surface}");
        for (category, card) in Category::ALL.iter().zip(cards) {
            let n = all().iter().filter(|e| e.category == *category).count();
            assert!(card.contains(&format!(">{}</h3>", category.label())), "{card}");
            assert!(card.contains(&format!(">{}</p>", count_label(n))), "{}: {card}", category.label());
        }
    }
}
