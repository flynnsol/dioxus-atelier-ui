use dioxus::prelude::*;

use super::select::{Select, SelectOption};
use crate::theme::{use_theme, Palette};

/// The palette picker's options: the seven [`Palette`]s in their listed order, valued by slug and labelled by name.
pub fn palette_options() -> Vec<SelectOption> {
    Palette::ALL.iter().map(|p| SelectOption::new(p.as_str(), p.label())).collect()
}

/// A swatch of `palette`'s accent (`--swatch-{slug}`, defined for every palette at once in `atelier-palettes.css`).
fn swatch(palette: Palette) -> Element {
    rsx! { span { class: "palette-swatch", style: "background: var(--swatch-{palette.as_str()})" } }
}

/// A drop-down that picks one of the seven Atelier palettes, such as `PalettePicker {}`.
///
/// A [`Select`] (the button keeps focus; the arrows, Home and End move, Enter or Space chooses, Escape closes, typing
/// jumps, and on a phone the open list is a sheet at the bottom of the screen) named `label` ("Palette"). The button
/// shows a swatch of the current accent before the palette's name; each option shows its own palette's accent and
/// the current one is checked (`aria-selected`). It reads and sets the palette through [`use_theme`], so it needs a
/// [`ThemeProvider`](crate::theme::ThemeProvider) above it, which applies the choice to `<html data-palette>` and
/// remembers it. The choice is independent of light and dark. Tokens only.
#[component]
pub fn PalettePicker(
    /// The button's `id`; the list's ids start with it.
    #[props(default = "palette-picker".to_string())]
    id: String,
    /// The accessible name.
    #[props(default = "Palette".to_string(), into)]
    label: String,
    /// Extra classes for the wrapper, beside `palette-picker`.
    #[props(default)]
    class: String,
) -> Element {
    let theme = use_theme();
    let class = if class.is_empty() { "palette-picker".to_string() } else { format!("palette-picker {class}") };
    let option_leading = use_callback(|i: usize| swatch(Palette::ALL[i]));
    rsx! {
        Select {
            id,
            class,
            aria_label: label,
            options: palette_options(),
            value: theme.palette().as_str(),
            leading: rsx! { span { class: "palette-swatch" } },
            option_leading,
            oninput: move |v: String| theme.set_palette(Palette::parse(&v)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ThemeProvider;

    #[test]
    fn the_options_are_the_seven_palettes_in_order() {
        let options = palette_options();
        assert_eq!(options.len(), 7);
        assert_eq!((options[0].value.as_str(), options[0].label.as_str()), ("olive-mist", "Olive Mist"));
        assert_eq!(options[4].label, "Ink and Coral");
        assert!(options.iter().zip(Palette::ALL).all(|(o, p)| Palette::parse(&o.value) == p));
    }

    #[test]
    fn it_is_a_named_select_with_the_current_palette_checked_and_a_swatch_on_every_option() {
        fn app() -> Element {
            rsx! { ThemeProvider { PalettePicker {} } }
        }
        let html = crate::elements::render(app);
        assert!(html.starts_with(r#"<div class="dropdown palette-picker"><button class="input dropdown-button" id="palette-picker" type="button" role="combobox" aria-label="Palette""#), "{html}");
        assert!(html.contains(r#"<span class="dropdown-leading" aria-hidden="true"><span class="palette-swatch"></span></span><span class="dropdown-label">Emerald Lab</span>"#), "{html}");
        assert_eq!(html.matches(r#"role="option""#).count(), 7, "{html}");
        assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1, "{html}");
        assert!(html.contains(r#"id="palette-picker-option-3" class="dropdown-option" role="option" aria-selected="true""#), "{html}");
        for p in Palette::ALL {
            let swatch = format!(r#"<span class="dropdown-option-leading" aria-hidden="true"><span class="palette-swatch" style="background: var(--swatch-{})"></span></span><span class="dropdown-option-label">{}</span>"#, p.as_str(), p.label());
            assert!(html.contains(&swatch), "{swatch} in {html}");
        }
        fn named() -> Element {
            rsx! { ThemeProvider { PalettePicker { id: "pp", label: "Colours", class: "toolbar" } } }
        }
        let html = crate::elements::render(named);
        assert!(html.starts_with(r#"<div class="dropdown palette-picker toolbar"><button class="input dropdown-button" id="pp""#) && html.contains(r#"aria-label="Colours""#), "{html}");
    }

    #[test]
    fn every_palette_has_a_swatch_token_in_both_themes() {
        let css = crate::styles::PALETTES_SRC;
        for (selector, accent_of) in [(":root {", ":not([data-theme=\"dark\"]) {"), (":root[data-theme=\"dark\"] {", "[data-theme=\"dark\"] {")] {
            let block = &css[css.find(&format!("\n{selector}")).unwrap_or_else(|| panic!("{selector}"))..];
            let block = &block[..block.find('}').unwrap()];
            for p in Palette::ALL {
                let own = format!(":root[data-palette=\"{}\"]{accent_of}", p.as_str());
                let own = &css[css.find(&own).unwrap()..];
                let accent = own.lines().find(|l| l.trim_start().starts_with("--color-accent:")).unwrap().split(':').nth(1).unwrap().trim();
                assert!(block.contains(&format!("--swatch-{}: {accent}", p.as_str())), "{} {selector}: {block}", p.label());
            }
        }
    }

    /// The lengths the palette picker may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 1] = [
        "1px", // the ring round a swatch, so a pale accent shows on a pale surface
    ];

    #[test]
    fn its_swatches_are_drawn_from_tokens() {
        crate::styles::css::assert_tokens_only("PalettePicker", &OWN_LENGTHS);
        let css = crate::styles::css::section("PalettePicker");
        let rule = crate::styles::css::rule(css, ".palette-swatch");
        assert!(rule.contains("background: var(--color-accent)") && rule.contains("width: var(--space-4)"), "{rule}");
    }
}
