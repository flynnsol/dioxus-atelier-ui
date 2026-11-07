use atelier_ui::prelude::*;
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        Styles {}
        ThemeProvider {
            main {
                h1 { "Atelier UI gallery" }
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
