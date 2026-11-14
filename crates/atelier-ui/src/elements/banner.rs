use dioxus::prelude::*;

use super::input::non_empty;

/// The tone of a [`Banner`]: one of the status colours, or neutral.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerTone {
    /// News, such as a new feature: the info colour.
    #[default]
    Info,
    /// Something went well: the success colour.
    Success,
    /// Something needs attention soon, such as planned downtime: the warning colour.
    Warning,
    /// Something is wrong now, such as an outage: the danger colour.
    Danger,
    /// No status: the muted text colour.
    Neutral,
}

impl BannerTone {
    /// The tone's modifier class, `banner--info` and so on.
    pub fn class(self) -> &'static str {
        match self {
            BannerTone::Info => "banner banner--info",
            BannerTone::Success => "banner banner--success",
            BannerTone::Warning => "banner banner--warning",
            BannerTone::Danger => "banner banner--danger",
            BannerTone::Neutral => "banner banner--neutral",
        }
    }

    /// The message's live role: `alert` (assertive) for warning and danger, which the reader needs now, as for
    /// [`Alert`](super::Alert); a polite `status` for the rest.
    pub fn role(self) -> &'static str {
        match self {
            BannerTone::Warning | BannerTone::Danger => "alert",
            BannerTone::Info | BannerTone::Success | BannerTone::Neutral => "status",
        }
    }

    /// A decorative glyph, so the tone is never told by colour alone.
    fn icon(self) -> &'static str {
        match self {
            BannerTone::Info | BannerTone::Neutral => "i",
            BannerTone::Success => "✓",
            BannerTone::Warning | BannerTone::Danger => "!",
        }
    }
}

