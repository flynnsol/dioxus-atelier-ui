//! Light/dark theming.
//!
//! [`ThemeProvider`] sets a `data-theme` attribute on `<html>`, which `atelier-tokens.css` keys
//! its dark palette on. The choice follows the system setting until the user picks one,
//! and is remembered in `localStorage`. It also sets `data-palette`, one of the seven [`Palette`]s,
//! with its own stored choice.

use dioxus::prelude::*;

/// The user's preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
    /// Follow the operating system.
    #[default]
    System,
}

/// What is actually shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolved {
    Light,
    Dark,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::System => "system",
        }
    }

    /// Parses a stored value; anything unknown means [`Theme::System`].
    pub fn parse(s: &str) -> Theme {
        match s.trim() {
            "light" => Theme::Light,
            "dark" => Theme::Dark,
            _ => Theme::System,
        }
    }

    pub fn resolve(self, system_dark: bool) -> Resolved {
        match self {
            Theme::Light => Resolved::Light,
            Theme::Dark => Resolved::Dark,
            Theme::System if system_dark => Resolved::Dark,
            Theme::System => Resolved::Light,
        }
    }

    /// The next preference when a toggle is pressed, given what is currently shown.
    pub fn toggled(resolved: Resolved) -> Theme {
        match resolved {
            Resolved::Light => Theme::Dark,
            Resolved::Dark => Theme::Light,
        }
    }
}

impl Resolved {
    pub fn as_str(self) -> &'static str {
        match self {
            Resolved::Light => "light",
            Resolved::Dark => "dark",
        }
    }
}


/// The Atelier palette: which of the seven colour sets is shown. Selected by `data-palette` on `<html>`;
/// `atelier-palettes.css` has a block for each, and Emerald Lab is also the default in `atelier-tokens.css`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Palette {
    OliveMist,
    EmberNight,
    MeadowCream,
    #[default]
    EmeraldLab,
    InkAndCoral,
    OceanGlass,
    PlumDusk,
}

impl Palette {
    /// Every palette, in the order the Atelier palettes are listed.
    pub const ALL: [Palette; 7] = [
        Palette::OliveMist,
        Palette::EmberNight,
        Palette::MeadowCream,
        Palette::EmeraldLab,
        Palette::InkAndCoral,
        Palette::OceanGlass,
        Palette::PlumDusk,
    ];

    /// The value of `data-palette`, and what is stored.
    pub fn as_str(self) -> &'static str {
        match self {
            Palette::OliveMist => "olive-mist",
            Palette::EmberNight => "ember-night",
            Palette::MeadowCream => "meadow-cream",
            Palette::EmeraldLab => "emerald-lab",
            Palette::InkAndCoral => "ink-and-coral",
            Palette::OceanGlass => "ocean-glass",
            Palette::PlumDusk => "plum-dusk",
        }
    }

    /// The name to show people.
    pub fn label(self) -> &'static str {
        match self {
            Palette::OliveMist => "Olive Mist",
            Palette::EmberNight => "Ember Night",
            Palette::MeadowCream => "Meadow Cream",
            Palette::EmeraldLab => "Emerald Lab",
            Palette::InkAndCoral => "Ink and Coral",
            Palette::OceanGlass => "Ocean Glass",
            Palette::PlumDusk => "Plum Dusk",
        }
    }

    /// Parses a stored value; anything unknown means the default palette.
    pub fn parse(s: &str) -> Palette {
        let s = s.trim();
        Palette::ALL.into_iter().find(|p| p.as_str() == s).unwrap_or_default()
    }
}

/// `localStorage` key holding the palette.
pub const PALETTE_STORAGE_KEY: &str = "atelier-palette";

/// JS that applies `palette` to `<html data-palette>` and remembers it. Storage can throw (private windows,
/// blocked site data), so it is wrapped.
fn apply_palette_script(palette: Palette) -> String {
    format!(
        r#"document.documentElement.dataset.palette = "{palette}";
try {{ localStorage.setItem("{key}", "{palette}"); }} catch (e) {{}}"#,
        palette = palette.as_str(),
        key = PALETTE_STORAGE_KEY,
    )
}

