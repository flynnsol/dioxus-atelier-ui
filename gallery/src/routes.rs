use crate::layout::Shell;
use crate::pages::{Foundations, Home, Motion, NotFound};
use dioxus::prelude::*;

#[derive(Routable, Clone, PartialEq, Debug)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Shell)]
        #[route("/")]
        Home {},
        #[route("/foundations")]
        Foundations {},
        #[route("/motion")]
        Motion {},
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

/// Primary navigation: label and destination.
pub fn nav() -> Vec<(&'static str, Route)> {
    vec![("Foundations", Route::Foundations {}), ("Motion", Route::Motion {})]
}
