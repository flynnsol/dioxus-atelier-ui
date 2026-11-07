//! Bundled fonts: Space Grotesk (headings) and Inter (body), Latin subset, OFL licensed.
//!
//! Dioxus renames bundled files with a content hash, so `@font-face` rules are written
//! from Rust with `asset!` URLs. [`Fonts`] adds the rules and preloads the files, with
//! `font-display: swap` so text shows at once in the fallback font.

use dioxus::prelude::*;

/// The `@font-face` rules as a stylesheet, linked in the page head at build time (`with_static_head`) so the
/// fonts are declared before the first paint. It names the font files relative to itself, so they must be
/// emitted next to it without a content hash (see the font constants below).
pub const FONTS_CSS: Asset = asset!("/assets/atelier-fonts.css", AssetOptions::css().with_static_head(true));

/// Space Grotesk 700 (`--font-display` in `atelier-tokens.css`). Not hashed: [`FONTS_CSS`] refers to it by name.
pub const SPACE_GROTESK_700: Asset = asset!("/assets/fonts/space-grotesk-700.woff2", AssetOptions::builder().with_hash_suffix(false));
/// Inter 400 (`--font-body`). Not hashed.
pub const INTER_400: Asset = asset!("/assets/fonts/inter-400.woff2", AssetOptions::builder().with_hash_suffix(false));
/// Inter 600. Not hashed.
pub const INTER_600: Asset = asset!("/assets/fonts/inter-600.woff2", AssetOptions::builder().with_hash_suffix(false));

/// The `@font-face` rules as a stylesheet, linked in the page head so the fonts are declared before the first paint.
#[cfg(test)]
pub(crate) const FONTS_SRC: &str = include_str!("../assets/atelier-fonts.css");

#[cfg(test)]
const SPACE_GROTESK_700_BYTES: &[u8] = include_bytes!("../assets/fonts/space-grotesk-700.woff2");
#[cfg(test)]
const INTER_400_BYTES: &[u8] = include_bytes!("../assets/fonts/inter-400.woff2");
#[cfg(test)]
const INTER_600_BYTES: &[u8] = include_bytes!("../assets/fonts/inter-600.woff2");

/// One `@font-face` rule for a `woff2` file.
pub fn font_face_css(family: &str, weight: u16, url: &str) -> String {
    format!(
        "@font-face{{font-family:'{family}';font-weight:{weight};font-display:swap;src:url({url}) format('woff2')}}"
    )
}

/// The rules for the bundled pairing, given the three file URLs.
pub fn default_fonts_css(space_grotesk_700: &str, inter_400: &str, inter_600: &str) -> String {
    [
        font_face_css("Space Grotesk", 700, space_grotesk_700),
        font_face_css("Inter", 400, inter_400),
        font_face_css("Inter", 600, inter_600),
    ]
    .concat()
}

/// Adds the bundled fonts to the page. Render it once near the app root.
///
/// The display font and Inter 400 are preloaded (the ones above the fold); Inter 600 loads
/// when first used.
#[component]
pub fn Fonts() -> Element {
    let css = default_fonts_css(&SPACE_GROTESK_700.to_string(), &INTER_400.to_string(), &INTER_600.to_string());
    rsx! {
        document::Link { rel: "preload", href: SPACE_GROTESK_700, r#as: "font", r#type: "font/woff2", crossorigin: "anonymous" }
        document::Link { rel: "preload", href: INTER_400, r#as: "font", r#type: "font/woff2", crossorigin: "anonymous" }
        document::Style { "{css}" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_face_has_swap_woff2_and_the_url() {
        let css = font_face_css("Inter", 400, "/assets/inter-abc.woff2");
        assert!(css.contains("font-family:'Inter'"));
        assert!(css.contains("font-weight:400"));
        assert!(css.contains("font-display:swap"));
        assert!(css.contains("url(/assets/inter-abc.woff2) format('woff2')"));
    }

    #[test]
    fn default_faces_cover_the_bundled_pairing() {
        let css = default_fonts_css("/p.woff2", "/i4.woff2", "/i6.woff2");
        assert!(css.contains("Space Grotesk"));
        assert!(!css.contains("Playfair"));
        assert_eq!(css.matches("@font-face").count(), 3);
        assert!(css.contains("font-weight:600"));
    }

    #[test]
    fn bundled_font_files_are_real_woff2() {
        for bytes in [SPACE_GROTESK_700_BYTES, INTER_400_BYTES, INTER_600_BYTES] {
            assert_eq!(&bytes[..4], b"wOF2");
        }
    }

    #[test]
    fn the_static_font_stylesheet_declares_every_bundled_face_with_swap_and_files_that_exist() {
        let css = FONTS_SRC;
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fonts");
        for (family, weight, file) in [("Space Grotesk", 700, "space-grotesk-700.woff2"), ("Inter", 400, "inter-400.woff2"), ("Inter", 600, "inter-600.woff2")] {
            assert!(css.contains(&format!("font-family:'{family}';font-weight:{weight};font-display:swap;src:url({file}) format('woff2')")), "{family} {weight} in {css}");
            assert!(dir.join(file).exists(), "{file} must exist next to the other fonts");
        }
        // The file names are relative to the stylesheet, so it works under any base path; they are not hashed.
        assert!(!css.contains("/assets/") && !css.contains("dxh"), "{css}");
    }
}
