use super::Demo;
use crate::snippets;
use atelier_ui::elements::AspectRatio;
use atelier_ui::elements::Checkbox;
use atelier_ui::elements::format_size;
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
/// What fills the hero demo's actions and footer.
#[derive(Clone, Copy, PartialEq)]
enum HeroLayout {
    Buttons,
    Stats,
    Logos,
    Email,
}
const HERO_LAYOUTS: [(HeroLayout, &str); 4] =
    [(HeroLayout::Buttons, "Buttons"), (HeroLayout::Stats, "Stats"), (HeroLayout::Logos, "Logo strip"), (HeroLayout::Email, "Email capture")];
/// Where the hero demo's media sits. Left and Right are Start and End in a left-to-right page.
const HERO_PLACEMENTS: [(HeroMedia, &str); 6] = [
    (HeroMedia::None, "None"),
    (HeroMedia::Start, "Left"),
    (HeroMedia::End, "Right"),
    (HeroMedia::Above, "Above"),
    (HeroMedia::Below, "Below"),
    (HeroMedia::Background, "Background"),
];
/// What the hero demo's media is: the placeholder block, or the bundled image cropped to a ratio.
#[derive(Clone, Copy, PartialEq)]
enum HeroPicture {
    Block,
    Image(HeroRatio),
}
const HERO_PICTURES: [(HeroPicture, &str); 5] = [
    (HeroPicture::Block, "Block"),
    (HeroPicture::Image(HeroRatio::Auto), "Image"),
    (HeroPicture::Image(HeroRatio::Wide), "Image 16:9"),
    (HeroPicture::Image(HeroRatio::Standard), "Image 4:3"),
    (HeroPicture::Image(HeroRatio::Square), "Image square"),
];
/// The hero demo's reading order: left to the placement, or media before or after the text.
const HERO_ORDERS: [(Option<bool>, &str); 3] = [(None, "By placement"), (Some(true), "Media first"), (Some(false), "Text first")];
const HERO_FRAMES: [(bool, &str); 2] = [(false, "Plain"), (true, "Framed")];
/// An abstract landscape drawn for the demo (an SVG of a few KB), so the gallery needs no third-party image.
const HERO_IMAGE: Asset = asset!("/assets/hero-placeholder.svg");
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
        "spinner" => rsx! { SpinnerDemo {} },
        "kbd" => rsx! { KbdDemo {} },
        "aspect-ratio" => rsx! { AspectRatioDemo {} },
        "separator" => rsx! { SeparatorDemo {} },
        "skeleton" => rsx! { SkeletonDemo {} },
        "switch" => rsx! { SwitchDemo {} },
        "checkbox" => rsx! { CheckboxDemo {} },
        "radio-group" => rsx! { RadioGroupDemo {} },
        "progress" => rsx! { ProgressDemo {} },
        "slider" => rsx! { SliderDemo {} },
        "field" => rsx! { FieldDemo {} },
        "input" => rsx! { InputDemo {} },
        "textarea" => rsx! { TextareaDemo {} },
        "select" => rsx! { SelectDemo {} },
        "input-group" => rsx! { InputGroupDemo {} },
        "otp-input" => rsx! { OtpInputDemo {} },
        // Keyed by slug, so its layout signal starts afresh whenever client-side navigation brings it back.
        "hero" => rsx! { HeroDemo { key: "{slug}" } },
        "hero-stats" => rsx! { HeroStatsDemo {} },
        "logo-strip" => rsx! { LogoStripDemo {} },
        "email-capture" => rsx! { EmailCaptureDemo {} },
        "card" => rsx! { CardsDemo {} },
        "section" => rsx! { SectionsDemo {} },
        "nav" => rsx! { NavDemo {} },
        "navigation-menu" => rsx! { NavigationMenuDemo {} },
        "navigation-item" => rsx! { NavigationItemDemo {} },
        "navigation-trigger" => rsx! { NavigationTriggerDemo {} },
        "navigation-panel" => rsx! { NavigationPanelDemo {} },
        "navigation-link-card" => rsx! { NavigationLinkCardDemo {} },
        "footer" => rsx! { FooterDemo {} },
        "empty-state" => rsx! { EmptyStateDemo {} },
        "alert" => rsx! { AlertDemo {} },
        "breadcrumb" => rsx! { BreadcrumbDemo {} },
        "avatar" => rsx! { AvatarDemo {} },
        "avatar-group" => rsx! { AvatarGroupDemo {} },
        "toggle" => rsx! { ToggleDemo {} },
        "toggle-group" => rsx! { ToggleGroupDemo {} },
        "button-group" => rsx! { ButtonGroupDemo {} },
        "pagination" => rsx! { PaginationDemo {} },
        "scroll-area" => rsx! { ScrollAreaDemo {} },
        "table" => rsx! { TableDemo {} },
        "tooltip" => rsx! { TooltipDemo {} },
        "code-block" => rsx! { CodeBlockDemo {} },
        "message" => rsx! { MessageDemo {} },
        "bubble" => rsx! { BubbleDemo {} },
        "prompt-input" => rsx! { PromptInputDemo {} },
        "suggestions" => rsx! { SuggestionsDemo {} },
        "suggestion" => rsx! { SuggestionDemo {} },
        "reasoning" => rsx! { ReasoningDemo {} },
        "attachments" => rsx! { AttachmentsDemo {} },
        "attachment" => rsx! { AttachmentDemo {} },
        "inline-citation" => rsx! { InlineCitationDemo {} },
        "sources" => rsx! { SourcesDemo {} },
        "streaming" => rsx! { StreamingDemo {} },
        "tool-call" => rsx! { ToolCallDemo {} },
        "toast-region" => rsx! { ToastRegionDemo {} },
        "message-scroller" => rsx! { MessageScrollerDemo {} },
        "popover" => rsx! { PopoverDemo {} },
        "drawer" => rsx! { DrawerDemo {} },
        "sheet" => rsx! { SheetDemo {} },
        "typography" => rsx! { TypographyDemo {} },
        _ => return None,
    };
    // Loud on purpose: None means "no such element", so a known slug with no snippet is a bug, not that.
    let code = snippets::snippet(slug).unwrap_or_else(|| panic!("elements::demo splits out {slug:?}, but snippets::snippet has no code for it"));
    Some(Demo { view, code })
}

#[component]
fn ButtonsDemo() -> Element {
    let mut clicks = use_signal(|| 0u32);
    rsx! {
        div {
            p { class: "muted", "Every size keeps a 44px touch target." }
            for (variant, vname) in VARIANTS {
                div { class: "element-row", key: "{vname}",
                    for (size, sname) in SIZES {
                        Button { key: "{sname}", variant, size, "{vname} {sname}" }
                    }
                }
            }
            h2 { class: "element-subtitle", "In use" }
            div { class: "element-row",
                Button { id: "counter", variant: ButtonVariant::Primary, onclick: move |_| clicks += 1, "Clicked {clicks} times" }
                Button { id: "disabled-button", disabled: true, "Disabled" }
                Button { id: "link-button", href: "#main", "A link that looks like a button" }
                Button { id: "disabled-link", href: "#main", disabled: true, "A disabled link" }
                Button { variant: ButtonVariant::Primary, class: "btn--arrow", "With an arrow" Arrow {} }
            }
        }
    }
}

#[component]
fn BadgesDemo() -> Element {
    rsx! {
        div {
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
        }
    }
}

/// The spinner at three text sizes, with its read-out label, and inside a button.
#[component]
fn SpinnerDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "It sizes with the text around it and holds still for reduced motion." }
            div { class: "element-row",
                for (size, name) in [("--text-small", "Small text"), ("--text-body", "Body text"), ("--text-h2", "Heading")] {
                    span { key: "{size}", style: "font-size: var({size})", Spinner { label: name } }
                }
            }
            h2 { class: "element-subtitle", "Labels" }
            p { class: "muted", "A status region reads its label out: Loading, unless you name the wait." }
            div { class: "element-row",
                Spinner {}
                Spinner { label: "Saving your changes" }
            }
            h2 { class: "element-subtitle", "In a button" }
            p { class: "muted", "A button's content is not a live region, so the spinner's label names the button; the visible words are hidden so it is not said twice." }
            div { class: "element-row",
                Button { variant: ButtonVariant::Primary, disabled: true,
                    Spinner { label: "Saving" }
                    span { aria_hidden: "true", "Saving…" }
                }
            }
        }
    }
}

/// Single key caps, combinations, and keys inside running text.
#[component]
fn KbdDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "A symbol can carry a label, which screen readers read in its place." }
            h2 { class: "element-subtitle", "Single keys" }
            div { class: "element-row",
                Kbd { "Esc" }
                Kbd { "Enter" }
                Kbd { "Shift" }
                Kbd { label: "Command", "⌘" }
                Kbd { label: "Up arrow", "↑" }
            }
            h2 { class: "element-subtitle", "Combinations" }
            div { class: "element-row",
                span { Kbd { "Ctrl" } " + " Kbd { "Shift" } " + " Kbd { "P" } }
                span { Kbd { label: "Command", "⌘" } " + " Kbd { "K" } }
            }
            h2 { class: "element-subtitle", "In a sentence" }
            p { "Press " Kbd { "Ctrl" } " + " Kbd { "K" } " to search, or " Kbd { label: "Command", "⌘" } " + " Kbd { "K" } " on a Mac." }
        }
    }
}

#[component]
fn AspectRatioDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Images cover it without stretching." }
            div { class: "grid-3",
                AspectRatio { ratio: 16.0 / 9.0, p { class: "muted aspect-ratio-label", "16 : 9" } }
                AspectRatio { ratio: 4.0 / 3.0, p { class: "muted aspect-ratio-label", "4 : 3" } }
                AspectRatio { p { class: "muted aspect-ratio-label", "1 : 1" } }
            }
        }
    }
}

#[component]
fn SeparatorDemo() -> Element {
    rsx! {
        div {
            Separator {}
            Separator { label: "or" }
            div { class: "element-row",
                "Docs"
                Separator { orientation: SeparatorOrientation::Vertical, decorative: true }
                "Blog"
            }
        }
    }
}

#[component]
fn SkeletonDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Hidden from screen readers; it holds still for reduced motion." }
            div { aria_busy: "true", style: "display: grid; gap: var(--space-2); max-width: 24rem;",
                Skeleton { shape: SkeletonShape::Circle }
                Skeleton { width: "60%" }
                Skeleton {}
                Skeleton { shape: SkeletonShape::Block, height: "6rem" }
            }
        }
    }
}

#[component]
fn SwitchDemo() -> Element {
    let mut updates = use_signal(|| false);
    rsx! {
        div {
            p { class: "muted", "The thumb holds still for reduced motion." }
            div { class: "element-row",
                Switch { checked: updates(), label: "Email me updates", onchange: move |on| updates.set(on) }
                Switch { checked: true, label: "Locked on", disabled: true }
            }
        }
    }
}

#[component]
fn CheckboxDemo() -> Element {
    let mut toppings = use_signal(|| [true, false]);
    rsx! {
        div {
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
        }
    }
}

#[component]
fn RadioGroupDemo() -> Element {
    let mut size = use_signal(|| "m".to_string());
    let mut turns = use_signal(|| 0usize);
    let mut options = vec![SelectOption::new("s", "Small"), SelectOption::new("m", "Medium"), SelectOption::new("l", "Large")];
    options.rotate_left(turns() % 3);
    rsx! {
        div { style: "display: grid; gap: var(--space-4); justify-items: start;",
            p { class: "muted", "Tab reaches the checked radio; the arrow keys move and check, and Home/End jump. The arrows follow the options when they change order." }
            RadioGroup {
                label: "Size",
                id: "size",
                options,
                value: size(),
                onchange: move |v| size.set(v),
            }
            Button { id: "rotate-sizes", onclick: move |_| turns += 1, "Move the first size to the end" }
        }
    }
}

#[component]
fn ProgressDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Fills to its value and reports it to screen readers. With no value it sweeps, and holds still for reduced motion." }
            div { style: "display: grid; gap: var(--space-4); max-width: 24rem;",
                Progress { value: 40.0, label: "Uploading" }
                Progress { value: 3.0, max: 4.0, label: "Step 3 of 4" }
                Progress { label: "Loading" }
            }
        }
    }
}

#[component]
fn SliderDemo() -> Element {
    let mut volume = use_signal(|| 40.0);
    rsx! {
        div {
            p { class: "muted", "A native range input named by its label. Arrow keys step, Home and End jump to the ends." }
            div { style: "display: grid; gap: var(--space-4); max-width: 24rem;",
                Slider { value: volume(), label: "Volume", step: 5.0, onchange: move |v| volume.set(v) }
                Slider { value: 70.0, label: "Locked", disabled: true }
            }
        }
    }
}

/// A sign-up form: Field's label, hint, required marker and error around each kind of control, and the
/// message flow of a failed submit (the error is announced and focus moves to the field).
#[component]
fn FieldDemo() -> Element {
    let mut email = use_signal(String::new);
    let mut nickname = use_signal(String::new);
    let mut about = use_signal(String::new);
    let mut role = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut done = use_signal(|| None::<String>);
    rsx! {
        div {
            p { class: "muted", "Sign up with an empty or malformed email: the error is announced, the field is marked invalid and focus returns to it." }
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
                    id: "role",
                    label: "Role",
                    control: FieldControl::Select,
                    options: vec![SelectOption::new("design", "Designer"), SelectOption::new("dev", "Developer"), SelectOption::new("lead", "Manager")],
                    placeholder: "Choose a role",
                    value: role(),
                    oninput: move |v: String| role.set(v),
                }
                Field {
                    id: "about",
                    label: "About you",
                    control: FieldControl::Textarea,
                    hint: "Optional.",
                    value: about(),
                    oninput: move |v: String| about.set(v),
                }
                Field { id: "plan", label: "Plan", value: "Free", disabled: true }
                div { class: "element-row",
                    Button { submit: true, variant: ButtonVariant::Primary, "Sign up" }
                    if let Some(address) = done() {
                        p { id: "form-done", class: "muted", role: "status", "Thanks, {address}." }
                    }
                }
            }
        }
    }
}

/// A grid that fits as many columns of labelled controls as the width allows, one on a phone.
const FORM_GRID: &str = "display: grid; gap: var(--space-4); align-items: start; grid-template-columns: repeat(auto-fill, minmax(min(100%, 14rem), 1fr));";

