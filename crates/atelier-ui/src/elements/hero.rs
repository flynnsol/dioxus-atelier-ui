use dioxus::prelude::*;

/// How a hero is laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeroVariant {
    /// Everything centred: tag, headline, supporting line, actions (the Atelier H1).
    #[default]
    Centered,
    /// Text on one side and media (a product shot, an object) on the other from 48rem; stacked on a phone (H4).
    Split,
}

/// The first section of a page: a tag, a headline, a supporting line and the actions.
///
/// The headline is the page's `h1`. Pass `level: 2` when a hero sits inside a page that already has one
/// (a demo, a second landing section). Empty `tag` and `lede` are left out. `media` is shown in the
/// split variant only.
#[component]
pub fn Hero(
    title: String,
    #[props(default)] variant: HeroVariant,
    #[props(default)] tag: String,
    #[props(default)] lede: String,
    #[props(default = 1)] level: u8,
    #[props(default = rsx! {})] actions: Element,
    #[props(default = rsx! {})] media: Element,
) -> Element {
    let class = match variant {
        HeroVariant::Centered => "hero hero--centered container",
        HeroVariant::Split => "hero hero--split container",
    };
    let split = variant == HeroVariant::Split;
    rsx! {
        section { class,
            div { class: "hero-copy",
                if !tag.is_empty() {
                    span { class: "pill", "{tag}" }
                }
                if level == 1 {
                    h1 { "{title}" }
                } else {
                    h2 { class: "hero-title", "{title}" }
                }
                if !lede.is_empty() {
                    p { class: "hero-lede", "{lede}" }
                }
                div { class: "hero-actions", {actions} }
            }
            if split {
                div { class: "hero-media", {media} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn a_hero_has_the_headline_as_the_page_h1_with_tag_lede_and_actions() {
        fn app() -> Element {
            rsx! { Hero { title: "Build faster", tag: "New", lede: "A short line.", actions: rsx! { a { id: "go", href: "/", "Go" } } } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="hero hero--centered container""#), "{html}");
        assert!(html.contains("<h1") && html.contains("Build faster"), "{html}");
        assert!(html.contains(r#"class="pill""#) && html.contains("New"), "{html}");
        assert!(html.contains(r#"class="hero-lede""#) && html.contains("A short line."), "{html}");
        assert!(html.contains(r#"class="hero-actions""#) && html.contains(r#"id="go""#), "{html}");
    }

    #[test]
    fn an_empty_tag_and_lede_leave_nothing_behind() {
        fn app() -> Element {
            rsx! { Hero { title: "Just a title" } }
        }
        let html = render(app);
        assert!(!html.contains("pill") && !html.contains("hero-lede"), "{html}");
        // The actions row is always there but empty, and CSS hides an empty one.
        assert!(html.contains(r#"<div class="hero-actions"></div>"#), "{html}");
    }

    #[test]
    fn level_two_makes_the_headline_an_h2_so_the_page_keeps_a_single_h1() {
        fn app() -> Element {
            rsx! { Hero { title: "Second", level: 2 } }
        }
        let html = render(app);
        assert!(html.contains("<h2") && !html.contains("<h1"), "{html}");
    }

    #[test]
    fn the_split_variant_shows_the_media_beside_the_text() {
        fn app() -> Element {
            rsx! { Hero { title: "Split", variant: HeroVariant::Split, media: rsx! { img { id: "shot", alt: "" } } } }
        }
        let html = render(app);
        assert!(html.contains("hero--split"), "{html}");
        assert!(html.contains(r#"class="hero-media""#) && html.contains(r#"id="shot""#), "{html}");
    }

    #[test]
    fn the_centred_variant_ignores_media() {
        fn app() -> Element {
            rsx! { Hero { title: "Centred", media: rsx! { img { id: "shot", alt: "" } } } }
        }
        assert!(!render(app).contains("hero-media"));
    }
}
