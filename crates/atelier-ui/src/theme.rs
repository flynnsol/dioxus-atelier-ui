//! Light/dark theming.
//!
//! [`ThemeProvider`] sets a `data-theme` attribute on `<html>`, which `atelier-tokens.css` keys
//! its dark palette on. The choice follows the system setting until the user picks one,
//! and is remembered in `localStorage`.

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
    use_context_provider(|| ThemeContext { theme, resolved });

    // Runs once in the browser: read the stored preference. Nothing is applied or stored
    // until this finishes, so the stored choice is never overwritten with the default.
    use_effect(move || {
        spawn(async move {
            let mut e = document::eval(&format!(
                r#"let v = null; try {{ v = localStorage.getItem("{STORAGE_KEY}"); }} catch (e) {{}} dioxus.send(v || "system");"#
            ));
            if let Ok(v) = e.recv::<String>().await {
                theme.set(Theme::parse(&v));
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
}
