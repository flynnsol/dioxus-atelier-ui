mod code;
mod component_page;
mod layout;
mod pages;
mod registry;
mod routes;
mod search;
#[cfg(test)]
mod snippets;
#[cfg(test)]
mod testing;

use atelier_ui::prelude::*;
use dioxus::prelude::*;
use routes::Route;

/// Linked in the page head at build time, after the library styles (`gallery` sorts after `crates`).
const _GALLERY_CSS: Asset = asset!("/assets/gallery.css", AssetOptions::css().with_static_head(true));

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        // The stylesheets (fonts, tokens, components, gallery) are linked in the page head at build time
        // (`with_static_head`), and gallery/index.html preloads the fonts, so nothing here adds them again.
        ThemeProvider {
            Router::<Route> {}
        }
    }
}
