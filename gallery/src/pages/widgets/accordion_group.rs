use atelier_ui::prelude::*;
use atelier_ui::elements::Switch;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="accordion-group""#;

pub const SNIPPET: &str = r#"let mut multiple = use_signal(|| false);
rsx! {
    Switch { checked: multiple(), label: "Several open at once", onchange: move |on| multiple.set(on) }
    // Exclusive by default: opening one closes the others. multiple: true lets several stay open.
    // Up/Down move between headers (stopping at the ends), Home/End jump to the first and last.
    AccordionGroup { multiple: multiple(),
        Accordion { title: "What is it?", initially_open: true, p { "A component library." } }
        Accordion { title: "Does it work without a mouse?", p { "Yes." } }
        Accordion { title: "What about reduced motion?", p { "Motion is switched off." } }
    }
    // Groups nest: each moves focus only among its own headers, and keys in a field stay there.
    AccordionGroup { multiple: true,
        Accordion { title: "Profile", initially_open: true,
            Field { label: "Display name", value: "Ada" }
        }
        Accordion { title: "Notifications", initially_open: true,
            AccordionGroup {
                Accordion { title: "Email", p { "A weekly summary." } }
                Accordion { title: "Push", p { "Only mentions." } }
            }
        }
        Accordion { title: "Privacy", p { "Your profile is visible to your team." } }
    }
}"#;

pub fn demo() -> Element {
    rsx! { AccordionGroupDemo {} }
}

const FAQ: [(&str, &str); 3] = [
    ("What is it?", "A Dioxus component library with plain-CSS tokens, light and dark themes and animated components."),
    ("Does it work without a mouse?", "Yes. Every widget is built from real buttons and links, so the keyboard works, and focus is always visible."),
    ("What about reduced motion?", "Anything that animates is switched off when the system asks for reduced motion."),
];

/// The grouping: exclusive by default, several open with `multiple`, and the arrow keys between headers.
#[component]
fn AccordionGroupDemo() -> Element {
    let mut multiple = use_signal(|| false);
    rsx! {
        p { class: "muted",
            "Exclusive by default: opening an item closes the one that was open, and the first starts open. "
            "Turn on multiple and each item opens and closes by itself. "
            "Focus a header and use Up and Down to move between headers (they stop at the ends), Home and End for the first and last."
        }
        Switch { checked: multiple(), label: "Several open at once (multiple)", onchange: move |on| multiple.set(on) }
        div { class: "widget-demo",
            AccordionGroup { multiple: multiple(),
                for (i, (title, text)) in FAQ.into_iter().enumerate() {
                    Accordion { key: "{title}", title: title.to_string(), initially_open: i == 0,
                        p { "{text}" }
                    }
                }
            }
        }
        p { class: "muted",
            "Groups nest: each moves focus only among its own headers. Keys typed into a field inside a panel stay in the field."
        }
        div { class: "widget-demo", id: "accordion-nesting",
            AccordionGroup { multiple: true,
                Accordion { title: "Profile", initially_open: true,
                    Field { label: "Display name", id: "accordion-display-name", value: "Ada" }
                }
                Accordion { title: "Notifications", initially_open: true,
                    AccordionGroup {
                        Accordion { title: "Email", p { "A weekly summary." } }
                        Accordion { title: "Push", p { "Only mentions." } }
                    }
                }
                Accordion { title: "Privacy", p { "Your profile is visible to your team." } }
            }
        }
    }
}
