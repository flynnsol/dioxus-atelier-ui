//! Atelier UI: animated, themeable Dioxus components.
//!
//! Animation crates are wasm-only (see the project plan); never add them as plain
//! dependencies, or server builds stop hydrating.

pub mod elements;
pub mod fonts;
pub mod motion;
pub mod styles;
pub mod widgets;
pub mod theme;

pub mod prelude {
    //! Convenience re-exports for consumers.
    pub use crate::elements::{Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Card, Field, FieldControl, Footer, Hero, HeroVariant, Input, InputType, Kbd, Nav, Section, SectionTone, Select, SelectOption, Spinner, Textarea};
    pub use crate::fonts::Fonts;
    pub use crate::motion::{prefers_reduced_motion, Arrow, CountUp, Hover, PointerVars, Reveal, RevealSpeed, RollText};
    pub use crate::styles::Styles;
    pub use crate::widgets::{Accordion, AccordionGroup, Carousel, Modal, TabPanel, Tabs};
    pub use crate::theme::{use_theme, Palette, Resolved, Theme, ThemeContext, ThemeProvider};
}
