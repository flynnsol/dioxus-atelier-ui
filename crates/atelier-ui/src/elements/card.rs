use dioxus::prelude::*;

/// A rounded surface. `highlight` fills it with the accent: use it for the one card on a page that
/// should stand out. `class` adds extras such as a hover effect (`glow`).
#[component]
pub fn Card(#[props(default)] highlight: bool, #[props(default)] class: String, children: Element) -> Element {
    let mut c = String::from("card");
    if highlight {
        c.push_str(" card--highlight");
    }
    if !class.is_empty() {
        c.push(' ');
        c.push_str(&class);
    }
    rsx! { div { class: "{c}", {children} } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn a_card_wraps_its_children() {
        fn app() -> Element {
            rsx! { Card { p { "inside" } } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="card""#) && html.contains("<p>inside</p>"), "{html}");
    }

    #[test]
    fn highlight_is_the_one_accent_card() {
        fn app() -> Element {
            rsx! { Card { highlight: true, "x" } }
        }
        assert!(render(app).contains("card card--highlight"));
    }

    #[test]
    fn extra_classes_are_added() {
        fn app() -> Element {
            rsx! { Card { class: "glow", "x" } }
        }
        assert!(render(app).contains(r#"class="card glow""#));
    }
}