/// `localStorage` key holding the preference.
pub const STORAGE_KEY: &str = "atelier-theme";

/// JS that applies `pref` to `<html data-theme>`, remembers it, and reports the resolved
/// theme ("light" or "dark") now and whenever the system setting changes (only while
/// following the system).
fn apply_script(pref: Theme) -> String {
    format!(
        r#"const pref = "{pref}";
const mq = window.matchMedia("(prefers-color-scheme: dark)");
const apply = () => {{
  const r = pref === "system" ? (mq.matches ? "dark" : "light") : pref;
  document.documentElement.dataset.theme = r;
  dioxus.send(r);
}};
if (window.__atelierThemeListener) mq.removeEventListener("change", window.__atelierThemeListener);
window.__atelierThemeListener = pref === "system" ? apply : null;
if (pref === "system") mq.addEventListener("change", apply);
try {{ localStorage.setItem("{key}", pref); }} catch (e) {{}}
apply();"#,
        pref = pref.as_str(),
        key = STORAGE_KEY,
    )
}

/// Read and change the theme from any component under [`ThemeProvider`].
#[derive(Clone, Copy)]
pub struct ThemeContext {
    theme: Signal<Theme>,
    resolved: Signal<Resolved>,
    palette: Signal<Palette>,
}

impl ThemeContext {
    /// The stored preference.
    pub fn theme(&self) -> Theme {
        (self.theme)()
    }
    /// What is currently shown.
    pub fn resolved(&self) -> Resolved {
        (self.resolved)()
    }
    /// The chosen palette.
    pub fn palette(&self) -> Palette {
        (self.palette)()
    }
    /// Choose a palette. It is applied to `<html>` and remembered.
    pub fn set_palette(mut self, palette: Palette) {
        self.palette.set(palette);
    }
    pub fn set(mut self, theme: Theme) {
        self.theme.set(theme);
    }
    /// Switch between light and dark, based on what is currently shown.
    pub fn toggle(self) {
        self.set(Theme::toggled(self.resolved()));
    }
}

/// Gets the theme context. Panics if there is no [`ThemeProvider`] above.
pub fn use_theme() -> ThemeContext {
    use_context::<ThemeContext>()
}

