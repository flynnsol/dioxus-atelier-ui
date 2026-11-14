//! Durations as short labels, shared by the agent activity views (ChainOfThought, SubagentRun, Trace).

/// A duration in milliseconds as a short label: `"350ms"`, `"1.2s"`, `"12s"`, `"2m 5s"` or `"1h 4m"`.
///
/// Rounded to the unit shown; a negative or non-finite value reads as `"0ms"`.
pub(crate) fn format_duration(ms: f64) -> String {
    let ms = if ms.is_finite() && ms > 0.0 { ms } else { 0.0 };
    if ms.round() < 1000.0 {
        return format!("{}ms", ms.round());
    }
    let tenths = (ms / 100.0).round() / 10.0;
    if tenths < 10.0 {
        return format!("{tenths}s");
    }
    // A float past u64::MAX saturates, so a huge value is a very large number of hours, not a panic.
    let secs = (ms / 1000.0).round() as u64;
    match (secs / 3600, secs % 3600 / 60, secs % 60) {
        (0, 0, s) => format!("{s}s"),
        (0, m, 0) => format!("{m}m"),
        (0, m, s) => format!("{m}m {s}s"),
        (h, 0, _) => format!("{h}h"),
        (h, m, _) => format!("{h}h {m}m"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_read_in_the_largest_sensible_unit() {
        for (ms, text) in [
            (0.0, "0ms"),
            (350.4, "350ms"),
            (999.6, "1s"),
            (1_200.0, "1.2s"),
            (9_960.0, "10s"),
            (12_000.0, "12s"),
            (59_600.0, "1m"),
            (125_000.0, "2m 5s"),
            (3_600_000.0, "1h"),
            (3_840_000.0, "1h 4m"),
        ] {
            assert_eq!(format_duration(ms), text, "{ms}ms");
        }
    }

    #[test]
    fn negative_non_finite_and_huge_durations_do_not_panic() {
        assert_eq!(format_duration(-5.0), "0ms");
        assert_eq!(format_duration(f64::NAN), "0ms");
        assert_eq!(format_duration(f64::INFINITY), "0ms");
        assert!(format_duration(f64::MAX).ends_with('h'), "{}", format_duration(f64::MAX));
    }
}