/// Input on its own: each type (the phone keyboard and autofill it brings), then the disabled and invalid states.
#[component]
fn InputDemo() -> Element {
    let mut name = use_signal(String::new);
    let types = [
        ("input-password", "Password", InputType::Password, "current-password"),
        ("input-search", "Search", InputType::Search, ""),
        ("input-number", "Quantity", InputType::Number, ""),
        ("input-tel", "Phone", InputType::Tel, "tel"),
        ("input-url", "Website", InputType::Url, "url"),
        ("input-email", "Email", InputType::Email, "email"),
    ];
    rsx! {
        div { style: "display: grid; gap: var(--space-6);",
            p { class: "muted", "The bare control, without Field: you lay out the label. Its type picks the phone keyboard and the browser's autofill." }
            div { style: FORM_GRID,
                div { class: "field",
                    label { class: "field-label", r#for: "input-name", "Name" }
                    Input { id: "input-name", value: name(), placeholder: "Ada Lovelace", oninput: move |v: String| name.set(v) }
                }
                for (id, label, kind, autocomplete) in types {
                    div { key: "{id}", class: "field",
                        label { class: "field-label", r#for: "{id}", "{label}" }
                        Input { id: id, input_type: kind, autocomplete: autocomplete, required: kind == InputType::Email }
                    }
                }
            }
            div { style: FORM_GRID,
                div { class: "field",
                    label { class: "field-label", r#for: "input-locked", "Disabled" }
                    Input { id: "input-locked", value: "Read only for now", disabled: true }
                }
                div { class: "field",
                    label { class: "field-label", r#for: "input-code", "Invalid" }
                    Input { id: "input-code", value: "AB-12", invalid: true, describedby: "input-code-error" }
                    p { class: "field-hint", id: "input-code-error", "Codes are four digits." }
                }
            }
        }
    }
}

/// The Textarea demo's character limit, which the page (not the Textarea) enforces.
const MESSAGE_LIMIT: usize = 280;

/// What the hidden live region says about the limit: only at 20 left and at none left, so it does not speak on
/// every keystroke. Past the limit the error message speaks instead.
fn limit_notice(count: usize) -> &'static str {
    match MESSAGE_LIMIT.checked_sub(count) {
        Some(0) => "No characters left.",
        Some(1..=20) => "20 characters or fewer left.",
        _ => "",
    }
}

/// Textarea on its own: a starting height from `rows`, a character limit the page keeps, and its states.
#[component]
fn TextareaDemo() -> Element {
    let mut message = use_signal(String::new);
    let mut summary = use_signal(String::new);
    let count = message().chars().count();
    let over = count > MESSAGE_LIMIT;
    let described = if over { "message-count message-error" } else { "message-count" };
    rsx! {
        div { style: "display: grid; gap: var(--space-6); max-width: 36rem;",
            p { class: "muted", "Rows set the starting height and the reader can drag it taller. The page keeps the count, says when 20 or no characters are left, and marks the message invalid past the limit." }
            div { class: "field",
                label { class: "field-label", r#for: "message", "Message" }
                Textarea {
                    id: "message",
                    rows: 6,
                    placeholder: "What would you like to tell us?",
                    value: message(),
                    invalid: over,
                    describedby: described,
                    oninput: move |v: String| message.set(v),
                }
                p { class: "field-hint", id: "message-count", "{count} of {MESSAGE_LIMIT} characters" }
                div { Button { id: "message-clear", disabled: count == 0, onclick: move |_| message.set(String::new()), "Clear" } }
                span { class: "sr-only", id: "message-limit", aria_live: "polite", "{limit_notice(count)}" }
                p { class: "field-error", id: "message-error", aria_live: "polite",
                    if over {
                        span { aria_hidden: "true", "!" }
                        span { "Keep it to {MESSAGE_LIMIT} characters." }
                    }
                }
            }
            div { style: FORM_GRID,
                div { class: "field",
                    label { class: "field-label", r#for: "summary", "Summary" }
                    Textarea { id: "summary", value: summary(), oninput: move |v: String| summary.set(v) }
                }
                div { class: "field",
                    label { class: "field-label", r#for: "archived", "Disabled" }
                    Textarea { id: "archived", value: "Closed in March.", disabled: true }
                }
                div { class: "field",
                    label { class: "field-label", r#for: "steps", "Invalid" }
                    Textarea { id: "steps", invalid: true, describedby: "steps-error" }
                    p { class: "field-hint", id: "steps-error", "Add the steps that lead to the bug." }
                }
            }
        }
    }
}

/// The custom Select: in a Field with a placeholder, a longer list to try type-ahead on, a toolbar one named
/// by `aria_label` with a leading mark, and a disabled one.
#[component]
fn SelectDemo() -> Element {
    let mut topic = use_signal(String::new);
    let mut city = use_signal(String::new);
    let mut sort = use_signal(|| "new".to_string());
    let cities = ["Amsterdam", "Berlin", "Bogotá", "Lagos", "Lima", "Lisbon", "London", "Osaka", "Oslo", "Seoul"]
        .map(|c| SelectOption::new(c.to_lowercase(), c))
        .to_vec();
    rsx! {
        div { style: "display: grid; gap: var(--space-6); max-width: 36rem;",
            p { class: "muted", "Drawn from the tokens, the same in every browser; on a phone the open list is a sheet at the bottom of the screen." }
            Field {
                id: "topic",
                label: "Topic",
                control: FieldControl::Select,
                options: vec![SelectOption::new("question", "A question"), SelectOption::new("bug", "A bug"), SelectOption::new("idea", "An idea")],
                placeholder: "Choose a topic",
                hint: "Arrows, Home and End move, Enter or Space chooses, Escape closes, and typing jumps to a label.",
                value: topic(),
                oninput: move |v: String| topic.set(v),
            }
            div { style: FORM_GRID,
                div { class: "field",
                    label { class: "field-label", r#for: "city", "City" }
                    Select { id: "city", name: "city", options: cities, placeholder: "Choose a city", value: city(), oninput: move |v: String| city.set(v) }
                    p { class: "field-hint", "Typed quickly, \u{201c}li\u{201d} reaches Lima and \u{201c}lis\u{201d} Lisbon; \u{201c}l\u{201d} again and again steps through the L cities." }
                }
                div { class: "field",
                    label { class: "field-label", r#for: "region", "Region" }
                    Select { id: "region", options: vec![SelectOption::new("eu", "Europe"), SelectOption::new("us", "Americas")], value: "eu", disabled: true }
                }
            }
            div { class: "element-row",
                span { class: "muted", "In a toolbar:" }
                Select {
                    aria_label: "Sort by",
                    leading: rsx! { span { aria_hidden: "true", "\u{2195}" } },
                    options: vec![SelectOption::new("new", "Newest first"), SelectOption::new("old", "Oldest first"), SelectOption::new("name", "By name")],
                    value: sort(),
                    oninput: move |v: String| sort.set(v),
                }
            }
        }
    }
}

#[component]
fn InputGroupDemo() -> Element {
    let mut site = use_signal(String::new);
    rsx! {
        div {
            p { class: "muted", "The border lights up while anything inside has focus; a button keeps its own tab stop and its 44px target." }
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
        }
    }
}

#[component]
fn OtpInputDemo() -> Element {
    let mut otp = use_signal(String::new);
    let mut otp_done = use_signal(|| None::<String>);
    rsx! {
        div {
            p { class: "muted", "One 44px box per digit. Typing moves on, Backspace steps back, the arrow keys move between boxes, and a pasted or autofilled code fills them all." }
            div { class: "field",
                label { class: "field-label", r#for: "otp-0", "Verification code" }
                OtpInput { id: "otp", label: "Verification code", value: otp(), onchange: move |c| otp.set(c), oncomplete: move |c| otp_done.set(Some(c)) }
                if let Some(code) = otp_done() {
                    p { class: "field-hint", role: "status", "Checking {code}…" }
                }
            }
        }
    }
}

/// The hero, with pickers for its layout (buttons, stats, logos or an email capture), media placement,
/// image, background, alignment, size and text width. Each layout also has its own page with the component alone.
#[component]
fn HeroDemo() -> Element {
    let mut hero_layout = use_signal(|| HeroLayout::Buttons);
    let mut hero_place = use_signal(|| HeroMedia::End);
    let mut hero_picture = use_signal(|| HeroPicture::Block);
    let mut hero_order = use_signal(|| None::<bool>);
    let mut hero_frame = use_signal(|| true);
    let mut hero_bg = use_signal(|| HeroBackground::Mesh);
    let mut hero_align = use_signal(|| HeroAlign::Start);
    let mut hero_size = use_signal(|| HeroSize::Medium);
    let mut hero_width = use_signal(|| HeroWidth::Full);
    let (image, ratio) = match hero_picture() {
        HeroPicture::Block => (None, HeroRatio::Auto),
        // Behind the text the image is decoration; beside or around it, it is described.
        HeroPicture::Image(ratio) if hero_place() == HeroMedia::Background => (Some(HeroImage::decorative(HERO_IMAGE.to_string())), ratio),
        HeroPicture::Image(ratio) => (Some(HeroImage::new(HERO_IMAGE.to_string(), "An abstract landscape: a low sun over two hills")), ratio),
    };
    rsx! {
        div {
            p { class: "muted", "The hero stacks on a phone. From tablet up its media sits to the left or right of the text, above or below it, or behind it under a scrim; None leaves the text alone. The media is a block or an image cropped to a ratio, framed or plain, and comes before or after the text in the reading order (how it stacks on a phone). This one is an h2 because the page already has an h1. Pick a background (media behind the text takes its place): each is drawn from the palette tokens, so the text stays readable in every palette. Then line the text up, size the hero and cap the width of its text." }
            div { class: "element-row", role: "group", aria_label: "Hero layout",
                for (l, label) in HERO_LAYOUTS {
                    Button {
                        size: ButtonSize::Small,
                        variant: if hero_layout() == l { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        onclick: move |_| hero_layout.set(l),
                        "{label}"
                    }
                }
            }
            div { class: "element-row", role: "group", aria_label: "Hero media placement",
                for (p, label) in HERO_PLACEMENTS {
                    Button {
                        size: ButtonSize::Small,
                        variant: if hero_place() == p { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        onclick: move |_| hero_place.set(p),
                        "{label}"
                    }
                }
            }
            div { class: "element-row", role: "group", aria_label: "Hero image",
                for (p, label) in HERO_PICTURES {
                    Button {
                        size: ButtonSize::Small,
                        variant: if hero_picture() == p { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        onclick: move |_| hero_picture.set(p),
                        "{label}"
                    }
                }
            }
            div { class: "element-row", role: "group", aria_label: "Hero media order",
                for (o, label) in HERO_ORDERS {
                    Button {
                        size: ButtonSize::Small,
                        variant: if hero_order() == o { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        onclick: move |_| hero_order.set(o),
                        "{label}"
                    }
                }
            }
            div { class: "element-row", role: "group", aria_label: "Hero media frame",
                for (f, label) in HERO_FRAMES {
                    Button {
                        size: ButtonSize::Small,
                        variant: if hero_frame() == f { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                        onclick: move |_| hero_frame.set(f),
                        "{label}"
                    }
                }
            }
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
            actions: match hero_layout() {
                HeroLayout::Email => rsx! { EmailCapture { id: "hero-email", button: "Join" } },
                _ => rsx! {
                    Button { variant: ButtonVariant::Primary, "Get started" }
                    Button { "Learn more" }
                },
            },
            media: rsx! { div { class: "demo-image", role: "img", aria_label: "A placeholder for product media" } },
            media_position: hero_place(),
            media_image: image,
            media_ratio: ratio,
            media_frame: hero_frame(),
            media_first: hero_order(),
            footer: match hero_layout() {
                HeroLayout::Stats => rsx! {
                    HeroStats {
                        items: vec![
                            HeroStat::counting(12500, "teams").suffix("+"),
                            HeroStat::new("99.9%", "uptime"),
                            HeroStat::counting(48, "countries"),
                            HeroStat::new("4.9/5", "average rating"),
                        ],
                    }
                },
                HeroLayout::Logos => rsx! {
                    LogoStrip {
                        logos: ["Kestrel", "Brightfold", "Quillon", "Aldermoor", "Velloway", "Saltmarsh"].map(LogoItem::new).to_vec(),
                    }
                },
                _ => rsx! {},
            },
        }
    }
}

/// HeroStats alone, on a surface band like the one a hero's footer sits on.
#[component]
fn HeroStatsDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "A named list of figures on a tinted glass surface. The counting ones run up as they scroll into view, and jump straight to the final number for reduced motion." }
            div { class: "demo-frame",
                div { class: "section section--surface",
                    div { class: "container",
                        HeroStats {
                            items: vec![
                                HeroStat::counting(12500, "teams").suffix("+"),
                                HeroStat::counting(48, "countries"),
                                HeroStat::new("99.9%", "uptime"),
                            ],
                        }
                    }
                }
            }
        }
    }
}

/// LogoStrip alone: wordmarks, one of them linked.
#[component]
fn LogoStripDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Muted and monochrome until hovered or focused. Tab to the linked one to light it up." }
            LogoStrip {
                id: "logos-demo",
                logos: vec![
                    LogoItem::new("Kestrel"),
                    LogoItem::new("Brightfold"),
                    LogoItem::new("Quillon").href("#main"),
                    LogoItem::new("Aldermoor"),
                    LogoItem::new("Velloway"),
                ],
            }
        }
    }
}

/// EmailCapture alone, with a line showing what `onsubmit` has received.
#[component]
fn EmailCaptureDemo() -> Element {
    let mut sent = use_signal(Vec::<String>::new);
    rsx! {
        div { class: "demo-form",
            p { class: "muted", "Submit it empty, then with a malformed address, then with a real one: each problem is announced, and only the valid address reaches onsubmit." }
            EmailCapture { id: "newsletter", button: "Join", onsubmit: move |email: String| sent.push(email) }
            p { class: "muted", id: "newsletter-sent",
                match sent.read().last() {
                    Some(last) => rsx! { "onsubmit received {last} ({sent.read().len()} in all)." },
                    None => rsx! { "onsubmit has not been called yet." },
                }
            }
        }
    }
}

/// Cards: plain, highlighted and with a glow.
#[component]
fn CardsDemo() -> Element {
    rsx! {
        div {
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
        }
    }
}

/// Page sections in each tone.
#[component]
fn SectionsDemo() -> Element {
    rsx! {
        div {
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
        }
    }
}

/// The three Nav variants other than the plain bar (the gallery's own header), each in a frame.
#[component]
fn NavDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "The header above is the plain bar. Narrow the window and each of these becomes its brand, its actions and a menu button." }
            p { class: "nav-demo-caption", "Centered: the brand in the middle, the links split either side, the actions in a column of their own" }
            p { class: "muted nav-demo-note", "Tab follows the page order, not the picture: the brand, the links before it, the links after it, then the actions." }
            div { class: "demo-frame",
                Nav {
                    label: "Example navigation",
                    variant: NavVariant::Centered,
                    brand: rsx! { span { class: "brand", "Brand" } },
                    actions: rsx! { Button { size: ButtonSize::Small, variant: ButtonVariant::Ghost, "Sign in" } },
                    end_links: rsx! {
                        li { a { class: "link-draw", href: "#main", "About" } }
                        li { a { class: "link-draw", href: "#main", "Blog" } }
                    },
                    li { a { class: "link-draw", href: "#main", "Docs" } }
                    li { a { class: "link-draw", href: "#main", "Pricing" } }
                }
            }
            p { class: "nav-demo-caption", "Floating: a raised pill, clear of the edges" }
            div { class: "demo-frame nav-demo-stage",
                Nav {
                    label: "Floating example",
                    variant: NavVariant::Floating,
                    brand: rsx! { span { class: "brand", "Studio" } },
                    actions: rsx! { Button { size: ButtonSize::Small, variant: ButtonVariant::Secondary, "Log in" } },
                    li { a { class: "link-draw", href: "#main", "Work" } }
                    li { a { class: "link-draw", href: "#main", "Services" } }
                    li { a { class: "link-draw", href: "#main", "Contact" } }
                }
            }
            p { class: "nav-demo-caption", "Minimal: a strong rule, an accent bar under the current link and a call to action" }
            div { class: "demo-frame",
                Nav {
                    label: "Minimal example",
                    variant: NavVariant::Minimal,
                    brand: rsx! { span { class: "brand", "Ledger" } },
                    actions: rsx! { Button { size: ButtonSize::Small, variant: ButtonVariant::Primary, "Get started" } },
                    li { a { href: "#main", aria_current: "page", "Product" } }
                    li { a { href: "#main", "Customers" } }
                    li { a { href: "#main", "Pricing" } }
                }
            }
        }
    }
}

/// A Footer in a frame.
#[component]
fn FooterDemo() -> Element {
    rsx! {
        div {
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
        }
    }
}

/// An empty state with an action.
#[component]
fn EmptyStateDemo() -> Element {
    rsx! {
        div {
            EmptyState {
                icon: rsx! { "📭" },
                title: "No messages yet",
                level: 3,
                action: rsx! { Button { variant: ButtonVariant::Primary, "Write one" } },
                "When someone writes to you, it shows up here."
            }
        }
    }
}

/// Every alert tone, and one that closes.
#[component]
fn AlertDemo() -> Element {
    let mut alert_shown = use_signal(|| true);
    rsx! {
        div {
            p { class: "muted", "Info and success are polite; warning and danger interrupt. The close button is a 44px target." }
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
        }
    }
}

/// A breadcrumb that folds its middle.
#[component]
fn BreadcrumbDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "The last item is the current page; a long trail folds its middle behind a button." }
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
        }
    }
}

