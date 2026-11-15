use dioxus::prelude::*;

use super::input::non_empty;
use super::menu_core::{focus_script, is_rtl, use_direction};

/// How much of one star is filled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StarFill {
    /// An outline only.
    Empty,
    /// The start half filled, the rest an outline.
    Half,
    /// Filled.
    Full,
}

impl StarFill {
    fn as_str(self) -> &'static str {
        match self {
            StarFill::Empty => "empty",
            StarFill::Half => "half",
            StarFill::Full => "full",
        }
    }
}

/// `max` stars at least one (a zero `max` would draw nothing to pick).
pub fn rating_max(max: u8) -> u8 {
    max.max(1)
}

/// A value shown or picked, kept to `0..=max` and rounded to the nearest half star (`half`) or whole star; NaN is
/// no rating, 0.
pub fn rating_clamp(value: f64, max: u8, half: bool) -> f64 {
    if value.is_nan() {
        return 0.0;
    }
    let steps = if half { 2.0 } else { 1.0 };
    ((value * steps).round() / steps).clamp(0.0, rating_max(max) as f64)
}

/// The fill of star `n` (counted from 1) for a value: full up to the value, half for a remaining half.
pub fn star_fill(n: u8, value: f64) -> StarFill {
    let n = n as f64;
    if value >= n {
        StarFill::Full
    } else if value >= n - 0.5 {
        StarFill::Half
    } else {
        StarFill::Empty
    }
}

/// The value after a key in the radio group, or `None` to leave the key alone: the arrows step one star (right and
/// up for more, left and down for less), Home picks one star and End `max`. From no rating any arrow picks the
/// first star. Steps stop at 1 and `max` rather than wrap, so an arrow never turns five stars into one.
pub fn rating_key(key: &str, value: u8, max: u8) -> Option<u8> {
    rating_step(key, value.into(), rating_max(max).into(), false).map(|s| s as u8)
}

