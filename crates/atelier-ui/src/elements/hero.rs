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

/// Where the hero's media sits. Left unset, the variant decides: [`HeroVariant::Split`] means `End`,
/// [`HeroVariant::Centered`] means `None`. On a phone every placement but `Background` stacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeroMedia {
    /// Text only: the media is left out and no empty column is kept for it.
    None,
    /// Beside the text, after it (on the right in a left-to-right page). The split hero's look.
    End,
    /// Beside the text, before it (on the left in a left-to-right page).
    Start,
    /// Full width over the text.
    Above,
    /// Full width under the text.
    Below,
    /// Behind the text, under the same scrim as [`HeroBackground::Image`], in place of the `background`.
    /// Use this for a real `img` (with its alt text, or a [`HeroImage::decorative`] one); keep
    /// `HeroBackground::Image` for a CSS-only pattern or texture.
    Background,
}

/// The shape of the media box. The media is cropped to fill it (`object-fit: cover` for an image).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeroRatio {
    /// The media's own shape.
    #[default]
    Auto,
    /// 16:9, a screenshot or a video still.
    Wide,
    /// 4:3, a photo.
    Standard,
    /// 1:1.
    Square,
}

/// An image for the hero's media: a plain `img`, cropped to its box and rounded like a card.
///
/// The alt text is required: describe what the image shows, or say it is decorative with
/// [`HeroImage::decorative`], which renders `alt=""` so a screen reader skips it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeroImage {
    src: String,
    alt: String,
}

impl HeroImage {
    /// An image that carries meaning, described by `alt`.
    pub fn new(src: impl Into<String>, alt: impl Into<String>) -> Self {
        Self { src: src.into(), alt: alt.into() }
    }

    /// An image that is only decoration: rendered with an explicitly empty alt.
    pub fn decorative(src: impl Into<String>) -> Self {
        Self::new(src, "")
    }
}