/// One avatar in its three sizes, then a picture beside the initials it falls back to.
#[component]
fn AvatarDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Small, medium (the default) and large." }
            div { class: "element-row",
                Avatar { name: "Alan Turing", size: AvatarSize::Small }
                Avatar { name: "Alan Turing" }
                Avatar { name: "Alan Turing", size: AvatarSize::Large }
            }
            h2 { class: "element-subtitle", "Picture or initials" }
            p { class: "muted", "The name is the picture's alt text. With no picture, or one that fails to load, the initials show and are read as the full name." }
            div { class: "element-row",
                Avatar { name: "Ada Lovelace", src: HERO_IMAGE.to_string(), size: AvatarSize::Large }
                Avatar { name: "Ada Lovelace", size: AvatarSize::Large }
            }
        }
    }
}

/// The people in the AvatarGroup demo: more than any of its limits, so each group has a count.
const TEAM: [&str; 6] = ["Grace Hopper", "Edsger Dijkstra", "Barbara Liskov", "Donald Knuth", "Margaret Hamilton", "Ken Thompson"];

/// Overlapping stacks: a +N count past `max`, everyone with no max, and the small and large sizes.
#[component]
fn AvatarGroupDemo() -> Element {
    let people = TEAM.map(AvatarPerson::new).to_vec();
    let pair = vec![AvatarPerson::new("Grace Hopper").with_src(HERO_IMAGE.to_string()), AvatarPerson::new("Ken Thompson")];
    rsx! {
        div {
            p { class: "muted", "Six reviewers with a limit of three: the rest are one more circle, read out as \"3 more\"." }
            div { class: "element-row",
                AvatarGroup { people: people.clone(), max: 3, label: "Reviewers" }
                AvatarGroup { people: pair }
            }
            h2 { class: "element-subtitle", "Sizes" }
            div { class: "element-row",
                AvatarGroup { people: people.clone(), max: 4, size: AvatarSize::Small, label: "Small" }
                AvatarGroup { people, max: 2, size: AvatarSize::Large, label: "Large" }
            }
        }
    }
}

/// Single toggles: one up, one pressed, one disabled, then one whose state the page owns.
#[component]
fn ToggleDemo() -> Element {
    let mut bold = use_signal(|| false);
    let mut italic = use_signal(|| true);
    let mut pinned = use_signal(|| true);
    rsx! {
        div {
            p { class: "muted", "A native button with aria-pressed. Space or Enter presses it, and again lets it up." }
            div { class: "element-row",
                Toggle { pressed: bold(), onchange: move |on| bold.set(on), "Bold" }
                Toggle { pressed: italic(), onchange: move |on| italic.set(on), "Italic" }
                Toggle { pressed: false, disabled: true, "Disabled" }
            }
            h2 { class: "element-subtitle", "Controlled" }
            p { class: "muted", "The page owns the state, so other controls can read and set it." }
            div { class: "element-row",
                Toggle { pressed: pinned(), label: "Pin", onchange: move |on| pinned.set(on), "📌" }
                span { id: "pin-state", class: "muted", aria_live: "polite", if pinned() { "Pinned" } else { "Not pinned" } }
                Button { size: ButtonSize::Small, variant: ButtonVariant::Secondary, onclick: move |_| pinned.set(false), "Unpin" }
            }
        }
    }
}

/// What a toggle group has pressed, for the line under it.
fn pressed_list(values: &[String]) -> String {
    if values.is_empty() { "nothing".into() } else { values.join(", ") }
}

/// A group that presses one at a time and a group that presses any number.
#[component]
fn ToggleGroupDemo() -> Element {
    let mut align = use_signal(|| vec!["left".to_string()]);
    let mut styles = use_signal(|| vec!["bold".to_string()]);
    rsx! {
        div {
            p { class: "muted", "Tab reaches the group once; the arrow keys move between its toggles, and Space or Enter presses one." }
            h2 { class: "element-subtitle", "One at a time" }
            div { class: "element-row",
                ToggleGroup {
                    label: "Alignment",
                    options: vec![SelectOption::new("left", "Left"), SelectOption::new("center", "Center"), SelectOption::new("right", "Right")],
                    value: align(),
                    onchange: move |v| align.set(v),
                }
                span { class: "muted", "Pressed: {pressed_list(&align())}" }
            }
            h2 { class: "element-subtitle", "Several at once" }
            div { class: "element-row",
                ToggleGroup {
                    label: "Text style",
                    multiple: true,
                    options: vec![SelectOption::new("bold", "Bold"), SelectOption::new("italic", "Italic"), SelectOption::new("underline", "Underline")],
                    value: styles(),
                    onchange: move |v| styles.set(v),
                }
                span { class: "muted", "Pressed: {pressed_list(&styles())}" }
            }
        }
    }
}

/// An attached and a vertical button group.
#[component]
fn ButtonGroupDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Attached buttons share their borders; each stays a 44px target and its own tab stop." }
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
        }
    }
}

/// Pagination on page 4 of 12.
#[component]
fn PaginationDemo() -> Element {
    let mut results_page = use_signal(|| 4);
    rsx! {
        div {
            Pagination { page: results_page(), total: 12, label: "Results pages", onchange: move |p| results_page.set(p) }
        }
    }
}

/// A vertical and a horizontal scroll area.
#[component]
fn ScrollAreaDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Tab to it and the arrow keys scroll it." }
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
        }
    }
}

/// A table with a selected and a disabled row.
#[component]
fn TableDemo() -> Element {
    let mut invoice = use_signal(|| "INV-002".to_string());
    rsx! {
        div {
            p { class: "muted", "It scrolls in a region named by its caption. Rows are 44px, and with onselect each enabled row is a tab stop that Enter or Space picks." }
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
        }
    }
}

/// Two tooltips, one placed below.
#[component]
fn TooltipDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "It hides as soon as you leave. The trigger is described by it, so a screen reader reads both." }
            div { style: "display: flex; flex-wrap: wrap; gap: var(--space-4); padding-block: var(--space-8);",
                Tooltip { content: "Copy the link to this page", id: "copy-tip-demo",
                    Button { variant: ButtonVariant::Secondary, "Copy link" }
                }
                Tooltip { content: "Opens in a new tab", placement: TooltipPlacement::Bottom, delay_ms: 600,
                    Button { variant: ButtonVariant::Ghost, href: "https://dioxuslabs.com", "Dioxus" }
                }
            }
        }
    }
}

/// Two code blocks.
#[component]
fn CodeBlockDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "After a copy the button reads Copied for two seconds and a screen reader hears it; the code itself is a tab stop, so the arrow keys scroll a long line." }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
                CodeBlock { language: "Rust", code: "fn main() {{\n    println!(\"Hello from Atelier\");\n}}" }
                CodeBlock { language: "Shell", label: "Install command", code: "cargo add atelier-ui" }
            }
        }
    }
}

/// The two roles, then a reply with every part: author, avatar, time and actions.
#[component]
fn MessageDemo() -> Element {
    let mut done = use_signal(|| None::<&'static str>);
    rsx! {
        div {
            p { class: "muted", "Yours sit at the end and replies at the start. Each is an article named by its author, or by You and Assistant when there is none." }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
                Message { "Can you summarise this thread?" }
                Message { role: MessageRole::Assistant, "Of course. Give me a moment to read it." }
            }
            h2 { class: "element-subtitle", "Every part" }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem;",
                Message { time: "09:40", datetime: "2026-11-11T09:40", "Who agreed to ship on Friday?" }
                Message { role: MessageRole::Assistant, author: "Atelier", avatar: "", time: "09:41", datetime: "2026-11-11T09:41",
                    actions_label: "Reply actions",
                    actions: rsx! {
                        for action in ["Copy", "Retry", "Share"] {
                            Button { key: "{action}", variant: ButtonVariant::Ghost, size: ButtonSize::Small, onclick: move |_| done.set(Some(action)), "{action}" }
                        }
                    },
                    "Three people agreed to ship on Friday; one asked for more tests first."
                }
                p { class: "field-hint", role: "status",
                    if let Some(action) = done() { "Pressed {action}." } else { "The actions are a named group of 44px buttons." }
                }
            }
        }
    }
}

/// Both tones on their own, placed at each side by the page, and a bubble with richer content.
#[component]
fn BubbleDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Just the box, with no author, time or actions around it. It has no alignment of its own, so the page places it." }
            div { class: "element-row", style: "align-items: flex-start;",
                Bubble { role: MessageRole::User, "In the accent, for the person" }
                Bubble { role: MessageRole::Assistant, "On the surface, for the reply" }
            }
            h2 { class: "element-subtitle", "Placed at each side" }
            div { style: "display: grid; gap: var(--space-2); max-width: 40rem;",
                div { style: "justify-self: end; max-width: 80%;", Bubble { role: MessageRole::User, "Is the release still on for Friday?" } }
                div { style: "justify-self: start; max-width: 80%;", Bubble { role: MessageRole::Assistant, "Yes. The last two fixes landed this morning." } }
                div { style: "justify-self: end; max-width: 80%;", Bubble { role: MessageRole::User, "Great, thanks." } }
            }
            h2 { class: "element-subtitle", "Richer content" }
            div { style: "max-width: 40rem;",
                Bubble { role: MessageRole::Assistant,
                    p { "Two things are left before the release:" }
                    ul {
                        li { "write the release notes" }
                        li { "tag the version" }
                    }
                }
            }
        }
    }
}

/// A prompt input that adds what you send above it.
#[component]
fn PromptInputDemo() -> Element {
    let mut draft = use_signal(String::new);
    let mut sent = use_signal(Vec::<String>::new);
    rsx! {
        div {
            p { class: "muted", "Enter while an input method is composing only confirms the word. Blank text is never sent; the send button is a 44px target." }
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
        }
    }
}

/// A wrapping and a scrolling row of prompts, the last one picked, and a switch that disables both rows.
#[component]
fn SuggestionsDemo() -> Element {
    let mut sent = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    rsx! {
        div {
            p { class: "muted", "Use them for ideas under an empty chat. The first row wraps onto more lines on a phone; the second keeps to one line and scrolls sideways." }
            Switch { checked: busy(), label: "A reply is on its way", onchange: move |on| busy.set(on) }
            div { style: "display: grid; gap: var(--space-4); max-width: 40rem; margin-top: var(--space-4);",
                Suggestions {
                    label: "Try asking",
                    items: vec!["Summarise this thread".into(), "Draft a reply".into(), "List the open questions".into()],
                    disabled: busy(),
                    onselect: move |s| sent.set(Some(s)),
                }
                Suggestions {
                    label: "More prompts",
                    scroll: true,
                    items: vec!["Plan a trip to Lisbon".into(), "Write a haiku about rain".into(), "Compare two laptops".into()],
                    disabled: busy(),
                    onselect: move |s| sent.set(Some(s)),
                }
                p { class: "field-hint", role: "status",
                    if let Some(s) = sent() { "Sent: {s}" } else { "Pick a prompt." }
                }
            }
        }
    }
}

/// One chip on its own, as a follow-up under an answer: ready, and disabled while a reply is on its way.
#[component]
fn SuggestionDemo() -> Element {
    let mut sent = use_signal(|| 0u32);
    rsx! {
        div {
            p { class: "muted", "A native button: Tab reaches it, and Enter or Space sends its text." }
            div { class: "element-row",
                Suggestion { text: "Explain this error", onselect: move |_: String| sent += 1 }
                Suggestion { text: "Waiting for a reply", disabled: true }
            }
            p { class: "field-hint", role: "status", style: "margin-top: var(--space-4);", "Sent {sent} times" }
        }
    }
}

/// A streaming reasoning block with a button to finish it, and one already done.
#[component]
fn ReasoningDemo() -> Element {
    let mut thinking = use_signal(|| true);
    rsx! {
        div {
            p { class: "muted", "If you open or close it yourself, it stays that way. The toggle is a native button with a 44px target." }
            div { class: "element-row",
                Button { size: ButtonSize::Small, variant: ButtonVariant::Secondary, onclick: move |_| thinking.toggle(),
                    if thinking() { "Finish streaming" } else { "Stream again" }
                }
            }
            div { class: "demo-reasoning",
                Reasoning { streaming: thinking(), "Reading the thread, then counting who agreed to ship on Friday." }
                Reasoning { "This one finished earlier, so it starts closed." }
            }
        }
    }
}

/// The files the attachments demo starts with: one long name, so the list shows a chip cut short.
const ATTACHMENTS_FILES: [(&str, u64); 6] = [
    ("report.pdf", 1_258_291),
    ("photo.svg", 48_230),
    ("site.zip", 73_400_320),
    ("notes.txt", 2_048),
    ("budget.xlsx", 5_242_880),
    ("draft-for-the-quarterly-review-meeting.docx", 102_400),
];

/// After a render, focuses the remove button at `index` among `#{list} .attachment-remove` (or the last one), or
/// the element with id `fallback` when there is none, so focus is not lost with the control that was pressed.
fn focus_after_render(list: &str, index: usize, fallback: &str) {
    document::eval(&format!(
        "requestAnimationFrame(() => {{ const b = document.querySelectorAll('#{list} .attachment-remove'); \
         const t = b[Math.min({index}, b.length - 1)] || document.getElementById('{fallback}'); if (t) t.focus(); }})"
    ));
}

