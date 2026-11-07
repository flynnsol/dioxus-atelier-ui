//! Atelier UI: animated, themeable Dioxus components.
//!
//! Animation crates are wasm-only (see the project plan); never add them as plain
//! dependencies, or server builds stop hydrating.

pub mod prelude {
    //! Convenience re-exports for consumers.
}

#[cfg(test)]
mod tests {
    #[test]
    fn crate_builds() {}
}
