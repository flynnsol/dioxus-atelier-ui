use super::HERO_IMAGE;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="hero hero--split"#;

pub const SNIPPET: &str = r#"Hero {
    variant: HeroVariant::Split,         // media at the end; the default, Centered, shows none unless placed
    level: 2,                            // the headline is the page's h1; use 2 for a second hero
    // Plain (the default glow), Gradient, Mesh, or Image("/hero.jpg".into()) under a readable scrim
    background: HeroBackground::Mesh,
    align: HeroAlign::Start,             // Start, Centre or End; left out, the variant decides
    size: HeroSize::Medium,              // Small, Medium (the default) or Large
    width: HeroWidth::Full,              // Full (the default), Wide or Narrow caps the text column
    tag: "Split hero",
    title: "Text on one side, the product on the other",
    lede: "The media can be a screenshot, a device or any block.",
    actions: rsx! {
        Button { variant: ButtonVariant::Primary, "Get started" }
        Button { "Learn more" }
    },
    media: rsx! { div { class: "demo-image", role: "img", aria_label: "A placeholder for product media" } },
    // Where the media sits from tablet up: End (the split default), Start, Above, Below, Background
    // (behind the text under the image scrim, in place of `background`) or None (text only).
    media_position: HeroMedia::End,
    // Or an image, which takes precedence over `media`: alt text is required. HeroImage::decorative("/hero.svg") says
    // it is decoration and renders alt="".
    media_image: HeroImage::new("/hero.svg", "An abstract landscape: a low sun over two hills"),
    media_ratio: HeroRatio::Wide,        // Auto (the default, its own shape), Wide 16:9, Standard 4:3 or Square
    media_frame: true,                   // a border and a soft shadow
    media_first: true,                   // before the text in reading order and on a phone; left out, the placement decides
    // A full-width row under the text and media: key figures, or a LogoStrip as below.
    footer: rsx! {
        HeroStats {
            label: "Key figures",
            items: vec![
                HeroStat::counting(12500, "teams").suffix("+"),   // counts up as it scrolls into view
                HeroStat::new("99.9%", "uptime"),
            ],
        }
    },
}

// In the footer instead: names (or images, with .src("/logo.svg")), muted until hovered or focused.
LogoStrip { label: "Trusted by", logos: vec![LogoItem::new("Kestrel"), LogoItem::new("Brightfold").href("/customers")] }

// In the actions instead: a labelled email field. An empty or malformed address is announced as an
// error; a valid one is passed to onsubmit, trimmed, once.
EmailCapture { button: "Join", onsubmit: move |email: String| subscribe(email) }"#;

/// Keyed by its slug, so its layout signal starts afresh whenever client-side navigation brings it back.
pub fn demo() -> Element {
    let slug = "hero";
    rsx! { HeroDemo { key: "{slug}" } }
}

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

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    /// The hero page combines the layouts behind a picker; each layout's own page shows that component alone,
    /// with the success line for the email capture.
    #[test]
    fn the_hero_demo_picks_a_layout_and_each_layout_page_shows_its_component_alone() {
        let markers = ["hero-stats", "logo-strip", "email-capture"];
        let hero = demo_html("hero");
        assert!(hero.contains(r#"role="group" aria-label="Hero layout""#), "{hero}");
        for label in ["Buttons", "Stats", "Logo strip", "Email capture"] {
            assert!(hero.contains(&format!(">{label}</button>")), "{label}: {hero}");
        }
        assert!(markers.iter().all(|m| !hero.contains(&format!(r#"class="{m}"#))), "the hero page opens on its buttons: {hero}");
        for slug in markers {
            let demo = demo_html(slug);
            assert!(!demo.contains("hero-copy") && !demo.contains("Hero layout"), "{slug} shows the whole hero: {demo}");
            for other in markers {
                assert_eq!(demo.contains(&format!(r#"class="{other}"#)), other == slug, "{slug} shows {other}: {demo}");
            }
        }
        assert!(demo_html("email-capture").contains(r#"id="newsletter-sent""#), "the email page shows what onsubmit received");
    }
}
