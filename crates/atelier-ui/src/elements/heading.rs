//! Headings at a level the caller picks, for components whose titles sit under the page's own headings.

use dioxus::prelude::*;

/// The heading level a component's titles use: `level` kept to `2..=6`, since a page has one `h1` of its own.
pub fn heading_level(level: u8) -> u8 {
    level.clamp(2, 6)
}

/// A heading of `level` (see [`heading_level`]) with `class`, an optional `id` and `children`.
pub(crate) fn heading(level: u8, class: &'static str, id: Option<String>, children: Element) -> Element {
    match heading_level(level) {
        2 => rsx! { h2 { class, id, {children} } },
        3 => rsx! { h3 { class, id, {children} } },
        4 => rsx! { h4 { class, id, {children} } },
        5 => rsx! { h5 { class, id, {children} } },
        _ => rsx! { h6 { class, id, {children} } },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn heading_levels_stay_between_2_and_6() {
        assert_eq!(heading_level(0), 2);
        assert_eq!(heading_level(1), 2, "the page has its own h1");
        assert_eq!(heading_level(3), 3);
        assert_eq!(heading_level(6), 6);
        assert_eq!(heading_level(9), 6);
        assert_eq!(heading_level(u8::MAX), 6);
    }

    #[test]
    fn each_level_renders_its_own_tag_with_its_class_and_id() {
        fn app() -> Element {
            rsx! {
                for level in 0u8..=8 {
                    {heading(level, "t", Some(format!("h{level}")), rsx! { "x" })}
                }
            }
        }
        let html = render(app);
        for (level, tag) in [(0, "h2"), (1, "h2"), (2, "h2"), (3, "h3"), (4, "h4"), (5, "h5"), (6, "h6"), (7, "h6"), (8, "h6")] {
            assert!(html.contains(&format!(r#"<{tag} class="t" id="h{level}">x</{tag}>"#)), "{level}: {html}");
        }
    }
}
