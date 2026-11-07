//! Core elements: the everyday building blocks, driven by tokens.

mod badge;
mod button;
mod card;
mod field;
mod footer;
mod input;
mod nav;

pub use badge::{Badge, BadgeTone};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use card::Card;
pub use field::Field;
pub use footer::Footer;
pub use input::{Input, InputType};
pub use nav::Nav;

#[cfg(test)]
pub(crate) fn render(app: fn() -> dioxus::prelude::Element) -> String {
    let mut vdom = dioxus::prelude::VirtualDom::new(app);
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}
