use atelier_ui::prelude::*;
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        Styles {}
        Fonts {}
        ThemeProvider {
            main {
                h1 { style: "font-family: var(--font-display)", "Atelier UI gallery" }
                p { "Body text in Inter, with a ", strong { "semibold" }, " word." }
                ThemeToggle {}
            }
        }
    }
}

// Temporary: the real gallery shell comes in T5.
#[component]
fn ThemeToggle() -> Element {
    let theme = use_theme();
    rsx! {
        button { onclick: move |_| theme.toggle(),
            "Theme: {theme.theme().as_str()} (showing {theme.resolved().as_str()})"
        }
    }
}
