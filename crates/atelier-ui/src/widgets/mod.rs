//! Interactive widgets: accessible by default (keyboard, ARIA, reduced motion).

mod accordion;
mod carousel;
mod modal;
mod tabs;

pub use accordion::{Accordion, AccordionGroup};
pub use carousel::Carousel;
pub use modal::Modal;
pub(crate) use modal::use_native_dialog;
pub use tabs::{TabPanel, Tabs};

#[cfg(test)]
pub(crate) fn render(app: fn() -> dioxus::prelude::Element) -> String {
    let mut vdom = dioxus::prelude::VirtualDom::new(app);
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}
