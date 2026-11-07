use atelier_ui::prelude::*;
use dioxus::prelude::*;

const FAQ: [(&str, &str); 3] = [
    ("What is it?", "A Dioxus component library with plain-CSS tokens, light and dark themes and animated components."),
    ("Does it work without a mouse?", "Yes. Every widget is built from real buttons and links, so the keyboard works, and focus is always visible."),
    ("What about reduced motion?", "Anything that animates is switched off when the system asks for reduced motion."),
];

/// Interactive widgets. Tabs, modal and carousel are added here as they are built.
#[component]
pub fn Widgets() -> Element {
    rsx! {
        section { class: "section container",
            span { class: "pill", "Widgets" }
            h1 { class: "page-title", "Interactive widgets" }
            p { class: "hero-lede",
                "Accessible by default: keyboard, labelled regions, and no motion when it is not wanted."
            }
        }
        section { class: "container section-tight",
            h2 { class: "section-title", "Accordion" }
            p { class: "muted", "In an AccordionGroup, opening one closes the others. Outside a group, each is independent." }
            div { class: "widget-demo",
                AccordionGroup {
                    for (i, (title, text)) in FAQ.into_iter().enumerate() {
                        Accordion { key: "{title}", title: title.to_string(), initially_open: i == 0,
                            p { "{text}" }
                        }
                    }
                }
            }
        }
    }
}
