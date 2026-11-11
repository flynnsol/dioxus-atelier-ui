use crate::registry::Category;
use crate::routes::CategoryIndex;
use crate::snippets;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

const FAQ: [(&str, &str); 3] = [
    ("What is it?", "A Dioxus component library with plain-CSS tokens, light and dark themes and animated components."),
    ("Does it work without a mouse?", "Yes. Every widget is built from real buttons and links, so the keyboard works, and focus is always visible."),
    ("What about reduced motion?", "Anything that animates is switched off when the system asks for reduced motion."),
];

const STORIES: [(&str, &str); 5] = [
    ("Northwind", "Cut page weight in half."),
    ("Lumen", "Shipped a redesign in a week."),
    ("Fathom", "Zero layout shift on load."),
    ("Parcel", "One theme, light and dark."),
    ("Quill", "Keyboard-first from day one."),
];

/// The old long page, now an index of the widgets' own pages.
#[component]
pub fn Widgets() -> Element {
    rsx! { CategoryIndex { category: Category::Widgets } }
}

/// The live demo and code for a widget's own page, by registry slug.
pub fn demo(slug: &str) -> Option<(Element, &'static str)> {
    Some(match slug {
        "accordion-group" | "accordion" => (rsx! { AccordionDemo {} }, snippets::ACCORDION),
        "tabs" | "tab-panel" => (rsx! { TabsDemo {} }, snippets::TABS),
        "modal" => (rsx! { ModalDemo {} }, snippets::MODAL),
        "carousel" => (rsx! { CarouselDemo {} }, snippets::CAROUSEL),
        _ => return None,
    })
}

#[component]
fn AccordionDemo() -> Element {
    rsx! {
        div {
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

#[component]
fn TabsDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Click, or focus a tab and use Left, Right, Home and End." }
            div { class: "widget-demo",
                Tabs { labels: vec!["Overview".to_string(), "Motion".to_string(), "Access".to_string()],
                    TabPanel { index: 0,
                        p { "Tokens, themes and components that share one set of design variables." }
                    }
                    TabPanel { index: 1,
                        p { "Reveal, count-up, pointer effects and hover effects, quiet under reduced motion." }
                    }
                    TabPanel { index: 2,
                        p { "Real buttons, labelled regions, and a keyboard path through every widget." }
                    }
                }
            }
        }
    }
}

#[component]
fn ModalDemo() -> Element {
    let mut modal_open = use_signal(|| false);
    rsx! {
        div {
            p { class: "muted", "Escape, the close button or a click outside closes it. Focus stays inside and returns here." }
            button { class: "btn btn--primary btn--arrow", r#type: "button", onclick: move |_| modal_open.set(true),
                "Open modal"
                Arrow {}
            }
            Modal { open: modal_open, title: "Unlock higher limits",
                p { class: "muted", "One clear action per modal keeps the choice simple." }
                div { class: "modal-actions",
                    button { class: "btn btn--primary", r#type: "button", onclick: move |_| modal_open.set(false), "Confirm" }
                    button { class: "btn", r#type: "button", onclick: move |_| modal_open.set(false), "Not now" }
                }
            }
        }
    }
}

#[component]
fn CarouselDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Use the buttons, the arrow keys, Home and End when a button has focus, or drag the cards." }
            Carousel {
                label: "Customer stories",
                items: STORIES.iter().map(|(name, line)| rsx! {
                    div { class: "story",
                        h3 { "{name}" }
                        p { "{line}" }
                        a { class: "link-draw story-link", href: "#main", "Read the story" }
                    }
                }).collect::<Vec<_>>(),
            }
        }
    }
}
