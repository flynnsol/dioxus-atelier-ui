use crate::routes::{nav, Route};
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// Page frame: skip link, header with navigation, palette picker and theme toggle, content, footer.
#[component]
pub fn Shell() -> Element {
    let route = use_route::<Route>();
    rsx! {
        a { class: "skip-link", href: "#main", "Skip to content" }
        Nav {
            label: "Primary",
            brand: rsx! { Link { class: "brand", to: Route::Home {}, "Atelier UI" } },
            actions: rsx! {
                PalettePicker {}
                ThemeToggle {}
            },
            for (label, to) in nav() {
                li { key: "{label}",
                    Link { class: "link-draw", to: to, "{label}" }
                }
            }
        }
        main { id: "main", tabindex: "-1",
            // Keyed by route so the page-in animation replays on navigation.
            div { class: "page", key: "{route}", Outlet::<Route> {} }
        }
        Footer {
            brand: rsx! {
                p { class: "brand", "Atelier UI" }
                p { class: "muted", "Components for Dioxus, designed with the Atelier skills." }
            },
        }
    }
}

/// Chooses one of the seven Atelier palettes. The current accent is drawn as a swatch; the name shows from 64rem.
#[component]
fn PalettePicker() -> Element {
    let theme = use_theme();
    let options: Vec<SelectOption> = Palette::ALL.iter().map(|p| SelectOption::new(p.as_str(), p.label())).collect();
    rsx! {
        Select {
            id: "palette-picker",
            class: "palette-picker",
            aria_label: "Palette",
            options,
            value: theme.palette().as_str(),
            leading: rsx! { span { class: "palette-swatch" } },
            oninput: move |v: String| theme.set_palette(Palette::parse(&v)),
        }
    }
}

#[component]
fn ThemeToggle() -> Element {
    let theme = use_theme();
    let dark = theme.resolved() == Resolved::Dark;
    let label = if dark { "Switch to light theme" } else { "Switch to dark theme" };
    rsx! {
        button {
            class: "btn theme-toggle",
            r#type: "button",
            aria_label: label,
            onclick: move |_| theme.toggle(),
            span { class: "icon-pop", aria_hidden: "true", if dark { "☀" } else { "☾" } }
        }
    }
}