/// [`rating_key`] in `steps` steps (whole stars, or half stars with `allow_half`), with ArrowLeft and ArrowRight
/// swapped when the row runs right to left (`rtl`), so the arrow toward more filled stars always adds.
pub fn rating_step(key: &str, step: u16, steps: u16, rtl: bool) -> Option<u16> {
    let steps = steps.max(1);
    let (more, less) = if rtl { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
    match key {
        k if k == more || k == "ArrowUp" => Some(step.saturating_add(1).clamp(1, steps)),
        k if k == less || k == "ArrowDown" => Some(step.saturating_sub(1).clamp(1, steps)),
        "Home" => Some(1),
        "End" => Some(steps),
        _ => None,
    }
}

/// The value of step `step`: itself in whole stars, or half of it with `half`.
pub fn step_value(step: u16, half: bool) -> f64 {
    if half { f64::from(step) / 2.0 } else { f64::from(step) }
}

/// The name of the radio for step `step`: "1 star", "3 stars", and with `half` "0.5 stars", "3.5 stars".
pub fn step_label(step: u16, half: bool) -> String {
    let v = step_value(step, half);
    if v == 1.0 { "1 star".to_string() } else { format!("{v} stars") }
}

/// The read-only rating's name, such as "Rated 4 out of 5" or "Rated 3.5 out of 5"; "Not rated yet" for 0.
pub fn rating_label(value: f64, max: u8) -> String {
    if value <= 0.0 {
        return "Not rated yet".to_string();
    }
    format!("Rated {value} out of {}", rating_max(max))
}

/// One star's name in the radio group: "1 star", "2 stars".
pub fn star_label(n: u8) -> String {
    if n == 1 { "1 star".to_string() } else { format!("{n} stars") }
}

/// The script that moves focus to star `n` of the group `base`, through the shared [`focus_script`], which escapes
/// the id for the script's string.
fn star_focus_script(base: &str, n: u16) -> String {
    focus_script(&format!("{base}-{n}"))
}

/// A star drawn as an outline over the same star filled, with `data-fill` deciding how much of the fill shows. The
/// outline is always there, so empty and filled differ in shape as well as colour.
fn star(fill: StarFill) -> Element {
    const STAR: &str = "M12 2.5l2.9 6.1 6.6.8-4.9 4.6 1.3 6.6L12 17.3l-5.9 3.3 1.3-6.6-4.9-4.6 6.6-.8z";
    rsx! {
        span { class: "rating-star", "data-fill": fill.as_str(), "aria-hidden": "true",
            svg { class: "rating-star-fill", view_box: "0 0 24 24", "focusable": "false",
                path { d: STAR }
            }
            svg { class: "rating-star-outline", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.6", stroke_linejoin: "round", "focusable": "false",
                path { d: STAR }
            }
        }
    }
}

/// A star rating, such as `Rating { label: "Your rating", value: stars(), onchange: move |v| stars.set(v) }`, or a
/// read-only display of one with `readonly: true`.
///
/// Input: a `role="radiogroup"` named `label` (or by the visible label whose id is `labelledby`), one `role="radio"` star a choice ("1 star" up to `max`, 5 by
/// default), each a 44px target with one tab stop on the checked star (or the first). Click or Enter or Space picks
/// a star; the arrows step one (see [`rating_key`]), Home picks one star and End all; focus follows. Hovering
/// previews a value with the pointer. Controlled: `onchange` gets the new whole-star value (and `onvalue` the same
/// as a number). Left and Right follow the row's computed direction: right to left, ArrowLeft adds a star.
///
/// `allow_half` makes it step by 0.5: each star holds two radios, named "0.5 stars" up to "5 stars", and `onvalue`
/// gets the value. Trade-offs: a radio group has no `aria-valuenow`, so each radio's name carries its value and the
/// group reads as twice as many choices ("7 of 10"); a slider would read as one value but loses the radio group's
/// pick-by-pointing and its name per choice. Each half is 24px wide by 44px tall (the WCAG 2.2 minimum target across,
/// the star as a whole still 44px and more), so a tap always lands on one half of the star pressed.
///
/// `clearable` adds a Clear button (44px, named `clear_label`, "Clear rating") after the stars that sets 0; it is
/// disabled with nothing to clear, and focus goes to the first star when it is pressed.
///
/// Read-only: a `role="img"` named "Rated 4 out of 5" ([`rating_label`]), which can show half stars
/// ([`rating_clamp`] rounds the value to the nearest half). Stars are SVG outlines, filled with the text-safe accent
/// where they count, so the value never rests on colour alone. Tokens only; it holds still for reduced motion.
#[component]
pub fn Rating(
    /// The value: whole stars for the input (halves with `allow_half`), halves too when read-only. Clamped to `0..=max`.
    #[props(default)]
    value: f64,
    /// How many stars.
    #[props(default = 5)]
    max: u8,
    /// The radio group's name.
    #[props(default = "Rating".to_string(), into)]
    label: String,
    /// The id of a visible label for the radio group, used instead of `label`.
    #[props(default)]
    labelledby: String,
    /// A display, not an input.
    #[props(default)]
    readonly: bool,
    /// Called with the picked number of stars.
    #[props(default)]
    onchange: EventHandler<u8>,
    /// The group's `id`; the stars' ids start with it.
    #[props(default)]
    id: String,
    /// Half stars can be picked too: two radios a star, stepping by 0.5.
    #[props(default)]
    allow_half: bool,
    /// Called with the picked value in stars, halves included (and 0 when cleared). With `allow_half` this is the
    /// one to use: `onchange` is only called without it.
    #[props(default)]
    onvalue: EventHandler<f64>,
    /// Adds a Clear button after the stars, which sets the value to 0.
    #[props(default)]
    clearable: bool,
    /// The Clear button's accessible name; keep the word "Clear" in it, as that is what it shows.
    #[props(default = "Clear rating".to_string(), into)]
    clear_label: String,
) -> Element {
    let max = rating_max(max);
    let base = if id.is_empty() { format!("rating-{}", dioxus::core::current_scope_id().0) } else { id.clone() };
    let mut preview = use_signal(|| None::<u16>);
    use_direction(&base);
    if readonly {
        let value = rating_clamp(value, max, true);
        return rsx! {
            div { class: "rating rating--readonly", id: non_empty(&id), role: "img", aria_label: rating_label(value, max),
                for n in 1..=max {
                    span { key: "{n}", class: "rating-cell", {star(star_fill(n, value))} }
                }
            }
        };
    }
    // A step is a whole star, or with `allow_half` half of one; the radios' ids count steps.
    let per = if allow_half { 2u16 } else { 1 };
    let steps = u16::from(max) * per;
    let checked = (rating_clamp(value, max, allow_half) * f64::from(per)) as u16;
    let shown = step_value(preview().unwrap_or(checked), allow_half);
    let pick = move |step: u16| {
        preview.set(None);
        if !allow_half {
            onchange.call(step as u8);
        }
        onvalue.call(step_value(step, allow_half));
    };
    let radio = {
        let base = base.clone();
        move |step: u16, class: &'static str, half: Option<&'static str>, drawing: Option<Element>| {
            let base = base.clone();
            let mut pick = pick;
            rsx! {
                span {
                    key: "{step}",
                    class,
                    "data-half": half,
                    id: "{base}-{step}",
                    role: "radio",
                    aria_checked: if checked == step { "true" } else { "false" },
                    aria_label: step_label(step, allow_half),
                    tabindex: if checked == step || (checked == 0 && step == 1) { "0" } else { "-1" },
                    // A preview follows a mouse only: after a tap or a pen it would stay stuck where it lifted.
                    onpointerenter: move |e: PointerEvent| {
                        if e.pointer_type() == "mouse" {
                            preview.set(Some(step));
                        }
                    },
                    onclick: move |_| pick(step),
                    onkeydown: move |evt: KeyboardEvent| {
                        let key = evt.key().to_string();
                        // The keyboard shows the value it picks, not where the mouse happens to rest.
                        preview.set(None);
                        if key == "Enter" || key == " " {
                            evt.prevent_default();
                            pick(step);
                            return;
                        }
                        // The arrows follow the row's direction, as read from the page when the key is pressed.
                        if let Some(next) = rating_step(&key, checked, steps, is_rtl(&base)) {
                            evt.prevent_default();
                            pick(next);
                            document::eval(&star_focus_script(&base, next));
                        }
                    },
                    {drawing}
                }
            }
        }
    };
    let group = rsx! {
        div {
            class: if allow_half { "rating rating--half" } else { "rating" },
            id: "{base}",
            role: "radiogroup",
            aria_label: if labelledby.is_empty() { Some(label.clone()) } else { None },
            aria_labelledby: non_empty(&labelledby),
            onpointerleave: move |_| preview.set(None),
            if allow_half {
                // Two radios a star, each half of its 48px cell; the star is drawn once beneath them.
                for n in 1..=max {
                    span { key: "{n}", class: "rating-cell",
                        {radio(u16::from(n) * 2 - 1, "rating-half", Some("start"), None)}
                        {radio(u16::from(n) * 2, "rating-half", Some("end"), None)}
                        {star(star_fill(n, shown))}
                    }
                }
            } else {
                {(1..=max).map(|n| radio(n.into(), "rating-cell", None, Some(star(star_fill(n, shown)))))}
            }
        }
    };
    if !clearable {
        return group;
    }
    let mut pick = pick;
    rsx! {
        span { class: "rating-with-clear",
            {group}
            button {
                class: "rating-clear",
                r#type: "button",
                aria_label: "{clear_label}",
                disabled: if checked == 0 { Some("true") } else { None },
                onclick: move |_| {
                    pick(0);
                    // The button is disabled once there is nothing to clear: focus goes to the first star.
                    document::eval(&star_focus_script(&base, 1));
                },
                span { class: "rating-clear-text", "Clear" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;

    #[test]
    fn values_are_clamped_and_rounded_to_whole_or_half_stars() {
        assert_eq!(rating_clamp(3.4, 5, false), 3.0);
        assert_eq!(rating_clamp(3.5, 5, false), 4.0);
        assert_eq!(rating_clamp(3.3, 5, true), 3.5);
        assert_eq!(rating_clamp(3.2, 5, true), 3.0);
        assert_eq!(rating_clamp(-2.0, 5, true), 0.0);
        assert_eq!(rating_clamp(9.0, 5, false), 5.0);
        assert_eq!(rating_clamp(f64::NAN, 5, false), 0.0);
        assert_eq!(rating_clamp(f64::INFINITY, 10, false), 10.0);
        assert_eq!(rating_clamp(2.0, 0, false), 1.0, "a zero max is one star");
        assert_eq!(rating_max(0), 1);
    }

    #[test]
    fn stars_fill_up_to_the_value_with_a_half_for_a_remaining_half() {
        let fills: Vec<StarFill> = (1..=5).map(|n| star_fill(n, 3.5)).collect();
        assert_eq!(fills, [StarFill::Full, StarFill::Full, StarFill::Full, StarFill::Half, StarFill::Empty]);
        assert!((1..=5).all(|n| star_fill(n, 0.0) == StarFill::Empty));
        assert!((1..=5).all(|n| star_fill(n, 5.0) == StarFill::Full));
    }

    #[test]
    fn arrows_step_and_stop_at_the_ends_home_and_end_jump() {
        assert_eq!(rating_key("ArrowRight", 3, 5), Some(4));
        assert_eq!(rating_key("ArrowUp", 5, 5), Some(5), "no wrap past the last");
        assert_eq!(rating_key("ArrowLeft", 3, 5), Some(2));
        assert_eq!(rating_key("ArrowDown", 1, 5), Some(1), "no wrap past the first");
        assert_eq!(rating_key("ArrowRight", 0, 5), Some(1), "from no rating, the first star");
        assert_eq!(rating_key("ArrowLeft", 0, 5), Some(1));
        assert_eq!(rating_key("Home", 4, 5), Some(1));
        assert_eq!(rating_key("End", 1, 7), Some(7));
        assert_eq!(rating_key("ArrowRight", 255, 255), Some(255), "no overflow at the largest max");
        assert_eq!(rating_key("ArrowUp", 255, 255), Some(255));
        assert_eq!(rating_key("End", 3, 255), Some(255));
        assert_eq!(rating_key("Tab", 3, 5), None);
        assert_eq!(rating_key("a", 3, 5), None);
    }

    #[test]
    fn right_to_left_the_left_and_right_arrows_swap_and_steps_can_be_halves() {
        assert_eq!(rating_step("ArrowRight", 3, 5, true), Some(2), "right is less when the row runs right to left");
        assert_eq!(rating_step("ArrowLeft", 3, 5, true), Some(4));
        assert_eq!(rating_step("ArrowUp", 3, 5, true), Some(4), "up and down do not mirror");
        assert_eq!(rating_step("ArrowDown", 3, 5, true), Some(2));
        assert_eq!(rating_step("ArrowLeft", 5, 5, true), Some(5), "no wrap");
        assert_eq!(rating_step("ArrowRight", 7, 10, false), Some(8), "ten half steps for five stars");
        assert_eq!(rating_step("End", 1, 510, false), Some(510), "half steps of the largest max fit");
        assert_eq!(rating_step("Tab", 3, 5, true), None);
        assert_eq!(step_value(7, true), 3.5);
        assert_eq!(step_value(4, false), 4.0);
        assert_eq!(step_label(1, true), "0.5 stars");
        assert_eq!(step_label(2, true), "1 star");
        assert_eq!(step_label(7, true), "3.5 stars");
        assert_eq!(step_label(3, false), "3 stars");
    }

    #[test]
    fn with_halves_each_star_is_two_radios_named_by_their_value() {
        fn app() -> Element {
            rsx! { Rating { id: "h", allow_half: true, value: 3.5 } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="rating rating--half" id="h" role="radiogroup" aria-label="Rating">"#), "{html}");
        assert_eq!(html.matches(r#"role="radio""#).count(), 10, "{html}");
        assert!(html.contains(r#"id="h-1" role="radio" aria-checked="false" aria-label="0.5 stars" tabindex="-1""#), "{html}");
        assert!(html.contains(r#"id="h-7" role="radio" aria-checked="true" aria-label="3.5 stars" tabindex="0""#), "{html}");
        assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"class="rating-half" data-half="start""#).count(), 5, "{html}");
        assert_eq!(html.matches(r#"data-fill="half""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"data-fill="full""#).count(), 3, "{html}");
        assert!(!html.contains("rating-clear"), "no clear button unless asked: {html}");
    }

    #[test]
    fn a_clearable_rating_has_a_named_clear_button_that_waits_for_a_value() {
        fn app() -> Element {
            rsx! {
                Rating { id: "c", clearable: true, value: 2.0 }
                Rating { id: "z", clearable: true, clear_label: "Remove my rating" }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<button class="rating-clear" type="button" aria-label="Clear rating">"#), "{html}");
        assert!(html.contains(r#"<button class="rating-clear" type="button" aria-label="Remove my rating" disabled="true">"#), "nothing to clear: {html}");
        assert!(html.contains(r#"<span class="rating-clear-text">Clear</span>"#), "a visible word in its name: {html}");
    }

    #[test]
    fn focus_goes_to_the_star_by_an_escaped_id() {
        let js = star_focus_script("r", 4);
        assert!(js.contains("getElementById('r-4')"), "{js}");
        let js = star_focus_script("it's", 2);
        assert!(js.contains(r"getElementById('it\'s-2')"), "a quote cannot end the string: {js}");
    }

    #[test]
    fn names_say_the_value_out_of_the_max() {
        assert_eq!(rating_label(4.0, 5), "Rated 4 out of 5");
        assert_eq!(rating_label(3.5, 5), "Rated 3.5 out of 5");
        assert_eq!(rating_label(0.0, 5), "Not rated yet");
        assert_eq!(star_label(1), "1 star");
        assert_eq!(star_label(3), "3 stars");
    }

    #[test]
    fn the_input_is_a_named_radio_group_with_one_tab_stop_on_the_checked_star() {
        fn app() -> Element {
            rsx! { Rating { id: "r", label: "Your rating", value: 3.0 } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="rating" id="r" role="radiogroup" aria-label="Your rating">"#), "{html}");
        assert_eq!(html.matches(r#"role="radio""#).count(), 5, "{html}");
        assert!(html.contains(r#"<span class="rating-cell" id="r-3" role="radio" aria-checked="true" aria-label="3 stars" tabindex="0">"#), "{html}");
        assert!(html.contains(r#"id="r-1" role="radio" aria-checked="false" aria-label="1 star" tabindex="-1""#), "{html}");
        assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"data-fill="full""#).count(), 3, "{html}");
        assert_eq!(html.matches(r#"data-fill="empty""#).count(), 2, "{html}");
        assert!(html.contains(r#"<span class="rating-star" data-fill="full" aria-hidden="true"><svg class="rating-star-fill""#), "{html}");
        fn unrated() -> Element {
            rsx! { Rating { id: "u", max: 3, labelledby: "heading" } }
        }
        let html = render(unrated);
        assert_eq!(html.matches(r#"role="radio""#).count(), 3, "{html}");
        assert!(html.contains(r#"id="u-1" role="radio" aria-checked="false" aria-label="1 star" tabindex="0""#), "the first star is the tab stop: {html}");
        assert!(!html.contains(r#"aria-checked="true""#), "{html}");
        assert!(html.starts_with(r#"<div class="rating" id="u" role="radiogroup" aria-labelledby="heading">"#), "a visible label names it: {html}");
    }

    #[test]
    fn the_display_is_one_named_image_with_half_stars() {
        fn app() -> Element {
            rsx! { Rating { id: "d", readonly: true, value: 3.6 } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="rating rating--readonly" id="d" role="img" aria-label="Rated 3.5 out of 5">"#), "{html}");
        assert!(!html.contains("role=\"radio") && !html.contains("tabindex"), "not focusable: {html}");
        assert_eq!(html.matches(r#"data-fill="half""#).count(), 1, "{html}");
    }

    /// The lengths the rating may write itself, each with its reason; everything else comes from a token.
    const OWN_LENGTHS: [&str; 5] = [
        "100%", // the row never outgrows its container, and each star drawing fills its box
        "44px", // each star's hit area, a touch target, and the Clear button's
        "50%",  // a half star's fill shows its start half, and each half radio is half its star
        "2px",  // the focus ring, as wide as the page's own
        "1px",  // the Clear button's border, as the other outlined buttons'
    ];

    #[test]
    fn it_is_drawn_from_tokens_with_44px_stars_and_holds_still_for_reduced_motion() {
        crate::styles::css::assert_tokens_only("Rating", &OWN_LENGTHS);
        let css = crate::styles::css::section("Rating");
        let rule = |s| crate::styles::css::rule(css, s);
        assert!(rule(".rating .rating-cell").contains("min-width: 44px") && rule(".rating .rating-cell").contains("min-height: 44px"), "{css}");
        assert!(rule(".rating-star-fill").contains("fill: var(--color-accent-text)"), "{css}");
        assert!(rule(r#".rating-star[data-fill="empty"] .rating-star-fill"#).contains("display: none"), "{css}");
        assert!(rule(r#".rating-star[data-fill="half"] .rating-star-fill"#).contains("clip-path: inset(0 50% 0 0)"), "{css}");
        assert!(css.contains(r#"[dir="rtl"] .rating-star[data-fill="half"] .rating-star-fill"#), "a half star fills from the right right to left: {css}");
        assert!(!rule(".rating--readonly .rating-cell").contains("44px"), "a display needs no touch target: {css}");
        let pair = rule(".rating--half .rating-cell");
        assert!(pair.contains("min-width: calc(var(--space-6) * 2)"), "two 24px halves a star: {css}");
        // The accepted trade-off: each half radio is the WCAG 2.2 minimum target across, which rests on this token.
        assert!(crate::styles::TOKENS_SRC.contains("--space-6: 24px;"), "a half star radio would fall below 24px");
        assert!(rule(r#".rating-half[data-half="end"]"#).contains("inset-inline-end: 0"), "halves follow the direction: {css}");
        let clear = rule(".rating-clear");
        assert!(clear.contains("min-height: 44px") && clear.contains("min-width: 44px"), "{css}");
    }
}
