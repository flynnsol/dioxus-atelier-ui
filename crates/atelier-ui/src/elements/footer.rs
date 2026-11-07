use dioxus::prelude::*;

/// A page footer: the brand and a short line on the left, links or columns (the children) beside
/// them, and a legal line underneath.
#[component]
pub fn Footer(#[props(default = rsx! {})] brand: Element, #[props(default)] legal: String, children: Element) -> Element {
    rsx! {
        footer { class: "footer",
            div { class: "container footer-inner",
                div { class: "footer-brand", {brand} }
                div { class: "footer-links", {children} }
            }
            if !legal.is_empty() {
                p { class: "container footer-legal", "{legal}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn it_is_a_footer_landmark_with_brand_links_and_legal_line() {
        fn app() -> Element {
            rsx! { Footer { brand: rsx! { p { id: "b", "Atelier" } }, legal: "© 2026", a { href: "/x", "X" } } }
        }
        let html = render(app);
        assert!(html.contains("<footer"), "{html}");
        for needle in [r#"id="b""#, "© 2026", r#"href="/x""#] {
            assert!(html.contains(needle), "{needle}: {html}");
        }
    }

    #[test]
    fn without_a_legal_line_nothing_empty_is_rendered() {
        fn app() -> Element {
            rsx! { Footer { a { href: "/x", "X" } } }
        }
        assert!(!render(app).contains("footer-legal"));
    }
}
