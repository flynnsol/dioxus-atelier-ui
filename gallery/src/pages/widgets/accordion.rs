use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = "Order #1042";

pub const SNIPPET: &str = r#"let mut open = use_signal(|| true);
rsx! {
    button { class: "btn", r#type: "button", onclick: move |_| open.toggle(),
        if open() { "Hide the order" } else { "Show the order" }
    }
    // Controlled: open decides and onchange asks for a change. Leave both out and
    // initially_open sets the start instead. The title names the button; header adds to it.
    Accordion {
        title: "Order #1042",
        header: rsx! {
            Badge { tone: BadgeTone::Success, "Shipped" }
            span { "3 items" }
        },
        open: open(),
        onchange: move |next| open.set(next),
        ul {
            li { "Linen shirt, size M" }
            li { "Canvas tote" }
            li { "Wool socks, two pairs" }
        }
        a { class: "link-draw", href: "/orders/1042", "Track the parcel" }
    }
}"#;

pub fn demo() -> Element {
    rsx! { AccordionDemo {} }
}

/// One item on its own, controlled from outside, with a rich header and rich content.
#[component]
fn AccordionDemo() -> Element {
    let mut open = use_signal(|| true);
    rsx! {
        p { class: "muted",
            "Controlled: its open state lives in the page, so the button below opens and closes it as well as its own header. "
            "The header holds a badge after the title, and the content can be anything."
        }
        button { class: "btn", r#type: "button", onclick: move |_| open.toggle(),
            if open() { "Hide the order" } else { "Show the order" }
        }
        div { class: "widget-demo",
            Accordion {
                title: "Order #1042",
                header: rsx! {
                    Badge { tone: BadgeTone::Success, "Shipped" }
                    span { "3 items" }
                },
                open: open(),
                onchange: move |next| open.set(next),
                ul {
                    li { "Linen shirt, size M" }
                    li { "Canvas tote" }
                    li { "Wool socks, two pairs" }
                }
                a { class: "link-draw", href: "#main", "Track the parcel" }
            }
        }
    }
}
