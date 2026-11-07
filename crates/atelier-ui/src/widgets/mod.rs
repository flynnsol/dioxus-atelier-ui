//! Interactive widgets: accessible by default (keyboard, ARIA, reduced motion).

mod accordion;

pub use accordion::{Accordion, AccordionGroup};

#[cfg(test)]
pub(crate) fn render(app: fn() -> dioxus::prelude::Element) -> String {
    let mut vdom = dioxus::prelude::VirtualDom::new(app);
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}
