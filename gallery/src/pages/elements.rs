use super::Demo;
use crate::snippets;
use atelier_ui::elements::AspectRatio;
use atelier_ui::elements::Checkbox;
use atelier_ui::prelude::*;
use atelier_ui::elements::{Separator, SeparatorOrientation};
use atelier_ui::elements::{Skeleton, SkeletonShape};
use atelier_ui::elements::Switch;
use atelier_ui::elements::RadioGroup;
use atelier_ui::elements::Progress;
use atelier_ui::elements::Slider;
use dioxus::prelude::*;

const VARIANTS: [(ButtonVariant, &str); 3] = [
    (ButtonVariant::Primary, "Primary"),
    (ButtonVariant::Secondary, "Secondary"),
    (ButtonVariant::Ghost, "Ghost"),
];
/// The hero background picker. The image is an inline SVG pattern, so the demo needs no asset; its
/// quotes and brackets are percent-encoded by the hero before they reach the CSS.
fn hero_backgrounds() -> [(HeroBackground, &'static str); 4] {
    [
        (HeroBackground::Plain, "Plain"),
        (HeroBackground::Gradient, "Gradient"),
        (HeroBackground::Mesh, "Mesh"),
        (
            HeroBackground::Image("data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='32' height='32'><circle cx='16' cy='16' r='5' fill-opacity='.4'/></svg>".into()),
            "Image",
        ),
    ]
}
const HERO_ALIGNS: [(HeroAlign, &str); 3] = [(HeroAlign::Start, "Start"), (HeroAlign::Centre, "Centre"), (HeroAlign::End, "End")];
const HERO_SIZES: [(HeroSize, &str); 3] = [(HeroSize::Small, "Small"), (HeroSize::Medium, "Medium"), (HeroSize::Large, "Large")];
const HERO_WIDTHS: [(HeroWidth, &str); 3] = [(HeroWidth::Full, "Full"), (HeroWidth::Wide, "Wide"), (HeroWidth::Narrow, "Narrow")];
/// The attachment demo preview: an inline SVG, so it needs no asset. It only ever lands in an img src.
const PREVIEW_SVG: &str = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 4 4'><rect width='4' height='4' fill='%236b8afd'/><circle cx='2' cy='2' r='1' fill='%23fff'/></svg>";
const SIZES: [(ButtonSize, &str); 3] = [(ButtonSize::Small, "Small"), (ButtonSize::Medium, "Medium"), (ButtonSize::Large, "Large")];

/// Good enough for a demo: something before an @, and a dot after it.
fn looks_like_an_email(s: &str) -> bool {
    match s.split_once('@') {
        Some((name, host)) => !name.is_empty() && host.contains('.') && !host.starts_with('.') && !host.ends_with('.'),
        None => false,
    }
}

/// The live demo for an element's own page, by registry slug, with its code from `snippets::snippet`.
/// Every Elements entry has one; an unknown slug gives None.
pub fn demo(slug: &str) -> Option<Demo> {
    let view = match slug {
        "button" => rsx! { ButtonsDemo {} },
        "badge" => rsx! { BadgesDemo {} },
        // The `|` arms share a demo on purpose; each page still shows the snippet for its own slug.
        // BUTTON_IN_USE and FORM stay on the long page only.
        "spinner" | "kbd" => rsx! { SpinnerDemo {} },
        "aspect-ratio" => rsx! { AspectRatioDemo {} },
        "separator" => rsx! { SeparatorDemo {} },
        "skeleton" => rsx! { SkeletonDemo {} },
        "switch" => rsx! { SwitchDemo {} },
        "checkbox" => rsx! { CheckboxDemo {} },
        "radio-group" => rsx! { RadioGroupDemo {} },
        "progress" => rsx! { ProgressDemo {} },
        "slider" => rsx! { SliderDemo {} },
        "field" | "input" | "textarea" | "select" => rsx! { FormDemo {} },
        "input-group" => rsx! { InputGroupDemo {} },
        "otp-input" => rsx! { OtpInputDemo {} },
        "native-select" => rsx! { NativeSelectDemo {} },
        "hero" => rsx! { HeroDemo {} },
        "card" => rsx! { CardsDemo {} },
        "section" => rsx! { SectionsDemo {} },
        "nav" => rsx! { NavDemo {} },
        "footer" => rsx! { FooterDemo {} },
        "empty-state" => rsx! { EmptyStateDemo {} },
        "alert" => rsx! { AlertDemo {} },
        "breadcrumb" => rsx! { BreadcrumbDemo {} },
        "avatar" | "avatar-group" => rsx! { AvatarDemo {} },
        "toggle" | "toggle-group" => rsx! { ToggleDemo {} },
        "button-group" => rsx! { ButtonGroupDemo {} },
        "pagination" => rsx! { PaginationDemo {} },
        "scroll-area" => rsx! { ScrollAreaDemo {} },
        "table" => rsx! { TableDemo {} },
        "tooltip" => rsx! { TooltipDemo {} },
        "code-block" => rsx! { CodeBlockDemo {} },
        // Shared on purpose too: one demo builds both halves of each pair.
        "message" | "bubble" => rsx! { MessageDemo {} },
        "prompt-input" => rsx! { PromptInputDemo {} },
        "suggestions" | "suggestion" => rsx! { SuggestionsDemo {} },
        "reasoning" => rsx! { ReasoningDemo {} },
        "attachments" | "attachment" => rsx! { AttachmentsDemo {} },
        "inline-citation" | "sources" => rsx! { CitationsDemo {} },
        "streaming" => rsx! { StreamingDemo {} },
        "tool-call" => rsx! { ToolCallDemo {} },
        "toast-region" => rsx! { ToastRegionDemo {} },
        "message-scroller" => rsx! { MessageScrollerDemo {} },
        "popover" => rsx! { PopoverDemo {} },
        "drawer" | "sheet" => rsx! { DrawerDemo {} },
        _ => return None,
    };
    // Loud on purpose: None means "no such element", so a known slug with no snippet is a bug, not that.
    let code = snippets::snippet(slug).unwrap_or_else(|| panic!("elements::demo splits out {slug:?}, but snippets::snippet has no code for it"));
    Some(Demo { view: rsx! { OwnPage { {view} } }, code })
}

/// Marks a demo shown on its own page, where the page already shows the code once below it.
#[derive(Clone, Copy)]
struct OnOwnPage;

/// Wraps a demo for its own page and turns off every `LongPageCode` inside it. Used only in `demo()`.
#[component]
fn OwnPage(children: Element) -> Element {
    use_context_provider(|| OnOwnPage);
    children
}

/// A code example, under an optional subtitle, that renders only on the long /elements page. Inside
/// `OwnPage` (set only in `demo()`) it renders nothing, so an own page shows the code once, in the
/// template's Code section. It wraps `crate::code::Code`, which always renders.
///
/// `own_section` puts the code in a page section of its own, for a demo that ends in a full-width
/// block (the hero), so the long page gets its section and an own page gets no empty one.
#[component]
fn LongPageCode(snippet: &'static str, #[props(default)] title: &'static str, #[props(default)] own_section: bool) -> Element {
    if try_use_context::<OnOwnPage>().is_some() {
        return rsx! {};
    }
    let code = rsx! {
        if !title.is_empty() {
            h3 { class: "element-subtitle", "{title}" }
        }
        crate::code::Code { snippet }
    };
    if own_section {
        rsx! { section { class: "container section-tight", {code} } }
    } else {
        code
    }
}

/// The long /elements page: every element's demo with its code, in page order. Each element also has
/// its own page through `demo()`; only Typography, which has no registry entry, is here alone.
#[component]
pub fn Elements() -> Element {
    rsx! {
        section { class: "section container",
            span { class: "pill", "Elements" }
            h1 { class: "page-title", "Core elements" }
            p { class: "hero-lede", "Buttons, badges and cards: everyday building blocks, all driven by the design tokens." }
        }
        ButtonsDemo {}
        BadgesDemo {}
        SpinnerDemo {}
        AspectRatioDemo {}
        SeparatorDemo {}
        SkeletonDemo {}
        SwitchDemo {}
        CheckboxDemo {}
        RadioGroupDemo {}
        ProgressDemo {}
        SliderDemo {}
        FormDemo {}
        InputGroupDemo {}
        OtpInputDemo {}
        NativeSelectDemo {}
        HeroDemo {}
        CardsDemo {}
        SectionsDemo {}
        NavDemo {}
        FooterDemo {}
        EmptyStateDemo {}
        AlertDemo {}
        BreadcrumbDemo {}
        AvatarDemo {}
        ToggleDemo {}
        ButtonGroupDemo {}
        PaginationDemo {}
        ScrollAreaDemo {}
        TableDemo {}
        TooltipDemo {}
        CodeBlockDemo {}
        MessageDemo {}
        PromptInputDemo {}
        SuggestionsDemo {}
        ReasoningDemo {}
        AttachmentsDemo {}
        CitationsDemo {}
        StreamingDemo {}
        ToolCallDemo {}
        ToastRegionDemo {}
        MessageScrollerDemo {}
        PopoverDemo {}
        DrawerDemo {}
        TypographyDemo {}
    }
}

#[component]
fn ButtonsDemo() -> Element {
    let mut clicks = use_signal(|| 0u32);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Buttons" }
            p { class: "muted", "Three weights and three sizes. Every size keeps a 44px touch target." }
            for (variant, vname) in VARIANTS {
                div { class: "element-row", key: "{vname}",
                    for (size, sname) in SIZES {
                        Button { key: "{sname}", variant, size, "{vname} {sname}" }
                    }
                }
            }
            LongPageCode { snippet: snippets::BUTTON }
            h3 { class: "element-subtitle", "In use" }
            div { class: "element-row",
                Button { id: "counter", variant: ButtonVariant::Primary, onclick: move |_| clicks += 1, "Clicked {clicks} times" }
                Button { id: "disabled-button", disabled: true, "Disabled" }
                Button { id: "link-button", href: "#main", "A link that looks like a button" }
                Button { id: "disabled-link", href: "#main", disabled: true, "A disabled link" }
                Button { variant: ButtonVariant::Primary, class: "btn--arrow", "With an arrow" Arrow {} }
            }
            LongPageCode { snippet: snippets::BUTTON_IN_USE }
        }
    }
}