/// A list of removable file chips that wraps, with a count above it and a way to put the files back.
#[component]
fn AttachmentsDemo() -> Element {
    let mut files = use_signal(|| ATTACHMENTS_FILES.to_vec());
    // The chip to focus once the list has re-rendered: the one after a removed chip, or the first after a restore.
    let mut refocus = use_signal(|| None::<usize>);
    use_effect(move || {
        if let Some(i) = refocus() {
            focus_after_render("attachments-files", i, "attachments-restore");
            refocus.set(None);
        }
    });
    let total: u64 = files().iter().map(|(_, size)| size).sum();
    let count = match files().len() {
        0 => "Nothing attached".to_string(),
        1 => format!("1 file, {}", format_size(total)),
        n => format!("{n} files, {}", format_size(total)),
    };
    rsx! {
        div {
            p { class: "muted", "The chips wrap onto new lines and a long name is cut short. Remove one to see the list close up; the count is the page's own." }
            div { class: "element-row", style: "justify-content: space-between;",
                p { class: "field-hint", id: "attachments-count", role: "status", style: "margin: 0;", "{count}" }
                // Disabling it takes focus with it, so the first chip takes focus after a restore.
                Button { id: "attachments-restore", variant: ButtonVariant::Secondary, size: ButtonSize::Small, disabled: files().len() == ATTACHMENTS_FILES.len(),
                    onclick: move |_| { files.set(ATTACHMENTS_FILES.to_vec()); refocus.set(Some(0)); }, "Put them back"
                }
            }
            div { id: "attachments-files", style: "max-width: 40rem;",
                Attachments { label: "Files to send",
                    for (i, (name, size)) in files().into_iter().enumerate() {
                        Attachment {
                            key: "{name}",
                            name,
                            size,
                            preview: name.ends_with(".svg").then(|| PREVIEW_SVG.to_string()),
                            onremove: move |_| { files.write().remove(i); refocus.set(Some(i)); },
                        }
                    }
                }
            }
        }
    }
}

/// One chip of each kind, then a chip with its kind set, and one without a remove button.
#[component]
fn AttachmentDemo() -> Element {
    let mut removed = use_signal(|| false);
    // Focus follows the swap: to the button that brings the chip back, then to the chip's remove button again.
    let mut moved = use_signal(|| false);
    use_effect(move || {
        if moved() {
            focus_after_render("attachment-removable", 0, "attachment-restore");
            moved.set(false);
        }
    });
    let kinds = [
        ("notes", 812u64),
        ("photo.svg", 48_230),
        ("brief.pdf", 1_258_291),
        ("interview.mp3", 4_299_161),
        ("clip.mp4", 73_400_320),
        ("site.zip", 3_145_728),
    ];
    rsx! {
        div {
            p { class: "muted", "The kind comes from the extension and is written in words beside the size; an image can show a preview instead of its icon." }
            div { style: "display: grid; gap: var(--space-2); justify-items: start; max-width: 100%;",
                for (name, size) in kinds {
                    Attachment { key: "{name}", name, size, preview: name.ends_with(".svg").then(|| PREVIEW_SVG.to_string()) }
                }
            }
            h2 { class: "element-subtitle", "Kind set and remove" }
            div { id: "attachment-removable", style: "display: grid; gap: var(--space-2); justify-items: start; max-width: 100%;",
                Attachment { name: "readme", kind: AttachmentKind::Document }
                if removed() {
                    Button { id: "attachment-restore", variant: ButtonVariant::Secondary, size: ButtonSize::Small,
                        onclick: move |_| { removed.set(false); moved.set(true); }, "Attach brief.pdf again"
                    }
                } else {
                    Attachment { name: "brief.pdf", size: 1_258_291, onremove: move |_| { removed.set(true); moved.set(true); } }
                }
            }
        }
    }
}

/// Citations in running text: two links that open their card on hover or focus, and one with no link.
#[component]
fn InlineCitationDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Hover a number or move focus to it to open its card; Escape closes it. On a phone the card is a sheet at the foot of the screen." }
            // A line may break on either side of a citation (an inline block), which left a comma or the number
            // alone at the start of a line, so each number is held to its word and punctuation. The card inherits
            // the nowrap; these titles and links are short enough to fit it at any width.
            p { style: "max-width: 40rem;",
                "Dioxus renders the same components on the web, the desktop and the "
                span { style: "white-space: nowrap;",
                    "server"
                    InlineCitation { index: 1, title: "Dioxus guide", href: "https://dioxuslabs.com/learn", id: "cite-1" }
                    ","
                }
                " and every colour here comes from the theme "
                span { style: "white-space: nowrap;",
                    "tokens"
                    InlineCitation { index: 2, title: "Atelier tokens", href: "/foundations/theme-provider", id: "cite-2" }
                    "."
                }
            }
            p { style: "max-width: 40rem;",
                "A source with no link, such as a printed book, is a button, and its card shows only the "
                span { style: "white-space: nowrap;",
                    "title"
                    InlineCitation { index: 3, title: "A printed style guide", id: "cite-3" }
                    "."
                }
            }
        }
    }
}

/// A references list with every kind of entry, and a sources footer under a short answer.
#[component]
fn SourcesDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "An ordered list whose numbers match the citations. Only http, https and relative links are written, and a new tab is announced." }
            div { style: "max-width: 40rem;",
                Sources {
                    id: "references",
                    label: "References",
                    items: vec![
                        Source::new("Dioxus guide", "https://dioxuslabs.com/learn"),
                        Source::new("Atelier tokens", "/foundations/theme-provider"),
                        Source::unlinked("A printed style guide"),
                        Source::new("A link that is not written", "javascript:alert(1)"),
                    ],
                }
            }
            h2 { class: "element-subtitle", "Under an answer" }
            div { class: "card", style: "display: grid; gap: var(--space-3); max-width: 40rem;",
                p { style: "margin: 0;", "Signals hold state, and a component reads them to update when they change [1]. Effects run after the render [2]." }
                Sources {
                    id: "answer-sources",
                    items: vec![
                        Source::new("Reactivity in Dioxus", "https://dioxuslabs.com/learn/0.7/essentials/basics/reactivity"),
                        Source::new("Effects", "https://dioxuslabs.com/learn/0.7/essentials/basics/effects"),
                    ],
                }
            }
        }
    }
}

/// A caret, a pulse, and a finished reply with no marker.
#[component]
fn StreamingDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "The marker is hidden from screen readers, with a polite status that says Typing. Under reduced motion it stops blinking but stays shown." }
            div { style: "display: grid; gap: var(--space-3); max-width: 40rem;",
                p { Streaming { active: true, "Three people agreed to ship on" } }
                p { Streaming { active: true, style: StreamingMarker::Pulse, label: "Writing", "Drafting the summary" } }
                p { Streaming { "This reply has finished, so the marker is gone." } }
            }
        }
    }
}

/// A running, a done and a failed tool call.
#[component]
fn ToolCallDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "The state shows as text and an icon, not colour alone; the header is a native button with a 44px target." }
            div { style: "display: grid; gap: var(--space-3); max-width: 40rem;",
                ToolCall { name: "search_docs", input: "{{ \"query\": \"signals\" }}" }
                ToolCall { name: "read_file", state: ToolCallState::Done, input: "src/main.rs", output: "fn main() {{ launch(app); }}", open: Some(true) }
                ToolCall { name: "run_tests", state: ToolCallState::Failed, input: "cargo test", output: "1 test failed" }
            }
        }
    }
}

/// A toast region with buttons that push toasts into it.
#[component]
fn ToastRegionDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "It sits in a corner and shows up to three toasts at once. The action and dismiss buttons are 44px targets." }
            ToastRegion { label: "Notifications", ToastDemo {} }
        }
    }
}

/// A pinned transcript with a button that adds replies.
#[component]
fn MessageScrollerDemo() -> Element {
    let mut replies = use_signal(|| 8usize);
    rsx! {
        div {
            p { class: "muted", "Scroll up and a 44px Jump to latest button appears; under reduced motion the jump is instant. Add replies to watch it follow." }
            div { style: "display: grid; gap: var(--space-3); max-width: 40rem;",
                MessageScroller { id: "transcript", label: "Conversation", max_height: "16rem",
                    for i in 0..replies() {
                        Message { key: "{i}", role: if i % 2 == 0 { MessageRole::User } else { MessageRole::Assistant }, "Message {i + 1} in a long conversation." }
                    }
                }
                div { Button { variant: ButtonVariant::Secondary, onclick: move |_| replies += 1, "Add a reply" } }
            }
        }
    }
}

/// Two popovers, one placed above.
#[component]
fn PopoverDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Focus moves in when it opens, and Escape puts it back on the button. It flips to the other side when there is no room." }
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
        }
    }
}

/// A small decorative line icon for the menu's link cards.
fn menu_icon(d: &'static str) -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            path { d }
        }
    }
}

/// One menu of the style demo: two triggers with panels and a plain, current link. All three share it, so only the
/// style differs.
fn styled_menu(id: &'static str, label: &'static str, variant: NavigationMenuStyle) -> Element {
    rsx! {
        NavigationMenu { id, label, variant,
            NavigationTrigger { label: "Components",
                NavigationPanel {
                    featured: rsx! {
                        p { class: "navigation-menu-group-title", "New" }
                        p { strong { "Popover and Drawer" } }
                        p { class: "muted", "Anchored panels and edge sheets, keyboard ready." }
                        a { href: "/elements/popover", "See what is new" }
                    },
                    div { class: "navigation-menu-group",
                        p { class: "navigation-menu-group-title", "Inputs" }
                        NavigationLinkCard { href: "/elements/button", title: "Button", description: "Actions in three variants", icon: menu_icon("M4 8h16v8H4zM8 12h8") }
                        NavigationLinkCard { href: "/elements/field", title: "Field", description: "Labels, hints and errors", icon: menu_icon("M4 6h16M4 12h10M4 18h7") }
                    }
                    div { class: "navigation-menu-group",
                        p { class: "navigation-menu-group-title", "Feedback" }
                        NavigationLinkCard { href: "/elements/alert", title: "Alert", description: "Inline status messages", icon: menu_icon("M12 4l9 16H3zM12 10v4M12 17v.5") }
                        NavigationLinkCard { href: "/elements/toast-region", title: "Toast", description: "Notes that go by themselves", icon: menu_icon("M5 5h14v10H9l-4 4z") }
                    }
                }
            }
            NavigationTrigger { label: "Guides",
                NavigationPanel {
                    div { class: "navigation-menu-group",
                        NavigationLinkCard { href: "/foundations/theme-provider", title: "Theming", description: "Light, dark and seven palettes" }
                        NavigationLinkCard { href: "/motion/reveal", title: "Motion", description: "Reveals that respect reduced motion" }
                    }
                }
            }
            NavigationItem { href: "/elements/navigation-menu", current: true, "Overview" }
        }
    }
}

/// The same menu in the underline, pill and segmented styles.
#[component]
fn NavigationMenuDemo() -> Element {
    rsx! {
        div { class: "nav-demo-stack nav-demo-room nav-demo-room--menus", "data-navigation-bounds": "true",
            p { class: "muted", "Rest the pointer on a trigger, click it, or focus it and press Enter or the down arrow. Escape returns to the trigger; the arrows move along the row. Below 48rem each becomes a list that opens in place." }
            p { class: "nav-demo-caption", "Underline: an accent bar under the current link" }
            {styled_menu("site-menu", "Example menu", NavigationMenuStyle::Underline)}
            p { class: "nav-demo-caption", "Pill: the current link filled with the accent" }
            {styled_menu("pill-menu", "Example pill menu", NavigationMenuStyle::Pill)}
            p { class: "nav-demo-caption", "Segmented: the current link a raised tile" }
            {styled_menu("boxed-menu", "Example segmented menu", NavigationMenuStyle::Segmented)}
        }
    }
}

/// Top-level links in their states: current, with an icon, with a badge.
#[component]
fn NavigationItemDemo() -> Element {
    rsx! {
        div { class: "nav-demo-stack",
            p { class: "muted", "The current link is filled and bold; with a pointer, the others light up under it. An icon leads a link and a badge follows it." }
            NavigationMenu { id: "item-menu", label: "Workspace", variant: NavigationMenuStyle::Pill,
                NavigationItem { href: "#main", current: true, icon: menu_icon("M4 11l8-7 8 7v9H4zM10 20v-5h4v5"), "Overview" }
                NavigationItem { href: "#main", badge: "12", "Inbox" }
                NavigationItem { href: "#main", icon: menu_icon("M5 19V11M12 19V5M19 19v-6"), "Reports" }
                NavigationItem { href: "#main", badge: "New", "Billing" }
            }
        }
    }
}

/// A text trigger, an icon-only trigger beside its link and a trigger with a count, each opening a compact list.
#[component]
fn NavigationTriggerDemo() -> Element {
    rsx! {
        div { class: "nav-demo-stack nav-demo-room", "data-navigation-bounds": "true",
            p { class: "muted", "Products is a text trigger; the chevron after Docs is an icon-only trigger named \"More docs\"; Updates carries a count. Each opens a compact list." }
            NavigationMenu { id: "trigger-menu", label: "Docs", variant: NavigationMenuStyle::Segmented,
                NavigationTrigger { label: "Products",
                    NavigationPanel { layout: NavigationPanelLayout::Compact,
                        div { class: "navigation-menu-group",
                            NavigationLinkCard { href: "/elements/button", title: "Buttons", description: "Three variants", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "/elements/field", title: "Forms", description: "Fields and inputs", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "/elements/alert", title: "Feedback", description: "Alerts and toasts", variant: NavigationLinkCardStyle::Compact }
                        }
                    }
                }
                NavigationItem { href: "#main", "Docs" }
                NavigationTrigger { label: "More docs", icon_only: true,
                    NavigationPanel { layout: NavigationPanelLayout::Compact,
                        div { class: "navigation-menu-group",
                            NavigationLinkCard { href: "/foundations/theme-provider", title: "Theming", description: "Palettes", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "/motion/reveal", title: "Motion", description: "Reveals", variant: NavigationLinkCardStyle::Compact }
                        }
                    }
                }
                NavigationTrigger { label: "Updates", count: 3u32,
                    NavigationPanel { layout: NavigationPanelLayout::Compact,
                        div { class: "navigation-menu-group",
                            NavigationLinkCard { href: "/elements/popover", title: "Popover", description: "New", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "/elements/drawer", title: "Drawer", description: "New", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "/elements/navigation-menu", title: "Menu styles", description: "Changed", variant: NavigationLinkCardStyle::Compact }
                        }
                    }
                }
            }
        }
    }
}

