use crate::layout::Shell;
use crate::pages::{Foundations, Home, NotFound};
use dioxus::prelude::*;

#[derive(Routable, Clone, PartialEq, Debug)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Shell)]
        #[route("/")]
        Home {},
        #[route("/foundations")]
        Foundations {},
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

/// Primary navigation: label and destination.
pub fn nav() -> Vec<(&'static str, Route)> {
    vec![("Foundations", Route::Foundations {})]
}
