use dioxus::prelude::*;

/// The tone of an [`Alert`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertTone {
    #[default]
    Info,
    Success,
    Warning,
    Danger,
}

impl AlertTone {
    pub fn class(self) -> &'static str {
        match self {
            AlertTone::Info => "alert alert--info",
            AlertTone::Success => "alert alert--success",
            AlertTone::Warning => "alert alert--warning",
            AlertTone::Danger => "alert alert--danger",
        }
    }

    /// `status` (polite) for news the reader can take in their own time; `alert` (assertive) when it needs them now.
    pub fn role(self) -> &'static str {
        match self {
            AlertTone::Info | AlertTone::Success => "status",
            AlertTone::Warning | AlertTone::Danger => "alert",
        }
    }

    /// A decorative glyph, so the tone is never told by colour alone.
    fn icon(self) -> &'static str {
        match self {
            AlertTone::Info => "i",
            AlertTone::Success => "✓",
            AlertTone::Warning | AlertTone::Danger => "!",
        }
    }
}

/// An inline message in an info, success, warning or danger tone, with an optional `title`.
///
/// Info and success are a polite `role="status"`; warning and danger are an assertive `role="alert"`.
/// Pass `onclose` to show a close button: a native `<button>`, so Space and Enter press it, named by
/// `close_label` ("Dismiss" by default) and at least 44px square. Removing the alert is up to the caller.
/// It eases in when it appears, and holds still for prefers-reduced-motion.
#[component]
pub fn Alert(
    #[props(default)] tone: AlertTone,
    #[props(default, into)] title: String,
    #[props(default = "Dismiss".to_string(), into)] close_label: String,
    onclose: Option<EventHandler<()>>,
    children: Element,
) -> Element {
    rsx! {
        div { class: tone.class(), role: tone.role(),
            span { class: "alert-icon", aria_hidden: "true", {tone.icon()} }
            div { class: "alert-body",
                if !title.is_empty() {
                    p { class: "alert-title", "{title}" }
                }
                {children}
            }
            if let Some(onclose) = onclose {
                button {
                    class: "alert-close",
                    r#type: "button",
                    aria_label: "{close_label}",
                    onclick: move |_| onclose.call(()),
                    span { aria_hidden: "true", "×" }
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
    fn renders_its_title_and_message_with_a_decorative_icon() {
        fn app() -> Element {
            rsx! { Alert { title: "Saved", "Your changes are live." } }
        }
        let html = render(app);
        assert!(html.starts_with("<div") && html.contains(r#"class="alert alert--info""#), "{html}");
        assert!(html.contains(r#"<p class="alert-title">Saved</p>"#), "{html}");
        assert!(html.contains("Your changes are live."), "{html}");
        assert!(html.contains(r#"class="alert-icon" aria-hidden="true""#), "the icon is decorative: {html}");
        fn untitled() -> Element {
            rsx! { Alert { "Just a line." } }
        }
        assert!(!render(untitled).contains("alert-title"), "no empty title");
    }

    #[test]
    fn quiet_tones_are_a_polite_status_and_urgent_ones_an_alert() {
        assert_eq!(AlertTone::Info.class(), "alert alert--info");
        assert_eq!(AlertTone::Success.class(), "alert alert--success");
        assert_eq!(AlertTone::Warning.class(), "alert alert--warning");
        assert_eq!(AlertTone::Danger.class(), "alert alert--danger");
        assert_eq!(AlertTone::Info.role(), "status");
        assert_eq!(AlertTone::Success.role(), "status");
        assert_eq!(AlertTone::Warning.role(), "alert");
        assert_eq!(AlertTone::Danger.role(), "alert");
        fn danger() -> Element {
            rsx! { Alert { tone: AlertTone::Danger, "Payment failed." } }
        }
        let html = render(danger);
        assert!(html.contains(r#"role="alert""#) && html.contains("alert--danger"), "{html}");
        fn info() -> Element {
            rsx! { Alert { "Heads up." } }
        }
        assert!(render(info).contains(r#"role="status""#));
    }

    #[test]
    fn the_close_button_appears_only_with_onclose_and_is_a_named_native_button() {
        fn plain() -> Element {
            rsx! { Alert { "No close." } }
        }
        assert!(!render(plain).contains("<button"), "no close button without onclose");
        fn closable() -> Element {
            rsx! { Alert { tone: AlertTone::Success, onclose: move |_| {}, "Done." } }
        }
        let html = render(closable);
        let at = html.find("<button").expect("a close button");
        let open = &html[at..at + html[at..].find('>').unwrap()];
        // A <button> is focusable, and the browser turns Space and Enter into the click that calls onclose.
        assert!(open.contains(r#"class="alert-close""#) && open.contains(r#"type="button""#), "{open}");
        assert!(open.contains(r#"aria-label="Dismiss""#), "the × needs a name: {open}");
        assert!(!open.contains("tabindex") && !open.contains("disabled"), "it stays in the tab order: {open}");
        fn labelled() -> Element {
            rsx! { Alert { onclose: move |_| {}, close_label: "Hide notice", "Done." } }
        }
        assert!(render(labelled).contains(r#"aria-label="Hide notice""#));
    }

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn tones_come_from_tokens_and_the_close_is_a_44px_target() {
        for tone in ["info", "success", "warning", "danger"] {
            let rule = declarations(&format!(".alert--{tone}"));
            assert!(rule.contains("--alert-tone: var(--color-"), "{tone}: {rule}");
        }
        for tone in TONES {
            let rule = declarations(&format!(".alert--{tone}"));
            assert!(rule.contains(&format!("--alert-tone: var(--color-{tone})")), "each tone uses its status token: {rule}");
        }
        let close = declarations(".alert-close");
        assert!(close.contains("min-width: 44px") && close.contains("min-height: 44px"), "{close}");
        for rule in [".alert", ".alert-icon", ".alert-close"] {
            assert!(!declarations(rule).contains('#'), "colours come from tokens in {rule}");
        }
    }

    const TONES: [&str; 4] = ["info", "success", "warning", "danger"];

    fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
        let lum = |c: [f64; 3]| {
            let f = |v: f64| {
                let v = v / 255.0;
                if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
        };
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    /// The hex value of `--name` in the first block of `css` whose selector is exactly `selector`.
    fn token(css: &str, selector: &str, name: &str) -> [f64; 3] {
        let at = css.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} missing"));
        let body = &css[at..at + css[at..].find('}').unwrap()];
        let line = body.lines().find(|l| l.trim_start().starts_with(&format!("{name}:"))).unwrap_or_else(|| panic!("{name} in {selector}"));
        let h = line.split(':').nth(1).unwrap().split(';').next().unwrap().trim().trim_start_matches('#');
        [0, 2, 4].map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap() as f64)
    }

    /// The `--alert-tint` percentage a tone's rule sets, or the `.alert` default.
    fn tint(rule: &str) -> Option<f64> {
        let at = rule.find("--alert-tint:")?;
        rule[at + 13..].split('%').next()?.trim().parse().ok()
    }

    #[test]
    fn each_tone_keeps_4_5_to_1_on_the_page_and_surface_of_every_palette_in_both_themes() {
        // The tone draws the stripe and the icon (the surface colour on the tone), and tints the surface under the text.
        let (tokens, palettes) = (crate::styles::TOKENS_SRC, crate::styles::PALETTES_SRC);
        let mut slugs: Vec<&str> = palettes.split(r#":root[data-palette=""#).skip(1).map(|s| &s[..s.find('"').unwrap()]).collect();
        slugs.dedup();
        assert_eq!(slugs.len(), 7, "{slugs:?}");
        let base_tint = tint(&declarations(".alert")).expect("a default tint");
        for dark in [false, true] {
            let root = if dark { r#":root[data-theme="dark"]"# } else { ":root" };
            for slug in &slugs {
                let sel = if dark {
                    format!(r#":root[data-palette="{slug}"][data-theme="dark"]"#)
                } else {
                    format!(r#":root[data-palette="{slug}"]:not([data-theme="dark"])"#)
                };
                let (bg, surface, text) = (token(palettes, &sel, "--color-bg"), token(palettes, &sel, "--color-surface"), token(palettes, &sel, "--color-text"));
                for tone in TONES {
                    let fg = token(tokens, root, &format!("--color-{tone}"));
                    let p = tint(&declarations(&format!(".alert--{tone}"))).unwrap_or(base_tint) / 100.0;
                    let tinted = [0, 1, 2].map(|i| fg[i] * p + surface[i] * (1.0 - p));
                    for (what, c) in [("the page", contrast(fg, bg)), ("the surface", contrast(fg, surface)), ("text on the tint", contrast(text, tinted))] {
                        assert!(c >= 4.5, "{slug} dark={dark}: {tone} against {what} is {c:.2}:1");
                    }
                }
            }
        }
    }

    #[test]
    fn it_eases_in_but_holds_still_for_reduced_motion() {
        assert!(declarations(".alert").contains("animation: alert-in"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .find(|b| b.contains(".alert"))
            .expect("a reduced-motion rule for the alert");
        assert!(reduced.contains("animation: none"), "{reduced}");
    }
}