/// True for an element with nothing in it, so an unused slot leaves no box behind: the default `rsx! {}`, an
/// `if` whose condition is false and a `for` over nothing count, at any depth of fragments. A component counts
/// as content even if it renders nothing, since that is only known once it runs; pass
/// `media_position: HeroMedia::None` for that case.
fn is_blank(element: &Element) -> bool {
    use dioxus::dioxus_core::{DynamicNode, TemplateNode};
    let Ok(node) = element else { return true };
    node.template.roots.iter().all(|root| match root {
        TemplateNode::Dynamic { id } => match &node.dynamic_nodes[*id] {
            DynamicNode::Placeholder(_) => true,
            DynamicNode::Fragment(nodes) => nodes.iter().all(|n| is_blank(&Ok(n.clone()))),
            _ => false,
        },
        _ => false,
    })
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
/// (a demo, a second landing section). Empty `tag` and `lede` are left out.
///
/// `media` is any block. `media_image` is a [`HeroImage`]; when both are given the image wins and `media` is
/// not rendered. Either is placed by `media_position` (see [`HeroMedia`]; left unset, only the split variant
/// shows it, at the end). With no media there is no media box at all: an empty `rsx! {}`, a false `if` and a `for`
/// over nothing count as no media, while a component always counts as media (use `HeroMedia::None` to hide one).
/// `media_ratio` crops the media to a shape ([`HeroRatio`]: an `img`, `video`, `svg` or `picture` is cropped
/// with `object-fit: cover`, a block is stretched to fill), and `media_frame` gives it a border and a soft shadow.
///
/// `media_first` picks whether the media comes before or after the text in the reading order, which is also
/// how it stacks on a phone. Left unset, it follows the placement: before for `Start` and `Above`, after for
/// `End` and `Below`. From 48rem the placement still puts the media on its side, so a `media_first` that
/// contradicts the placement (say `Start` with `media_first: false`) reads text first but shows the media
/// first on a wide screen. Behind the text (`Background`) the order makes no visual difference.
///
/// `footer` is a full-width row under the text and media, for [`HeroStats`](super::HeroStats)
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
    /// Any block as the media. Not rendered when `media_image` is set: the image takes precedence.
    #[props(default = rsx! {})]
    media: Element,
    #[props(default)] media_position: Option<HeroMedia>,
    /// An image as the media. Takes precedence over `media`, which is then not rendered.
    #[props(default)]
    media_image: Option<HeroImage>,
    #[props(default)] media_ratio: HeroRatio,
    #[props(default)] media_frame: bool,
    #[props(default)] media_first: Option<bool>,
    #[props(default = rsx! {})] footer: Element,
) -> Element {
    let placement = media_position.unwrap_or(match variant {
        HeroVariant::Split => HeroMedia::End,
        HeroVariant::Centered => HeroMedia::None,
    });
    let has_media = placement != HeroMedia::None && (media_image.is_some() || !is_blank(&media));
    let behind = has_media && placement == HeroMedia::Background;
    let media_before = placement == HeroMedia::Background
        || media_first.unwrap_or(matches!(placement, HeroMedia::Start | HeroMedia::Above));
    let position = match media_position {
        None => "",
        Some(HeroMedia::None) => " hero--media-none",
        Some(HeroMedia::End) => " hero--media-end",
        Some(HeroMedia::Start) => " hero--media-start",
        Some(HeroMedia::Above) => " hero--media-above",
        Some(HeroMedia::Below) => " hero--media-below",
        Some(HeroMedia::Background) => " hero--media-background",
    };
    let media_class = if behind {
        "hero-media hero-media--background".to_string()
    } else {
        let ratio = match media_ratio {
            HeroRatio::Auto => "",
            HeroRatio::Wide => " hero-media--ratio hero-media--16x9",
            HeroRatio::Standard => " hero-media--ratio hero-media--4x3",
            HeroRatio::Square => " hero-media--ratio hero-media--1x1",
        };
        format!("hero-media{ratio}{}", if media_frame { " hero-media--framed" } else { "" })
    };
    let media_box = if has_media {
        rsx! {
            div { class: media_class,
                if let Some(image) = &media_image {
                    img { class: "hero-image", src: "{image.src}", alt: "{image.alt}" }
                } else {
                    {media}
                }
            }
        }
    } else {
        rsx! {}
    };
    // Media behind the text replaces the background; without media the background prop still applies.
    let backdrop = if behind { " hero--bg-media" } else { background.class() };
    let background = if behind { HeroBackground::Plain } else { background };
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
    let class = format!("hero {layout}{position}{backdrop}{align}{size}{width} container");
    let style = match &background {
        HeroBackground::Image(url) if !url.is_empty() => Some(format!("--hero-image:{}", css_url(url))),
        _ => None,
    };
    rsx! {
        section { class, style,
            if media_before {
                {media_box.clone()}
            }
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
            if !media_before {
                {media_box}
            }
            div { class: "hero-footer", {footer} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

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
            rsx! { Hero { title: "F", variant: HeroVariant::Split, media: rsx! { img { alt: "" } }, footer: rsx! { p { id: "stats" } } } }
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

    /// Where `needle` first appears, or a failure that prints the html.
    fn at(html: &str, needle: &str) -> usize {
        html.find(needle).unwrap_or_else(|| panic!("no {needle} in {html}"))
    }

    #[test]
    fn each_placement_adds_its_class_and_puts_the_media_in_reading_order() {
        fn hero(position: HeroMedia) -> String {
            #[component]
            fn Probe(position: HeroMedia) -> Element {
                rsx! { Hero { title: "P", media_position: position, media: rsx! { img { id: "shot", alt: "" } } } }
            }
            let mut dom = VirtualDom::new_with_props(Probe, ProbeProps { position });
            dom.rebuild_in_place();
            dioxus_ssr::render(&dom)
        }
        for (position, class, media_first) in [
            (HeroMedia::End, "hero--media-end", false),
            (HeroMedia::Start, "hero--media-start", true),
            (HeroMedia::Above, "hero--media-above", true),
            (HeroMedia::Below, "hero--media-below", false),
            (HeroMedia::Background, "hero--media-background", true),
        ] {
            let html = hero(position);
            assert!(html.contains(class), "{position:?}: {html}");
            let (media, copy) = (at(&html, r#"class="hero-media"#), at(&html, r#"class="hero-copy""#));
            assert_eq!(media < copy, media_first, "{position:?}: {html}");
            assert!(at(&html, r#"id="shot""#) > media, "{position:?}: {html}");
        }
    }

    #[test]
    fn a_text_only_hero_has_no_empty_media_column() {
        fn none() -> Element {
            rsx! { Hero { title: "N", media_position: HeroMedia::None, media: rsx! { img { id: "shot", alt: "" } } } }
        }
        fn split_without_media() -> Element {
            rsx! { Hero { title: "S", variant: HeroVariant::Split } }
        }
        fn placed_without_media() -> Element {
            rsx! { Hero { title: "S", media_position: HeroMedia::Start } }
        }
        let n = render(none);
        assert!(n.contains("hero--media-none") && !n.contains("hero-media\"") && !n.contains("shot"), "{n}");
        assert!(!render(split_without_media).contains("hero-media"));
        assert!(!render(placed_without_media).contains(r#"class="hero-media"#));
    }

    #[test]
    fn the_split_variant_still_means_media_at_the_end_and_centred_means_none() {
        fn split() -> Element {
            rsx! { Hero { title: "S", variant: HeroVariant::Split, media: rsx! { img { id: "shot", alt: "" } } } }
        }
        let html = render(split);
        assert!(html.contains(r#"class="hero hero--split container""#), "no placement class when left unset: {html}");
        assert!(at(&html, "hero-copy") < at(&html, "hero-media"), "{html}");
    }

    #[test]
    fn a_media_image_is_a_cover_img_with_its_alt_text() {
        fn app() -> Element {
            rsx! { Hero { title: "I", media_position: HeroMedia::End, media_image: HeroImage::new("/shot.png", "The dashboard") } }
        }
        let html = render(app);
        assert!(html.contains(r#"<img class="hero-image" src="/shot.png" alt="The dashboard""#), "{html}");
    }

    #[test]
    fn a_decorative_image_says_so_with_an_explicitly_empty_alt() {
        fn app() -> Element {
            rsx! { Hero { title: "D", media_position: HeroMedia::Below, media_image: HeroImage::decorative("/swirl.svg") } }
        }
        let html = render(app);
        assert!(html.contains(r#"src="/swirl.svg" alt="""#), "{html}");
        assert_eq!(HeroImage::decorative("/a.png"), HeroImage::new("/a.png", ""));
    }

    #[test]
    fn a_media_image_takes_the_place_of_the_media_slot() {
        fn app() -> Element {
            rsx! { Hero { title: "I", media_position: HeroMedia::End, media_image: HeroImage::decorative("/a.png"), media: rsx! { p { id: "slot" } } } }
        }
        let html = render(app);
        assert!(html.contains("hero-image") && !html.contains("slot"), "{html}");
    }

    #[test]
    fn ratio_and_frame_add_classes_to_the_media_box() {
        fn app() -> Element {
            rsx! {
                Hero { title: "R", media_position: HeroMedia::Above, media_ratio: HeroRatio::Wide, media_frame: true, media_image: HeroImage::decorative("/a.png") }
                Hero { title: "S", media_position: HeroMedia::End, media_ratio: HeroRatio::Standard, media_image: HeroImage::decorative("/a.png") }
                Hero { title: "Q", media_position: HeroMedia::End, media_ratio: HeroRatio::Square, media_image: HeroImage::decorative("/a.png") }
                Hero { title: "A", media_position: HeroMedia::End, media_image: HeroImage::decorative("/a.png") }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"class="hero-media hero-media--ratio hero-media--16x9 hero-media--framed""#), "{html}");
        assert!(html.contains(r#"class="hero-media hero-media--ratio hero-media--4x3""#), "{html}");
        assert!(html.contains(r#"class="hero-media hero-media--ratio hero-media--1x1""#), "{html}");
        assert!(html.contains(r#"<div class="hero-media"><img"#), "auto adds nothing: {html}");
    }

    #[test]
    fn media_first_sets_the_reading_order_so_it_matches_the_phone_stack() {
        fn first() -> Element {
            rsx! { Hero { title: "F", media_position: HeroMedia::End, media_first: true, media_image: HeroImage::decorative("/a.png") } }
        }
        fn last() -> Element {
            rsx! { Hero { title: "L", media_position: HeroMedia::Start, media_first: false, media_image: HeroImage::decorative("/a.png") } }
        }
        let f = render(first);
        assert!(at(&f, "hero-media") < at(&f, "hero-copy"), "{f}");
        assert!(f.contains(r#"class="hero hero--centered hero--media-end container""#), "no extra class: {f}");
        let l = render(last);
        assert!(at(&l, "hero-copy") < at(&l, "hero-media"), "{l}");
        // From 48rem the placement puts the media back on its side, whatever the reading order.
        let wide = COMPONENTS_SRC.split("@media (min-width: 48rem) {").map(|b| b.split("\n}").next().unwrap()).collect::<String>();
        assert!(wide.contains(".hero--media-start > .hero-media") && wide.contains("order: -1"), "{wide}");
        assert!(wide.contains(".hero--media-end > .hero-media") && wide.contains("order: 1"), "{wide}");
    }

    /// The declarations of the first rule for exactly `selector`, at the start of a line.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn the_background_placement_lays_the_media_under_the_scrim_in_place_of_the_background() {
        fn app() -> Element {
            rsx! { Hero { title: "B", background: HeroBackground::Mesh, media_position: HeroMedia::Background, media_ratio: HeroRatio::Square, media_image: HeroImage::decorative("/a.png") } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="hero hero--centered hero--media-background hero--bg-media container""#), "{html}");
        assert!(html.contains(r#"<div class="hero-media hero-media--background"><img"#), "no ratio or frame behind the text: {html}");
        // The same scrim as HeroBackground::Image, from one custom property.
        assert!(declarations(".hero").contains("--hero-scrim: linear-gradient("), "a shared scrim");
        let media = declarations(".hero--bg-media::before");
        assert!(media.contains("background: var(--hero-scrim)") && !media.contains("radial"), "{media}");
        let image = declarations(".hero--bg-image::before");
        assert!(image.contains("var(--hero-scrim),") && image.contains("var(--hero-image, none)"), "{image}");
    }

    #[test]
    fn only_the_frame_draws_a_border_and_a_ratio_crops_media_elements_not_any_block() {
        assert!(!COMPONENTS_SRC.contains(".hero--split .hero-media"), "the split variant no longer borders its media");
        let framed = declarations(".hero-media--framed");
        assert!(framed.contains("border: 1px solid var(--color-border)") && framed.contains("box-shadow"), "{framed}");
        assert!(!COMPONENTS_SRC.contains(".hero-media--ratio > *"), "a ratio box no longer reaches into any child");
        let crop = declarations(".hero .hero-media--ratio > :is(img, video, svg, picture)");
        assert!(crop.contains("object-fit: cover") && crop.contains("height: 100%"), "{crop}");
    }

    #[test]
    fn conditional_and_looped_media_that_render_nothing_count_as_blank() {
        fn falsy() -> Element {
            let show = false;
            rsx! { Hero { title: "C", media_position: HeroMedia::End, media: rsx! { if show { img { alt: "" } } } } }
        }
        fn looped() -> Element {
            let shots: Vec<&str> = Vec::new();
            rsx! { Hero { title: "L", media_position: HeroMedia::End, media: rsx! { for s in shots { img { src: s, alt: "" } } } } }
        }
        fn truthy() -> Element {
            let show = true;
            rsx! { Hero { title: "T", media_position: HeroMedia::End, media: rsx! { if show { img { id: "shot", alt: "" } } } } }
        }
        assert!(!render(falsy).contains("hero-media"), "{}", render(falsy));
        assert!(!render(looped).contains("hero-media"), "{}", render(looped));
        assert!(render(truthy).contains(r#"id="shot""#), "{}", render(truthy));
    }

    #[test]
    fn the_background_placement_without_media_keeps_the_background_prop() {
        fn app() -> Element {
            rsx! { Hero { title: "B", background: HeroBackground::Mesh, media_position: HeroMedia::Background } }
        }
        let html = render(app);
        assert!(html.contains("hero--bg-mesh") && !html.contains(r#"class="hero-media"#), "{html}");
    }
}
