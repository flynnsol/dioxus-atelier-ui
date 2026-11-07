use atelier_ui::prelude::*;
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        Styles {}
        main { h1 { "Atelier UI gallery" } }
    }
}
