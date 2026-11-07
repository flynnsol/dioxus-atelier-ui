//! Reduced motion, decided in one place.
//!
//! CSS animations and transitions are switched off by the `prefers-reduced-motion` rule in
//! `atelier-tokens.css`. Animation driven from Rust (such as the count-up) has to ask the browser itself;
//! it does so through this module so there is one answer everywhere.

/// Whether the user asked the system for reduced motion. Always `false` outside the browser build,
/// where nothing animates anyway.
#[cfg(target_arch = "wasm32")]
pub fn prefers_reduced_motion() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
        .map(|m| m.matches())
        .unwrap_or(false)
}

/// Whether the user asked the system for reduced motion (host builds: never).
#[cfg(not(target_arch = "wasm32"))]
pub fn prefers_reduced_motion() -> bool {
    false
}

/// The duration to use for a script-driven animation: `requested_ms`, or effectively instant
/// (1ms, since some back ends reject zero-length tweens) when `reduced` is set.
pub fn effective_ms(requested_ms: u64, reduced: bool) -> u64 {
    if reduced {
        1
    } else {
        requested_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_are_kept_unless_the_user_prefers_reduced_motion() {
        assert_eq!(effective_ms(1400, false), 1400);
        assert_eq!(effective_ms(0, false), 0);
    }

    #[test]
    fn reduced_motion_collapses_to_one_millisecond_not_zero() {
        // Zero-length tweens are rejected by some animation back ends; 1ms is effectively instant.
        assert_eq!(effective_ms(1400, true), 1);
        assert_eq!(effective_ms(0, true), 1);
    }

    #[test]
    fn host_builds_never_ask_the_browser() {
        assert!(!prefers_reduced_motion());
    }

    /// `dioxus-motion` as a plain dependency breaks hydration in fullstack builds: the page renders
    /// and nothing responds. It must only appear under a `[target.'cfg(target_arch = "wasm32")'...]` table.
    fn plain_dependency_tables(manifest: &str) -> String {
        let mut keep = String::new();
        let mut in_plain = false;
        for line in manifest.lines() {
            let t = line.trim();
            if t.starts_with('[') {
                in_plain = t == "[dependencies]" || t == "[workspace.dependencies]" || t == "[dev-dependencies]" || t == "[build-dependencies]" || t.starts_with("[dependencies.");
            } else if in_plain {
                keep.push_str(line);
                keep.push('\n');
            }
        }
        keep
    }

    #[test]
    fn dioxus_motion_is_only_a_wasm_only_dependency() {
        let lib = include_str!("../../Cargo.toml");
        let gallery = include_str!("../../../../gallery/Cargo.toml");
        let workspace = include_str!("../../../../Cargo.toml");
        for (name, manifest) in [("atelier-ui", lib), ("gallery", gallery), ("workspace", workspace)] {
            assert!(!plain_dependency_tables(manifest).contains("dioxus-motion"), "{name}: dioxus-motion in a plain dependency table");
        }
        let (_, wasm_only) = lib.split_once("[target.'cfg(target_arch = \"wasm32\")'.dependencies]").expect("wasm32 table");
        assert!(wasm_only.contains("dioxus-motion"));
    }

    #[test]
    fn the_guard_notices_a_plain_dependency() {
        let bad = "[dependencies]\ndioxus = \"0.7\"\ndioxus-motion = \"0.4\"\n";
        assert!(plain_dependency_tables(bad).contains("dioxus-motion"));
        let ok = "[dependencies]\ndioxus = \"0.7\"\n[target.'cfg(target_arch = \"wasm32\")'.dependencies]\ndioxus-motion = \"0.4\"\n";
        assert!(!plain_dependency_tables(ok).contains("dioxus-motion"));
    }
}
