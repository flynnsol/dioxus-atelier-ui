//! Motion primitives. CSS does the motion; Rust decides when.

mod count_up;
mod hover;
mod pointer_vars;
pub mod reduced;
mod reveal;

pub use count_up::{counter_value, format_thousands, CountUp};
pub use hover::{Arrow, Hover, RollText};
pub use pointer_vars::{pointer_vars, PointerVars, Rect, Vars};
pub use reduced::{effective_ms, prefers_reduced_motion};
pub use reveal::{Reveal, RevealSpeed};

#[cfg(test)]
pub(crate) fn render(app: fn() -> dioxus::prelude::Element) -> String {
    let mut vdom = dioxus::prelude::VirtualDom::new(app);
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}
