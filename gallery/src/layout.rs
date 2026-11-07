use crate::routes::{nav, Route};
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// Page frame: skip link, header with navigation and theme toggle, content, footer.
#[component]
pub fn Shell() -> Element {
    let route = use_route::<Route>();
    rsx! {
        a { class: "skip-link", href: "#main", "Skip to content" }
        header { class: "site-header",
            div { class: "container site-header-inner",
                Link { class: "brand", to: Route::Home {}, "Atelier UI" }
                nav { class: "site-nav", aria_label: "Primary",
                    ul {
                        for (label, to) in nav() {
                            li { key: "{label}",
                                Link { class: "link-draw", to: to, "{label}" }
                            }
                        }
                    }
                }
                ThemeToggle {}
            }
        }
        main { id: "main", tabindex: "-1",
            // Keyed by route so the page-in animation replays on navigation.
            div { class: "page", key: "{route}", Outlet::<Route> {} }
        }
        footer { class: "site-footer",
            div { class: "container site-footer-inner",
                p { class: "brand", "Atelier UI" }
                p { class: "muted", "Components for Dioxus, designed with the Atelier skills." }
            }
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
