//! Code examples shown under the demos. Plain text: the demos above them are the real, tested components.
//! A test fails if a public component in the library has no example here.

pub const SETUP: &str = r#"fn App() -> Element {
    rsx! {
        // Provides light/dark and the palette; reads and saves the reader's choice.
        ThemeProvider {
            Router::<Route> {}
        }
    }
}

// Fullstack apps (no static page head) add the stylesheets and fonts from the app instead:
fn Head() -> Element {
    rsx! {
        Styles {}
        Fonts {}
    }
}"#;

pub const BUTTON: &str = r#"Button { variant: ButtonVariant::Primary, onclick: move |_| count += 1, "Save" }
Button { size: ButtonSize::Small, "Small" }
Button { href: "/docs".to_string(), "A link that looks like a button" }
Button { disabled: true, "Disabled" }
Button { submit: true, "Submit a form" }"#;

pub const BADGE: &str = r#"Badge { "Draft" }
Badge { tone: BadgeTone::Accent, "New" }"#;

pub const CARD: &str = r#"Card { h3 { "Plain" } p { "A surface with a border." } }
Card { highlight: true, h3 { "Highlighted" } }   // one per page
Card { class: "glow", h3 { "With a hover effect" } }"#;

pub const FIELD: &str = r#"Field {
    id: "email",
    label: "Email",
    input_type: InputType::Email,
    autocomplete: "email",
    required: true,
    hint: "We never share it.",
    value: email(),
    error: error(),            // empty means no error; set it to announce one
    oninput: move |v: String| email.set(v),
}"#;

pub const INPUT: &str = r#"// Without Field: lay the label out yourself and give the input an id for its `for`.
label { r#for: "name", "Name" }
Input { id: "name", value: name(), oninput: move |v: String| name.set(v) }"#;

pub const TEXTAREA: &str = r#"Field {
    id: "message",
    label: "Message",
    control: FieldControl::Textarea,
    rows: 6,
    value: message(),
    oninput: move |v: String| message.set(v),
}
// Or on its own: Textarea { id: "message", value: message(), oninput: move |v: String| message.set(v) }"#;

pub const SELECT: &str = r#"Field {
    id: "topic",
    label: "Topic",
    control: FieldControl::Select,
    options: vec![SelectOption::new("bug", "A bug"), SelectOption::new("idea", "An idea")],
    placeholder: "Choose a topic",
    value: topic(),
    oninput: move |v: String| topic.set(v),
}
// Or on its own, for a toolbar: Select { aria_label: "Palette", options, value, oninput }"#;

pub const HERO: &str = r#"Hero {
    tag: "New",
    title: "One headline, one action",     // the page's h1; pass level: 2 for a second hero
    lede: "A supporting line.",
    actions: rsx! { Button { variant: ButtonVariant::Primary, "Get started" } },
}
Hero { variant: HeroVariant::Split, title: "Text and media", media: rsx! { img { src: "/shot.png", alt: "" } } }"#;

pub const SECTION: &str = r#"Section { title: "Features", lede: "Three reasons." /* the base tone */ }
Section { tone: SectionTone::Surface, tag: "Why", title: "Alternate the backgrounds" }
Section { tone: SectionTone::Accent, title: "One accent section per page" }"#;

pub const NAV: &str = r#"Nav {
    label: "Primary",
    brand: rsx! { Link { class: "brand", to: Route::Home {}, "Brand" } },
    actions: rsx! { ThemeToggle {} },        // optional: stays visible beside the menu button on a phone
    li { Link { to: Route::Docs {}, "Docs" } }
    li { Link { to: Route::Pricing {}, "Pricing" } }
}"#;

pub const FOOTER: &str = r#"Footer {
    brand: rsx! { p { class: "brand", "Brand" } },
    legal: "© 2026 Brand",
    a { href: "/privacy", "Privacy" }
    a { href: "/terms", "Terms" }
}"#;

pub const ACCORDION: &str = r#"AccordionGroup {          // opening one closes the others; leave it out for independent items
    Accordion { title: "First", initially_open: true, p { "Answer." } }
    Accordion { title: "Second", p { "Answer." } }
}"#;

pub const TABS: &str = r#"Tabs { labels: vec!["Overview".to_string(), "Details".to_string()],
    TabPanel { index: 0, p { "First panel." } }
    TabPanel { index: 1, p { "Second panel." } }
}"#;

pub const MODAL: &str = r#"let mut open = use_signal(|| false);
button { onclick: move |_| open.set(true), "Open" }
Modal { open, title: "Unlock higher limits",
    p { "One clear action per modal." }
    Button { onclick: move |_| open.set(false), "Done" }
}"#;

pub const CAROUSEL: &str = r#"Carousel {
    label: "Customer stories",
    items: stories.iter().map(|s| rsx! { h3 { "{s.name}" } p { "{s.quote}" } }).collect::<Vec<_>>(),
}"#;

pub const COUNT_UP: &str = r#"CountUp { target: 12500 }              // counts from 0 when it scrolls into view
CountUp { target: 99, ms: 1000 }"#;

pub const REVEAL: &str = r#"for (i, card) in cards.iter().enumerate() {
    Reveal { index: i as u32, speed: RevealSpeed::Normal,    // Slow, Normal or Fast
        Card { h3 { "{card.title}" } }
    }
}"#;

pub const POINTER_VARS: &str = r#"PointerVars { class: "spotlight card", h3 { "Spotlight" } }
PointerVars { class: "pointer-zone",
    div { class: "tilt card", h3 { "Tilt" } }     // the zone stays still while the card moves
}"#;

pub const HOVER: &str = r#"// Each effect is a class (`Hover::Arrow.class()` is "btn--arrow"), used on the element it is meant for.
button { class: "btn btn--primary btn--arrow", "Get started" Arrow {} }
button { class: "btn btn--roll", RollText { text: "Learn more" } }
a { class: "link-draw", href: "/docs", "Read the docs" }"#;

pub const ALL: &[&str] = &[
    SETUP, BUTTON, BADGE, CARD, FIELD, INPUT, TEXTAREA, SELECT, HERO, SECTION, NAV, FOOTER, ACCORDION, TABS, MODAL, CAROUSEL,
    COUNT_UP, REVEAL, POINTER_VARS, HOVER,
];