/// Provides theming to its children. Render it once near the app root, inside or around
/// everything that reads [`use_theme`].
#[component]
pub fn ThemeProvider(children: Element) -> Element {
    let mut theme = use_signal(|| Theme::System);
    let resolved = use_signal(|| Resolved::Light);
    let mut loaded = use_signal(|| false);
    let mut palette = use_signal(Palette::default);
    use_context_provider(|| ThemeContext { theme, resolved, palette });

    // Runs once in the browser: read the stored preference. Nothing is applied or stored
    // until this finishes, so the stored choice is never overwritten with the default.
    use_effect(move || {
        spawn(async move {
            let mut e = document::eval(&format!(
                r#"let t = null, p = null; try {{ t = localStorage.getItem("{STORAGE_KEY}"); p = localStorage.getItem("{PALETTE_STORAGE_KEY}"); }} catch (e) {{}}
dioxus.send(t || "system"); dioxus.send(p || "");"#
            ));
            if let Ok(v) = e.recv::<String>().await {
                theme.set(Theme::parse(&v));
            }
            if let Ok(v) = e.recv::<String>().await {
                palette.set(Palette::parse(&v));
            }
            loaded.set(true);
        });
    });

    // Re-runs (cancelling the previous run) when the preference changes.
    let _apply = use_resource(move || {
        let mut resolved = resolved;
        async move {
            if !loaded() {
                return;
            }
            let mut e = document::eval(&apply_script(theme()));
            while let Ok(r) = e.recv::<String>().await {
                resolved.set(if r == "dark" { Resolved::Dark } else { Resolved::Light });
            }
        }
    });

    // Applies the palette whenever it changes, once the stored choice has been read.
    let _apply_palette = use_resource(move || async move {
        if !loaded() {
            return;
        }
        let _ = document::eval(&apply_palette_script(palette())).await;
    });

    rsx! { {children} }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_round_trips_and_defaults_to_system() {
        for t in [Theme::Light, Theme::Dark, Theme::System] {
            assert_eq!(Theme::parse(t.as_str()), t);
        }
        assert_eq!(Theme::parse("purple"), Theme::System);
        assert_eq!(Theme::parse(""), Theme::System);
    }

    #[test]
    fn explicit_choice_beats_system() {
        assert_eq!(Theme::Light.resolve(true), Resolved::Light);
        assert_eq!(Theme::Dark.resolve(false), Resolved::Dark);
    }

    #[test]
    fn system_follows_the_os() {
        assert_eq!(Theme::System.resolve(true), Resolved::Dark);
        assert_eq!(Theme::System.resolve(false), Resolved::Light);
    }

    #[test]
    fn script_applies_and_stores_the_preference() {
        let js = apply_script(Theme::Dark);
        assert!(js.contains(r#"const pref = "dark";"#));
        assert!(js.contains(STORAGE_KEY));
        assert!(js.contains("dataset.theme"));
    }

    #[test]
    fn toggle_flips_what_is_shown() {
        assert_eq!(Theme::toggled(Resolved::Light), Theme::Dark);
        assert_eq!(Theme::toggled(Resolved::Dark), Theme::Light);
    }

    #[test]
    fn there_are_seven_palettes_with_unique_slugs_and_emerald_lab_is_the_default() {
        assert_eq!(Palette::ALL.len(), 7);
        let mut slugs: Vec<&str> = Palette::ALL.iter().map(|p| p.as_str()).collect();
        slugs.sort();
        slugs.dedup();
        assert_eq!(slugs.len(), 7);
        assert_eq!(Palette::default(), Palette::EmeraldLab);
        assert_eq!(Palette::default().as_str(), "emerald-lab");
    }

    #[test]
    fn palettes_parse_back_and_unknown_values_mean_the_default() {
        for p in Palette::ALL {
            assert_eq!(Palette::parse(p.as_str()), p);
        }
        assert_eq!(Palette::parse(" ocean-glass "), Palette::OceanGlass);
        assert_eq!(Palette::parse("neon"), Palette::default());
        assert_eq!(Palette::parse(""), Palette::default());
    }

    #[test]
    fn every_palette_has_a_label_and_its_css_block() {
        for p in Palette::ALL {
            assert!(!p.label().is_empty());
            let selector = format!(r#"data-palette="{}""#, p.as_str());
            assert!(crate::styles::PALETTES_SRC.contains(&selector), "{} has no CSS", p.label());
        }
        assert_eq!(Palette::InkAndCoral.label(), "Ink and Coral");
    }

    #[test]
    fn the_palette_script_applies_remembers_and_survives_storage_being_blocked() {
        let js = apply_palette_script(Palette::PlumDusk);
        assert!(js.contains("dataset.palette = \"plum-dusk\""), "{js}");
        assert!(js.contains(PALETTE_STORAGE_KEY) && js.contains("localStorage.setItem"), "{js}");
        assert!(js.contains("try") && js.contains("catch"), "storage can throw in private windows: {js}");
        assert_ne!(PALETTE_STORAGE_KEY, STORAGE_KEY);
    }

    #[test]
    fn the_theme_context_starts_on_the_default_palette() {
        fn app() -> Element {
            rsx! { ThemeProvider { Probe {} } }
        }
        #[component]
        fn Probe() -> Element {
            let theme = use_theme();
            rsx! { span { "{theme.palette().as_str()}" } }
        }
        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
        assert!(dioxus_ssr::render(&vdom).contains("emerald-lab"));
    }
}
