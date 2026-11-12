//! Blocks that slot into a [`Hero`](super::Hero): a row of key figures, a strip of logos and an email capture.

use super::button::{Button, ButtonVariant};
use super::input::{Input, InputType};
use crate::motion::CountUp;
use dioxus::core::current_scope_id;
use dioxus::prelude::*;

/// Why an address cannot be sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EmailProblem {
    /// Nothing, or only spaces, was typed.
    Empty,
    /// It does not look like an address: one `@`, a name before it and a dotted host after it.
    Invalid,
}

impl EmailProblem {
    /// The message shown and announced for the problem.
    pub(crate) fn message(self) -> &'static str {
        match self {
            EmailProblem::Empty => "Enter your email address.",
            EmailProblem::Invalid => "Enter an email address like name@example.com.",
        }
    }
}

/// The longest address a mail path can carry.
const MAX_EMAIL_LEN: usize = 254;

/// What is wrong with `value` as an email address, if anything. Leading and trailing spaces are ignored.
/// A light check, not a full grammar: the server that sends the mail has the last word.
pub(crate) fn email_problem(value: &str) -> Option<EmailProblem> {
    let value = value.trim();
    if value.is_empty() {
        return Some(EmailProblem::Empty);
    }
    if value.len() > MAX_EMAIL_LEN {
        return Some(EmailProblem::Invalid);
    }
    let ok = match value.split_once('@') {
        Some((name, host)) => {
            !name.is_empty()
                && !host.contains('@')
                && host.split('.').count() >= 2
                && host.split('.').all(|part| !part.is_empty())
                && !value.chars().any(|c| c.is_whitespace() || c.is_control() || "<>()[]\\,;:\"".contains(c))
        }
        None => false,
    };
    (!ok).then_some(EmailProblem::Invalid)
}

/// Sends the trimmed `value` through `send`, once, when it is a valid address; otherwise says why not and
/// sends nothing.
pub(crate) fn email_capture_submit(value: &str, send: impl FnOnce(String)) -> Result<(), EmailProblem> {
    match email_problem(value) {
        Some(problem) => Err(problem),
        None => {
            send(value.trim().to_string());
            Ok(())
        }
    }
}

/// One figure in [`HeroStats`]: a value and what it counts.
#[derive(Clone, Debug, PartialEq)]
pub struct HeroStat {
    /// The figure as shown, such as `99.9%`. Ignored when `count_to` is set.
    pub value: String,
    /// What the figure counts, shown under it, such as `uptime`.
    pub label: String,
    /// When set, the figure counts up to this number with [`CountUp`] as it scrolls into view, and `value`
    /// is ignored.
    pub count_to: Option<i64>,
    /// Text after the value, such as `+` or `%`.
    pub suffix: String,
}

impl HeroStat {
    /// A fixed value, such as `HeroStat::new("99.9%", "uptime")`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into(), count_to: None, suffix: String::new() }
    }
    /// A number that counts up from zero, such as `HeroStat::counting(12500, "teams").suffix("+")`.
    pub fn counting(target: i64, label: impl Into<String>) -> Self {
        Self { count_to: Some(target), ..Self::new(String::new(), label) }
    }
    /// Adds text after the figure, such as `+` or `%`.
    pub fn suffix(self, suffix: impl Into<String>) -> Self {
        Self { suffix: suffix.into(), ..self }
    }
}

/// A row of key figures on a tinted, slightly glassy surface, for a hero's `footer`. It is a list named
/// by `label`; each item reads as its value then its label. A counting value keeps its final number for
/// assistive technology and jumps straight to it for reduced motion.
#[component]
pub fn HeroStats(
    /// The figures, in order.
    items: Vec<HeroStat>,
    /// The list's accessible name.
    #[props(default = "Key figures".to_string(), into)]
    label: String,
) -> Element {
    rsx! {
        ul { class: "hero-stats", role: "list", aria_label: "{label}",
            for (i, stat) in items.into_iter().enumerate() {
                li { key: "{i}", class: "hero-stat",
                    span { class: "hero-stat-value",
                        if let Some(target) = stat.count_to {
                            CountUp { target }
                        } else {
                            "{stat.value}"
                        }
                        if !stat.suffix.is_empty() {
                            span { "{stat.suffix}" }
                        }
                    }
                    span { class: "hero-stat-label", "{stat.label}" }
                }
            }
        }
    }
}