/// A full-width announcement bar across the top of a page or a panel, such as
/// `Banner { title: "New: dark mode", dismissible: true, open: shown(), ondismiss: move |_| shown.set(false), "Try it." }`.
///
/// A `role="region"` landmark named `label` (by default the `title`, else "Announcement"), so it can be found and
/// skipped. Inside it the message (an icon, the bold `title` and `children`) is a live region: a polite
/// `role="status"` for info, success and neutral, an assertive `role="alert"` for warning and danger (see
/// [`BannerTone::role`]); live regions announce changes, so a banner already there when the page loads is found by
/// its landmark rather than read out, and one shown later is announced. An optional `action` (a link or button) follows the message. With `dismissible` a 44px
/// native close button named `dismiss_label` ("Dismiss") calls `ondismiss`; the banner is controlled, so it stays
/// until the caller sets `open` to false, and remembering a dismissal is up to the caller too. On a phone the parts
/// wrap under one another; nothing scrolls sideways. Tones come from the status tokens, as for Alert; it eases in
/// and holds still for reduced motion.
#[component]
pub fn Banner(
    /// The colour and live role.
    #[props(default)]
    tone: BannerTone,
    /// The bold first words, and the region's name unless `label` is set.
    #[props(default, into)]
    title: String,
    /// The region's name.
    #[props(default, into)]
    label: String,
    /// Whether it is shown. Set it to false from `ondismiss` to dismiss it.
    #[props(default = true)]
    open: bool,
    /// Show the 44px dismiss button.
    #[props(default)]
    dismissible: bool,
    /// The dismiss button's name.
    #[props(default = "Dismiss".to_string(), into)]
    dismiss_label: String,
    /// Called when the dismiss button is pressed.
    #[props(default)]
    ondismiss: Option<EventHandler<()>>,
    /// A link or button after the message.
    #[props(default)]
    action: Option<Element>,
    /// The region's `id`.
    #[props(default)]
    id: String,
    /// The message.
    children: Element,
) -> Element {
    if !open {
        return rsx! {};
    }
    let name = match (label.is_empty(), title.is_empty()) {
        (false, _) => label,
        (true, false) => title.clone(),
        (true, true) => "Announcement".to_string(),
    };
    rsx! {
        div { class: tone.class(), id: non_empty(&id), role: "region", aria_label: "{name}",
            div { class: "banner-message", role: tone.role(),
                span { class: "banner-icon", aria_hidden: "true", {tone.icon()} }
                p { class: "banner-text",
                    if !title.is_empty() {
                        strong { class: "banner-title", "{title}" }
                        " "
                    }
                    {children}
                }
            }
            if let Some(action) = action {
                div { class: "banner-action", {action} }
            }
            if dismissible {
                button {
                    class: "banner-dismiss",
                    r#type: "button",
                    aria_label: "{dismiss_label}",
                    onclick: move |_| {
                        if let Some(ondismiss) = ondismiss {
                            ondismiss.call(());
                        }
                    },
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

    const TONES: [BannerTone; 5] = [BannerTone::Info, BannerTone::Success, BannerTone::Warning, BannerTone::Danger, BannerTone::Neutral];

    #[test]
    fn urgent_tones_are_an_alert_and_the_rest_a_polite_status() {
        let roles: Vec<&str> = TONES.iter().map(|t| t.role()).collect();
        assert_eq!(roles, ["status", "status", "alert", "alert", "status"]);
        let classes: Vec<&str> = TONES.iter().map(|t| t.class()).collect();
        assert_eq!(classes, ["banner banner--info", "banner banner--success", "banner banner--warning", "banner banner--danger", "banner banner--neutral"]);
        assert_eq!(BannerTone::default(), BannerTone::Info);
    }

    #[test]
    fn it_is_a_named_region_with_a_live_message_an_action_and_a_named_dismiss() {
        fn app() -> Element {
            rsx! {
                Banner { id: "b", tone: BannerTone::Danger, title: "Outage", dismissible: true, ondismiss: move |_| {}, action: rsx! { a { href: "/status", "Status page" } },
                    "Payments are failing."
                }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="banner banner--danger" id="b" role="region" aria-label="Outage"><div class="banner-message" role="alert">"#), "{html}");
        assert!(html.contains(r#"<span class="banner-icon" aria-hidden="true">!</span><p class="banner-text"><strong class="banner-title">Outage</strong> Payments are failing.</p>"#), "{html}");
        assert!(html.contains(r#"<div class="banner-action"><a href="/status">Status page</a></div>"#), "{html}");
        assert!(html.contains(r#"<button class="banner-dismiss" type="button" aria-label="Dismiss"><span aria-hidden="true">×</span></button>"#), "{html}");
    }

    #[test]
    fn it_is_named_by_its_label_or_a_default_and_shows_nothing_once_closed() {
        fn plain() -> Element {
            rsx! { Banner { "Hello." } }
        }
        let html = render(plain);
        assert!(html.contains(r#"role="region" aria-label="Announcement""#) && html.contains(r#"role="status""#), "{html}");
        assert!(!html.contains("<button") && !html.contains("banner-title") && !html.contains("banner-action"), "{html}");
        fn labelled() -> Element {
            rsx! { Banner { label: "Site notice", title: "New", dismiss_label: "Hide notice", dismissible: true, "Hi." } }
        }
        let html = render(labelled);
        assert!(html.contains(r#"aria-label="Site notice""#) && html.contains(r#"aria-label="Hide notice""#), "{html}");
        fn closed() -> Element {
            rsx! { Banner { open: false, dismissible: true, "Gone." } }
        }
        assert_eq!(render(closed), "", "the caller's open decides");
    }

    /// The lengths the banner may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 6] = [
        "100%", // the message takes a 256px column at least, or the whole bar when that is narrower
        "1px",  // the hairline under the bar
        "4px",  // the tone edge, as wide as Alert's
        "44px", // the dismiss button, a touch target
        "8%",   // the tint under the text, as Alert's (the contrast test reads it)
        "2px",  // the focus ring, as wide as the page's own
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_a_44px_dismiss_and_wraps_on_a_phone() {
        crate::styles::css::assert_tokens_only("Banner", &OWN_LENGTHS);
        let css = crate::styles::css::section("Banner");
        let rule = |s: &str| crate::styles::css::rule(css, s);
        for tone in ["info", "success", "warning", "danger"] {
            assert!(rule(&format!(".banner--{tone}")).contains(&format!("--banner-tone: var(--color-{tone})")), "{tone}");
        }
        assert!(rule(".banner--neutral").contains("--banner-tone: var(--color-text-muted)"));
        assert!(rule(".banner").contains("flex-wrap: wrap") && rule(".banner").contains("animation: banner-in"), "{css}");
        assert!(rule(".banner-dismiss").contains("min-width: 44px") && rule(".banner-dismiss").contains("min-height: 44px"));
        let reduced = css.split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion block");
        assert!(reduced.contains(".banner { animation: none; }") && reduced.contains("transition: none !important"), "{reduced}");
    }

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

    #[test]
    fn each_tone_keeps_its_contrast_on_the_tint_in_every_palette_and_theme() {
        // The bar is the tone tinted 8% into the surface; on it the text needs 4.5:1, the tone edge and the icon's
        // circle 3:1, and the icon's glyph (the surface colour on the tone) 4.5:1.
        let (tokens, palettes) = (crate::styles::TOKENS_SRC, crate::styles::PALETTES_SRC);
        let mut slugs: Vec<&str> = palettes.split(r#":root[data-palette=""#).skip(1).map(|s| &s[..s.find('"').unwrap()]).collect();
        slugs.dedup();
        assert_eq!(slugs.len(), 7, "{slugs:?}");
        for dark in [false, true] {
            let root = if dark { r#":root[data-theme="dark"]"# } else { ":root" };
            for slug in &slugs {
                let sel = if dark { format!(r#":root[data-palette="{slug}"][data-theme="dark"]"#) } else { format!(r#":root[data-palette="{slug}"]:not([data-theme="dark"])"#) };
                let (surface, text) = (token(palettes, &sel, "--color-surface"), token(palettes, &sel, "--color-text"));
                for tone in ["info", "success", "warning", "danger", "neutral"] {
                    let fg = if tone == "neutral" { token(palettes, &sel, "--color-text-muted") } else { token(tokens, root, &format!("--color-{tone}")) };
                    let tinted = [0, 1, 2].map(|i| fg[i] * 0.08 + surface[i] * 0.92);
                    for (what, c, need) in [("text on the tint", contrast(text, tinted), 4.5), ("the edge on the tint", contrast(fg, tinted), 3.0), ("the glyph", contrast(surface, fg), 4.5)] {
                        assert!(c >= need, "{slug} dark={dark}: {tone} {what} is {c:.2}:1");
                    }
                }
            }
        }
    }
}
