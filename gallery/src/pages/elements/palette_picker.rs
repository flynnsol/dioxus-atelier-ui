use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="palette-picker-demo""#;

pub const SNIPPET: &str = r#"// Under the app's ThemeProvider, which applies the palette to <html data-palette> and remembers it.
ThemeProvider {
    header {
        PalettePicker {}   // named "Palette"; each option shows its own palette's accent
        ThemeToggle {}
    }
}

// Two on one page need their own ids:
PalettePicker { id: "settings-palette", label: "Colour palette" }

// Read the choice anywhere below the provider:
let palette: Palette = use_theme().palette();"#;

pub fn demo() -> Element {
    rsx! { PalettePickerDemo {} }
}

/// A labelled settings row with the picker and a line that names the palette shown; it is the same choice as the
/// header's.
#[component]
fn PalettePickerDemo() -> Element {
    let palette = use_theme().palette();
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: 24rem;",
            PalettePicker { id: "palette-picker-demo", label: "Colour palette" }
            p { id: "palette-picker-shown", style: "margin: 0;", "{palette.label()} is shown, here and in the header." }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_a_named_picker_of_seven_palettes_like_its_example() {
        let html = render_at("/elements/palette-picker");
        let demo = html.split(r#"class="component-page-demo""#).nth(1).unwrap();
        assert!(demo.contains(r#"id="palette-picker-demo" type="button" role="combobox" aria-label="Colour palette""#), "{demo}");
        assert_eq!(demo.split("</ul>").next().unwrap().matches(r#"role="option""#).count(), 7, "{demo}");
        assert!(demo.contains("Emerald Lab is shown"), "{demo}");
        for text in ["PalettePicker {}", "ThemeProvider {", "use_theme().palette()", "label:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