#[component]
fn BadgesDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Badges" }
            div { class: "element-row",
                Badge { "Draft" }
                Badge { tone: BadgeTone::Accent, "New" }
                Badge { fill: BadgeFill::Soft, "Archived" }
                Badge { tone: BadgeTone::Accent, fill: BadgeFill::Soft, "Beta" }
                Badge { fill: BadgeFill::Solid, "Live" }
                Badge { tone: BadgeTone::Accent, fill: BadgeFill::Solid, "Featured" }
            }
            div { class: "element-row",
                Badge { tone: BadgeTone::Success, "Paid" }
                Badge { tone: BadgeTone::Warning, fill: BadgeFill::Soft, "Pending" }
                Badge { tone: BadgeTone::Danger, fill: BadgeFill::Solid, "Failed" }
                Badge { tone: BadgeTone::Info, fill: BadgeFill::Soft, "Beta" }
            }
            div { class: "element-row",
                Badge { size: BadgeSize::Small, "Small" }
                Badge { "Medium" }
                Badge { size: BadgeSize::Large, tone: BadgeTone::Accent, "Large" }
            }
            LongPageCode { snippet: snippets::BADGE }
        }
    }
}

/// Spinner and Kbd share a section, so their pages share this demo.
#[component]
fn SpinnerDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Spinner" }
            p { class: "muted", "Announced as a status. It sizes with the text and holds still for reduced motion." }
            div { class: "element-row",
                Spinner {}
                Spinner { label: "Saving your changes" }
            }
            LongPageCode { snippet: snippets::SPINNER }
            h2 { class: "section-title", "Keyboard keys" }
            p { class: "muted",
                "Press " Kbd { "Ctrl" } " + " Kbd { "K" } " to search, or "
                Kbd { label: "Command", "⌘" } " + " Kbd { "K" } " on a Mac."
            }
            LongPageCode { snippet: snippets::KBD }
        }
    }
}

#[component]
fn AspectRatioDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Aspect ratio" }
            p { class: "muted", "Keeps its contents at a fixed shape as the width changes. Images cover it without stretching." }
            div { class: "grid-3",
                AspectRatio { ratio: 16.0 / 9.0, p { class: "muted", "16 : 9" } }
                AspectRatio { ratio: 4.0 / 3.0, p { class: "muted", "4 : 3" } }
                AspectRatio { p { class: "muted", "1 : 1" } }
            }
            LongPageCode { snippet: snippets::ASPECT_RATIO }
        }
    }
}

#[component]
fn SeparatorDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Separators" }
            p { class: "muted", "A hairline between groups, with an optional centred label." }
            Separator {}
            Separator { label: "or" }
            div { class: "element-row",
                "Docs"
                Separator { orientation: SeparatorOrientation::Vertical, decorative: true }
                "Blog"
            }
            LongPageCode { snippet: snippets::SEPARATOR }
        }
    }
}

#[component]
fn SkeletonDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Skeleton" }
            p { class: "muted", "Holds a layout while content loads. Hidden from screen readers; it holds still for reduced motion." }
            div { aria_busy: "true", style: "display: grid; gap: var(--space-2); max-width: 24rem;",
                Skeleton { shape: SkeletonShape::Circle }
                Skeleton { width: "60%" }
                Skeleton {}
                Skeleton { shape: SkeletonShape::Block, height: "6rem" }
            }
            LongPageCode { snippet: snippets::SKELETON }
        }
    }
}

#[component]
fn SwitchDemo() -> Element {
    let mut updates = use_signal(|| false);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Switch" }
            p { class: "muted", "An on/off setting. Space and Enter toggle it, and the thumb holds still for reduced motion." }
            div { class: "element-row",
                Switch { checked: updates(), label: "Email me updates", onchange: move |on| updates.set(on) }
                Switch { checked: true, label: "Locked on", disabled: true }
            }
            LongPageCode { snippet: snippets::SWITCH }
        }
    }
}

#[component]
fn CheckboxDemo() -> Element {
    let mut toppings = use_signal(|| [true, false]);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Checkbox" }
            p { class: "muted", "Space toggles it. A parent shows a dash, read as mixed, when only some are ticked." }
            div { class: "element-row",
                Checkbox {
                    label: "Both toppings",
                    checked: toppings().iter().all(|t| *t),
                    indeterminate: toppings()[0] != toppings()[1],
                    onchange: move |on| toppings.set([on, on]),
                }
                for (i, name) in ["Basil", "Olives"].into_iter().enumerate() {
                    Checkbox { key: "{name}", label: name, checked: toppings()[i], onchange: move |on| toppings.write()[i] = on }
                }
            }
            LongPageCode { snippet: snippets::CHECKBOX }
        }
    }
}

#[component]
fn RadioGroupDemo() -> Element {
    let mut size = use_signal(|| "m".to_string());
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Radio group" }
            p { class: "muted", "Picks one option. Tab reaches the checked radio; the arrow keys move and check, and Home/End jump." }
            RadioGroup {
                label: "Size",
                options: vec![SelectOption::new("s", "Small"), SelectOption::new("m", "Medium"), SelectOption::new("l", "Large")],
                value: size(),
                onchange: move |v| size.set(v),
            }
            LongPageCode { snippet: snippets::RADIO_GROUP }
        }
    }
}

#[component]
fn ProgressDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Progress" }
            p { class: "muted", "Fills to its value and reports it to screen readers. With no value it sweeps, and holds still for reduced motion." }
            div { style: "display: grid; gap: var(--space-4); max-width: 24rem;",
                Progress { value: 40.0, label: "Uploading" }
                Progress { value: 3.0, max: 4.0, label: "Step 3 of 4" }
                Progress { label: "Loading" }
            }
            LongPageCode { snippet: snippets::PROGRESS }
        }
    }
}

#[component]
fn SliderDemo() -> Element {
    let mut volume = use_signal(|| 40.0);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Slider" }
            p { class: "muted", "A native range input named by its label. Arrow keys step, Home and End jump to the ends." }
            div { style: "display: grid; gap: var(--space-4); max-width: 24rem;",
                Slider { value: volume(), label: "Volume", step: 5.0, onchange: move |v| volume.set(v) }
                Slider { value: 70.0, label: "Locked", disabled: true }
            }
            LongPageCode { snippet: snippets::SLIDER }
        }
    }
}

/// Field, Input, Textarea and Select share the sign-up form, so their pages share this demo.
#[component]
fn FormDemo() -> Element {
    let mut email = use_signal(String::new);
    let mut nickname = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut topic = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut done = use_signal(|| None::<String>);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Form fields" }
            p { class: "muted", "A field wires its label, hint and error to the input, and announces errors." }
            form {
                id: "signup",
                class: "demo-form",
                // Our own message replaces the browser's validation bubble.
                novalidate: "true",
                onsubmit: move |e| {
                    e.prevent_default();
                    if looks_like_an_email(&email()) {
                        error.set(String::new());
                        done.set(Some(email()));
                    } else {
                        done.set(None);
                        error.set("Enter an email address like name@example.com.".to_string());
                        // Move focus to the field that needs fixing.
                        document::eval("document.getElementById('email').focus()");
                    }
                },
                Field {
                    id: "email",
                    label: "Email",
                    input_type: InputType::Email,
                    autocomplete: "email",
                    required: true,
                    hint: "We never share it.",
                    value: email(),
                    error: error(),
                    oninput: move |v: String| {
                        email.set(v);
                        error.set(String::new());
                    },
                }
                Field {
                    id: "nickname",
                    label: "Nickname",
                    hint: "Optional.",
                    value: nickname(),
                    oninput: move |v: String| nickname.set(v),
                }
                Field {
                    id: "topic",
                    label: "Topic",
                    control: FieldControl::Select,
                    options: vec![SelectOption::new("question", "A question"), SelectOption::new("bug", "A bug"), SelectOption::new("idea", "An idea")],
                    placeholder: "Choose a topic",
                    value: topic(),
                    oninput: move |v: String| topic.set(v),
                }
                Field {
                    id: "message",
                    label: "Message",
                    control: FieldControl::Textarea,
                    hint: "Optional.",
                    value: message(),
                    oninput: move |v: String| message.set(v),
                }
                Field { id: "plan", label: "Plan", value: "Free", disabled: true }
                div { class: "element-row",
                    Button { submit: true, variant: ButtonVariant::Primary, "Sign up" }
                    if let Some(address) = done() {
                        p { id: "form-done", class: "muted", role: "status", "Thanks, {address}." }
                    }
                }
            }
            LongPageCode { title: "The form above", snippet: snippets::FORM }
            LongPageCode { title: "Field", snippet: snippets::FIELD }
            LongPageCode { title: "Input on its own", snippet: snippets::INPUT }
            LongPageCode { title: "Textarea", snippet: snippets::TEXTAREA }
            LongPageCode { title: "Select", snippet: snippets::SELECT }
        }
    }
}

