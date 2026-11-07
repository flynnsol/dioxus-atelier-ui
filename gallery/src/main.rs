mod layout;
mod pages;
mod routes;
#[cfg(test)]
mod testing;

use atelier_ui::prelude::*;
use dioxus::prelude::*;
use routes::Route;

const GALLERY_CSS: Asset = asset!("/assets/gallery.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        Styles {}
        Fonts {}
        document::Stylesheet { href: GALLERY_CSS }
        ThemeProvider {
            Router::<Route> {}
        }
    }
}
