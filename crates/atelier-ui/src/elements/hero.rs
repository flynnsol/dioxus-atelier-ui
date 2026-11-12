use dioxus::prelude::*;

/// How a hero is laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeroVariant {
    /// Everything centred: tag, headline, supporting line, actions (the Atelier H1).
    #[default]
    Centered,
    /// Text on one side and media (a product shot, an object) on the other from 48rem; stacked on a phone (H4).
    Split,
}

/// What sits behind a hero. Every option is drawn from the palette tokens, so the text stays readable
/// in every palette and in dark mode.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum HeroBackground {
    /// The soft accent glow behind the headline (the current look).
    #[default]
    Plain,
    /// A linear wash from a hint of the accent into the page background.
    Gradient,
    /// A photo, covered by a scrim in the page background colour so the text keeps its contrast.
    /// The URL is percent-encoded where needed so it cannot break out of the CSS `url()`.
    Image(String),
    /// Layered radial gradients in the accent and surface tokens.
    Mesh,
}

/// Where the hero's text lines up. Left unset, the variant decides: centred for
/// [`HeroVariant::Centered`], start for [`HeroVariant::Split`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeroAlign {
    Start,
    Centre,
    End,
}

/// How much room the hero takes: its padding and headline size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeroSize {
    /// Tighter padding and an h2-sized headline, for an inner page.
    Small,
    /// The current look.
    #[default]
    Medium,
    /// More padding, for a landing page that wants the hero to fill the first screen.
    Large,
}

/// A cap on the width of the hero's text, inside the page container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeroWidth {
    /// No cap beyond the container (the current look).
    #[default]
    Full,
    /// About 64rem: room for a wide headline.
    Wide,
    /// About 40rem: a single readable column.
    Narrow,
}

impl HeroBackground {
    fn class(&self) -> &'static str {
        match self {
            HeroBackground::Plain => "",
            HeroBackground::Gradient => " hero--bg-gradient",
            HeroBackground::Image(_) => " hero--bg-image",
            HeroBackground::Mesh => " hero--bg-mesh",
        }
    }
}