#[component]
fn InputGroupDemo() -> Element {
    let mut site = use_signal(String::new);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Input group" }
            p { class: "muted", "An input with a prefix or a suffix (text, an icon or a button) inside one border. The border lights up while anything inside has focus; a button keeps its own tab stop and its 44px target." }
            div { style: "display: grid; gap: var(--space-4); max-width: 24rem;",
                div { class: "field",
                    label { class: "field-label", r#for: "site", "Website" }
                    InputGroup { prefix: rsx! { "https://" }, suffix: rsx! { ".com" },
                        Input { id: "site", value: site(), oninput: move |v: String| site.set(v) }
                    }
                }
                div { class: "field",
                    label { class: "field-label", r#for: "q", "Search" }
                    InputGroup { label: "Search", suffix: rsx! { Button { "Go" } },
                        Input { id: "q", input_type: InputType::Search }
                    }
                }
            }
            LongPageCode { snippet: snippets::INPUT_GROUP }
        }
    }
}

#[component]
fn OtpInputDemo() -> Element {
    let mut otp = use_signal(String::new);
    let mut otp_done = use_signal(|| None::<String>);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "One-time code" }
            p { class: "muted", "One 44px box per digit. Typing moves on, Backspace steps back, the arrow keys move between boxes, and a pasted or autofilled code fills them all." }
            div { class: "field",
                label { class: "field-label", r#for: "otp-0", "Verification code" }
                OtpInput { id: "otp", label: "Verification code", value: otp(), onchange: move |c| otp.set(c), oncomplete: move |c| otp_done.set(Some(c)) }
                if let Some(code) = otp_done() {
                    p { class: "field-hint", role: "status", "Checking {code}…" }
                }
            }
            LongPageCode { snippet: snippets::OTP_INPUT }
        }
    }
}

#[component]
fn NativeSelectDemo() -> Element {
    let mut country = use_signal(String::new);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Native select" }
            p { class: "muted", "The browser's own drop-down, drawn from the tokens: the phone's picker, typing to jump and form submission all come free." }
            div { class: "field", style: "max-width: 24rem;",
                label { class: "field-label", r#for: "country", "Country" }
                NativeSelect {
                    id: "country",
                    name: "country",
                    placeholder: "Choose a country",
                    options: vec![SelectOption::new("fr", "France"), SelectOption::new("jp", "Japan"), SelectOption::new("mx", "Mexico")],
                    value: country(),
                    oninput: move |v: String| country.set(v),
                }
            }
            LongPageCode { snippet: snippets::NATIVE_SELECT }
        }
    }
}

/// The hero, with pickers for its background, alignment, size and text width.
#[component]
fn HeroDemo() -> Element {
    let mut hero_bg = use_signal(|| HeroBackground::Mesh);
    let mut hero_align = use_signal(|| HeroAlign::Start);
    let mut hero_size = use_signal(|| HeroSize::Medium);
    let mut hero_width = use_signal(|| HeroWidth::Full);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Hero" }
            p { class: "muted", "The split hero stacks on a phone and sits side by side from tablet up. This one is an h2 because the page already has an h1. Pick a background: each is drawn from the palette tokens, and the image sits under a scrim, so the text stays readable in every palette. Then line the text up, size the hero and cap the width of its text." }
            div { class: "element-row", role: "group", aria_label: "Hero background",
                for (bg, label) in hero_backgrounds() {
                    Button {
                        size: ButtonSize::Small,
                        variant: if hero_bg() == bg { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        onclick: move |_| hero_bg.set(bg.clone()),
                        "{label}"
                    }
                }
            }
            div { class: "element-row", role: "group", aria_label: "Hero alignment",
                for (a, label) in HERO_ALIGNS {
                    Button {
                        size: ButtonSize::Small,
                        variant: if hero_align() == a { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        onclick: move |_| hero_align.set(a),
                        "{label}"
                    }
                }
            }
            div { class: "element-row", role: "group", aria_label: "Hero size",
                for (s, label) in HERO_SIZES {
                    Button {
                        size: ButtonSize::Small,
                        variant: if hero_size() == s { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        onclick: move |_| hero_size.set(s),
                        "{label}"
                    }
                }
            }
            div { class: "element-row", role: "group", aria_label: "Hero text width",
                for (w, label) in HERO_WIDTHS {
                    Button {
                        size: ButtonSize::Small,
                        variant: if hero_width() == w { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        onclick: move |_| hero_width.set(w),
                        "{label}"
                    }
                }
            }
        }
        Hero {
            variant: HeroVariant::Split,
            background: hero_bg(),
            align: hero_align(),
            size: hero_size(),
            width: hero_width(),
            level: 2,
            tag: "Split hero",
            title: "Text on one side, the product on the other",
            lede: "The media can be a screenshot, a device or any block.",
            actions: rsx! {
                Button { variant: ButtonVariant::Primary, "Get started" }
                Button { "Learn more" }
            },
            media: rsx! { div { class: "demo-image", role: "img", aria_label: "A placeholder for product media" } },
        }
        LongPageCode { snippet: snippets::HERO, own_section: true }
    }
}

/// Cards: plain, highlighted and with a glow.
#[component]
fn CardsDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Cards" }
            p { class: "muted", "Use one highlighted card per page." }
            div { class: "grid-3",
                Card {
                    h3 { "Plain" }
                    p { class: "muted", "A surface with a border and a soft lift on hover." }
                }
                Card { highlight: true,
                    h3 { "Highlighted" }
                    p { "The one card that should stand out." }
                }
                Card { class: "glow",
                    h3 { "With a glow" }
                    p { class: "muted", "Extra classes add a hover effect." }
                }
            }
            LongPageCode { snippet: snippets::CARD }
        }
    }
}

/// Page sections in each tone.
#[component]
fn SectionsDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Sections" }
            p { class: "muted", "One job and one headline each. Alternate the tones down a page, with at most one accent section." }
            div { class: "demo-frame",
                // Built from the same data as the example below, so the two cannot disagree.
                for (tone, tag, title, lede) in snippets::SECTION_DEMOS {
                    Section {
                        key: "{title}",
                        tone: match tone {
                            "SectionTone::Surface" => SectionTone::Surface,
                            "SectionTone::Accent" => SectionTone::Accent,
                            _ => SectionTone::Base,
                        },
                        tag,
                        title,
                        lede,
                        p { "The content goes here." }
                    }
                }
            }
            LongPageCode { snippet: snippets::section() }
        }
    }
}

/// A Nav in a frame.
#[component]
fn NavDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Navigation" }
            p { class: "muted", "The header above is a Nav. Narrow the window to see the menu button; the actions stay beside it." }
            div { class: "demo-frame",
                Nav {
                    label: "Example navigation",
                    brand: rsx! { span { class: "brand", "Brand" } },
                    actions: rsx! { Button { size: ButtonSize::Small, variant: ButtonVariant::Primary, "Sign up" } },
                    li { a { class: "link-draw", href: "#main", "Docs" } }
                    li { a { class: "link-draw", href: "#main", "Pricing" } }
                    li { a { class: "link-draw", href: "#main", "About" } }
                }
            }
            LongPageCode { snippet: snippets::NAV }
        }
    }
}

/// A Footer in a frame.
#[component]
fn FooterDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Footer" }
            p { class: "muted", "The page footer below is a Footer: a brand, links and an optional legal line." }
            div { class: "demo-frame",
                Footer {
                    brand: rsx! {
                        p { class: "brand", "Brand" }
                        p { class: "muted", "A short line about the brand." }
                    },
                    legal: "© 2026 Brand",
                    a { class: "link-draw", href: "#main", "Privacy" }
                    a { class: "link-draw", href: "#main", "Terms" }
                }
            }
            LongPageCode { snippet: snippets::FOOTER }
        }
    }
}

