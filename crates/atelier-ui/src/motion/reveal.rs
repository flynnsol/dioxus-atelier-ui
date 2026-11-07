use dioxus::prelude::*;

/// Fades and rises once when scrolled into view. `index` staggers siblings through `--i`.
///
/// Starts hidden (`.reveal`) and gains `.in` on the `onvisible` event; `tokens.css` shows
/// everything at once under reduced motion.
#[component]
pub fn Reveal(#[props(default = 0)] index: u32, children: Element) -> Element {
    let mut shown = use_signal(|| false);
    rsx! {
        div {
            class: if shown() { "reveal in" } else { "reveal" },
            style: "--i: {index}",
            onvisible: move |_| shown.set(true),
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::render;

    #[test]
    fn renders_children_with_the_stagger_index() {
        fn app() -> Element {
            rsx! { Reveal { index: 3, p { "hello" } } }
        }
        let html = render(app);
        assert!(html.contains("--i: 3"), "{html}");
        assert!(html.contains("<p>hello</p>"));
    }

    #[test]
    fn starts_hidden_until_visible() {
        fn app() -> Element {
            rsx! { Reveal { "x" } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="reveal""#), "{html}");
        assert!(!html.contains("reveal in"));
    }
}