/// One logo in a [`LogoStrip`]: its name, an optional image and an optional link.
#[derive(Clone, Debug, PartialEq)]
pub struct LogoItem {
    /// Shown as a wordmark when there is no image, and the image's alt text when there is.
    pub name: String,
    /// The logo image's URL; without one the name is shown.
    pub src: Option<String>,
    /// Where the logo links to. Written into the `href` as given, so it must be a trusted URL (never one
    /// a visitor typed): a `javascript:` URL would run when clicked.
    pub href: Option<String>,
}

impl LogoItem {
    /// A logo shown as its name.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), src: None, href: None }
    }
    /// Shows an image instead of the name, which becomes its alt text.
    pub fn src(self, src: impl Into<String>) -> Self {
        Self { src: Some(src.into()), ..self }
    }
    /// Links the logo; `href` must be trusted (see [`LogoItem::href`](LogoItem#structfield.href)).
    pub fn href(self, href: impl Into<String>) -> Self {
        Self { href: Some(href.into()), ..self }
    }
}

/// An evenly spaced row of logos or names under a visible `label` that also names the list, for a hero's
/// `footer`. They sit muted and monochrome until hovered or focused (a linked logo is a 44px target); the
/// change is instant for reduced motion. Give `id` to fix the label's id; otherwise it comes from the scope.
#[component]
pub fn LogoStrip(
    /// The logos, in order.
    logos: Vec<LogoItem>,
    /// The base for the label's id, `{id}-label`. Defaults to one from the scope.
    #[props(default, into)]
    id: String,
    /// The visible label, which also names the list.
    #[props(default = "Trusted by".to_string(), into)]
    label: String,
) -> Element {
    let base = if id.is_empty() { format!("logo-strip-{}", current_scope_id().0) } else { id };
    let label_id = format!("{base}-label");
    rsx! {
        div { class: "logo-strip",
            p { class: "logo-strip-label", id: "{label_id}", "{label}" }
            ul { class: "logo-strip-list", role: "list", aria_labelledby: "{label_id}",
                for (i, logo) in logos.into_iter().enumerate() {
                    li { key: "{i}", class: "logo-strip-item",
                        match logo.href.clone() {
                            Some(href) => rsx! { a { class: "logo-strip-link", href, LogoMark { logo: logo.clone() } } },
                            None => rsx! { LogoMark { logo: logo.clone() } },
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn LogoMark(logo: LogoItem) -> Element {
    match logo.src {
        Some(src) => rsx! { img { class: "logo-strip-img", src, alt: "{logo.name}", loading: "lazy" } },
        None => rsx! { span { class: "logo-strip-name", "{logo.name}" } },
    }
}

/// An email sign-up: a visible label, an email [`Input`] and a submit [`Button`]. On a phone they stack;
/// from 30rem the button sits inside a pill-shaped field.
///
/// Submitting an empty or malformed address sets `aria-invalid` on the input and shows the problem in a
/// polite live region that the input's `aria-describedby` points at, so it is announced. A valid address
/// is passed, trimmed, to `onsubmit` once per submission; the field then clears and `success` is announced.
/// Each submit puts its message in a new node, so the same message after a second submit is announced again.
/// The form posts (never gets), so a submit before the page hydrates cannot put the address in the URL.
#[component]
pub fn EmailCapture(
    /// The input's id; the message's id is `{id}-message`. Defaults to one from the scope.
    #[props(default, into)]
    id: String,
    /// The visible label of the input.
    #[props(default = "Email address".to_string(), into)]
    label: String,
    #[props(default = "you@example.com".to_string(), into)] placeholder: String,
    /// The submit button's text.
    #[props(default = "Subscribe".to_string(), into)]
    button: String,
    /// Announced after a valid address is sent.
    #[props(default = "Thanks, you are on the list.".to_string(), into)]
    success: String,
    /// Receives each valid address, trimmed, once per submit.
    #[props(default)]
    onsubmit: EventHandler<String>,
) -> Element {
    let base = if id.is_empty() { format!("email-capture-{}", current_scope_id().0) } else { id };
    let message_id = format!("{base}-message");
    let mut value = use_signal(String::new);
    let mut problem = use_signal(|| None::<EmailProblem>);
    let mut sent = use_signal(|| false);
    let mut submits = use_signal(|| 0u32);
    let (class, message) = match (problem(), sent()) {
        (Some(p), _) => ("email-capture-message email-capture-message--error", p.message().to_string()),
        (None, true) => ("email-capture-message email-capture-message--ok", success),
        (None, false) => ("email-capture-message", String::new()),
    };
    rsx! {
        form {
            class: "email-capture",
            method: "post",
            novalidate: true,
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                submits += 1;
                let result = email_capture_submit(&value.peek(), |email| onsubmit.call(email));
                problem.set(result.err());
                sent.set(result.is_ok());
                if result.is_ok() {
                    value.set(String::new());
                }
            },
            label { class: "email-capture-label", r#for: "{base}", "{label}" }
            div { class: "email-capture-row",
                Input {
                    id: base.clone(),
                    name: "email",
                    input_type: InputType::Email,
                    value: value(),
                    placeholder,
                    autocomplete: "email",
                    invalid: problem().is_some(),
                    describedby: if problem().is_some() { message_id.clone() } else { String::new() },
                    oninput: move |v| {
                        value.set(v);
                        sent.set(false);
                    },
                }
                Button { variant: ButtonVariant::Primary, submit: true, "{button}" }
            }
            p { class, id: "{message_id}", aria_live: "polite",
                if !message.is_empty() {
                    // Keyed by the submit count: a new node each time, so a repeated message is announced again.
                    for n in [submits()] {
                        span { key: "{n}", "{message}" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    #[test]
    fn an_empty_or_blank_address_is_empty_and_a_malformed_one_is_invalid() {
        assert_eq!(email_problem(""), Some(EmailProblem::Empty));
        assert_eq!(email_problem("   "), Some(EmailProblem::Empty));
        for bad in ["plain", "@host.dev", "name@", "name@host", "name@.dev", "name@host.", "a b@host.dev", "a@b@host.dev", "name@host..dev", "<a>@host.dev"] {
            assert_eq!(email_problem(bad), Some(EmailProblem::Invalid), "{bad:?}");
        }
        for good in ["name@host.dev", " name.last+tag@mail.host.dev ", "x@y.co"] {
            assert_eq!(email_problem(good), None, "{good:?}");
        }
        // 254 characters is the longest address that fits a mail path.
        let host = ".dev";
        let longest = format!("{}@{}{host}", "a".repeat(64), "b".repeat(254 - 64 - 1 - host.len()));
        assert_eq!(longest.len(), 254);
        assert_eq!(email_problem(&longest), None);
        assert_eq!(email_problem(&format!("a{longest}")), Some(EmailProblem::Invalid), "255 characters");
        assert!(EmailProblem::Empty.message().contains("Enter your email"));
        assert!(EmailProblem::Invalid.message().contains("name@example.com"));
    }

    #[test]
    fn submitting_sends_a_valid_address_once_trimmed_and_an_invalid_one_never() {
        let mut sent = Vec::new();
        assert_eq!(email_capture_submit("  ada@host.dev ", |e| sent.push(e)), Ok(()));
        assert_eq!(sent, ["ada@host.dev"], "called once with the trimmed address");
        assert_eq!(email_capture_submit("", |e| sent.push(e)), Err(EmailProblem::Empty));
        assert_eq!(email_capture_submit("nope", |e| sent.push(e)), Err(EmailProblem::Invalid));
        assert_eq!(sent.len(), 1, "an empty or invalid address is never sent");
    }

    #[test]
    fn the_email_capture_is_a_labelled_form_with_an_email_input_a_submit_button_and_a_live_message() {
        fn app() -> Element {
            rsx! { EmailCapture { id: "news", button: "Join" } }
        }
        let html = render(app);
        // POST: a submit before the page hydrates cannot put the address in the URL.
        assert!(html.starts_with(r#"<form class="email-capture" method="post" novalidate"#), "{html}");
        assert!(html.contains(r#"<label class="email-capture-label" for="news">Email address</label>"#), "{html}");
        assert!(html.contains(r#"id="news""#) && html.contains(r#"type="email""#) && html.contains(r#"autocomplete="email""#), "{html}");
        assert!(html.contains(r#"type="submit""#) && html.contains("Join"), "{html}");
        assert!(html.contains(r#"<p class="email-capture-message" id="news-message" aria-live="polite"></p>"#), "{html}");
        // No error yet: nothing points at the empty message.
        assert!(!html.contains("aria-invalid") && !html.contains("aria-describedby"), "{html}");
    }

    #[test]
    fn hero_stats_are_a_named_list_of_values_and_labels_and_a_counting_one_keeps_its_final_value() {
        fn app() -> Element {
            rsx! { HeroStats { label: "In numbers", items: vec![HeroStat::counting(12500, "teams").suffix("+"), HeroStat::new("99.9%", "uptime")] } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<ul class="hero-stats" role="list" aria-label="In numbers">"#), "{html}");
        assert_eq!(html.matches(r#"<li class="hero-stat">"#).count(), 2, "{html}");
        assert!(html.contains(r#"data-target="12500""#) && html.contains("12,500") && html.contains("+</span>"), "{html}");
        assert!(html.contains(r#"<span class="hero-stat-value">99.9%</span><span class="hero-stat-label">uptime</span>"#), "{html}");
    }

    #[test]
    fn a_logo_strip_is_a_named_list_of_images_with_alt_text_names_and_links() {
        fn app() -> Element {
            rsx! { LogoStrip { id: "trust", logos: vec![LogoItem::new("Kestrel"), LogoItem::new("Brightfold").src("/b.svg"), LogoItem::new("Quillon").href("/q")] } }
        }
        let html = render(app);
        assert!(html.contains(r#"<p class="logo-strip-label" id="trust-label">Trusted by</p>"#), "{html}");
        assert!(html.contains(r#"<ul class="logo-strip-list" role="list" aria-labelledby="trust-label">"#), "{html}");
        assert!(html.contains(r#"<span class="logo-strip-name">Kestrel</span>"#), "{html}");
        assert!(html.contains(r#"src="/b.svg""#) && html.contains(r#"alt="Brightfold""#), "{html}");
        assert!(html.contains(r#"<a class="logo-strip-link" href="/q">"#), "{html}");
    }

    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    /// Tokens only, like the rest of the file: no raw colours, no px but a 1px border or a 44px target, and no
    /// fluid `clamp()`/`vw` sizes (those are the `--text-*` tokens). Fixed rem text sizes are the file's convention.
    #[test]
    fn the_layouts_are_drawn_from_tokens_with_44px_targets() {
        for rule in [".hero-stats", ".hero-stat-value", ".hero-stat-label", ".logo-strip-label", ".logo-strip-item", ".logo-strip-name", ".logo-strip-link", ".email-capture", ".email-capture-row"] {
            let d = declarations(rule);
            assert!(!d.contains('#'), "{rule} must use tokens only: {d}");
            for px in d.match_indices("px").map(|(i, _)| &d[..i]) {
                assert!(px.ends_with("44") || px.ends_with(" 1"), "{rule}: raw px other than a 1px border or a 44px target: {d}");
            }
            assert!(!d.contains("clamp(") && !d.contains("vw"), "{rule}: a fluid size belongs in a token: {d}");
            assert!(!d.contains("blur("), "{rule}: the blur goes in the @supports block: {d}");
        }
        assert!(declarations(".logo-strip-link").contains("min-height: 44px"));
        assert!(declarations(".hero-footer:empty").contains("display: none"));
    }

    #[test]
    fn the_stats_glass_is_a_blur_token_behind_a_supports_check_with_an_opaque_fallback() {
        assert!(crate::styles::TOKENS_SRC.contains("--blur-glass:"), "a blur token");
        let fallback = declarations(".hero-stats");
        assert!(fallback.contains("color-mix(in srgb, var(--color-surface) 94%, transparent)") && !fallback.contains("backdrop-filter"), "{fallback}");
        let (_, glass) = COMPONENTS_SRC.split_once("@supports (backdrop-filter: blur(1px)) {\n  .hero-stats {").expect("an @supports block");
        let glass = &glass[..glass.find('}').unwrap()];
        assert!(glass.contains("backdrop-filter: blur(var(--blur-glass))") && glass.contains("72%"), "{glass}");
    }

    #[test]
    fn the_logo_strip_is_muted_until_hovered_or_focused() {
        let item = declarations(".logo-strip-item");
        assert!(item.contains("transition") && item.contains("grayscale"), "{item}");
        assert!(declarations(".logo-strip-item:focus-within").contains("filter: none"), "lit on focus");
        let hover = COMPONENTS_SRC.split_once("@media (hover: hover) and (pointer: fine) {\n  .logo-strip-item:hover {").expect("lit on hover, where there is hover").1;
        assert!(hover[..hover.find('}').unwrap()].contains("filter: none"), "{hover}");
    }

    /// The reduced-motion rule has the same specificity as the rules it overrides, so it must come after every
    /// rule that gives the selector a transition, including the one inside the 30rem block.
    #[test]
    fn reduced_motion_drops_the_logo_and_email_transitions_after_every_rule_that_sets_them() {
        for selector in [".logo-strip-item", ".email-capture-row"] {
            let reduced = COMPONENTS_SRC
                .match_indices("@media (prefers-reduced-motion: reduce) {")
                .map(|(at, _)| (at, &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()]))
                .find(|(_, block)| block.contains(selector) && block.contains("transition: none"))
                .unwrap_or_else(|| panic!("a reduced-motion rule for {selector}"))
                .0;
            let last_set = COMPONENTS_SRC
                .match_indices(&format!("{selector} {{"))
                .map(|(at, _)| at)
                .filter(|at| {
                    let body = &COMPONENTS_SRC[*at..at + COMPONENTS_SRC[*at..].find('}').unwrap()];
                    body.contains("transition:") && !body.contains("transition: none")
                })
                .max()
                .unwrap_or_else(|| panic!("{selector} has a transition"));
            assert!(reduced > last_set, "{selector}: the reduced-motion rule at {reduced} comes before the transition at {last_set}");
        }
    }

    #[test]
    fn the_email_field_is_a_pill_with_the_button_inside_from_30rem_and_stacked_below() {
        let (_, wide) = COMPONENTS_SRC.split_once("@media (min-width: 30rem) {\n  .email-capture-row {").expect("a 30rem block");
        let wide = &wide[..wide.find('}').unwrap()];
        assert!(wide.contains("grid-template-columns") && wide.contains("var(--radius-pill)"), "{wide}");
        assert!(!declarations(".email-capture-row").contains("grid-template-columns"), "stacked on a phone");
    }
}
