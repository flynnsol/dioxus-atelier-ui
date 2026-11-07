use dioxus::prelude::*;

/// Groups digits in thousands: `1234567` becomes `1,234,567`.
pub fn format_thousands(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// The animation lives in the browser build only (`dioxus-motion` is a wasm-only dependency).
/// On the server `use_counter` just reports the final value, so the HTML already shows it.
#[cfg(target_arch = "wasm32")]
mod counter {
    use dioxus_motion::prelude::*;
    use std::time::Duration;

    fn prefers_reduced_motion() -> bool {
        web_sys::window()
            .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
            .map(|m| m.matches())
            .unwrap_or(false)
    }

    pub fn use_counter(_target: i64) -> (impl Fn() -> i64 + Copy, impl FnMut(i64, u64) + Copy) {
        let motion = use_motion(0.0_f32).expect("finite initial value");
        let get = move || motion.get_value().round() as i64;
        let start = move |target: i64, ms: u64| {
            let mut motion = motion;
            let ms = if prefers_reduced_motion() { 1 } else { ms };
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
}