/// A mega panel (open from the start) and a compact one.
#[component]
fn NavigationPanelDemo() -> Element {
    rsx! {
        div { class: "nav-demo-stack nav-demo-room nav-demo-room--mega", "data-navigation-bounds": "true",
            p { class: "muted", "Platform's mega panel starts open: its groups split by rules, the featured block filled with the accent. Company opens a compact list. Press Escape or outside to close." }
            NavigationMenu { id: "panel-menu", label: "Site", default_open: 0usize,
                NavigationTrigger { label: "Platform",
                    NavigationPanel {
                        layout: NavigationPanelLayout::Mega,
                        featured: rsx! {
                            p { class: "navigation-menu-group-title", "New" }
                            p { strong { "Release 2.0" } }
                            p { "Menus in three styles, mega panels and feature cards." }
                            a { href: "/elements/navigation-menu", "Read the notes" }
                        },
                        div { class: "navigation-menu-group",
                            p { class: "navigation-menu-group-title", "Build" }
                            NavigationLinkCard { href: "/elements/code-block", title: "Editor", description: "Write and preview", icon: menu_icon("M8 7l-5 5 5 5M16 7l5 5-5 5") }
                            NavigationLinkCard { href: "/elements/table", title: "Data", description: "Tables and exports", icon: menu_icon("M4 5h16v14H4zM4 10h16M10 10v9") }
                        }
                        div { class: "navigation-menu-group",
                            p { class: "navigation-menu-group-title", "Ship" }
                            NavigationLinkCard { href: "/elements/progress", title: "Deploys", description: "Every push, tracked", icon: menu_icon("M12 3v12M7 10l5 5 5-5M5 21h14") }
                            NavigationLinkCard { href: "/elements/badge", title: "Domains", description: "Names and certificates", icon: menu_icon("M12 3a9 9 0 100 18 9 9 0 000-18zM3 12h18M12 3c3 3 3 15 0 18") }
                        }
                        div { class: "navigation-menu-group",
                            p { class: "navigation-menu-group-title", "Grow" }
                            NavigationLinkCard { href: "/elements/slider", title: "Analytics", description: "See what happens", icon: menu_icon("M5 19V11M12 19V5M19 19v-6") }
                            NavigationLinkCard { href: "/elements/toggle", title: "Experiments", description: "Test before you ship", icon: menu_icon("M9 3h6M10 3v6l-5 10h14L14 9V3") }
                        }
                    }
                }
                NavigationTrigger { label: "Company",
                    NavigationPanel { layout: NavigationPanelLayout::Compact,
                        div { class: "navigation-menu-group",
                            NavigationLinkCard { href: "#main", title: "About", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "#main", title: "Careers", description: "4 open roles", variant: NavigationLinkCardStyle::Compact }
                        }
                        div { class: "navigation-menu-group",
                            NavigationLinkCard { href: "#main", title: "Press", variant: NavigationLinkCardStyle::Compact }
                            NavigationLinkCard { href: "#main", title: "Contact", variant: NavigationLinkCardStyle::Compact }
                        }
                    }
                }
                NavigationItem { href: "#main", "Pricing" }
            }
        }
    }
}

/// The three card styles on their own, outside a menu: feature tiles, standard cards and compact rows.
#[component]
fn NavigationLinkCardDemo() -> Element {
    rsx! {
        div { class: "link-card-demo",
            p { class: "muted", "A card works in a panel or on its own. Feature tiles lead, standard cards list, compact rows summarise; the current card is underlined and bolder." }
            div { class: "link-card-demo-features",
                NavigationLinkCard { href: "#main", title: "Launch week", description: "Five days of releases, one a day, with notes and short videos.", icon: menu_icon("M12 3l2.5 6H21l-5 4 2 7-6-4-6 4 2-7-5-4h6.5z"), variant: NavigationLinkCardStyle::Feature }
                NavigationLinkCard { href: "#main", title: "Design tokens", description: "Colour, type and space that follow every palette.", icon: menu_icon("M12 3a9 9 0 100 18c1 0 2-1 1-2s0-3 2-3h3a3 3 0 003-3 9 9 0 00-9-10z"), variant: NavigationLinkCardStyle::Feature }
                NavigationLinkCard { href: "#main", title: "Templates", description: "Start from a landing page, a dashboard or a chat.", icon: menu_icon("M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"), variant: NavigationLinkCardStyle::Feature }
            }
            div { class: "link-card-demo-split",
                div { class: "link-card-demo-list",
                    p { class: "nav-demo-caption", "Standard" }
                    NavigationLinkCard { href: "#main", title: "Analytics", description: "See what happens", icon: menu_icon("M5 19V11M12 19V5M19 19v-6"), current: true }
                    NavigationLinkCard { href: "#main", title: "Billing", description: "Plans, invoices and tax", icon: menu_icon("M3 7h18v10H3zM3 11h18") }
                    NavigationLinkCard { href: "#main", title: "Security", description: "Keys, sessions and audit logs", icon: menu_icon("M12 3l8 3v6c0 5-4 8-8 9-4-1-8-4-8-9V6z") }
                }
                div { class: "link-card-demo-list",
                    p { class: "nav-demo-caption", "Compact" }
                    div { class: "link-card-demo-rows",
                        NavigationLinkCard { href: "#main", title: "Status", description: "All systems normal", variant: NavigationLinkCardStyle::Compact }
                        NavigationLinkCard { href: "#main", title: "Changelog", description: "Version 2.4", variant: NavigationLinkCardStyle::Compact }
                        NavigationLinkCard { href: "#main", title: "Roadmap", description: "What is next", variant: NavigationLinkCardStyle::Compact }
                        NavigationLinkCard { href: "#main", title: "Support", description: "Talk to a person", variant: NavigationLinkCardStyle::Compact }
                    }
                }
            }
        }
    }
}

/// One drawer that opens from whichever edge's button was pressed.
#[component]
fn DrawerDemo() -> Element {
    let mut drawer_side = use_signal(|| None::<DrawerSide>);
    rsx! {
        div {
            p { class: "muted", "It is built on the native dialog: focus stays inside, and Escape, the backdrop and the close button close it. Start and End follow the writing direction; the slide is off under reduced motion." }
            div { style: "display: flex; flex-wrap: wrap; gap: var(--space-3);",
                for (side, name) in [(DrawerSide::Start, "Start"), (DrawerSide::End, "End"), (DrawerSide::Top, "Top"), (DrawerSide::Bottom, "Bottom")] {
                    Button { key: "{name}", onclick: move |_| drawer_side.set(Some(side)), "From {name}" }
                }
            }
            Drawer {
                open: drawer_side().is_some(),
                onclose: move |_| drawer_side.set(None),
                side: drawer_side().unwrap_or_default(),
                label: "Filters",
                p { "Narrow the list, then close the panel." }
                Button { onclick: move |_| drawer_side.set(None), "Done" }
            }
        }
    }
}

