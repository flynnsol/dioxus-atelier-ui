//! A conversation's scroll area: it stays pinned to the newest text while a reply streams and lets go
//! when the reader scrolls up, offering a "Jump to latest" button until they are back at the bottom.

use dioxus::prelude::*;

use super::input::non_empty;

/// Whether a scroll position counts as the bottom: no more than `threshold` pixels left to scroll.
/// Content shorter than the window is always at the bottom.
pub fn is_at_bottom(scroll_top: f64, client_height: f64, scroll_height: f64, threshold: f64) -> bool {
    scroll_height - client_height - scroll_top <= threshold
}

/// Whether the scroller stays pinned after a scroll from `last_top` to `scroll_top`: reaching the bottom
/// pins it, moving up short of the bottom releases it, and moving down (such as a smooth jump on its
/// way) keeps whatever it was.
pub fn scroller_pinned(was_pinned: bool, last_top: f64, scroll_top: f64, client_height: f64, scroll_height: f64, threshold: f64) -> bool {
    if is_at_bottom(scroll_top, client_height, scroll_height, threshold) {
        true
    } else if scroll_top < last_top {
        false
    } else {
        was_pinned
    }
}

/// The script `behavior` for a jump to the latest message: a glide, or an instant jump for reduced motion.
pub fn scroller_jump_behavior(reduced_motion: bool) -> &'static str {
    if reduced_motion { "instant" } else { "smooth" }
}