/// An empty state with an action.
#[component]
fn EmptyStateDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Empty state" }
            p { class: "muted", "For a screen with nothing to show yet: an icon, a headline, a line of text and one action." }
            EmptyState {
                icon: rsx! { "📭" },
                title: "No messages yet",
                level: 3,
                action: rsx! { Button { variant: ButtonVariant::Primary, "Write one" } },
                "When someone writes to you, it shows up here."
            }
            LongPageCode { snippet: snippets::EMPTY_STATE }
        }
    }
}

/// Every alert tone, and one that closes.
#[component]
fn AlertDemo() -> Element {
    let mut alert_shown = use_signal(|| true);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Alert" }
            p { class: "muted", "An inline message in four tones. Info and success are polite; warning and danger interrupt. The close button is a 44px target." }
            div { style: "display: grid; gap: var(--space-3); max-width: 36rem;",
                Alert { title: "Heads up", "The beta ends on Friday." }
                Alert { tone: AlertTone::Success, "Your changes are live." }
                Alert { tone: AlertTone::Warning, "Your card expires next month." }
                if alert_shown() {
                    Alert { tone: AlertTone::Danger, title: "Payment failed", onclose: move |_| alert_shown.set(false), "Check your card details." }
                } else {
                    Button { onclick: move |_| alert_shown.set(true), "Show the alert again" }
                }
            }
            LongPageCode { snippet: snippets::ALERT }
        }
    }
}

/// A breadcrumb that folds its middle.
#[component]
fn BreadcrumbDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Breadcrumb" }
            p { class: "muted", "A trail from the top of the site to this page. The last item is the current page; a long trail folds its middle behind a button." }
            Breadcrumb {
                max_items: 3,
                items: vec![
                    BreadcrumbItem::link("Home", "/"),
                    BreadcrumbItem::link("Docs", "/docs"),
                    BreadcrumbItem::link("Components", "/docs/components"),
                    BreadcrumbItem::link("Elements", "/elements"),
                    BreadcrumbItem::text("Breadcrumb"),
                ],
            }
            LongPageCode { snippet: snippets::BREADCRUMB }
        }
    }
}

/// Avatars in three sizes and an avatar group. Avatar and AvatarGroup share it.
#[component]
fn AvatarDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Avatar" }
            p { class: "muted", "A picture in a circle, or the initials when there is none. A group overlaps them and counts the rest." }
            div { class: "element-row",
                Avatar { name: "Alan Turing", size: AvatarSize::Small }
                Avatar { name: "Alan Turing" }
                Avatar { name: "Alan Turing", size: AvatarSize::Large }
                AvatarGroup {
                    people: vec![AvatarPerson::new("Ada Lovelace"), AvatarPerson::new("Alan Turing"), AvatarPerson::new("Grace Hopper")],
                    max: 2,
                    label: "Reviewers",
                }
            }
            LongPageCode { snippet: snippets::AVATAR }
        }
    }
}

/// A toggle and both kinds of toggle group. Toggle and ToggleGroup share it.
#[component]
fn ToggleDemo() -> Element {
    let mut pinned = use_signal(|| true);
    let mut align = use_signal(|| vec!["left".to_string()]);
    let mut styles = use_signal(|| vec!["b".to_string()]);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Toggle" }
            p { class: "muted", "A button that stays pressed. A group presses one, or any number with multiple; Tab reaches one toggle and the arrow keys move between them." }
            div { class: "element-row",
                Toggle { pressed: pinned(), label: "Pin", onchange: move |on| pinned.set(on), "📌" }
                ToggleGroup {
                    label: "Alignment",
                    options: vec![SelectOption::new("left", "Left"), SelectOption::new("center", "Center"), SelectOption::new("right", "Right")],
                    value: align(),
                    onchange: move |v| align.set(v),
                }
                ToggleGroup {
                    label: "Text style",
                    multiple: true,
                    options: vec![SelectOption::new("b", "Bold"), SelectOption::new("i", "Italic"), SelectOption::new("u", "Underline")],
                    value: styles(),
                    onchange: move |v| styles.set(v),
                }
            }
            LongPageCode { snippet: snippets::TOGGLE }
        }
    }
}

/// An attached and a vertical button group.
#[component]
fn ButtonGroupDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Button group" }
            p { class: "muted", "A named set of related buttons in a row or a column. Attached buttons share their borders; each stays a 44px target and its own tab stop." }
            div { class: "element-row",
                ButtonGroup { label: "Text alignment", attached: true,
                    Button { "Left" }
                    Button { "Centre" }
                    Button { "Right" }
                }
                ButtonGroup { label: "Zoom", orientation: ButtonGroupOrientation::Vertical,
                    Button { size: ButtonSize::Small, "Zoom in" }
                    Button { size: ButtonSize::Small, "Zoom out" }
                }
            }
            LongPageCode { snippet: snippets::BUTTON_GROUP }
        }
    }
}

/// Pagination on page 4 of 12.
#[component]
fn PaginationDemo() -> Element {
    let mut results_page = use_signal(|| 4);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Pagination" }
            p { class: "muted", "Previous, next and the pages around this one, with an ellipsis for each gap. On a phone it folds to previous, Page N of M and next." }
            Pagination { page: results_page(), total: 12, label: "Results pages", onchange: move |p| results_page.set(p) }
            LongPageCode { snippet: snippets::PAGINATION }
        }
    }
}

/// A vertical and a horizontal scroll area.
#[component]
fn ScrollAreaDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Scroll area" }
            p { class: "muted", "A named scroll box. Tab to it and the arrow keys scroll it; a soft shadow marks each edge with more to see." }
            div { style: "display: grid; gap: var(--space-4); max-width: 24rem;",
                ScrollArea { label: "Release notes", max_height: "12rem",
                    div { style: "padding: var(--space-4);",
                        for n in (1..=12).rev() {
                            p { key: "{n}", "Version 1.{n}" }
                        }
                    }
                }
                ScrollArea { label: "Tags", orientation: ScrollAreaOrientation::Horizontal,
                    div { style: "display: flex; gap: var(--space-2); width: max-content; padding: var(--space-3);",
                        for tag in ["Design", "Tokens", "Motion", "Access", "Dark mode", "Layout", "Forms", "Gallery"] {
                            Badge { key: "{tag}", "{tag}" }
                        }
                    }
                }
            }
            LongPageCode { snippet: snippets::SCROLL_AREA }
        }
    }
}

/// A table with a selected and a disabled row.
#[component]
fn TableDemo() -> Element {
    let mut invoice = use_signal(|| "INV-002".to_string());
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Table" }
            p { class: "muted", "A semantic table in a scroll region named by its caption. The header sticks while it scrolls; rows are 44px, and with onselect each enabled row is a tab stop that Enter or Space picks." }
            div { style: "--table-max-height: 16rem;",
                Table {
                    caption: "Invoices",
                    id: "invoices",
                    columns: vec![TableColumn::new("Invoice"), TableColumn::new("Client"), TableColumn::end("Amount")],
                    rows: ["INV-001", "INV-002", "INV-003", "INV-004", "INV-005", "INV-006"]
                        .iter()
                        .zip(["Acme", "Globex", "Initech", "Umbrella", "Hooli", "Stark"])
                        .zip(["$120.00", "$89.50", "$1,200.00", "$45.00", "$310.25", "$999.99"])
                        .map(|((n, c), a)| {
                            let state = if invoice() == *n {
                                TableRowState::Selected
                            } else if *n == "INV-004" {
                                TableRowState::Disabled
                            } else {
                                TableRowState::Default
                            };
                            TableRow::new(*n, [*n, c, a]).state(state)
                        })
                        .collect(),
                    onselect: move |k| invoice.set(k),
                }
            }
            LongPageCode { snippet: snippets::TABLE }
        }
    }
}

/// Two tooltips, one placed below.
#[component]
fn TooltipDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Tooltip" }
            p { class: "muted", "A short hint that shows after a moment of hover or focus and hides as soon as you leave. Escape dismisses it; the trigger is described by it, so a screen reader reads both." }
            div { style: "display: flex; flex-wrap: wrap; gap: var(--space-4); padding-block: var(--space-8);",
                Tooltip { content: "Copy the link to this page", id: "copy-tip-demo",
                    Button { variant: ButtonVariant::Secondary, "Copy link" }
                }
                Tooltip { content: "Opens in a new tab", placement: TooltipPlacement::Bottom, delay_ms: 600,
                    Button { variant: ButtonVariant::Ghost, href: "https://dioxuslabs.com", "Dioxus" }
                }
            }
            LongPageCode { snippet: snippets::TOOLTIP }
        }
    }
}

/// Two code blocks.
#[component]
fn CodeBlockDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Code block" }
            p { class: "muted", "Code with a language label and a copy button. After a copy the button reads Copied for two seconds and a screen reader hears it; the code itself is a tab stop, so the arrow keys scroll a long line." }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
                CodeBlock { language: "Rust", code: "fn main() {{\n    println!(\"Hello from Atelier\");\n}}" }
                CodeBlock { language: "Shell", label: "Install command", code: "cargo add atelier-ui" }
            }
            LongPageCode { snippet: snippets::CODE_BLOCK }
        }
    }
}

