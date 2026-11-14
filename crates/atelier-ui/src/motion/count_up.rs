use dioxus::prelude::*;

/// Groups digits in thousands: `1234567` becomes `1,234,567`.
pub fn format_thousands(n: i64) -> String {
    // unsigned_abs: i64::MIN has no positive i64.
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// The whole number a counter heading for `target` shows while its tween is at `value`. The tween runs in f32, which
/// holds whole numbers exactly only up to 2^24, so once it reaches the target (or would pass it) this is the exact
/// target, not the target rounded through f32; on the way it is `value` rounded.
pub fn counter_value(value: f32, target: i64) -> i64 {
    let end = target as f32;
    let reached = if target >= 0 { value >= end } else { value <= end };
    if reached { target } else { value.round() as i64 }
}

/// The animation lives in the browser build only (`dioxus-motion` is a wasm-only dependency).
/// On the server `use_counter` just reports the final value, so the HTML already shows it.
#[cfg(target_arch = "wasm32")]
mod counter {
    use dioxus_motion::prelude::*;
    use std::time::Duration;

    pub fn use_counter(target: i64) -> (impl Fn() -> i64 + Copy, impl FnMut(i64, u64) + Copy) {
        let motion = use_motion(0.0_f32).expect("finite initial value");
        // Snaps to the exact target at the tween's end (see counter_value). Before it starts the value is 0, which a
        // target of 0 has already reached.
        let get = move || super::counter_value(motion.get_value(), target);
        let start = move |target: i64, ms: u64| {
            let mut motion = motion;
            let ms = super::super::reduced::effective_ms(ms, super::super::reduced::prefers_reduced_motion());
            let cfg = AnimationConfig::new(AnimationMode::Tween(Tween::new(Duration::from_millis(ms))));
            let _ = motion.animate_to(target as f32, cfg);
        };
        (get, start)
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod counter {
    pub fn use_counter(target: i64) -> (impl Fn() -> i64 + Copy, impl FnMut(i64, u64) + Copy) {
        (move || target, |_target: i64, _ms: u64| {})
    }
}

/// Counts from 0 to `target` once when visible. The animated number is hidden from assistive
/// technology; a visually hidden copy carries the final value, and `data-target` holds it for tests.
/// Under reduced motion it jumps straight to the final value.
#[component]
pub fn CountUp(target: i64, #[props(default = 1400)] ms: u64) -> Element {
    let (current, mut start) = counter::use_counter(target);
    let mut started = use_signal(|| false);
    rsx! {
        span {
            class: "stat-number",
            "data-target": "{target}",
            "data-testid": "count",
            onvisible: move |_| {
                if !started() {
                    started.set(true);
                    start(target, ms);
                }
            },
            span { "aria-hidden": "true", "{format_thousands(current())}" }
            span { class: "sr-only", "{format_thousands(target)}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::render;

    #[test]
    fn thousands_are_grouped() {
        assert_eq!(format_thousands(0), "0");
        assert_eq!(format_thousands(999), "999");
        assert_eq!(format_thousands(1000), "1,000");
        assert_eq!(format_thousands(1234567), "1,234,567");
        assert_eq!(format_thousands(-12345), "-12,345");
        assert_eq!(format_thousands(-1), "-1");
        assert_eq!(format_thousands(-999), "-999");
        assert_eq!(format_thousands(i64::MAX), "9,223,372,036,854,775,807");
        assert_eq!(format_thousands(i64::MIN), "-9,223,372,036,854,775,808", "no overflow taking its size");
    }

    #[test]
    fn the_shown_value_snaps_to_the_exact_target_when_the_tween_ends() {
        // f32 holds whole numbers exactly only up to 2^24: the tween's end value is the target rounded to f32.
        let big = 123_456_789_i64;
        assert_ne!(big as f32 as i64, big, "the premise: f32 cannot hold it");
        assert_eq!(counter_value(big as f32, big), big, "the end of the tween shows the exact target");
        assert_eq!(counter_value(1234.4, 48200), 1234, "on the way it rounds");
        assert_eq!(counter_value(0.0, 0), 0);
        assert_eq!(counter_value(-500.0, -12345), -500);
        assert_eq!(counter_value(-12345.0, -12345), -12345);
        assert_eq!(counter_value(i64::MAX as f32, i64::MAX), i64::MAX);
        assert_eq!(counter_value(i64::MIN as f32, i64::MIN), i64::MIN);
        assert_eq!(counter_value(1e30, 5), 5, "never past the target");
        assert_eq!(counter_value(-1e30, -5), -5);
    }

    #[test]
    fn exposes_the_final_value_to_assistive_tech_and_tests() {
        fn app() -> Element {
            rsx! { CountUp { target: 12500 } }
        }
        let html = render(app);
        assert!(html.contains(r#"data-target="12500""#), "{html}");
        assert!(html.contains(r#"class="sr-only""#) && html.contains("12,500"));
        assert!(html.contains(r#"aria-hidden="true""#), "animated number hidden from AT");
    }

    #[test]
    fn off_the_browser_the_visible_number_is_the_final_one_from_the_start() {
        // Server and desktop have no tween (dioxus-motion is wasm32-only): never a 0 that does not count up.
        fn app() -> Element {
            rsx! { CountUp { target: 12500 } }
        }
        assert!(render(app).contains(r#"<span aria-hidden="true">12,500</span>"#), "{}", render(app));
    }
}
