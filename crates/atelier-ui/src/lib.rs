//! Atelier UI: animated, themeable Dioxus components.
//!
//! Animation crates are wasm-only (see the project plan); never add them as plain
//! dependencies, or server builds stop hydrating.

pub mod styles;
pub mod theme;

pub mod prelude {
    //! Convenience re-exports for consumers.
    pub use crate::styles::Styles;
    pub use crate::theme::{use_theme, Resolved, Theme, ThemeContext, ThemeProvider};
}