/// Two messages, one with actions, and a bubble on its own.
#[component]
fn MessageDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Message" }
            p { class: "muted", "One turn of a conversation. Your turns sit at the end in the accent colour, replies at the start on the surface; each is an article named by its author, and its actions are a named group of 44px buttons." }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
                Message { time: "09:41", "Can you summarise this thread?" }
                Message { role: MessageRole::Assistant, author: "Atelier", avatar: "", time: "09:41",
                    actions: rsx! {
                        Button { variant: ButtonVariant::Ghost, size: ButtonSize::Small, "Copy" }
                        Button { variant: ButtonVariant::Ghost, size: ButtonSize::Small, "Retry" }
                    },
                    "Three people agreed to ship on Friday; one asked for more tests first."
                }
                Bubble { role: MessageRole::Assistant, "A bubble on its own, without the article around it." }
            }
            LongPageCode { snippet: snippets::MESSAGE }
        }
    }
}

/// A prompt input that adds what you send above it.
#[component]
fn PromptInputDemo() -> Element {
    let mut draft = use_signal(String::new);
    let mut sent = use_signal(Vec::<String>::new);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Prompt input" }
            p { class: "muted", "A message box that grows with its text. Enter sends, Shift+Enter adds a line, and Enter while an input method is composing only confirms the word. Blank text is never sent; the send button is a 44px target." }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
                for (i, text) in sent().into_iter().enumerate() {
                    Message { key: "{i}", "{text}" }
                }
                PromptInput {
                    id: "prompt",
                    label: "Message the assistant",
                    placeholder: "Ask anything",
                    value: draft(),
                    onchange: move |t| draft.set(t),
                    onsubmit: move |t: String| { sent.write().push(t); draft.set(String::new()); },
                }
            }
            LongPageCode { snippet: snippets::PROMPT_INPUT }
        }
    }
}

/// A wrapping and a scrolling row of prompts, with the last one picked.
#[component]
fn SuggestionsDemo() -> Element {
    let mut picked_prompt = use_signal(|| None::<String>);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Suggestions" }
            p { class: "muted", "Short prompts that send in one click, such as ideas under an empty chat. A named group of 44px chips that wraps, or keeps to one line that scrolls sideways on a phone." }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
                Suggestions {
                    label: "Try asking",
                    items: vec!["Summarise this thread".into(), "Draft a reply".into(), "List the open questions".into()],
                    onselect: move |s| picked_prompt.set(Some(s)),
                }
                Suggestions {
                    label: "More prompts",
                    scroll: true,
                    items: vec!["Plan a trip to Lisbon".into(), "Explain this error".into(), "Write a haiku about rain".into(), "Compare two laptops".into()],
                    onselect: move |s| picked_prompt.set(Some(s)),
                }
                p { class: "field-hint", role: "status",
                    if let Some(s) = picked_prompt() { "Sent: {s}" } else { "Pick a prompt." }
                }
            }
            LongPageCode { snippet: snippets::SUGGESTIONS }
        }
    }
}

/// A streaming reasoning block with a button to finish it, and one already done.
#[component]
fn ReasoningDemo() -> Element {
    let mut thinking = use_signal(|| true);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Reasoning" }
            p { class: "muted", "The thinking behind a reply. It opens while the reply streams and closes when it is done, unless you opened or closed it yourself. The toggle is a native button with a 44px target." }
            div { class: "element-row",
                Button { size: ButtonSize::Small, variant: ButtonVariant::Secondary, onclick: move |_| thinking.toggle(),
                    if thinking() { "Finish streaming" } else { "Stream again" }
                }
            }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
                Reasoning { streaming: thinking(), "Reading the thread, then counting who agreed to ship on Friday." }
                Reasoning { "This one finished earlier, so it starts closed." }
            }
            LongPageCode { snippet: snippets::REASONING }
        }
    }
}

/// A list of removable file chips.
#[component]
fn AttachmentsDemo() -> Element {
    let mut files = use_signal(|| vec![("brief.pdf", Some(1_258_291u64)), ("photo.svg", Some(48_200)), ("site.zip", Some(73_400_320)), ("notes", None)]);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Attachments" }
            p { class: "muted", "File chips with a type icon or an image preview, the kind and size in words, and a 44px remove button named for its file. Remove one to see the list close up." }
            Attachments { label: "Files to send",
                for (i, (name, size)) in files().into_iter().enumerate() {
                    Attachment {
                        key: "{name}",
                        name,
                        size,
                        preview: name.ends_with(".svg").then(|| PREVIEW_SVG.to_string()),
                        onremove: move |_| { files.write().remove(i); },
                    }
                }
            }
            LongPageCode { snippet: snippets::ATTACHMENTS }
        }
    }
}

/// Two inline citations in a sentence, and the sources list they point to.
#[component]
fn CitationsDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Citations" }
            p { class: "muted", "A numbered citation in running text opens a card with its source on hover or focus, and Escape closes it. The sources list below repeats the numbers, and only http, https and relative links are written." }
            p { style: "max-width: 40rem;",
                "Dioxus renders the same components on the web, the desktop and the server"
                InlineCitation { index: 1, title: "Dioxus guide", href: "https://dioxuslabs.com/learn", id: "cite-1" }
                ", and every colour here comes from the theme tokens"
                InlineCitation { index: 2, title: "Atelier tokens", href: "#sources-2", id: "cite-2" }
                "."
            }
            Sources {
                id: "sources",
                items: vec![
                    Source::new("Dioxus guide", "https://dioxuslabs.com/learn"),
                    Source::unlinked("Atelier tokens"),
                ],
            }
            LongPageCode { snippet: snippets::CITATIONS }
        }
    }
}

/// A caret, a pulse, and a finished reply with no marker.
#[component]
fn StreamingDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Streaming" }
            p { class: "muted", "A marker after text that is still arriving: a blinking caret or a pulsing dot, hidden from screen readers, with a polite status that says Typing. Under reduced motion it stops blinking but stays shown." }
            div { style: "display: grid; gap: var(--space-3); max-width: 40rem;",
                p { Streaming { active: true, "Three people agreed to ship on" } }
                p { Streaming { active: true, style: StreamingMarker::Pulse, label: "Writing", "Drafting the summary" } }
                p { Streaming { "This reply has finished, so the marker is gone." } }
            }
            LongPageCode { snippet: snippets::STREAMING }
        }
    }
}

/// A running, a done and a failed tool call.
#[component]
fn ToolCallDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "ToolCall" }
            p { class: "muted", "One tool call, from its input to its output. The state shows as text and an icon, not colour alone; the header is a native button with a 44px target." }
            div { style: "display: grid; gap: var(--space-3); max-width: 40rem;",
                ToolCall { name: "search_docs", input: "{{ \"query\": \"signals\" }}" }
                ToolCall { name: "read_file", state: ToolCallState::Done, input: "src/main.rs", output: "fn main() {{ launch(app); }}", open: Some(true) }
                ToolCall { name: "run_tests", state: ToolCallState::Failed, input: "cargo test", output: "1 test failed" }
            }
            LongPageCode { snippet: snippets::TOOL_CALL }
        }
    }
}

/// A toast region with buttons that push toasts into it.
#[component]
fn ToastRegionDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Toast" }
            p { class: "muted", "A polite live region in the corner that shows up to three toasts and queues the rest. Each goes after its time unless the pointer or focus is on it; the action and dismiss buttons are 44px targets." }
            ToastRegion { label: "Notifications", ToastDemo {} }
            LongPageCode { snippet: snippets::TOAST }
        }
    }
}

/// A pinned transcript with a button that adds replies.
#[component]
fn MessageScrollerDemo() -> Element {
    let mut replies = use_signal(|| 8usize);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "MessageScroller" }
            p { class: "muted", "A transcript that stays pinned to the newest message as replies arrive. Scroll up and it lets go, and a 44px Jump to latest button appears; under reduced motion the jump is instant. Add replies to watch it follow." }
            div { style: "display: grid; gap: var(--space-3); max-width: 40rem;",
                MessageScroller { id: "transcript", label: "Conversation", max_height: "16rem",
                    for i in 0..replies() {
                        Message { key: "{i}", role: if i % 2 == 0 { MessageRole::User } else { MessageRole::Assistant }, "Message {i + 1} in a long conversation." }
                    }
                }
                div { Button { variant: ButtonVariant::Secondary, onclick: move |_| replies += 1, "Add a reply" } }
            }
            LongPageCode { snippet: snippets::MESSAGE_SCROLLER }
        }
    }
}

