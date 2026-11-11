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
        // Part 1 so far; parts 2 and 3 (DAU-148, DAU-149) still give None.
        Category::Elements => elements::demo(slug),
        // Still shown on their long pages until they are split: DAU-150 Foundations, DAU-145 Motion, DAU-146 Hover.
        Category::Foundations | Category::Motion | Category::Hover => None,
    }
}
