use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="banner-demo""#;

pub const SNIPPET: &str = r#"let mut shown = use_signal(|| true);   // remembering a dismissal (in storage, say) is up to you

Banner {
    tone: BannerTone::Info,              // Info, Success, Warning, Danger or Neutral
    title: "Version 2 is out",           // bold, and the region's name
    dismissible: true,
    open: shown(),
    ondismiss: move |_| shown.set(false),
    action: rsx! { Button { size: ButtonSize::Small, "What's new" } },
    "Dark mode, seven palettes and a faster build."
}

// Warning and Danger are an assertive role="alert"; the rest a polite role="status".
Banner { tone: BannerTone::Warning, title: "Planned maintenance", "Saturday 02:00 to 03:00 UTC." }"#;

pub fn demo() -> Element {
    rsx! { BannerDemo {} }
}

/// A dismissible info banner with an action and a way to bring it back, and a warning that stays.
#[component]
fn BannerDemo() -> Element {
    let mut shown = use_signal(|| true);
    rsx! {
        div { style: "display: grid; gap: var(--space-4);",
            Banner {
                id: "banner-demo",
                title: "Version 2 is out",
                dismissible: true,
                open: shown(),
                ondismiss: move |_| shown.set(false),
                action: rsx! { Button { size: ButtonSize::Small, "What's new" } },
                "Dark mode, seven palettes and a faster build."
            }
            if !shown() {
                div {
                    Button { id: "banner-demo-show", onclick: move |_| shown.set(true), "Show the banner again" }
                }
            }
            Banner { id: "banner-demo-warning", tone: BannerTone::Warning, title: "Planned maintenance", "Saturday 02:00 to 03:00 UTC." }
            Banner { id: "banner-demo-neutral", tone: BannerTone::Neutral, label: "Cookies", "We only use cookies that keep you signed in." }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::{render_at, ssr_escaped};

    #[test]
    fn its_page_shows_an_info_a_warning_and_a_neutral_banner_like_its_example() {
        let html = render_at("/elements/banner");
        assert!(html.contains(r#"<div class="banner banner--info" id="banner-demo" role="region" aria-label="Version 2 is out"><div class="banner-message" role="status">"#), "{html}");
        assert!(html.contains(r#"id="banner-demo-warning" role="region" aria-label="Planned maintenance"><div class="banner-message" role="alert">"#), "{html}");
        assert!(html.contains(r#"id="banner-demo-neutral" role="region" aria-label="Cookies""#), "{html}");
        assert!(html.contains(&ssr_escaped("What's new")), "{html}");
        assert!(!html.contains("banner-demo-show"), "nothing to bring back while it is shown");
        for text in ["Banner {", "tone:", "title:", "dismissible: true", "open:", "ondismiss:", "action:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