/// Two popovers, one placed above.
#[component]
fn PopoverDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Popover" }
            p { class: "muted", "A button that opens a small non-modal dialog beside it. Focus moves in when it opens; Escape closes it and puts focus back on the button, and a click outside closes it too. It flips to the other side when there is no room." }
            div { style: "display: flex; flex-wrap: wrap; gap: var(--space-4); padding-block: var(--space-8);",
                Popover { id: "share-popover", label: "Share this page", trigger: rsx! { "Share" },
                    div { style: "display: grid; gap: var(--space-2);",
                        p { style: "margin: 0;", "Anyone with the link can view this page." }
                        Button { variant: ButtonVariant::Secondary, "Copy link" }
                    }
                }
                Popover { id: "help-popover", label: "About tokens", placement: PopoverPlacement::Top, trigger: rsx! { "What is a token?" },
                    p { style: "margin: 0;", "A named value, such as a colour or a space, that every component reads from the theme." }
                }
            }
            LongPageCode { snippet: snippets::POPOVER }
        }
    }
}

/// A drawer from each edge and a sheet, each opened by its own button.
#[component]
fn DrawerDemo() -> Element {
    let mut drawer_side = use_signal(|| None::<DrawerSide>);
    let mut sheet_open = use_signal(|| false);
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Drawer and Sheet" }
            p { class: "muted", "A modal panel from any edge, on the native dialog: focus stays inside, and Escape, the backdrop and the close button close it. On touch, drag the 44px handle towards the edge. The slide is off under reduced motion." }
            div { style: "display: flex; flex-wrap: wrap; gap: var(--space-3);",
                for (side, name) in [(DrawerSide::Start, "Start"), (DrawerSide::End, "End"), (DrawerSide::Top, "Top"), (DrawerSide::Bottom, "Bottom")] {
                    Button { key: "{name}", onclick: move |_| drawer_side.set(Some(side)), "From {name}" }
                }
                Button { variant: ButtonVariant::Primary, onclick: move |_| sheet_open.set(true), "Open sheet" }
            }
            Drawer {
                open: drawer_side().is_some(),
                onclose: move |_| drawer_side.set(None),
                side: drawer_side().unwrap_or_default(),
                label: "Filters",
                p { "Narrow the list, then close the panel." }
                Button { onclick: move |_| drawer_side.set(None), "Done" }
            }
            Sheet { open: sheet_open(), onclose: move |_| sheet_open.set(false), label: "Share",
                p { "Send a link to this page." }
            }
            LongPageCode { snippet: snippets::DRAWER }
        }
    }
}

/// The typography classes and a prose block. Long page only: Typography is CSS classes, not a
/// component, so it has no registry entry and no own page.
#[component]
fn TypographyDemo() -> Element {
    rsx! {
        section { class: "container section-tight",
            h2 { class: "section-title", "Typography" }
            p { class: "muted", "Heading, lead and muted classes for any element, and a prose wrapper that styles the plain tags of long-form text: headings, lists, quotes, inline code, links and rules." }
            div { class: "card", style: "display: grid; gap: var(--space-3); margin-bottom: var(--space-6);",
                p { class: "h3", "Heading three, as a class" }
                p { class: "lead", "A lead paragraph opens a page: larger, with a quieter colour." }
                p { class: "muted", "Muted text for captions and supporting lines." }
            }
            article { class: "prose",
                h2 { "Release notes" }
                p {
                    "Add the crate with " code { "cargo add atelier-ui" } ", then read the "
                    a { href: "https://dioxuslabs.com", "Dioxus guide" } " for the basics."
                }
                h3 { "What is new" }
                ul {
                    li { "Typography classes from the type tokens" }
                    li { "A prose wrapper for long-form text" }
                }
                ol {
                    li { "Wrap the text in an element with the prose class" }
                    li { "Write plain tags inside it" }
                }
                blockquote { p { "Type is the voice of the page." } }
                hr {}
                p { "Everything above follows the theme and the palette." }
            }
            LongPageCode { snippet: snippets::TYPOGRAPHY }
        }
    }
}