/// `s` made safe inside a single-quoted JavaScript string: backslashes, quotes and the line terminators (`\n`, `\r`,
/// U+2028 and U+2029, which would end the string) are escaped.
pub(crate) fn js_str(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

#[cfg(test)]
mod js_str_tests {
    #[test]
    fn js_str_escapes_quotes_backslashes_and_every_line_terminator() {
        assert_eq!(super::js_str(r"a'b\c"), r"a\'b\\c");
        assert_eq!(super::js_str("a\nb\rc\u{2028}d\u{2029}e"), "a\\nb\\rc\\u2028d\\u2029e");
        assert_eq!(super::js_str("plain-id_1"), "plain-id_1");
    }
}

/// Watches the region and, while it is pinned, keeps it at the bottom as content arrives. Installed once.
pub(crate) fn follow_script(id: &str) -> String {
    format!(
        "const el = document.getElementById('{}'); if (el && !el.__atelierFollow) {{ \
         const follow = () => {{ if (el.dataset.pinned === 'true') el.scrollTo({{ top: el.scrollHeight, behavior: 'instant' }}); }}; \
         el.__atelierFollow = new MutationObserver(follow); \
         el.__atelierFollow.observe(el, {{ childList: true, subtree: true, characterData: true }}); follow(); }}",
        js_str(id)
    )
}

/// Scrolls to the bottom (instantly under reduced motion) and moves focus to the region, since the button goes.
fn jump_script(id: &str) -> String {
    format!(
        "const el = document.getElementById('{}'); if (el) {{ \
         const behavior = matchMedia('(prefers-reduced-motion: reduce)').matches ? '{}' : '{}'; \
         el.scrollTo({{ top: el.scrollHeight, behavior }}); el.focus({{ preventScroll: true }}); }}",
        js_str(id),
        scroller_jump_behavior(true),
        scroller_jump_behavior(false)
    )
}

/// A chat transcript that follows a streaming reply, such as `MessageScroller { id: "chat", label:
/// "Conversation", for m in messages() { Message { ... } } }`.
///
/// It is a [`ScrollArea`](super::ScrollArea): a `role="region"` named by `label`, a tab stop with a visible
/// ring, and edge shadows. It starts pinned to the bottom and stays there as content arrives; scrolling up
/// more than `threshold` pixels (32 by default) releases it, and a 44px "Jump to latest" button
/// (`jump_label`) appears. That button glides back down (instantly under reduced motion), pins it again and
/// moves focus to the region; scrolling back to the bottom by hand pins it too. `id` is required, since the
/// follow and jump scripts find the region by it. Drawn from tokens, so it follows the light and dark themes.
#[component]
pub fn MessageScroller(
    #[props(into)] id: String,
    #[props(into)] label: String,
    #[props(default, into)] max_height: String,
    #[props(default = "Jump to latest".to_string(), into)] jump_label: String,
    /// How close to the bottom, in pixels, still counts as the bottom.
    #[props(default = 32.0)]
    threshold: f64,
    children: Element,
) -> Element {
    let mut pinned = use_signal(|| true);
    let mut last_top = use_signal(|| 0.0_f64);
    let style = non_empty(&max_height).map(|h| format!("--scroll-area-max: {h};"));
    let follow = follow_script(&id);
    let jump = jump_script(&id);
    rsx! {
        div { class: "message-scroller", id: "{id}-wrap",
            div {
                class: "scroll-area scroll-area--vertical message-scroller-viewport",
                id: "{id}",
                role: "region",
                aria_label: "{label}",
                tabindex: "0",
                "data-pinned": "{pinned}",
                style,
                onmounted: move |_| {
                    document::eval(&follow);
                },
                onscroll: move |e: ScrollEvent| {
                    let top = e.scroll_top();
                    let was = *pinned.peek();
                    let next = scroller_pinned(was, *last_top.peek(), top, e.client_height() as f64, e.scroll_height() as f64, threshold);
                    last_top.set(top);
                    if next != was {
                        pinned.set(next);
                    }
                },
                {children}
            }
            button {
                class: "message-scroller-jump",
                r#type: "button",
                aria_controls: "{id}",
                hidden: pinned(),
                onclick: move |_| {
                    pinned.set(true);
                    document::eval(&jump);
                },
                svg { view_box: "0 0 24 24", width: "16", height: "16", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", "focusable": "false",
                    path { d: "M12 5v14M5 12l7 7 7-7" }
                }
                span { "{jump_label}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    /// The declarations of the first rule that starts with `selector {` on its own line.
    fn rule(selector: &str) -> &'static str {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("no {selector} rule"));
        &COMPONENTS_SRC[at..at + COMPONENTS_SRC[at..].find('}').unwrap()]
    }

    #[test]
    fn the_bottom_is_within_the_threshold() {
        // 1000px of content in a 400px window: the bottom is at 600.
        assert!(is_at_bottom(600.0, 400.0, 1000.0, 0.0));
        assert!(is_at_bottom(570.0, 400.0, 1000.0, 32.0), "30px short is close enough");
        assert!(!is_at_bottom(560.0, 400.0, 1000.0, 32.0), "40px short is not");
        assert!(is_at_bottom(0.0, 400.0, 300.0, 0.0), "content shorter than the window is always at the bottom");
        assert!(is_at_bottom(600.5, 400.0, 1000.0, 0.0), "sub-pixel overshoot on zoomed screens");
    }

    #[test]
    fn scrolling_up_releases_and_reaching_the_bottom_pins_again() {
        assert!(!scroller_pinned(true, 600.0, 400.0, 400.0, 1000.0, 32.0), "the reader scrolled up");
        assert!(scroller_pinned(true, 400.0, 500.0, 400.0, 1200.0, 32.0), "moving down (a smooth jump) keeps the pin");
        assert!(!scroller_pinned(false, 400.0, 500.0, 400.0, 1200.0, 32.0), "moving down short of the bottom stays released");
        assert!(scroller_pinned(false, 400.0, 590.0, 400.0, 1000.0, 32.0), "back at the bottom pins again");
        assert!(scroller_pinned(true, 600.0, 600.0, 400.0, 1400.0, 32.0), "content growing below is not a scroll up");
    }

    #[test]
    fn a_jump_glides_unless_motion_is_reduced() {
        assert_eq!(scroller_jump_behavior(false), "smooth");
        assert_eq!(scroller_jump_behavior(true), "instant");
    }

    #[test]
    fn it_is_a_named_focusable_region_pinned_to_the_bottom_with_a_hidden_jump_button() {
        fn app() -> Element {
            rsx! { MessageScroller { id: "chat", label: "Conversation", p { "Hi" } } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="message-scroller" id="chat-wrap">"#), "{html}");
        assert!(
            html.contains(r#"<div class="scroll-area scroll-area--vertical message-scroller-viewport" id="chat" role="region" aria-label="Conversation" tabindex="0" data-pinned="true">"#),
            "{html}"
        );
        assert!(html.contains("<p>Hi</p></div>"), "{html}");
        assert!(html.contains(r#"<button class="message-scroller-jump" type="button" aria-controls="chat" hidden"#), "{html}");
        assert!(html.contains("Jump to latest</span></button></div>"), "{html}");
        assert!(!html.contains("style="), "{html}");
    }

    #[test]
    fn it_takes_a_height_and_a_jump_label() {
        fn app() -> Element {
            rsx! { MessageScroller { id: "c", label: "Chat", max_height: "30rem", jump_label: "Newest", "x" } }
        }
        let html = render(app);
        assert!(html.contains(r#"style="--scroll-area-max: 30rem;""#), "{html}");
        assert!(html.contains("Newest</span></button>"), "{html}");
    }

    #[test]
    fn the_scripts_escape_the_id_and_check_reduced_motion() {
        let follow = follow_script("a'b\\c");
        assert!(follow.contains(r"getElementById('a\'b\\c')"), "{follow}");
        assert!(follow.contains("MutationObserver") && follow.contains("behavior: 'instant'"), "{follow}");
        let jump = jump_script("a'b");
        assert!(jump.contains(r"getElementById('a\'b')"), "{jump}");
        assert!(jump.contains("matchMedia('(prefers-reduced-motion: reduce)')") && jump.contains("'smooth'"), "{jump}");
        assert!(jump.contains("preventScroll: true"), "focus moves to the region, not the vanished button: {jump}");
    }

    #[test]
    fn the_jump_button_is_a_44px_target_drawn_from_tokens() {
        let jump = rule(".message-scroller-jump");
        assert!(jump.contains("min-height: 44px") && jump.contains("min-width: 44px"), "{jump}");
        assert!(jump.contains("var(--color-surface)") && jump.contains("var(--color-text)") && !jump.contains('#'), "{jump}");
        assert!(rule(".message-scroller-jump:focus-visible").contains("outline: 2px solid var(--color-accent-text)"));
        assert!(COMPONENTS_SRC.contains(".message-scroller-jump[hidden] { display: none; }"));
    }

    #[test]
    fn it_jumps_instantly_for_reduced_motion() {
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .find(|b| b.contains(".message-scroller-jump"))
            .expect("a reduced-motion rule for the message scroller");
        assert!(reduced.contains("transition: none") && reduced.contains("scroll-behavior: auto"), "{reduced}");
    }
}
