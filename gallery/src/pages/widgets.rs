use super::Demo;
use crate::snippets;
use atelier_ui::elements::Switch;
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

/// The live demo and code for a widget's own page, by registry slug.
pub fn demo(slug: &str) -> Option<Demo> {
    let view = match slug {
        "accordion-group" => rsx! { AccordionGroupDemo {} },
        "accordion" => rsx! { AccordionDemo {} },
        "tabs" => rsx! { TabsDemo {} },
        "tab-panel" => rsx! { TabPanelDemo {} },
        "modal" => rsx! { ModalDemo {} },
        "carousel" => rsx! { CarouselDemo {} },
        _ => return None,
    };
    Some(Demo { view, code: snippets::snippet(slug)? })
}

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

/// The tab list: labels, a starting tab other than the first, and the keyboard.
#[component]
fn TabsDemo() -> Element {
    rsx! {
        p { class: "muted",
            "Starts on Specifications. Click, or focus a tab and use Left, Right, Home and End. "
            "The tabs share the row equally and each label stays on one line. On a narrow phone where they do not fit, the tab list scrolls sideways by itself, the page does not, its edges fade where there is more, and selecting a tab brings it fully into view."
        }
        div { class: "widget-demo",
            Tabs { labels: vec!["Overview".to_string(), "Specifications".to_string(), "Reviews".to_string()], initial: 1,
                TabPanel { index: 0, p { "A light rain shell that packs into its own pocket." } }
                TabPanel { index: 1, p { "Recycled nylon, taped seams, 180 grams." } }
                TabPanel { index: 2, p { "4.7 out of 5 from 312 reviews." } }
            }
        }
    }
}

/// One panel: its `index` pairs it with a label, and it can hold anything.
#[component]
fn TabPanelDemo() -> Element {
    rsx! {
        p { class: "muted", "Each TabPanel's index matches a label of its Tabs: index 0 shows while the first tab is selected. Tab from the selected tab moves into its panel." }
        div { class: "widget-demo",
            Tabs { labels: vec!["Plan".to_string(), "Usage".to_string()],
                TabPanel { index: 0,
                    p { strong { "Pro plan" } " · billed monthly" }
                    div { class: "element-row",
                        Badge { tone: BadgeTone::Accent, "Current" }
                        Badge { fill: BadgeFill::Soft, "Renews 1 December" }
                    }
                    div { class: "element-row", Button { variant: ButtonVariant::Secondary, "Change plan" } }
                }
                TabPanel { index: 1,
                    p { "12,400 of 50,000 requests used." }
                    Button { variant: ButtonVariant::Primary, "Raise the limit" }
                }
            }
        }
    }
}

#[component]
fn ModalDemo() -> Element {
    let mut modal_open = use_signal(|| false);
    rsx! {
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

#[cfg(test)]
mod tests {
    use crate::snippets;
    use crate::testing::render_at;

    /// The paired widget pages (AccordionGroup and Accordion, Tabs and TabPanel): each slug, a marker only
    /// its own demo renders, and the pair it must differ from.
    const PAIRS: [(&str, &str, &str); 4] = [
        ("accordion-group", r#"class="accordion-group""#, "accordion"),
        ("accordion", "Order #1042", "accordion-group"),
        ("tabs", ">Specifications</button>", "tab-panel"),
        ("tab-panel", "Pro plan", "tabs"),
    ];

    /// The demo slot and the code slot of a widget page.
    fn slots(slug: &str) -> (String, String) {
        let html = render_at(&format!("/widgets/{slug}"));
        let page = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{slug} has no demo"));
        let (demo, code) = page.split_once(r#"class="component-page-code""#).unwrap_or_else(|| panic!("{slug} has no code"));
        (demo.to_string(), code.to_string())
    }

    fn escaped(snippet: &str) -> String {
        snippet.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
    }

    #[test]
    fn each_paired_widget_page_has_its_own_demo_marker_and_its_own_snippet() {
        for (slug, marker, pair) in PAIRS {
            let (demo, code) = slots(slug);
            let (pair_demo, _) = slots(pair);
            assert!(demo.contains(marker), "{slug}: the demo has no {marker}: {demo}");
            assert!(!pair_demo.contains(marker), "{pair}: shows {slug}'s marker {marker}, so the two demos are the same");
            let own = snippets::snippet(slug).unwrap();
            assert_ne!(Some(own), snippets::snippet(pair), "{slug} and {pair} share a snippet");
            assert!(code.contains(&format!("<code>{}</code>", escaped(own))), "{slug}: the code is not its own snippet: {code}");
            assert!(!demo.contains(r#"<pre class="code""#), "{slug}: code inside the demo");
        }
    }

    #[test]
    fn the_accordion_page_shows_one_standalone_item_and_the_group_page_three_grouped() {
        let (demo, _) = slots("accordion");
        assert_eq!(demo.matches(r#"role="region""#).count(), 1, "{demo}");
        assert!(!demo.contains("accordion-group"), "{demo}");
        let (group, _) = slots("accordion-group");
        let (group, nesting) = group.split_once(r#"id="accordion-nesting""#).expect("the nesting example follows the FAQ");
        assert_eq!(group.matches(r#"role="region""#).count(), 3, "{group}");
        assert_eq!(nesting.matches(r#"class="accordion-group""#).count(), 2, "a group inside a group: {nesting}");
        assert_eq!(group.matches(r#"aria-expanded="true""#).count(), 1, "one starts open");
    }

    #[test]
    fn the_group_page_switches_between_exclusive_and_multiple_and_the_item_page_is_controlled_with_a_rich_header() {
        let (group, group_code) = slots("accordion-group");
        assert!(group.contains(r#"role="switch""#) && group.contains(r#"data-multiple="false""#), "{group}");
        assert!(group.contains("Up and Down") && group_code.contains("multiple"), "{group}");
        let (item, item_code) = slots("accordion");
        assert_eq!(item.matches("<button").count(), 2, "the external toggle and the header: {item}");
        assert!(item.contains("Hide the order") && item.contains(r#"class="accordion-meta""#), "{item}");
        assert!(item.contains("aria-labelledby") && item_code.contains("onchange"), "{item}");
    }

    #[test]
    fn the_rich_header_slot_holds_nothing_interactive() {
        // It renders inside the header's button, where a nested control is invalid and cannot be reached.
        let (item, _) = slots("accordion");
        let meta = item.split(r#"class="accordion-meta">"#).nth(1).expect("a rich header").split("</button>").next().unwrap();
        for tag in ["<a ", "<a>", "<button", "<input", "<select", "<textarea", "<details", "tabindex", "contenteditable"] {
            assert!(!meta.contains(tag), "the header slot has {tag}: {meta}");
        }
        assert!(meta.contains("Shipped"), "{meta}");
    }

    #[test]
    fn the_tabs_page_starts_on_its_second_tab_and_the_tab_panel_page_pairs_two_panels() {
        let (tabs, _) = slots("tabs");
        let selected: Vec<&str> = tabs.split(r#"role="tab" aria-selected=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        assert_eq!(selected, ["false", "true", "false"], "initial picks the second tab: {tabs}");
        let (panel, _) = slots("tab-panel");
        assert_eq!(panel.matches(r#"role="tabpanel""#).count(), 2, "{panel}");
    }
}

#[component]
fn CarouselDemo() -> Element {
    rsx! {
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