/// The toast demo buttons; they sit inside the region so `use_toasts` finds it.
#[component]
fn ToastDemo() -> Element {
    let toasts = use_toasts();
    let mut count = use_signal(|| 0);
    let mut undone = use_signal(|| 0);
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: var(--space-2); align-items: center;",
            Button {
                variant: ButtonVariant::Primary,
                onclick: move |_| {
                    count += 1;
                    toasts.push(Toast::new(format!("Saved draft {count}")).body("It is safe on this device.").tone(AlertTone::Success));
                },
                "Show a toast"
            }
            Button {
                onclick: move |_| {
                    toasts.push(Toast::new("Message archived").duration_ms(8000).action("Undo", Callback::new(move |_| undone += 1)));
                },
                "Show one with Undo"
            }
            span { class: "muted", "Undone {undone} times" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::{self, Category};
    use crate::snippets;
    use crate::testing::render_at;

    /// Every Elements entry: a control its demo renders, and the snippet its page must show. The
    /// snippets are listed by hand so the test does not trust `demo()`.
    /// Spinner and Kbd share one demo, as do Field, Input, Textarea and Select, Avatar and AvatarGroup,
    /// Toggle and ToggleGroup, Message and Bubble, Suggestions and Suggestion, Attachments and
    /// Attachment, InlineCitation and Sources, and Drawer and Sheet, so within those groups the demo
    /// marker only proves the slug's own control is there. Where the snippet is shared too, see
    /// `SHARED_SNIPPETS`.
    fn own_pages() -> Vec<(&'static str, &'static str, &'static str)> {
        vec![
        ("button", r#"id="counter""#, snippets::BUTTON),
        ("badge", r#"class="pill pill--success""#, snippets::BADGE),
        ("spinner", r#"class="spinner"#, snippets::SPINNER),
        ("kbd", "<kbd", snippets::KBD),
        ("aspect-ratio", r#"class="aspect-ratio"#, snippets::ASPECT_RATIO),
        ("separator", r#"class="separator-label""#, snippets::SEPARATOR),
        ("skeleton", r#"class="skeleton"#, snippets::SKELETON),
        ("switch", r#"role="switch""#, snippets::SWITCH),
        ("checkbox", r#"role="checkbox""#, snippets::CHECKBOX),
        ("radio-group", r#"role="radiogroup""#, snippets::RADIO_GROUP),
        ("progress", r#"role="progressbar""#, snippets::PROGRESS),
        ("slider", r#"type="range""#, snippets::SLIDER),
        ("field", r#"type="email""#, snippets::FIELD),
        ("input", r#"id="nickname""#, snippets::INPUT),
        ("textarea", "<textarea", snippets::TEXTAREA),
        ("select", r#"role="combobox""#, snippets::SELECT),
        ("input-group", r#"class="input-group""#, snippets::INPUT_GROUP),
        ("otp-input", r#"class="otp""#, snippets::OTP_INPUT),
        ("native-select", r#"id="country""#, snippets::NATIVE_SELECT),
        ("hero", r#"class="hero hero--split"#, snippets::HERO),
        ("card", r#"class="card card--highlight""#, snippets::CARD),
        ("section", "section--accent", snippets::section()),
        ("nav", r#"aria-label="Example navigation""#, snippets::NAV),
        ("footer", r#"<footer class="footer">"#, snippets::FOOTER),
        ("empty-state", r#"<h3 class="empty-state-title">No messages yet</h3>"#, snippets::EMPTY_STATE),
        ("alert", r#"class="alert-close""#, snippets::ALERT),
        ("breadcrumb", r#"aria-label="Show 2 more""#, snippets::BREADCRUMB),
        ("avatar", r#"<span class="avatar-initials" aria-hidden="true">AT</span>"#, snippets::AVATAR),
        ("avatar-group", r#"role="group" aria-label="Reviewers""#, snippets::AVATAR),
        ("toggle", r#"aria-pressed="true" aria-label="Pin""#, snippets::TOGGLE),
        ("toggle-group", r#"role="group" aria-label="Text style""#, snippets::TOGGLE),
        ("button-group", r#"role="group" aria-label="Text alignment""#, snippets::BUTTON_GROUP),
        ("pagination", r#"<li class="pagination-compact">Page 4 of 12</li>"#, snippets::PAGINATION),
        ("scroll-area", r#"aria-label="Release notes" tabindex="0""#, snippets::SCROLL_AREA),
        ("table", r#"<caption id="invoices-caption">Invoices</caption>"#, snippets::TABLE),
        ("tooltip", r#"id="copy-tip-demo-tip""#, snippets::TOOLTIP),
        ("code-block", r#"class="code-block""#, snippets::CODE_BLOCK),
        ("message", r#"<article class="message message--user" aria-label="You">"#, snippets::MESSAGE),
        ("bubble", r#"<div class="bubble bubble--assistant">A bubble on its own"#, snippets::MESSAGE),
        ("prompt-input", r#"<textarea class="prompt-input-field" id="prompt""#, snippets::PROMPT_INPUT),
        ("suggestions", r#"class="suggestions" role="group" aria-label="Try asking""#, snippets::SUGGESTIONS),
        ("suggestion", r#"<button class="suggestion" type="button">Draft a reply</button>"#, snippets::SUGGESTIONS),
        ("reasoning", r#"class="reasoning reasoning--streaming open""#, snippets::REASONING),
        ("attachments", r#"class="attachments" role="list" aria-label="Files to send""#, snippets::ATTACHMENTS),
        ("attachment", r#"aria-label="Remove brief.pdf""#, snippets::ATTACHMENTS),
        ("inline-citation", r#"<span class="citation" id="cite-1""#, snippets::CITATIONS),
        ("sources", r#"<ol class="sources-list""#, snippets::CITATIONS),
        ("streaming", "streaming-marker streaming-marker--caret", snippets::STREAMING),
        ("tool-call", r#"class="tool-call tool-call--failed""#, snippets::TOOL_CALL),
        ("toast-region", r#"class="toast-region" role="region""#, snippets::TOAST),
        ("message-scroller", r#"id="transcript" role="region""#, snippets::MESSAGE_SCROLLER),
        ("popover", r#"id="share-popover""#, snippets::POPOVER),
        ("drawer", r#"<dialog class="drawer drawer--end""#, snippets::DRAWER),
        ("sheet", "drawer--sheet", snippets::DRAWER),
        ]
    }

    /// Pairs that intentionally show one snippet: each pair's single example builds both components.
    const SHARED_SNIPPETS: [(&str, &str); 7] = [
        ("avatar", "avatar-group"),
        ("toggle", "toggle-group"),
        ("message", "bubble"),
        ("suggestions", "suggestion"),
        ("attachments", "attachment"),
        ("inline-citation", "sources"),
        ("drawer", "sheet"),
    ];

    /// The snippet as the code block writes it into the HTML.
    fn escaped(snippet: &str) -> String {
        snippet.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
    }

    #[test]
    fn every_own_page_shows_a_different_snippet_unless_it_shares_one_on_purpose() {
        for (i, (a, _, x)) in own_pages().iter().enumerate() {
            for (b, _, y) in &own_pages()[i + 1..] {
                let shared = SHARED_SNIPPETS.contains(&(*a, *b));
                assert_eq!(x == y, shared, "{a} and {b}: same snippet is {}, shared on purpose is {shared}", x == y);
            }
        }
    }

    #[test]
    fn every_split_element_has_its_own_page_with_its_demo_and_one_code_example() {
        for (slug, marker, snippet) in own_pages() {
            let entry = registry::find("elements", slug).unwrap_or_else(|| panic!("no entry {slug}"));
            let html = render_at(&entry.route().to_string());
            let page = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{slug} has no demo: {html}"));
            let (demo, code) = page.split_once(r#"class="component-page-code""#).unwrap_or_else(|| panic!("{slug} has no code: {page}"));
            assert!(demo.contains(r#"class="component-page-demo-fill""#), "{slug}: the demo does not fill its slot: {demo}");
            assert!(demo.contains(marker), "{slug}: the demo has no {marker}: {demo}");
            assert!(!demo.contains(r#"<pre class="code""#), "{slug}: the demo repeats the code the page shows below it: {demo}");
            assert!(!demo.contains(r#"section-tight"></section>"#), "{slug}: the demo leaves an empty section where the code was: {demo}");
            assert_eq!(code.matches(r#"<pre class="code" tabindex="0" aria-label="Code example">"#).count(), 1, "{slug}: {code}");
            assert!(code.contains(&format!("{} {{", entry.name)), "{slug}: the code does not use it: {code}");
            assert!(code.contains(&format!("<code>{}</code>", escaped(snippet))), "{slug}: the code is not its own snippet: {code}");
        }
    }

    /// Keeps the table and `demo()` in step: a slug split out in `demo()` but left out of the table would
    /// otherwise count as "later" and go unchecked.
    #[test]
    fn the_own_page_table_lists_exactly_the_elements_that_demo_splits_out() {
        let table: Vec<&str> = own_pages().iter().map(|(s, _, _)| *s).collect();
        for entry in registry::all().iter().filter(|e| e.category == Category::Elements) {
            let has_demo = super::demo(entry.slug).is_some();
            assert_eq!(has_demo, table.contains(&entry.slug), "{}: demo() gives one is {has_demo}, but the table says otherwise", entry.slug);
        }
        for slug in &table {
            assert!(registry::find("elements", slug).is_some(), "the table lists {slug}, which is not an Elements entry");
        }
    }

    #[test]
    fn every_elements_entry_has_its_own_demo() {
        for entry in registry::all().iter().filter(|e| e.category == Category::Elements) {
            assert!(super::demo(entry.slug).is_some(), "{} has no demo of its own", entry.slug);
        }
    }

    #[test]
    fn the_elements_page_demonstrates_toasts_that_match_their_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<div class="toast-region" role="region" aria-live="polite" aria-label="Notifications">"#), "{html}");
        assert!(html.contains(">Show a toast</button>") && html.contains(">Show one with Undo</button>"), "{html}");
        for text in ["ToastRegion {", "use_toasts()", "Toast::new", ".action(", ".duration_ms(", "max_visible"] {
            assert!(snippets::TOAST.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::TOAST));
    }

    #[test]
    fn the_elements_page_demonstrates_a_message_scroller_that_matches_its_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<div class="message-scroller" id="transcript-wrap">"#), "{html}");
        assert!(html.contains(r#"id="transcript" role="region" aria-label="Conversation" tabindex="0" data-pinned="true""#), "{html}");
        assert!(html.contains(r#"<button class="message-scroller-jump" type="button" aria-controls="transcript" hidden"#), "{html}");
        for text in ["MessageScroller {", "id:", "label:", "max_height", "jump_label", "threshold"] {
            assert!(snippets::MESSAGE_SCROLLER.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::MESSAGE_SCROLLER));
    }

    #[test]
    fn the_elements_page_demonstrates_popovers_that_match_their_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<div class="popover popover--bottom" id="share-popover" data-state="closed">"#), "{html}");
        assert!(html.contains(r#"aria-haspopup="dialog" aria-expanded="false" aria-controls="share-popover-panel""#), "{html}");
        assert!(html.contains(r#"role="dialog" aria-label="Share this page""#), "{html}");
        assert!(html.contains(r#"class="popover popover--top" id="help-popover""#), "{html}");
        for text in ["Popover {", "label:", "trigger: rsx!", "PopoverPlacement::Top", "onopenchange"] {
            assert!(snippets::POPOVER.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::POPOVER));
    }

    #[test]
    fn the_elements_page_demonstrates_drawers_and_sheets_that_match_their_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<dialog class="drawer drawer--end""#), "{html}");
        assert!(html.contains(r#"<dialog class="drawer drawer--bottom drawer--sheet""#), "{html}");
        for text in ["Drawer {", "Sheet {", "DrawerSide::", "onclose", "label"] {
            assert!(snippets::DRAWER.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::DRAWER));
    }

    #[test]
    fn the_elements_page_demonstrates_tool_calls_that_match_their_example() {
        let html = render_at("/elements");
        for class in ["tool-call tool-call--running", "tool-call tool-call--done open", "tool-call tool-call--failed"] {
            assert!(html.contains(&format!(r#"class="{class}""#)), "{class}: {html}");
        }
        for text in ["ToolCall {", "ToolCallState::Done", "input", "output", "open: Some"] {
            assert!(snippets::TOOL_CALL.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::TOOL_CALL));
    }

    #[test]
    fn the_elements_page_demonstrates_reasoning_that_matches_its_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"class="reasoning reasoning--streaming open""#), "{html}");
        assert!(html.contains(r#"class="reasoning""#) && html.contains(">Thought<"), "{html}");
        for text in ["Reasoning {", "streaming", "label", "open: Some"] {
            assert!(snippets::REASONING.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::REASONING));
    }

    #[test]
    fn the_elements_page_demonstrates_attachments_that_match_their_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<div class="attachments" role="list" aria-label="Files to send">"#), "{html}");
        assert!(html.contains(r#"aria-label="Remove brief.pdf""#) && html.contains(">Document, 1.2 MB<"), "{html}");
        assert!(html.contains(r#"<img class="attachment-preview""#), "{html}");
        for text in ["Attachments {", "Attachment {", "size:", "preview:", "onremove", "AttachmentKind::"] {
            assert!(snippets::ATTACHMENTS.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::ATTACHMENTS));
    }

    #[test]
    fn the_elements_page_demonstrates_citations_that_match_their_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<span class="citation" id="cite-1" data-state="closed">"#), "{html}");
        assert!(html.contains(r#"rel="noopener noreferrer" aria-label="Source 1: Dioxus guide" aria-describedby="cite-1-card">1</a>"#), "{html}");
        assert!(html.contains(r#"<ol class="sources-list" aria-labelledby="sources-label">"#), "{html}");
        for text in ["InlineCitation {", "Sources {", "Source::new", "Source::unlinked", "index", "href"] {
            assert!(snippets::CITATIONS.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::CITATIONS));
    }

    #[test]
    fn the_elements_page_demonstrates_streaming_markers_that_match_their_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<span class="streaming-marker streaming-marker--caret" aria-hidden="true"></span>"#), "{html}");
        assert!(html.contains(r#"<span class="streaming-marker streaming-marker--pulse" aria-hidden="true"></span>"#), "{html}");
        assert!(html.contains(r#"<span class="sr-only" role="status" aria-live="polite">Typing</span>"#), "{html}");
        for text in ["Streaming {", "active", "StreamingMarker::Pulse", "label"] {
            assert!(snippets::STREAMING.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::STREAMING));
    }

    #[test]
    fn the_elements_page_demonstrates_messages_that_match_their_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<article class="message message--user" aria-label="You">"#), "{html}");
        assert!(html.contains(r#"<article class="message message--assistant" aria-label="Atelier">"#), "{html}");
        assert!(html.contains(r#"class="message-actions" role="group" aria-label="Message actions""#), "{html}");
        for text in ["Message {", "Bubble {", "MessageRole::Assistant", "actions: rsx!", "avatar"] {
            assert!(snippets::MESSAGE.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_a_prompt_input_that_matches_its_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<div class="prompt-input" id="prompt-wrap">"#), "{html}");
        assert!(html.contains(r#"<textarea class="prompt-input-field" id="prompt" rows="1""#), "{html}");
        assert!(html.contains(r#"aria-label="Message the assistant""#), "{html}");
        for text in ["PromptInput {", "onchange", "onsubmit", "max_rows", "placeholder"] {
            assert!(snippets::PROMPT_INPUT.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_suggestions_that_match_their_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<div class="suggestions" role="group" aria-label="Try asking">"#), "{html}");
        assert!(html.contains(r#"<div class="suggestions suggestions--scroll" role="group" aria-label="More prompts">"#), "{html}");
        assert!(html.contains(r#"<button class="suggestion" type="button">Draft a reply</button>"#), "{html}");
        for text in ["Suggestions {", "items:", "onselect", "scroll: true", "Suggestion {"] {
            assert!(snippets::SUGGESTIONS.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_typography_classes_that_match_its_example() {
        let html = render_at("/elements");
        for class in [r#"class="prose""#, r#"class="h3""#, r#"class="lead""#] {
            assert!(html.contains(class), "the page leaves out {class}");
        }
        for tag in ["<blockquote>", "<ul>", "<ol>", "<code>", "<hr", "<a "] {
            assert!(html.contains(tag), "the prose demo leaves out {tag}");
        }
        for text in ["class: \"prose\"", "class: \"h1\"", "class: \"lead\"", "class: \"muted\"", "blockquote", "code"] {
            assert!(snippets::TYPOGRAPHY.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::TYPOGRAPHY));
    }

    #[test]
    fn the_elements_page_demonstrates_a_table_with_row_states_that_matches_its_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<table class="table table--sticky" id="invoices">"#), "{html}");
        assert!(html.contains(r#"<caption id="invoices-caption">Invoices</caption>"#), "{html}");
        assert!(html.contains(r#"aria-selected="true""#) && html.contains(r#"aria-disabled="true""#), "{html}");
        for text in ["Table {", "caption: \"Invoices\"", "TableColumn::end", "TableRowState::Disabled", "onselect"] {
            assert!(snippets::TABLE.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_an_empty_state_that_matches_its_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<h3 class="empty-state-title">No messages yet</h3>"#), "{html}");
        for text in ["No messages yet", "When someone writes to you, it shows up here.", "Write one", "level: 3"] {
            assert!(snippets::EMPTY_STATE.contains(text), "the example leaves out {text:?}");
        }
        assert!(html.contains("When someone writes to you, it shows up here.") && html.contains("Write one"), "{html}");
    }

    #[test]
    fn the_elements_page_demonstrates_an_otp_input_that_matches_its_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<div class="otp" role="group" aria-label="Verification code" id="otp">"#), "{html}");
        assert!(html.contains(r#"for="otp-0""#) && html.contains(r#"aria-label="Digit 6 of 6""#), "{html}");
        for text in ["OtpInput {", "onchange", "oncomplete", "numeric: false"] {
            assert!(snippets::OTP_INPUT.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_input_groups_that_match_their_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<span class="input-group-addon input-group-addon--prefix">https://</span>"#), "{html}");
        assert!(html.contains(r#"class="input-group" role="group" aria-label="Search""#), "{html}");
        for text in ["InputGroup {", "prefix: rsx!", "suffix: rsx! { Button"] {
            assert!(snippets::INPUT_GROUP.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_button_groups_that_match_their_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"class="button-group button-group--horizontal button-group--attached" role="group" aria-label="Text alignment""#), "{html}");
        assert!(html.contains(r#"class="button-group button-group--vertical" role="group" aria-label="Zoom""#), "{html}");
        for text in ["label: \"Text alignment\"", "attached: true", "ButtonGroupOrientation::Vertical"] {
            assert!(snippets::BUTTON_GROUP.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_every_alert_tone_and_a_close() {
        let html = render_at("/elements");
        for (tone, variant) in [("info", "Info"), ("success", "Success"), ("warning", "Warning"), ("danger", "Danger")] {
            assert!(html.contains(&format!("alert alert--{tone}")), "no {tone} alert: {html}");
            assert!(snippets::ALERT.contains(&format!("AlertTone::{variant}")), "the example leaves out {variant}");
        }
        assert!(html.contains(r#"class="alert-close""#), "{html}");
        assert!(snippets::ALERT.contains("onclose"));
    }

    #[test]
    fn the_elements_page_demonstrates_pagination_that_matches_its_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<nav class="pagination" aria-label="Results pages">"#), "{html}");
        assert!(html.contains(r#"aria-label="Page 4" aria-current="page">4</button>"#), "{html}");
        assert!(html.contains(r#"<li class="pagination-compact">Page 4 of 12</li>"#), "{html}");
        for text in ["Pagination {", "total: 12", "onchange", "href: \"/posts?page=\""] {
            assert!(snippets::PAGINATION.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_a_breadcrumb_that_matches_its_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<nav class="breadcrumb" aria-label="Breadcrumb">"#), "{html}");
        assert!(html.contains(r#"aria-current="page">Breadcrumb</span>"#), "{html}");
        assert!(html.contains(r#"aria-label="Show 2 more""#), "{html}");
        for text in ["BreadcrumbItem::link(\"Home\", \"/\")", "max_items: 3", "BreadcrumbItem::text(\"Breadcrumb\")"] {
            assert!(snippets::BREADCRUMB.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_avatars_and_a_group_with_a_count() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<span class="avatar-initials" aria-hidden="true">AT</span>"#), "{html}");
        assert!(html.contains(r#"role="group" aria-label="Reviewers""#), "{html}");
        assert!(html.contains(r#"aria-label="1 more""#), "{html}");
    }

    #[test]
    fn the_elements_page_demonstrates_a_slider_that_matches_its_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<span class="slider-label">Volume</span>"#), "{html}");
        assert!(html.contains(r#"type="range""#) && html.contains(r#"step="5""#), "{html}");
        for text in ["Slider {", "label: \"Volume\"", "step: 5.0", "onchange"] {
            assert!(snippets::SLIDER.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_a_toggle_and_both_kinds_of_group() {
        let html = render_at("/elements");
        assert!(html.contains(r#"class="toggle" type="button" aria-pressed="true" aria-label="Pin""#), "{html}");
        assert!(html.contains(r#"role="group" aria-label="Alignment""#), "{html}");
        assert!(html.contains(r#"role="group" aria-label="Text style""#), "{html}");
        for text in ["Toggle {", "ToggleGroup {", "multiple: true"] {
            assert!(snippets::TOGGLE.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_a_labelled_native_select_that_matches_its_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"for="country""#) && html.contains(r#"<select class="input native-select-control" id="country""#), "{html}");
        assert!(html.contains(r#"<option value="" disabled="true" selected="true">Choose a country</option>"#), "{html}");
        for text in ["NativeSelect {", "placeholder: \"Choose a country\"", "oninput"] {
            assert!(snippets::NATIVE_SELECT.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_tooltips_that_match_their_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"<span class="tooltip tooltip--top" id="copy-tip-demo" data-state="closed""#), "{html}");
        assert!(html.contains(r#"<span class="tooltip-bubble" role="tooltip" id="copy-tip-demo-tip">Copy the link to this page</span>"#), "{html}");
        assert!(html.contains(r#"class="tooltip tooltip--bottom""#), "{html}");
        for text in ["Tooltip {", "content: \"Copy the link to this page\"", "TooltipPlacement::Bottom", "delay_ms"] {
            assert!(snippets::TOOLTIP.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_elements_page_demonstrates_both_scroll_areas_that_match_their_example() {
        let html = render_at("/elements");
        assert!(html.contains(r#"class="scroll-area scroll-area--vertical" role="region" aria-label="Release notes" tabindex="0""#), "{html}");
        assert!(html.contains(r#"class="scroll-area scroll-area--horizontal" role="region" aria-label="Tags" tabindex="0""#), "{html}");
        for text in ["ScrollArea {", "max_height: \"12rem\"", "ScrollAreaOrientation::Horizontal"] {
            assert!(snippets::SCROLL_AREA.contains(text), "the example leaves out {text:?}");
        }
    }
}
