use dioxus::prelude::*;

/// The background of a section. Alternate them down a page for rhythm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SectionTone {
    /// The page background.
    #[default]
    Base,
    /// A slightly different surface, with a border above and below.
    Surface,
    /// Filled with the accent. Use one per page, like a highlighted card.
    Accent,
}

/// A page section with one job and one headline: an optional tag, an `h2`, an optional lede, then the
/// content.
#[component]
pub fn Section(
    title: String,
    #[props(default)] tone: SectionTone,
    #[props(default)] tag: String,
    #[props(default)] lede: String,
    #[props(default)] id: String,
    children: Element,
) -> Element {
    let class = match tone {
        SectionTone::Base => "section section--base",
        SectionTone::Surface => "section section--surface",
        SectionTone::Accent => "section section--accent",
    };
    rsx! {
        section { class, id: if id.is_empty() { None } else { Some(id) },
            div { class: "container",
                header { class: "section-head",
                    if !tag.is_empty() {
                        span { class: "pill", "{tag}" }
                    }
                    h2 { class: "section-title", "{title}" }
                    if !lede.is_empty() {
                        p { class: "section-lede", "{lede}" }
                    }
                }
                {children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn a_section_has_a_headline_a_tag_a_lede_and_its_content() {
        fn app() -> Element {
            rsx! { Section { title: "Features", tag: "Why", lede: "Three reasons.", p { id: "body", "x" } } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="section section--base""#), "{html}");
        assert!(html.contains("<h2") && html.contains("Features"), "{html}");
        assert!(html.contains("pill") && html.contains("Why"), "{html}");
        assert!(html.contains("section-lede") && html.contains("Three reasons."), "{html}");
        assert!(html.contains(r#"id="body""#), "{html}");
    }

    #[test]
    fn tones_set_a_class_and_the_content_stays_in_the_container() {
        fn app() -> Element {
            rsx! {
                Section { title: "A", tone: SectionTone::Surface, "a" }
                Section { title: "B", tone: SectionTone::Accent, "b" }
            }
        }
        let html = render(app);
        assert!(html.contains("section--surface") && html.contains("section--accent"), "{html}");
        assert_eq!(html.matches(r#"class="container"#).count(), 2, "{html}");
    }

    #[test]
    fn an_id_makes_the_section_a_link_target_and_is_otherwise_absent() {
        fn with_id() -> Element {
            rsx! { Section { title: "A", id: "pricing", "a" } }
        }
        fn without() -> Element {
            rsx! { Section { title: "A", "a" } }
        }
        assert!(render(with_id).contains(r#"id="pricing""#));
        assert!(!render(without).contains(" id="));
    }

    #[test]
    fn empty_tag_and_lede_leave_nothing_behind() {
        fn app() -> Element {
            rsx! { Section { title: "Plain", "x" } }
        }
        let html = render(app);
        assert!(!html.contains("pill") && !html.contains("section-lede"), "{html}");
    }
}