/// A share sheet: a short list of actions at the bottom of the screen, and what the last one did.
#[component]
fn SheetDemo() -> Element {
    let mut open = use_signal(|| false);
    let mut picked = use_signal(|| None::<&'static str>);
    rsx! {
        div {
            p { class: "muted", "It rises from the bottom with rounded top corners. On touch, drag its 44px handle down to close it. It suits a few quick choices on a phone." }
            div { class: "element-row",
                Button { variant: ButtonVariant::Primary, onclick: move |_| open.set(true), "Share this page" }
                p { class: "field-hint", id: "sheet-picked", role: "status", style: "margin: 0;",
                    if let Some(action) = picked() { "Chose {action}." } else { "Nothing chosen yet." }
                }
            }
            Sheet { open: open(), onclose: move |_| open.set(false), label: "Share",
                div { style: "display: grid; gap: var(--space-2); padding-block-end: var(--space-4);",
                    for action in ["Copy link", "Email", "Embed"] {
                        Button { key: "{action}", variant: ButtonVariant::Secondary, onclick: move |_| { picked.set(Some(action)); open.set(false); }, "{action}" }
                    }
                }
            }
        }
    }
}

/// The typography classes and a prose block. Typography is CSS classes, not a component.
#[component]
fn TypographyDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "The classes go on any element; the prose wrapper styles plain headings, lists, quotes, inline code, links and rules." }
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
    use crate::registry::{self, Category, EntryKind};
    use crate::snippets;
    use crate::testing::render_at;

    /// Every Elements entry: a control its demo renders, and the snippet its page must show. The
    /// snippets are listed by hand so the test does not trust `demo()`. No two pages share a demo or a snippet
    /// (`testing::tests::no_two_registry_pages_share_a_snippet_a_demo_or_code`).
    fn own_pages() -> Vec<(&'static str, &'static str, &'static str)> {
        vec![
        ("button", r#"id="counter""#, snippets::BUTTON),
        ("badge", r#"class="pill pill--success""#, snippets::BADGE),
        ("spinner", r#"class="spinner""#, snippets::SPINNER),
        ("kbd", r#"<kbd class="kbd""#, snippets::KBD),
        ("aspect-ratio", r#"class="aspect-ratio"#, snippets::ASPECT_RATIO),
        ("separator", r#"class="separator-label""#, snippets::SEPARATOR),
        ("skeleton", r#"class="skeleton"#, snippets::SKELETON),
        ("switch", r#"role="switch""#, snippets::SWITCH),
        ("checkbox", r#"role="checkbox""#, snippets::CHECKBOX),
        ("radio-group", r#"role="radiogroup""#, snippets::RADIO_GROUP),
        ("progress", r#"role="progressbar""#, snippets::PROGRESS),
        ("slider", r#"type="range""#, snippets::SLIDER),
        ("field", r#"<form id="signup""#, snippets::FIELD),
        ("input", r#"type="password""#, snippets::INPUT),
        ("textarea", r#"id="message-count""#, snippets::TEXTAREA),
        ("select", r#"id="city""#, snippets::SELECT),
        ("input-group", r#"class="input-group""#, snippets::INPUT_GROUP),
        ("otp-input", r#"class="otp""#, snippets::OTP_INPUT),
        ("hero", r#"class="hero hero--split"#, snippets::HERO),
        ("hero-stats", r#"<ul class="hero-stats" role="list" aria-label="Key figures">"#, snippets::HERO_STATS),
        ("logo-strip", r#"<ul class="logo-strip-list" role="list" aria-labelledby="logos-demo-label">"#, snippets::LOGO_STRIP),
        ("email-capture", r#"<input class="input" id="newsletter""#, snippets::EMAIL_CAPTURE),
        ("card", r#"class="card card--highlight""#, snippets::CARD),
        ("section", "section--accent", snippets::section()),
        ("nav", NAV_MARKERS[0], snippets::NAV),
        ("navigation-menu", NAV_MARKERS[1], snippets::NAVIGATION_MENU),
        ("navigation-item", NAV_MARKERS[2], snippets::NAVIGATION_ITEM),
        ("navigation-trigger", NAV_MARKERS[3], snippets::NAVIGATION_TRIGGER),
        ("navigation-panel", NAV_MARKERS[4], snippets::NAVIGATION_PANEL),
        ("navigation-link-card", NAV_MARKERS[5], snippets::NAVIGATION_LINK_CARD),
        ("footer", r#"<footer class="footer">"#, snippets::FOOTER),
        ("empty-state", r#"<h3 class="empty-state-title">No messages yet</h3>"#, snippets::EMPTY_STATE),
        ("alert", r#"class="alert-close""#, snippets::ALERT),
        ("breadcrumb", r#"aria-label="Show 2 more""#, snippets::BREADCRUMB),
        ("avatar", r#"<span class="avatar-initials" aria-hidden="true">AT</span>"#, snippets::AVATAR),
        ("avatar-group", r#"role="group" aria-label="Reviewers""#, snippets::AVATAR_GROUP),
        ("toggle", r#"aria-label="Pin""#, snippets::TOGGLE),
        ("toggle-group", r#"class="toggle-group""#, snippets::TOGGLE_GROUP),
        ("button-group", r#"role="group" aria-label="Text alignment""#, snippets::BUTTON_GROUP),
        ("pagination", r#"<li class="pagination-compact">Page 4 of 12</li>"#, snippets::PAGINATION),
        ("scroll-area", r#"aria-label="Release notes" tabindex="0""#, snippets::SCROLL_AREA),
        ("table", r#"<caption id="invoices-caption">Invoices</caption>"#, snippets::TABLE),
        ("tooltip", r#"id="copy-tip-demo-tip""#, snippets::TOOLTIP),
        ("code-block", r#"class="code-block""#, snippets::CODE_BLOCK),
        ("message", r#"<article class="message message--user" aria-label="You">"#, snippets::MESSAGE),
        ("bubble", r#"<div class="bubble bubble--user">In the accent, for the person"#, snippets::BUBBLE),
        ("prompt-input", r#"<textarea class="prompt-input-field" id="prompt""#, snippets::PROMPT_INPUT),
        ("suggestions", r#"class="suggestions" role="group" aria-label="Try asking""#, snippets::SUGGESTIONS),
        ("suggestion", r#">Waiting for a reply</button>"#, snippets::SUGGESTION),
        ("reasoning", r#"class="reasoning reasoning--streaming open""#, snippets::REASONING),
        ("attachments", r#"class="attachments" role="list" aria-label="Files to send""#, snippets::ATTACHMENTS),
        ("attachment", r#"<span class="attachment-meta">Audio, 4.1 MB</span>"#, snippets::ATTACHMENT),
        ("inline-citation", r#"<span class="citation" id="cite-1""#, snippets::INLINE_CITATION),
        ("sources", r#"<ol class="sources-list" aria-labelledby="references-label">"#, snippets::SOURCES),
        ("streaming", "streaming-marker streaming-marker--caret", snippets::STREAMING),
        ("tool-call", r#"class="tool-call tool-call--failed""#, snippets::TOOL_CALL),
        ("toast-region", r#"class="toast-region" role="region""#, snippets::TOAST),
        ("message-scroller", r#"id="transcript" role="region""#, snippets::MESSAGE_SCROLLER),
        ("popover", r#"id="share-popover""#, snippets::POPOVER),
        ("drawer", r#"<dialog class="drawer drawer--end""#, snippets::DRAWER),
        ("sheet", "drawer--sheet", snippets::SHEET),
        ("typography", r#"<article class="prose">"#, snippets::TYPOGRAPHY),
        ]
    }

    /// The navigation pages, in `NAV_MARKERS` order: each demo shows its own block in its own look.
    const NAV_SLUGS: [&str; 6] = ["nav", "navigation-menu", "navigation-item", "navigation-trigger", "navigation-panel", "navigation-link-card"];
    /// What only that page's demo renders: a centred Nav, the underline menu, an item badge, a trigger count, a mega
    /// panel open from the start and a feature card.
    const NAV_MARKERS: [&str; 6] = [
        r#"<header class="nav nav--centered">"#,
        r#"<nav class="navigation-menu navigation-menu--underline" id="site-menu""#,
        r#"<span class="navigation-menu-badge">12</span>"#,
        r#"<span class="navigation-menu-count">3</span>"#,
        r#"<div class="navigation-menu-panel navigation-menu-panel--mega" id="panel-menu-panel-0""#,
        r#"class="navigation-link-card navigation-link-card--feature""#,
    ];

    /// The demo part of a page: between its demo slot and its code.
    fn demo_of(slug: &str) -> String {
        let html = render_at(&format!("/elements/{slug}"));
        let page = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{slug} has no demo")).to_string();
        page.split(r#"class="component-page-code""#).next().unwrap().to_string()
    }

    #[test]
    fn each_navigation_page_has_its_own_demo_marker_and_snippet() {
        let demos: Vec<String> = NAV_SLUGS.iter().map(|s| demo_of(s)).collect();
        for (i, slug) in NAV_SLUGS.iter().enumerate() {
            for (j, other) in NAV_SLUGS.iter().enumerate() {
                assert_eq!(demos[j].contains(NAV_MARKERS[i]), i == j, "{slug}'s marker on the {other} page is {}", i != j);
            }
        }
        // Every demo with a panel keeps it inside the demo: its wrapper is the panels' region.
        for (slug, demo) in NAV_SLUGS.iter().zip(&demos) {
            assert_eq!(demo.contains(r#"data-navigation-bounds="true""#), demo.contains("navigation-menu-panel"), "{slug}");
        }
        let mut snippets: Vec<&str> = NAV_SLUGS.iter().map(|s| snippets::snippet(s).unwrap()).collect();
        snippets.sort();
        snippets.dedup();
        assert_eq!(snippets.len(), NAV_SLUGS.len(), "a navigation snippet is shared");
    }

    #[test]
    fn the_nav_page_shows_the_centred_floating_and_minimal_bars() {
        let demo = demo_of("nav");
        for class in ["nav nav--centered", "nav nav--floating", "nav nav--minimal"] {
            assert_eq!(demo.matches(&format!(r#"<header class="{class}">"#)).count(), 1, "{class}: {demo}");
        }
        assert!(demo.contains(r#"<ul class="nav-list nav-list--end">"#), "the centred links split either side: {demo}");
        assert!(demo.contains(r#"aria-current="page""#), "the minimal bar marks the current link");
        for text in ["NavVariant::Centered", "NavVariant::Floating", "NavVariant::Minimal", "end_links:"] {
            assert!(snippets::NAV.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_item_trigger_panel_and_card_pages_show_their_own_states() {
        let item = demo_of("navigation-item");
        assert!(item.contains("navigation-menu navigation-menu--pill") && item.contains(r#"class="navigation-menu-link-icon""#), "{item}");
        assert!(item.contains(r#"aria-current="page""#), "{item}");
        let trigger = demo_of("navigation-trigger");
        assert!(trigger.contains("navigation-menu navigation-menu--segmented") && trigger.contains("navigation-menu-trigger navigation-menu-trigger--icon"), "{trigger}");
        assert!(trigger.matches(r#"<button class="navigation-menu-trigger""#).count() >= 2, "a text trigger and a counted one: {trigger}");
        let panel = demo_of("navigation-panel");
        assert!(panel.contains(r#"class="navigation-menu-panel navigation-menu-panel--compact" id="panel-menu-panel-1" data-state="closed""#), "{panel}");
        assert!(panel.contains(r#"class="navigation-menu-featured""#), "{panel}");
        let card = demo_of("navigation-link-card");
        assert!(card.contains("navigation-link-card navigation-link-card--compact") && card.contains(r#"<a class="navigation-link-card" href="#), "{card}");
        for (code, texts) in [
            (snippets::NAVIGATION_ITEM, &["NavigationItem {", "current: true", "icon:", "badge:"][..]),
            (snippets::NAVIGATION_TRIGGER, &["NavigationTrigger {", "icon_only: true", "count:"][..]),
            (snippets::NAVIGATION_PANEL, &["NavigationPanel {", "NavigationPanelLayout::Mega", "NavigationPanelLayout::Compact", "featured:", "navigation-menu-group", "default_open:"][..]),
            (snippets::NAVIGATION_LINK_CARD, &["NavigationLinkCard {", "NavigationLinkCardStyle::Feature", "NavigationLinkCardStyle::Compact", "description:", "icon:", "current:", "onnavigate:"][..]),
        ] {
            for text in texts {
                assert!(code.contains(text), "the example leaves out {text:?}: {code}");
            }
            assert!(snippets::all().contains(&code));
        }
    }

    /// The snippet as the code block writes it into the HTML.
    fn escaped(snippet: &str) -> String {
        snippet.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&#62;").replace('"', "&#34;").replace('\'', "&#39;")
    }

    #[test]
    fn every_own_page_shows_a_different_snippet() {
        for (i, (a, _, x)) in own_pages().iter().enumerate() {
            for (b, _, y) in &own_pages()[i + 1..] {
                assert_ne!(x, y, "{a} and {b} show the same snippet");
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
            assert_eq!(code.matches(r#"<pre class="code" tabindex="0" aria-label="Code example">"#).count(), 1, "{slug}: {code}");
            // A component is written `Name {`; a set of CSS classes is used as `class: "…"` for each class.
            let uses: Vec<String> = match entry.kind {
                EntryKind::CssClasses(classes) => classes.iter().map(|c| format!("class: &#34;{c}&#34;")).collect(),
                _ => vec![format!("{} {{", entry.name)],
            };
            for u in uses {
                assert!(code.contains(&u), "{slug}: the code does not use {u}: {code}");
            }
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

    /// Categories whose demos are not checked yet. The Motion demos keep their headings on purpose: their rows (such
    /// as Spotlight, Tilt and Reveal) add information rather than repeat the page title.
    const DEMO_HEADING_CHECK_SKIPS: [Category; 1] = [Category::Motion];

    /// The text of every `<h1>`..`<h6>` in `html`, in order, tags stripped.
    fn headings(html: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = html;
        while let Some(at) = rest.match_indices("<h").map(|(i, _)| i).find(|i| rest.as_bytes().get(i + 2).is_some_and(|b| (b'1'..=b'6').contains(b))) {
            let close = format!("</h{}>", rest.as_bytes()[at + 2] as char);
            let Some(end) = rest[at..].find(&close).map(|e| at + e) else { break };
            let mut text = String::new();
            let mut in_tag = false;
            for c in rest[at..end].chars() {
                match c {
                    '<' => in_tag = true,
                    '>' => in_tag = false,
                    c if !in_tag => text.push(c),
                    _ => {}
                }
            }
            out.push(text.trim().to_string());
            rest = &rest[end + close.len()..];
        }
        out
    }

    /// Whether `heading` restates `entry`'s page: its name (case and spaces aside, singular or plural) or, for a
    /// heading of more than one word, a phrase of its summary.
    ///
    /// Limitation: a one-word heading is checked against the name only, so a one-word heading that is a word of the
    /// summary (but not the name) passes. This is on purpose: the Section demo's own "Base" section is the component
    /// on show, and "base" is in its summary.
    fn repeats_page(heading: &str, entry: &registry::Entry) -> bool {
        let squashed = |s: &str| s.to_lowercase().split_whitespace().collect::<String>();
        let (h, name) = (squashed(heading), squashed(entry.name));
        let repeats_name = h == name || h == format!("{name}s") || format!("{h}s") == name;
        let in_summary = heading.split_whitespace().count() > 1 && entry.summary.to_lowercase().contains(&heading.to_lowercase());
        repeats_name || in_summary
    }

    #[test]
    fn no_demo_heading_repeats_its_page_title_or_summary() {
        for entry in registry::all().iter().filter(|e| !DEMO_HEADING_CHECK_SKIPS.contains(&e.category)) {
            assert!(crate::pages::demo(entry.category, entry.slug).is_some(), "{} has no demo", entry.slug);
            let html = render_at(&entry.route().to_string());
            let demo = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{} has no demo", entry.slug));
            let demo = demo.split(r#"class="component-page-code""#).next().unwrap();
            for heading in headings(demo) {
                assert!(!repeats_page(&heading, entry), "{}: the demo has the heading {heading:?}, which repeats the page", entry.slug);
            }
        }
    }

    #[test]
    fn the_heading_check_catches_the_old_demo_headings_and_nothing_else() {
        let html = r#"<p>x</p><h2 class="t">Radio <b>group</b></h2><header>no</header><h3>In use</h3>"#;
        assert_eq!(headings(html), ["Radio group", "In use"]);
        assert!(headings("<header><hr/><p>none</p></header>").is_empty());
        let entry = |slug| registry::find("elements", slug).unwrap();
        for (heading, slug) in [("Buttons", "button"), ("Radio group", "radio-group"), ("hero", "hero"), ("A keyboard key", "kbd")] {
            assert!(repeats_page(heading, entry(slug)), "{heading:?} should repeat the {slug} page");
        }
        for (heading, slug) in [("Base", "section"), ("In use", "button"), ("Keyboard keys", "spinner")] {
            assert!(!repeats_page(heading, entry(slug)), "{heading:?} does not repeat the {slug} page");
        }
    }

    /// The hero page combines the layouts behind a picker; each layout's own page shows that component alone,
    /// with the success line for the email capture.
    #[test]
    fn the_hero_demo_picks_a_layout_and_each_layout_page_shows_its_component_alone() {
        let markers = ["hero-stats", "logo-strip", "email-capture"];
        let demo_of = |slug: &str| {
            let html = render_at(&format!("/elements/{slug}"));
            html.split(r#"class="component-page-demo""#).nth(1).unwrap().split(r#"class="component-page-code""#).next().unwrap().to_string()
        };
        let hero = demo_of("hero");
        assert!(hero.contains(r#"role="group" aria-label="Hero layout""#), "{hero}");
        for label in ["Buttons", "Stats", "Logo strip", "Email capture"] {
            assert!(hero.contains(&format!(">{label}</button>")), "{label}: {hero}");
        }
        assert!(markers.iter().all(|m| !hero.contains(&format!(r#"class="{m}"#))), "the hero page opens on its buttons: {hero}");
        for slug in markers {
            let demo = demo_of(slug);
            assert!(!demo.contains("hero-copy") && !demo.contains("Hero layout"), "{slug} shows the whole hero: {demo}");
            for other in markers {
                assert_eq!(demo.contains(&format!(r#"class="{other}"#)), other == slug, "{slug} shows {other}: {demo}");
            }
        }
        assert!(demo_of("email-capture").contains(r#"id="newsletter-sent""#), "the email page shows what onsubmit received");
    }

    /// The demo subheadings sit straight under the page h1, so they are h2s.
    #[test]
    fn the_demo_subheadings_are_second_level() {
        for (path, text) in [("/elements/button", "In use"), ("/elements/kbd", "Combinations"), ("/elements/spinner", "In a button")] {
            let html = render_at(path);
            assert!(html.contains(&format!(r#"<h2 class="element-subtitle">{text}</h2>"#)), "{path}: {html}");
        }
    }

    #[test]
    fn every_elements_entry_has_its_own_demo() {
        for entry in registry::all().iter().filter(|e| e.category == Category::Elements) {
            assert!(super::demo(entry.slug).is_some(), "{} has no demo of its own", entry.slug);
        }
    }

    #[test]
    fn its_page_demonstrates_toasts_that_match_their_example() {
        let html = render_at("/elements/toast-region");
        assert!(html.contains(r#"<div class="toast-region" role="region" aria-live="polite" aria-label="Notifications">"#), "{html}");
        assert!(html.contains(">Show a toast</button>") && html.contains(">Show one with Undo</button>"), "{html}");
        for text in ["ToastRegion {", "use_toasts()", "Toast::new", ".action(", ".duration_ms(", "max_visible"] {
            assert!(snippets::TOAST.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::TOAST));
    }

    #[test]
    fn its_page_demonstrates_a_message_scroller_that_matches_its_example() {
        let html = render_at("/elements/message-scroller");
        assert!(html.contains(r#"<div class="message-scroller" id="transcript-wrap">"#), "{html}");
        assert!(html.contains(r#"id="transcript" role="region" aria-label="Conversation" tabindex="0" data-pinned="true""#), "{html}");
        assert!(html.contains(r#"<button class="message-scroller-jump" type="button" aria-controls="transcript" hidden"#), "{html}");
        for text in ["MessageScroller {", "id:", "label:", "max_height", "jump_label", "threshold"] {
            assert!(snippets::MESSAGE_SCROLLER.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::MESSAGE_SCROLLER));
    }

    #[test]
    fn its_page_demonstrates_popovers_that_match_their_example() {
        let html = render_at("/elements/popover");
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
    fn its_page_demonstrates_a_navigation_menu_that_matches_its_example() {
        let html = render_at("/elements/navigation-menu");
        assert!(html.contains(r#"<nav class="navigation-menu navigation-menu--underline" id="site-menu" aria-label="Example menu" data-state="closed">"#), "{html}");
        assert!(html.contains(r#"<nav class="navigation-menu navigation-menu--pill" id="pill-menu""#), "{html}");
        assert!(html.contains(r#"<nav class="navigation-menu navigation-menu--segmented" id="boxed-menu""#), "{html}");
        assert!(html.contains(r#"type="button" aria-expanded="false" aria-controls="site-menu-panel-0""#), "{html}");
        assert!(html.contains(r#"class="navigation-menu-featured""#) && html.contains(r#"class="navigation-link-card-icon""#), "{html}");
        for text in ["NavigationMenu {", "NavigationItem {", "NavigationTrigger {", "NavigationPanel {", "NavigationLinkCard {", "NavigationMenuStyle::Underline", "NavigationMenuStyle::Pill", "NavigationMenuStyle::Segmented"] {
            assert!(snippets::NAVIGATION_MENU.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::NAVIGATION_MENU));
    }

    #[test]
    fn its_page_demonstrates_a_drawer_from_each_edge() {
        let demo = demo_html("drawer");
        assert!(demo.contains(r#"<dialog class="drawer drawer--end""#), "{demo}");
        for side in ["Start", "End", "Top", "Bottom"] {
            assert!(demo.contains(&format!(">From {side}</button>")), "no {side} button: {demo}");
        }
        assert!(!demo.contains("drawer--sheet"), "{demo}");
        for text in ["Drawer {", "DrawerSide::Start", "DrawerSide::Top", "DrawerSide::Bottom", "onclose", "label"] {
            assert!(snippets::DRAWER.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::DRAWER));
    }

    #[test]
    fn its_page_demonstrates_a_sheet_with_its_actions() {
        let demo = demo_html("sheet");
        assert!(demo.contains(r#"<dialog class="drawer drawer--bottom drawer--sheet""#), "{demo}");
        for action in ["Copy link", "Email", "Embed"] {
            assert!(demo.contains(&format!(">{action}</button>")), "no {action}: {demo}");
        }
        assert!(demo.contains(r#"id="sheet-picked""#), "the demo shows what the sheet did: {demo}");
        assert!(!demo.contains("drawer--end") && !demo.contains("From Start"), "{demo}");
        for text in ["Sheet {", "onclose", "label: \"Share\""] {
            assert!(snippets::SHEET.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::SHEET));
    }

    #[test]
    fn its_page_demonstrates_tool_calls_that_match_their_example() {
        let html = render_at("/elements/tool-call");
        for class in ["tool-call tool-call--running", "tool-call tool-call--done open", "tool-call tool-call--failed"] {
            assert!(html.contains(&format!(r#"class="{class}""#)), "{class}: {html}");
        }
        for text in ["ToolCall {", "ToolCallState::Done", "input", "output", "open: Some"] {
            assert!(snippets::TOOL_CALL.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::TOOL_CALL));
    }

    #[test]
    fn its_page_demonstrates_reasoning_that_matches_its_example() {
        let html = render_at("/elements/reasoning");
        assert!(html.contains(r#"class="reasoning reasoning--streaming open""#), "{html}");
        assert!(html.contains(r#"class="reasoning""#) && html.contains(">Thought<"), "{html}");
        for text in ["Reasoning {", "streaming", "label", "open: Some"] {
            assert!(snippets::REASONING.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::REASONING));
    }

    #[test]
    fn its_page_demonstrates_a_list_with_a_count_remove_buttons_and_wrapping() {
        let demo = demo_html("attachments");
        assert!(demo.contains(r#"<div class="attachments" role="list" aria-label="Files to send">"#), "{demo}");
        assert_eq!(demo.matches(r#"role="listitem""#).count(), 6, "{demo}");
        assert_eq!(demo.matches(r#"class="attachment-remove""#).count(), 6, "every chip can be removed: {demo}");
        assert!(demo.contains(r#"id="attachments-count" role="status""#) && demo.contains("6 files, 76.3 MB"), "{demo}");
        assert!(demo.contains("quarterly-review"), "a long name to show the chips wrap and truncate: {demo}");
        assert!(!demo.contains("Audio,"), "{demo}");
        for text in ["Attachments {", "Attachment {", "onremove", "files().len()"] {
            assert!(snippets::ATTACHMENTS.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::ATTACHMENTS));
    }

    #[test]
    fn its_page_demonstrates_one_chip_of_each_kind_with_and_without_remove() {
        let demo = demo_html("attachment");
        for meta in ["File, 812 B", "Image, 47.1 KB", "Document, 1.2 MB", "Audio, 4.1 MB", "Video, 70 MB", "Archive, 3 MB"] {
            assert!(demo.contains(&format!(r#"<span class="attachment-meta">{meta}</span>"#)), "no {meta}: {demo}");
        }
        assert!(demo.contains(r#"<img class="attachment-preview""#), "{demo}");
        assert!(demo.contains(r#"aria-label="Remove brief.pdf""#), "{demo}");
        assert!(demo.contains(r#"<span class="attachment-meta">Document</span>"#), "a chip with its kind set and no size: {demo}");
        assert!(demo.contains(r#"aria-hidden="true">DOC</span><span class="attachment-text"><span class="attachment-name" title="readme">"#), "{demo}");
        assert!(!demo.contains(r#"class="attachments""#) && !demo.contains("listitem"), "lone chips, not a list: {demo}");
        for text in ["Attachment {", "AttachmentKind::Document", "preview:", "onremove", "size:"] {
            assert!(snippets::ATTACHMENT.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::ATTACHMENT));
    }

    #[test]
    fn its_page_demonstrates_citations_in_a_sentence_as_links_and_a_button() {
        let demo = demo_html("inline-citation");
        assert!(demo.contains(r#"<span class="citation" id="cite-1" data-state="closed">"#), "{demo}");
        assert!(demo.contains(r#"rel="noopener noreferrer" aria-label="Source 1: Dioxus guide" aria-describedby="cite-1-card">1</a>"#), "{demo}");
        assert!(demo.contains(r#"<a class="citation-trigger" href="/foundations/theme-provider" aria-label="Source 2: Atelier tokens""#), "{demo}");
        assert!(demo.contains(r#"<button class="citation-trigger" type="button" aria-label="Source 3: A printed style guide""#), "{demo}");
        assert!(!demo.contains("sources-list"), "{demo}");
        for text in ["InlineCitation {", "index", "href", "id: \"cite-1\""] {
            assert!(snippets::INLINE_CITATION.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::INLINE_CITATION));
    }

    #[test]
    fn its_page_demonstrates_a_references_list_and_a_sources_footer() {
        let demo = demo_html("sources");
        assert!(demo.contains(r#"<p class="sources-label" id="references-label">References</p>"#), "{demo}");
        assert_eq!(demo.matches(r#"class="sources-item""#).count(), 6, "four references and two sources: {demo}");
        assert!(demo.contains(r#"<span class="sr-only"> (opens in a new tab)</span>"#), "{demo}");
        assert!(demo.contains(r#"<a class="sources-link" href="/foundations/theme-provider">"#), "{demo}");
        assert!(demo.contains(r#"<span class="sources-title">"#), "an unlinked source: {demo}");
        assert!(demo.contains(r#"<p class="sources-label" id="answer-sources-label">Sources</p>"#), "{demo}");
        assert!(!demo.contains(r#"class="citation""#), "{demo}");
        for text in ["Sources {", "Source::new", "Source::unlinked", "label: \"References\"", "id:"] {
            assert!(snippets::SOURCES.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::SOURCES));
    }

    /// The four pairs below used to share a demo and a snippet (DAU-167). Each page now shows its own component,
    /// so its marker is missing from its partner's page and the two examples differ.
    #[test]
    fn attachments_citation_drawer_and_message_pairs_each_have_a_demo_and_snippet_of_their_own() {
        let marker = |slug: &str| own_pages().into_iter().find(|(s, _, _)| *s == slug).unwrap().1;
        for (a, b) in [("attachments", "attachment"), ("inline-citation", "sources"), ("drawer", "sheet"), ("message", "bubble")] {
            let (da, db) = (demo_html(a), demo_html(b));
            assert_ne!(da, db, "{a} and {b} show the same demo");
            assert!(!db.contains(marker(a)), "the {b} page shows {a}'s {}: {db}", marker(a));
            assert!(!da.contains(marker(b)), "the {a} page shows {b}'s {}: {da}", marker(b));
            assert_ne!(snippets::snippet(a), snippets::snippet(b), "{a} and {b} show the same code");
        }
        assert!(!snippets::ATTACHMENT.contains("Attachments {"));
        assert!(!snippets::INLINE_CITATION.contains("Sources {") && !snippets::SOURCES.contains("InlineCitation {"));
        assert!(!snippets::DRAWER.contains("Sheet {") && !snippets::SHEET.contains("Drawer {"));
        assert!(!snippets::MESSAGE.contains("Bubble {") && !snippets::BUBBLE.contains("Message {"));
    }

    #[test]
    fn its_page_demonstrates_streaming_markers_that_match_their_example() {
        let html = render_at("/elements/streaming");
        assert!(html.contains(r#"<span class="streaming-marker streaming-marker--caret" aria-hidden="true"></span>"#), "{html}");
        assert!(html.contains(r#"<span class="streaming-marker streaming-marker--pulse" aria-hidden="true"></span>"#), "{html}");
        assert!(html.contains(r#"<span class="sr-only" role="status" aria-live="polite">Typing</span>"#), "{html}");
        for text in ["Streaming {", "active", "StreamingMarker::Pulse", "label"] {
            assert!(snippets::STREAMING.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::STREAMING));
    }

    #[test]
    fn its_page_demonstrates_both_roles_and_a_full_message_with_actions() {
        let demo = demo_html("message");
        assert!(demo.contains(r#"<article class="message message--user" aria-label="You">"#), "{demo}");
        assert!(demo.contains(r#"<article class="message message--assistant" aria-label="Atelier">"#), "{demo}");
        assert!(demo.contains(r#"<time class="message-time" datetime="2026-11-11T09:41">09:41</time>"#), "{demo}");
        assert!(demo.contains(r#"<span class="message-avatar" aria-hidden="true">"#), "{demo}");
        assert!(demo.contains(r#"class="message-actions" role="group" aria-label="Reply actions""#), "{demo}");
        for action in ["Copy", "Retry", "Share"] {
            assert!(demo.contains(&format!(">{action}</button>")), "no {action}: {demo}");
        }
        for text in ["Message {", "MessageRole::Assistant", "actions: rsx!", "actions_label", "avatar", "datetime"] {
            assert!(snippets::MESSAGE.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn its_page_demonstrates_both_bubble_tones_and_placing_them() {
        let demo = demo_html("bubble");
        assert!(demo.contains(r#"<div class="bubble bubble--user">"#) && demo.contains(r#"<div class="bubble bubble--assistant">"#), "{demo}");
        assert!(demo.contains("justify-self: end") && demo.contains("justify-self: start"), "the bubbles are placed at each side: {demo}");
        assert!(demo.contains("<ul>"), "a bubble holds richer content too: {demo}");
        assert!(!demo.contains("<article") && !demo.contains("message-actions"), "{demo}");
        for text in ["Bubble {", "MessageRole::User", "MessageRole::Assistant", "justify-self"] {
            assert!(snippets::BUBBLE.contains(text), "the example leaves out {text:?}");
        }
        assert!(snippets::all().contains(&snippets::BUBBLE));
    }

    #[test]
    fn its_page_demonstrates_a_prompt_input_that_matches_its_example() {
        let html = render_at("/elements/prompt-input");
        assert!(html.contains(r#"<div class="prompt-input" id="prompt-wrap">"#), "{html}");
        assert!(html.contains(r#"<textarea class="prompt-input-field" id="prompt" rows="1""#), "{html}");
        assert!(html.contains(r#"aria-label="Message the assistant""#), "{html}");
        for text in ["PromptInput {", "onchange", "onsubmit", "max_rows", "placeholder"] {
            assert!(snippets::PROMPT_INPUT.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn its_page_demonstrates_suggestions_that_match_their_example() {
        let html = demo_html("suggestions");
        assert!(html.contains(r#"<div class="suggestions" role="group" aria-label="Try asking">"#), "{html}");
        assert!(html.contains(r#"<div class="suggestions suggestions--scroll" role="group" aria-label="More prompts">"#), "{html}");
        assert!(html.contains(r#"<button class="suggestion" type="button">Draft a reply</button>"#), "{html}");
        assert!(html.contains(r#"role="switch""#) && html.contains("A reply is on its way"), "the switch that disables the rows: {html}");
        assert!(html.contains("Pick a prompt."), "{html}");
        for text in ["Suggestions {", "items:", "onselect", "scroll: true", "disabled: busy()", "Switch {", "Summarise this thread", "Plan a trip to Lisbon", "Pick a prompt."] {
            assert!(snippets::SUGGESTIONS.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_suggestion_page_shows_one_chip_ready_and_one_disabled() {
        let html = demo_html("suggestion");
        assert!(html.contains(r#"<button class="suggestion" type="button">Explain this error</button>"#), "{html}");
        assert!(html.contains(r#"disabled="true">Waiting for a reply</button>"#), "{html}");
        assert!(!html.contains(r#"class="suggestions"#), "a chip on its own, not in a row: {html}");
        assert!(html.contains("Sent 0 times"), "{html}");
        for text in ["Suggestion {", "text: \"Explain this error\"", "disabled: true", "onselect", "Sent {sent} times"] {
            assert!(snippets::SUGGESTION.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn its_page_demonstrates_typography_classes_that_match_its_example() {
        let html = render_at("/elements/typography");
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
    fn its_page_demonstrates_a_table_with_row_states_that_matches_its_example() {
        let html = render_at("/elements/table");
        assert!(html.contains(r#"<table class="table table--sticky" id="invoices">"#), "{html}");
        assert!(html.contains(r#"<caption id="invoices-caption">Invoices</caption>"#), "{html}");
        assert!(html.contains(r#"aria-selected="true""#) && html.contains(r#"aria-disabled="true""#), "{html}");
        for text in ["Table {", "caption: \"Invoices\"", "TableColumn::end", "TableRowState::Disabled", "onselect"] {
            assert!(snippets::TABLE.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn its_page_demonstrates_an_empty_state_that_matches_its_example() {
        let html = render_at("/elements/empty-state");
        assert!(html.contains(r#"<h3 class="empty-state-title">No messages yet</h3>"#), "{html}");
        for text in ["No messages yet", "When someone writes to you, it shows up here.", "Write one", "level: 3"] {
            assert!(snippets::EMPTY_STATE.contains(text), "the example leaves out {text:?}");
        }
        assert!(html.contains("When someone writes to you, it shows up here.") && html.contains("Write one"), "{html}");
    }

    #[test]
    fn its_page_demonstrates_an_otp_input_that_matches_its_example() {
        let html = render_at("/elements/otp-input");
        assert!(html.contains(r#"<div class="otp" role="group" aria-label="Verification code" id="otp">"#), "{html}");
        assert!(html.contains(r#"for="otp-0""#) && html.contains(r#"aria-label="Digit 6 of 6""#), "{html}");
        for text in ["OtpInput {", "onchange", "oncomplete", "numeric: false"] {
            assert!(snippets::OTP_INPUT.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn its_page_demonstrates_input_groups_that_match_their_example() {
        let html = render_at("/elements/input-group");
        assert!(html.contains(r#"<span class="input-group-addon input-group-addon--prefix">https://</span>"#), "{html}");
        assert!(html.contains(r#"class="input-group" role="group" aria-label="Search""#), "{html}");
        for text in ["InputGroup {", "prefix: rsx!", "suffix: rsx! { Button"] {
            assert!(snippets::INPUT_GROUP.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn its_page_demonstrates_button_groups_that_match_their_example() {
        let html = render_at("/elements/button-group");
        assert!(html.contains(r#"class="button-group button-group--horizontal button-group--attached" role="group" aria-label="Text alignment""#), "{html}");
        assert!(html.contains(r#"class="button-group button-group--vertical" role="group" aria-label="Zoom""#), "{html}");
        for text in ["label: \"Text alignment\"", "attached: true", "ButtonGroupOrientation::Vertical"] {
            assert!(snippets::BUTTON_GROUP.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn its_page_demonstrates_every_alert_tone_and_a_close() {
        let html = render_at("/elements/alert");
        for (tone, variant) in [("info", "Info"), ("success", "Success"), ("warning", "Warning"), ("danger", "Danger")] {
            assert!(html.contains(&format!("alert alert--{tone}")), "no {tone} alert: {html}");
            assert!(snippets::ALERT.contains(&format!("AlertTone::{variant}")), "the example leaves out {variant}");
        }
        assert!(html.contains(r#"class="alert-close""#), "{html}");
        assert!(snippets::ALERT.contains("onclose"));
    }

    #[test]
    fn its_page_demonstrates_pagination_that_matches_its_example() {
        let html = render_at("/elements/pagination");
        assert!(html.contains(r#"<nav class="pagination" aria-label="Results pages">"#), "{html}");
        assert!(html.contains(r#"aria-label="Page 4" aria-current="page">4</button>"#), "{html}");
        assert!(html.contains(r#"<li class="pagination-compact">Page 4 of 12</li>"#), "{html}");
        for text in ["Pagination {", "total: 12", "onchange", "href: \"/posts?page=\""] {
            assert!(snippets::PAGINATION.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn its_page_demonstrates_a_breadcrumb_that_matches_its_example() {
        let html = render_at("/elements/breadcrumb");
        assert!(html.contains(r#"<nav class="breadcrumb" aria-label="Breadcrumb">"#), "{html}");
        assert!(html.contains(r#"aria-current="page">Breadcrumb</span>"#), "{html}");
        assert!(html.contains(r#"aria-label="Show 2 more""#), "{html}");
        for text in ["BreadcrumbItem::link(\"Home\", \"/\")", "max_items: 3", "BreadcrumbItem::text(\"Breadcrumb\")"] {
            assert!(snippets::BREADCRUMB.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_avatar_page_shows_its_sizes_and_a_picture_beside_its_initials() {
        let demo = demo_html("avatar");
        for size in ["sm", "md", "lg"] {
            assert!(demo.contains(&format!(r#"<span class="avatar avatar--{size}" role="img" aria-label="Alan Turing">"#)), "{size}: {demo}");
        }
        assert!(demo.contains(r#"<img class="avatar-image" src="#) && demo.contains(r#"alt="Ada Lovelace""#), "a picture: {demo}");
        assert!(demo.contains(r#"<span class="avatar-initials" aria-hidden="true">AL</span>"#), "its fallback: {demo}");
        assert!(!demo.contains("avatar-group"), "{demo}");
        for text in ["AvatarSize::Small", "AvatarSize::Large", "src:", "Avatar { name: \"Ada Lovelace\", size"] {
            assert!(snippets::AVATAR.contains(text), "the example leaves out {text:?}");
        }
        assert!(!snippets::AVATAR.contains("AvatarGroup"), "{}", snippets::AVATAR);
    }

    #[test]
    fn the_avatar_group_page_shows_a_count_everyone_and_two_sizes() {
        let demo = demo_html("avatar-group");
        assert_eq!(demo.matches(r#"class="avatar-group""#).count(), 4, "{demo}");
        assert!(demo.contains(r#"aria-label="Reviewers""#) && demo.contains(r#"aria-label="3 more""#), "past max 3: {demo}");
        assert!(demo.contains(r#"aria-label="2 people""#), "no max and no label: {demo}");
        assert!(demo.contains(r#"class="avatar avatar--sm avatar-overflow" role="img" aria-label="2 more""#), "{demo}");
        assert!(demo.contains(r#"class="avatar avatar--lg avatar-overflow" role="img" aria-label="4 more""#), "{demo}");
        for text in ["AvatarGroup {", "AvatarPerson::new", "with_src", "max: 3", "label: \"Reviewers\"", "AvatarSize::Small", "AvatarSize::Large"] {
            assert!(snippets::AVATAR_GROUP.contains(text), "the example leaves out {text:?}");
        }
        for name in super::TEAM {
            assert!(snippets::AVATAR_GROUP.contains(name), "the example leaves out {name}");
        }
    }

    /// Avatar and AvatarGroup, and Suggestions and Suggestion, used to share a demo and a snippet (DAU-172).
    #[test]
    fn avatar_and_suggestion_pairs_each_have_a_demo_and_snippet_of_their_own() {
        let marker = |slug: &str| own_pages().into_iter().find(|(s, _, _)| *s == slug).unwrap().1;
        for (a, b) in [("avatar", "avatar-group"), ("suggestions", "suggestion")] {
            let (da, db) = (demo_html(a), demo_html(b));
            assert!(!db.contains(marker(a)), "the {b} page shows {a}'s {}: {db}", marker(a));
            assert!(!da.contains(marker(b)), "the {a} page shows {b}'s {}: {da}", marker(b));
            assert_ne!(snippets::snippet(a), snippets::snippet(b), "{a} and {b} show the same code");
        }
        assert!(!snippets::SUGGESTION.contains("Suggestions {") && !snippets::SUGGESTIONS.contains("Suggestion {"));
    }

    #[test]
    fn its_page_demonstrates_a_slider_that_matches_its_example() {
        let html = render_at("/elements/slider");
        assert!(html.contains(r#"<span class="slider-label">Volume</span>"#), "{html}");
        assert!(html.contains(r#"type="range""#) && html.contains(r#"step="5""#), "{html}");
        for text in ["Slider {", "label: \"Volume\"", "step: 5.0", "onchange"] {
            assert!(snippets::SLIDER.contains(text), "the example leaves out {text:?}");
        }
    }

    /// The demo part of an element's page: between the demo slot and the code section.
    fn demo_html(slug: &str) -> String {
        let html = render_at(&format!("/elements/{slug}"));
        let demo = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{slug} has no demo: {html}"));
        demo.split(r#"class="component-page-code""#).next().unwrap().to_string()
    }

    /// Spinner and Kbd, and Toggle and ToggleGroup, used to share a demo and a snippet (DAU-166). Each page now
    /// shows its own component only, so its marker is missing from its partner's page.
    #[test]
    fn spinner_kbd_toggle_and_toggle_group_each_have_a_demo_and_snippet_of_their_own() {
        let marker = |slug: &str| own_pages().into_iter().find(|(s, _, _)| *s == slug).unwrap().1;
        for (a, b) in [("spinner", "kbd"), ("toggle", "toggle-group")] {
            let (da, db) = (demo_html(a), demo_html(b));
            assert_ne!(da, db, "{a} and {b} show the same demo");
            assert!(!db.contains(marker(a)), "the {b} page shows {a}'s {}: {db}", marker(a));
            assert!(!da.contains(marker(b)), "the {a} page shows {b}'s {}: {da}", marker(b));
            assert_ne!(snippets::snippet(a), snippets::snippet(b), "{a} and {b} show the same code");
        }
        assert!(!snippets::TOGGLE.contains("ToggleGroup"), "the Toggle example shows a group: {}", snippets::TOGGLE);
        assert!(!snippets::SPINNER.contains("Kbd") && !snippets::KBD.contains("Spinner"));
    }

    #[test]
    fn its_page_demonstrates_spinner_sizes_labels_and_a_spinner_in_a_button() {
        let demo = demo_html("spinner");
        for (size, name) in [("--text-small", "Small text"), ("--text-body", "Body text"), ("--text-h2", "Heading")] {
            assert!(demo.contains(&format!("font-size: var({size})")), "no {size} spinner: {demo}");
            assert!(demo.contains(&format!(r#"<span class="sr-only">{name}</span>"#)), "the {size} spinner is not labelled {name}: {demo}");
        }
        assert!(!snippets::SPINNER.contains("speaks"), "a button's content is not a live region");
        assert!(demo.contains(r#"<span class="sr-only">Saving your changes</span>"#), "{demo}");
        let button = demo.split("<button").nth(1).unwrap_or_else(|| panic!("no button: {demo}"));
        assert!(button.split("</button>").next().unwrap().contains(r#"class="spinner""#), "the button holds no spinner: {demo}");
        for text in ["Spinner {}", "label: \"Saving your changes\"", "Button {"] {
            assert!(snippets::SPINNER.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn its_page_demonstrates_single_keys_combinations_and_keys_in_a_sentence() {
        let demo = demo_html("kbd");
        for key in ["Esc", "Enter", "Shift"] {
            assert!(demo.contains(&format!(r#"<kbd class="kbd">{key}</kbd>"#)), "no {key} key: {demo}");
        }
        assert!(demo.contains(r#"<span class="sr-only">Command</span>"#), "{demo}");
        for heading in ["Single keys", "Combinations", "In a sentence"] {
            assert!(demo.contains(&format!(r#"<h2 class="element-subtitle">{heading}</h2>"#)), "no {heading}: {demo}");
        }
        assert!(demo.contains("to search"), "{demo}");
        for text in ["Kbd { \"Esc\" }", "Kbd { label: \"Command\", \"⌘\" }", "to search"] {
            assert!(snippets::KBD.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn its_page_demonstrates_a_pressed_and_an_unpressed_toggle_and_a_controlled_one() {
        let demo = demo_html("toggle");
        assert!(demo.contains(r#"class="toggle" type="button" aria-pressed="false""#), "{demo}");
        assert!(demo.contains(r#"class="toggle" type="button" aria-pressed="true""#), "{demo}");
        assert!(demo.contains(r#"aria-pressed="true" aria-label="Pin""#), "{demo}");
        assert!(demo.contains(r#"id="pin-state""#) && demo.contains(">Unpin</button>"), "the controlled toggle has no outside reader or setter: {demo}");
        assert!(!demo.contains("toggle-group"), "{demo}");
        for text in ["Toggle {", "pressed: pinned()", "onchange: move |on| pinned.set(on)", "pinned.set(false)", "aria_live: \"polite\""] {
            assert!(snippets::TOGGLE.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn its_page_demonstrates_single_and_multiple_selection_groups() {
        let demo = demo_html("toggle-group");
        assert!(demo.contains(r#"role="group" aria-label="Alignment""#), "{demo}");
        assert!(demo.contains(r#"role="group" aria-label="Text style""#), "{demo}");
        assert!(demo.contains("arrow keys"), "the demo does not mention the arrow keys: {demo}");
        assert!(!demo.contains(r#"aria-label="Pin""#), "{demo}");
        for text in ["ToggleGroup {", "multiple: true", "value: align()"] {
            assert!(snippets::TOGGLE_GROUP.contains(text), "the example leaves out {text:?}");
        }
    }

    /// Each ratio's label sits in the middle of its block (DAU-166); tests/browser/test_demo_pairs.py measures it.
    #[test]
    fn the_aspect_ratio_labels_are_centred_in_their_blocks() {
        let demo = demo_html("aspect-ratio");
        for ratio in ["16 : 9", "4 : 3", "1 : 1"] {
            assert!(demo.contains(&format!(r#"<p class="muted aspect-ratio-label">{ratio}</p>"#)), "{ratio}: {demo}");
        }
        let css = include_str!("../../assets/gallery.css");
        let rule = css.split(".aspect-ratio > .aspect-ratio-label {").nth(1).expect("no label rule in gallery.css");
        let rule = rule.split('}').next().unwrap();
        assert!(rule.contains("place-items: center") && rule.contains("margin: 0"), "{rule}");
    }

    /// Field, Input, Textarea and Select used to share one sign-up form (DAU-169). Each page now shows its own
    /// component: its marker is on its page only, and the four demos and examples all differ.
    const FORM_SLUGS: [&str; 4] = ["field", "input", "textarea", "select"];

    #[test]
    fn field_input_textarea_and_select_each_have_a_demo_and_snippet_of_their_own() {
        let marker = |slug: &str| own_pages().into_iter().find(|(s, _, _)| *s == slug).unwrap().1;
        let demos: Vec<String> = FORM_SLUGS.iter().map(|s| demo_of(s)).collect();
        for (i, a) in FORM_SLUGS.iter().enumerate() {
            for (j, b) in FORM_SLUGS.iter().enumerate() {
                assert_eq!(demos[j].contains(marker(a)), i == j, "{a}'s marker {} on the {b} page", marker(a));
                if i < j {
                    assert_ne!(demos[i], demos[j], "{a} and {b} show the same demo");
                    assert_ne!(snippets::snippet(a), snippets::snippet(b), "{a} and {b} show the same code");
                }
            }
        }
    }

    #[test]
    fn the_input_page_shows_its_types_and_states_and_matches_its_example() {
        let demo = demo_of("input");
        for t in ["text", "email", "password", "search", "number", "tel", "url"] {
            assert!(demo.contains(&format!(r#"type="{t}""#)), "{t}: {demo}");
        }
        assert!(demo.contains(r#"disabled="true""#) && demo.contains(r#"aria-invalid="true""#), "{demo}");
        assert!(demo.contains(r#"aria-describedby="input-code-error""#), "{demo}");
        assert!(!demo.contains("<form") && !demo.contains(r#"class="field-error""#), "no Field on the Input page: {demo}");
        for text in ["let mut name = use_signal", "Input {", "InputType::Password", "InputType::Url", "disabled: true", "invalid: true", "describedby:", "InputGroup"] {
            assert!(snippets::INPUT.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_textarea_page_shows_rows_a_count_and_states_and_matches_its_example() {
        let demo = demo_of("textarea");
        assert!(demo.contains(r#"<label class="field-label" for="message">"#) && demo.contains(r#"rows="6""#), "{demo}");
        assert_eq!(demo.matches(r#"rows="4""#).count(), 3, "the default height: {demo}");
        // The count changes on every key, so it is only described-by (read on focus), never live.
        assert!(demo.contains(r#"<p class="field-hint" id="message-count">0 of 280 characters</p>"#), "{demo}");
        assert!(demo.contains(r#"<span class="sr-only" id="message-limit" aria-live="polite"></span>"#), "{demo}");
        assert!(demo.contains(r#"<p class="field-error" id="message-error" aria-live="polite">"#), "{demo}");
        assert_eq!(super::limit_notice(259), "");
        assert_eq!(super::limit_notice(260), "20 characters or fewer left.");
        assert_eq!(super::limit_notice(279), "20 characters or fewer left.", "the same text is not spoken again");
        assert_eq!(super::limit_notice(280), "No characters left.");
        assert_eq!(super::limit_notice(281), "", "past the limit the error speaks");
        assert!(demo.contains(r#"disabled="true""#) && demo.contains(r#"aria-invalid="true""#), "{demo}");
        assert!(!demo.contains(r#"role="combobox""#) && !demo.contains("<form"), "{demo}");
        assert!(!snippets::TEXTAREA.contains(r#"p { id: "message-count", aria_live"#));
        for text in ["Textarea {", "4 rows by default", "rows: 6", "chars().count()", "disabled: true", "invalid: over", "Keep it to {LIMIT} characters.", "class: \"sr-only\"", "use_signal"] {
            assert!(snippets::TEXTAREA.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn the_select_page_shows_the_custom_select_alone_in_a_field_disabled_and_in_a_toolbar() {
        let demo = demo_of("select");
        assert!(demo.contains(r#"for="topic""#) && demo.contains("Choose a topic") && demo.contains("A question"), "{demo}");
        assert!(demo.contains(r#"id="city""#) && demo.contains("Lisbon") && demo.contains(r#"aria-label="Sort by""#), "{demo}");
        assert!(demo.contains(r#"id="region""#) && demo.contains(r#"disabled="true""#), "{demo}");
        assert!(!demo.contains("<textarea") && !demo.contains("<form") && !demo.contains("<select"), "{demo}");
        for text in ["Select {", "FieldControl::Select", "placeholder: \"Choose a city\"", "aria_label:", "leading:", "disabled: true", "let mut topic", "let mut city", "let mut sort", "let cities", "let sorts", "let regions"] {
            assert!(snippets::SELECT.contains(text), "the example leaves out {text:?}");
        }
    }

    /// The custom Select is the only drop-down (DAU-169): the browser-select component, its page and its example are gone.
    #[test]
    fn the_custom_select_is_the_only_drop_down_with_a_page_entry_or_example() {
        let slug = ["native", "select"].join("-");
        assert!(registry::find("elements", &slug).is_none());
        assert!(registry::all().iter().all(|e| !e.slug.contains("native")));
        assert!(render_at(&format!("/elements/{slug}")).contains("Page not found"));
        assert!(snippets::snippet(&slug).is_none());
        assert!(snippets::all().iter().all(|code| !code.contains("<select") && !code.contains(&["Native", "Select"].concat())));
        for css in [include_str!("../../../crates/atelier-ui/assets/atelier-ui.css"), include_str!("../../assets/gallery.css")] {
            assert!(!css.contains(&slug), "a stylesheet still styles the browser-select component");
        }
    }

    #[test]
    fn its_page_demonstrates_tooltips_that_match_their_example() {
        let html = render_at("/elements/tooltip");
        assert!(html.contains(r#"<span class="tooltip tooltip--top" id="copy-tip-demo" data-state="closed""#), "{html}");
        assert!(html.contains(r#"<span class="tooltip-bubble" role="tooltip" id="copy-tip-demo-tip">Copy the link to this page</span>"#), "{html}");
        assert!(html.contains(r#"class="tooltip tooltip--bottom""#), "{html}");
        for text in ["Tooltip {", "content: \"Copy the link to this page\"", "TooltipPlacement::Bottom", "delay_ms"] {
            assert!(snippets::TOOLTIP.contains(text), "the example leaves out {text:?}");
        }
    }

    #[test]
    fn its_page_demonstrates_both_scroll_areas_that_match_their_example() {
        let html = render_at("/elements/scroll-area");
        assert!(html.contains(r#"class="scroll-area scroll-area--vertical" role="region" aria-label="Release notes" tabindex="0""#), "{html}");
        assert!(html.contains(r#"class="scroll-area scroll-area--horizontal" role="region" aria-label="Tags" tabindex="0""#), "{html}");
        for text in ["ScrollArea {", "max_height: \"12rem\"", "ScrollAreaOrientation::Horizontal"] {
            assert!(snippets::SCROLL_AREA.contains(text), "the example leaves out {text:?}");
        }
    }
}