/// Wraps a URL in a quoted CSS `url()`, percent-encoding every character that could end the string,
/// the function or the declaration (quotes, brackets, backslashes, semicolons, whitespace, controls).
pub(crate) fn css_url(url: &str) -> String {
    let mut out = String::from("url(\"");
    for c in url.chars() {
        if c.is_ascii_alphanumeric() || "-._~:/?#[]@!$&*+,=%".contains(c) || (!c.is_ascii() && !c.is_control() && !c.is_whitespace()) {
            out.push(c);
        } else {
            let mut buf = [0u8; 4];
            for b in c.encode_utf8(&mut buf).bytes() {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out.push_str("\")");
    out
}

/// The first section of a page: a tag, a headline, a supporting line and the actions.
///
/// The headline is the page's `h1`. Pass `level: 2` when a hero sits inside a page that already has one
/// (a demo, a second landing section). Empty `tag` and `lede` are left out. `media` is shown in the
/// split variant only. `footer` is a full-width row under the text and media, for [`HeroStats`](super::HeroStats)
/// or a [`LogoStrip`](super::LogoStrip); an [`EmailCapture`](super::EmailCapture) fits in `actions`. `background` picks what sits behind it (see [`HeroBackground`]); `align`,
/// `size` and `width` line up, scale and cap the text (see [`HeroAlign`], [`HeroSize`], [`HeroWidth`]).
#[component]
pub fn Hero(
    title: String,
    #[props(default)] variant: HeroVariant,
    #[props(default)] background: HeroBackground,
    #[props(default)] align: Option<HeroAlign>,
    #[props(default)] size: HeroSize,
    #[props(default)] width: HeroWidth,
    #[props(default)] tag: String,
    #[props(default)] lede: String,
    #[props(default = 1)] level: u8,
    #[props(default = rsx! {})] actions: Element,
    #[props(default = rsx! {})] media: Element,
    #[props(default = rsx! {})] footer: Element,
) -> Element {
    let layout = match variant {
        HeroVariant::Centered => "hero--centered",
        HeroVariant::Split => "hero--split",
    };
    let align = match align {
        None => "",
        Some(HeroAlign::Start) => " hero--align-start",
        Some(HeroAlign::Centre) => " hero--align-centre",
        Some(HeroAlign::End) => " hero--align-end",
    };
    let size = match size {
        HeroSize::Small => " hero--sm",
        HeroSize::Medium => "",
        HeroSize::Large => " hero--lg",
    };
    let width = match width {
        HeroWidth::Full => "",
        HeroWidth::Wide => " hero--wide",
        HeroWidth::Narrow => " hero--narrow",
    };
    let class = format!("hero {layout}{}{align}{size}{width} container", background.class());
    let style = match &background {
        HeroBackground::Image(url) if !url.is_empty() => Some(format!("--hero-image:{}", css_url(url))),
        _ => None,
    };
    let split = variant == HeroVariant::Split;
    rsx! {
        section { class, style,
            div { class: "hero-copy",
                if !tag.is_empty() {
                    span { class: "pill", "{tag}" }
                }
                if level == 1 {
                    h1 { "{title}" }
                } else {
                    h2 { class: "hero-title", "{title}" }
                }
                if !lede.is_empty() {
                    p { class: "hero-lede", "{lede}" }
                }
                div { class: "hero-actions", {actions} }
            }
            if split {
                div { class: "hero-media", {media} }
            }
            div { class: "hero-footer", {footer} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn a_hero_has_the_headline_as_the_page_h1_with_tag_lede_and_actions() {
        fn app() -> Element {
            rsx! { Hero { title: "Build faster", tag: "New", lede: "A short line.", actions: rsx! { a { id: "go", href: "/", "Go" } } } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="hero hero--centered container""#), "{html}");
        assert!(html.contains("<h1") && html.contains("Build faster"), "{html}");
        assert!(html.contains(r#"class="pill""#) && html.contains("New"), "{html}");
        assert!(html.contains(r#"class="hero-lede""#) && html.contains("A short line."), "{html}");
        assert!(html.contains(r#"class="hero-actions""#) && html.contains(r#"id="go""#), "{html}");
    }

    #[test]
    fn an_empty_tag_and_lede_leave_nothing_behind() {
        fn app() -> Element {
            rsx! { Hero { title: "Just a title" } }
        }
        let html = render(app);
        assert!(!html.contains("pill") && !html.contains("hero-lede"), "{html}");
        // The actions row is always there but empty, and CSS hides an empty one.
        assert!(html.contains(r#"<div class="hero-actions"></div>"#), "{html}");
    }

    #[test]
    fn level_two_makes_the_headline_an_h2_so_the_page_keeps_a_single_h1() {
        fn app() -> Element {
            rsx! { Hero { title: "Second", level: 2 } }
        }
        let html = render(app);
        assert!(html.contains("<h2") && !html.contains("<h1"), "{html}");
    }

    #[test]
    fn the_split_variant_shows_the_media_beside_the_text() {
        fn app() -> Element {
            rsx! { Hero { title: "Split", variant: HeroVariant::Split, media: rsx! { img { id: "shot", alt: "" } } } }
        }
        let html = render(app);
        assert!(html.contains("hero--split"), "{html}");
        assert!(html.contains(r#"class="hero-media""#) && html.contains(r#"id="shot""#), "{html}");
    }

    #[test]
    fn the_centred_variant_ignores_media() {
        fn app() -> Element {
            rsx! { Hero { title: "Centred", media: rsx! { img { id: "shot", alt: "" } } } }
        }
        assert!(!render(app).contains("hero-media"));
    }

    #[test]
    fn the_plain_background_keeps_the_current_look() {
        fn app() -> Element {
            rsx! { Hero { title: "Plain", background: HeroBackground::Plain } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="hero hero--centered container""#), "{html}");
        assert!(!html.contains("hero--bg-") && !html.contains("style="), "{html}");
    }

    #[test]
    fn gradient_and_mesh_backgrounds_add_a_class_only() {
        fn gradient() -> Element {
            rsx! { Hero { title: "G", background: HeroBackground::Gradient } }
        }
        fn mesh() -> Element {
            rsx! { Hero { title: "M", variant: HeroVariant::Split, background: HeroBackground::Mesh } }
        }
        let g = render(gradient);
        assert!(g.contains(r#"class="hero hero--centered hero--bg-gradient container""#), "{g}");
        let m = render(mesh);
        assert!(m.contains(r#"class="hero hero--split hero--bg-mesh container""#), "{m}");
        assert!(!g.contains("style=") && !m.contains("style="), "{g}{m}");
    }

    #[test]
    fn an_image_background_sets_the_url_as_a_custom_property() {
        fn app() -> Element {
            rsx! { Hero { title: "I", background: HeroBackground::Image("/img/hero.jpg".into()) } }
        }
        let html = render(app);
        assert!(html.contains("hero--bg-image"), "{html}");
        assert!(html.contains(r#"style="--hero-image:url(&#34;/img/hero.jpg&#34;)""#), "{html}");
    }

    #[test]
    fn an_image_url_cannot_break_out_of_the_css_url() {
        let out = css_url(r#"x.png"); background: red; --a: url("y"#);
        assert!(out.starts_with("url(\"") && out.ends_with("\")"), "{out}");
        let inner = &out[5..out.len() - 2];
        for bad in ['"', '\'', '(', ')', '\\', ';', ' ', '\n', '<', '>', '{', '}'] {
            assert!(!inner.contains(bad), "{bad:?} in {out}");
        }
        assert_eq!(css_url("a\\b\nc"), r#"url("a%5Cb%0Ac")"#);
        assert_eq!(css_url("https://x.dev/a.png?w=1&h=2#f"), r#"url("https://x.dev/a.png?w=1&h=2#f")"#);
    }

    #[test]
    fn the_default_alignment_size_and_width_add_no_class() {
        fn app() -> Element {
            rsx! { Hero { title: "D", size: HeroSize::Medium, width: HeroWidth::Full } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="hero hero--centered container""#), "{html}");
    }

    #[test]
    fn alignment_size_and_width_each_add_a_class() {
        fn start() -> Element {
            rsx! { Hero { title: "S", align: HeroAlign::Start, size: HeroSize::Small, width: HeroWidth::Narrow } }
        }
        fn centre() -> Element {
            rsx! { Hero { title: "C", variant: HeroVariant::Split, align: HeroAlign::Centre, size: HeroSize::Large, width: HeroWidth::Wide } }
        }
        fn end() -> Element {
            rsx! { Hero { title: "E", background: HeroBackground::Mesh, align: HeroAlign::End } }
        }
        let s = render(start);
        assert!(s.contains(r#"class="hero hero--centered hero--align-start hero--sm hero--narrow container""#), "{s}");
        let c = render(centre);
        assert!(c.contains(r#"class="hero hero--split hero--align-centre hero--lg hero--wide container""#), "{c}");
        let e = render(end);
        assert!(e.contains(r#"class="hero hero--centered hero--bg-mesh hero--align-end container""#), "{e}");
    }

    #[test]
    fn the_footer_is_a_full_width_row_after_the_text_and_media() {
        fn app() -> Element {
            rsx! { Hero { title: "F", variant: HeroVariant::Split, footer: rsx! { p { id: "stats" } } } }
        }
        let html = render(app);
        let footer = html.find(r#"<div class="hero-footer"><p id="stats"></p></div>"#).expect(&html);
        assert!(html.find("hero-media").unwrap() < footer, "{html}");
    }

    #[test]
    fn an_empty_footer_has_no_children_so_css_empty_hides_it() {
        fn app() -> Element {
            rsx! { Hero { title: "F" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<div class="hero-footer"></div>"#), "no text or comment node inside: {html}");
    }

    #[test]
    fn an_empty_image_url_falls_back_to_the_scrim_without_a_url() {
        fn app() -> Element {
            rsx! { Hero { title: "E", background: HeroBackground::Image(String::new()) } }
        }
        let html = render(app);
        assert!(html.contains("hero--bg-image") && !html.contains("url("), "{html}");
    }
}
