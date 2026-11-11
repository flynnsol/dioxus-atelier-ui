mod elements;
pub mod foundations;
mod home;
mod hover;
mod motion;
mod not_found;
mod widgets;

pub use elements::Elements;
pub use foundations::Foundations;
pub use home::Home;
pub use hover::HoverPage;
pub use motion::Motion;
pub use not_found::NotFound;
pub use widgets::Widgets;

use crate::registry::Category;
use dioxus::prelude::*;

/// A component's live demo and the code that builds it.
pub struct Demo {
    pub view: Element,
    pub code: &'static str,
}

/// The demo for a component's own page. Every category is listed, so a new one will not compile until it is handled here.
pub fn demo(category: Category, slug: &str) -> Option<Demo> {
    match category {
        Category::Widgets => widgets::demo(slug),
        Category::Foundations => foundations::demo(slug),
        Category::Motion => motion::demo(slug),
        Category::Hover => hover::demo(slug),
        // Parts 1 and 2 split out; part 3 (DAU-149) still gives None and shows the long-page link.
        Category::Elements => elements::demo(slug),
    }
}
