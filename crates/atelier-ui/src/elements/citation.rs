use dioxus::prelude::*;

use super::popover::keep_clear_script;
use super::tooltip::{dismisses, is_open, use_escape_dismiss};

/// One entry in a [`Sources`] list: a title and, optionally, where it lives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub title: String,
    pub href: Option<String>,
}

impl Source {
    /// A source with a link.
    pub fn new(title: impl Into<String>, href: impl Into<String>) -> Self {
        Self { title: title.into(), href: Some(href.into()) }
    }

    /// A source without a link, such as a printed book.
    pub fn unlinked(title: impl Into<String>) -> Self {
        Self { title: title.into(), href: None }
    }
}

/// The href to write, if it is safe: `http:`, `https:` or relative. Anything else (`javascript:`,
/// `data:`, `mailto:` and so on, or one with control characters in it) gives `None`.
pub(crate) fn safe_href(href: &str) -> Option<String> {
    let href = href.trim();
    if href.is_empty() || href.chars().any(char::is_control) {
        return None;
    }
    let scheme_end = href.find(':').filter(|&at| !href[..at].contains(['/', '?', '#']));
    match scheme_end {
        Some(at) if !["http", "https"].iter().any(|s| href[..at].eq_ignore_ascii_case(s)) => None,
        _ => Some(href.to_string()),
    }
}

/// Whether a safe href leaves the site, so it opens in a new tab with `rel="noopener noreferrer"`.
pub(crate) fn is_external(href: &str) -> bool {
    let lower = href.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("//")
}

/// Where a citation link opens: the given `target` if it is not blank, else a new tab for an external link.
pub(crate) fn opens_in(href: &str, target: Option<&str>) -> Option<String> {
    match target.map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) => Some(t.to_string()),
        None => is_external(href).then(|| "_blank".to_string()),
    }
}

/// A link that opens in another tab or window does not hand it the page (`rel="noopener noreferrer"`).
pub(crate) fn link_rel(target: Option<&str>) -> Option<&'static str> {
    target.filter(|t| !t.eq_ignore_ascii_case("_self")).map(|_| "noopener noreferrer")
}

/// A numbered citation inside running text, such as
/// `InlineCitation { index: 1, title: "Dioxus guide", href: "https://dioxuslabs.com" }`.
///
/// It draws a small raised number that is a link when `href` is safe (`http:`, `https:` or relative;
/// external links open in a new tab with `rel="noopener noreferrer"`; `target` sets where it opens instead)
/// and a button otherwise. A click, a tap or Enter (or Space on the button) opens it and calls `onopen`,
/// say to scroll a [`Sources`] list or note the visit; a link still follows its href. Hovering or
/// focusing it opens a card with the title and the url, like a [`Tooltip`](super::Tooltip), and Escape
/// dismisses the card wherever focus is. The trigger is named "Source N: title" and described by the card. The hit area is
/// 44px even though the number is small; colours come from tokens, so it follows the light and dark
/// themes, and for reduced motion the card appears without the fade.
#[component]
pub fn InlineCitation(
    index: usize,
    #[props(into)] title: String,
    #[props(default, into)] href: Option<String>,
    #[props(default, into)] target: Option<String>,
    onopen: Option<EventHandler<()>>,
    #[props(default)] id: String,
) -> Element {
    let base = if id.is_empty() { format!("citation-{}", dioxus::core::current_scope_id().0) } else { id };
    let card_id = format!("{base}-card");
    let href = href.as_deref().and_then(safe_href);
    let mut hovered = use_signal(|| false);
    let mut focused = use_signal(|| false);
    let mut dismissed = use_signal(|| false);
    let open = is_open(hovered(), focused(), dismissed());
    use_escape_dismiss(&base, open, dismissed);
    let label = format!("Source {index}: {title}");
    let clear = keep_clear_script(&base, ".citation-trigger", &card_id);
    let opens = href.as_deref().and_then(|url| opens_in(url, target.as_deref()));
    let open_source = move || {
        if let Some(onopen) = onopen {
            onopen.call(());
        }
    };
    use_effect(use_reactive!(|open| {
        if open {
            document::eval(&clear);
        }
    }));
    rsx! {
        span {
            class: "citation",
            id: "{base}",
            "data-state": if open { "open" } else { "closed" },
            onmouseenter: move |_| {
                dismissed.set(false);
                hovered.set(true);
            },
            onmouseleave: move |_| hovered.set(false),
            onfocusin: move |_| {
                dismissed.set(false);
                focused.set(true);
            },
            onfocusout: move |_| focused.set(false),
            onkeydown: move |evt: KeyboardEvent| {
                if open && dismisses(&evt.key().to_string()) {
                    dismissed.set(true);
                }
            },
            if let Some(url) = href.clone() {
                a {
                    class: "citation-trigger",
                    href: "{url}",
                    target: opens.clone(),
                    rel: link_rel(opens.as_deref()),
                    aria_label: "{label}",
                    aria_describedby: "{card_id}",
                    onclick: move |_| open_source(),
                    "{index}"
                }
            } else {
                button {
                    class: "citation-trigger",
                    r#type: "button",
                    aria_label: "{label}",
                    aria_describedby: "{card_id}",
                    onclick: move |_| open_source(),
                    "{index}"
                }
            }
            span { class: "citation-card", role: "tooltip", id: "{card_id}",
                span { class: "citation-title", "{title}" }
                if let Some(url) = href {
                    span { class: "citation-url", "{url}" }
                }
            }
        }
    }
}

/// A numbered list of sources whose numbers match the [`InlineCitation`]s that point at them, such as
/// `Sources { items: vec![Source::new("Dioxus guide", "https://dioxuslabs.com")] }`.
///
/// It is an ordered list named by its `label` ("Sources" by default). The first item is number 1, and
/// with an `id` each item gets `{id}-N`, so a citation can link to `#{id}-N`. Only safe hrefs are
/// written (`http:`, `https:` or relative); external ones open in a new tab with
/// `rel="noopener noreferrer"` and say so to a screen reader. Links are 44px targets.
#[component]
pub fn Sources(#[props(default = "Sources".to_string(), into)] label: String, items: Vec<Source>, #[props(default)] id: String) -> Element {
    let base = if id.is_empty() { format!("sources-{}", dioxus::core::current_scope_id().0) } else { id };
    let label_id = format!("{base}-label");
    rsx! {
        div { class: "sources", id: "{base}",
            p { class: "sources-label", id: "{label_id}", "{label}" }
            ol { class: "sources-list", aria_labelledby: "{label_id}",
                for (i, item) in items.into_iter().enumerate() {
                    li { key: "{i}", class: "sources-item", id: "{base}-{i + 1}",
                        span { class: "sources-index", aria_hidden: "true", "{i + 1}" }
                        match item.href.as_deref().and_then(safe_href) {
                            Some(url) if is_external(&url) => rsx! {
                                a { class: "sources-link", href: "{url}", target: "_blank", rel: "noopener noreferrer",
                                    "{item.title}"
                                    span { class: "sr-only", " (opens in a new tab)" }
                                }
                            },
                            Some(url) => rsx! { a { class: "sources-link", href: "{url}", "{item.title}" } },
                            None => rsx! { span { class: "sources-title", "{item.title}" } },
                        }
                    }
                }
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
    fn only_http_https_and_relative_hrefs_are_written() {
        for ok in ["https://dioxuslabs.com", "HTTP://example.com/a?b#c", "/docs", "./notes", "../up", "#sources", "?q=1", "page.html", "//cdn.example.com/x"] {
            assert_eq!(safe_href(ok).as_deref(), Some(ok), "{ok}");
        }
        assert_eq!(safe_href("  /docs ").as_deref(), Some("/docs"), "trimmed");
        for bad in ["javascript:alert(1)", "JavaScript:alert(1)", " javascript:alert(1)", "java\tscript:alert(1)", "data:text/html,x", "vbscript:x", "mailto:a@b.c", "file:///etc/passwd", "", "   "] {
            assert_eq!(safe_href(bad), None, "{bad:?}");
        }
        assert!(is_external("https://a.b") && is_external("http://a.b") && is_external("//a.b"));
        assert!(!is_external("/docs") && !is_external("#s") && !is_external("page.html"));
    }

    #[test]
    fn a_citation_is_a_numbered_link_described_by_a_closed_card() {
        fn app() -> Element {
            rsx! { InlineCitation { index: 2, title: "Dioxus guide", href: "https://dioxuslabs.com/learn", id: "c2" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<span class="citation" id="c2" data-state="closed">"#), "{html}");
        assert!(
            html.contains(r#"<a class="citation-trigger" href="https://dioxuslabs.com/learn" target="_blank" rel="noopener noreferrer" aria-label="Source 2: Dioxus guide" aria-describedby="c2-card">2</a>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<span class="citation-card" role="tooltip" id="c2-card"><span class="citation-title">Dioxus guide</span><span class="citation-url">https://dioxuslabs.com/learn</span></span></span>"#),
            "{html}"
        );
    }

    #[test]
    fn without_a_safe_href_the_citation_is_a_button_and_the_card_has_no_url() {
        fn app() -> Element {
            rsx! {
                InlineCitation { index: 1, title: "A printed book", id: "c1" }
                InlineCitation { index: 3, title: "Bad", href: "javascript:alert(1)", id: "c3" }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<button class="citation-trigger" type="button" aria-label="Source 1: A printed book" aria-describedby="c1-card">1</button>"#), "{html}");
        assert!(html.contains(r#"<button class="citation-trigger" type="button" aria-label="Source 3: Bad" aria-describedby="c3-card">3</button>"#), "{html}");
        assert!(!html.contains("javascript") && !html.contains("citation-url"), "{html}");
    }

    #[test]
    fn a_relative_link_stays_in_the_tab_and_ids_are_made_when_missing() {
        fn app() -> Element {
            rsx! { InlineCitation { index: 4, title: "Notes", href: "/notes" } }
        }
        let html = render(app);
        assert!(html.contains(r#"<a class="citation-trigger" href="/notes" aria-label="Source 4: Notes" aria-describedby="citation-"#), "{html}");
        assert!(html.contains(r#"class="citation" id="citation-"#) && !html.contains("_blank"), "{html}");
    }

    #[test]
    fn an_external_link_opens_a_new_tab_unless_a_target_is_given() {
        assert_eq!(opens_in("https://a.b", None).as_deref(), Some("_blank"));
        assert_eq!(opens_in("/notes", None), None);
        assert_eq!(opens_in("/notes", Some("_blank")).as_deref(), Some("_blank"));
        assert_eq!(opens_in("https://a.b", Some("_self")).as_deref(), Some("_self"));
        assert_eq!(opens_in("https://a.b", Some("  ")).as_deref(), Some("_blank"), "a blank target is no target");
        assert_eq!(link_rel(Some("_blank")), Some("noopener noreferrer"));
        assert_eq!(link_rel(Some("sources")), Some("noopener noreferrer"));
        assert_eq!(link_rel(Some("_self")), None);
        assert_eq!(link_rel(None), None);
    }

    #[test]
    fn a_given_target_is_written_with_rel_unless_it_is_the_same_tab() {
        fn app() -> Element {
            rsx! {
                InlineCitation { index: 5, title: "Notes", href: "/notes", target: "_blank", id: "c5", onopen: |_| {} }
                InlineCitation { index: 6, title: "Guide", href: "https://a.b", target: "_self", id: "c6" }
            }
        }
        let html = render(app);
        assert!(html.contains(r#"<a class="citation-trigger" href="/notes" target="_blank" rel="noopener noreferrer" aria-label="Source 5: Notes" aria-describedby="c5-card">5</a>"#), "{html}");
        assert!(html.contains(r#"<a class="citation-trigger" href="https://a.b" target="_self" aria-label="Source 6: Guide" aria-describedby="c6-card">6</a>"#), "{html}");
    }

    #[test]
    fn hover_or_focus_opens_the_card_and_escape_dismisses_it() {
        // The citation shares the tooltip's open and dismiss rules.
        assert!(is_open(true, false, false) && is_open(false, true, false) && !is_open(true, true, true));
        assert!(dismisses("Escape") && !dismisses("Enter"));
    }

    #[test]
    fn sources_is_a_named_ordered_list_with_matching_numbers_and_safe_links() {
        fn app() -> Element {
            rsx! {
                Sources {
                    id: "refs",
                    items: vec![
                        Source::new("Dioxus guide", "https://dioxuslabs.com/learn"),
                        Source::unlinked("A printed book"),
                        Source::new("Notes", "/notes"),
                        Source::new("Bad", "javascript:alert(1)"),
                    ],
                }
            }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="sources" id="refs"><p class="sources-label" id="refs-label">Sources</p><ol class="sources-list" aria-labelledby="refs-label">"#), "{html}");
        assert!(html.contains(r#"<li class="sources-item" id="refs-1"><span class="sources-index" aria-hidden="true">1</span><a class="sources-link" href="https://dioxuslabs.com/learn" target="_blank" rel="noopener noreferrer">Dioxus guide<span class="sr-only"> (opens in a new tab)</span></a></li>"#), "{html}");
        assert!(html.contains(r#"<li class="sources-item" id="refs-2"><span class="sources-index" aria-hidden="true">2</span><span class="sources-title">A printed book</span></li>"#), "{html}");
        assert!(html.contains(r#"<li class="sources-item" id="refs-3"><span class="sources-index" aria-hidden="true">3</span><a class="sources-link" href="/notes">Notes</a></li>"#), "{html}");
        assert!(html.contains(r#"id="refs-4"><span class="sources-index" aria-hidden="true">4</span><span class="sources-title">Bad</span>"#) && !html.contains("javascript"), "{html}");
    }

    #[test]
    fn sources_takes_a_label() {
        fn app() -> Element {
            rsx! { Sources { label: "References", items: vec![Source::unlinked("One")] } }
        }
        let html = render(app);
        assert!(html.contains(r#">References</p><ol class="sources-list" aria-labelledby="sources-"#), "{html}");
    }

    #[test]
    fn it_is_drawn_from_tokens_with_44px_targets() {
        let trigger = rule(".citation-trigger");
        assert!(trigger.contains("color: var(--color-accent-text)") && !trigger.contains('#'), "{trigger}");
        let hit = rule(".citation-trigger::after");
        assert!(hit.contains("width: 44px") && hit.contains("height: 44px"), "{hit}");
        let card = rule(".citation-card");
        assert!(card.contains("background: var(--color-surface)") && card.contains("color: var(--color-text)"), "{card}");
        assert!(card.contains("border: 1px solid var(--color-border)") && card.contains("visibility: hidden") && !card.contains('#'), "{card}");
        let open = rule(r#".citation[data-state="open"] .citation-card"#);
        assert!(open.contains("visibility: visible"), "{open}");
        assert!(rule(".sources-link").contains("min-height: 44px"));
    }

    #[test]
    fn hidden_the_card_takes_no_room_and_on_a_phone_it_is_a_sheet_above_the_toasts() {
        let card = rule(".citation-card");
        assert!(card.contains("display: none") && card.contains("pointer-events: none"), "a hidden card must not widen the page");
        assert!(card.contains("position: fixed") && card.contains("inset: auto var(--space-4)"), "phone first, at the bottom: {card}");
        assert!(card.contains("display var(--dur-fast)") && card.contains("transition-behavior: allow-discrete"), "it fades out: {card}");
        assert!(card.contains("z-index: 40"), "over the toast region (z-index 30)");
        assert!(rule(r#".citation-card[data-sheet="top"]"#).contains("auto;"), "the sheet can go to the top edge");
        assert!(rule(r#".citation[data-state="open"] .citation-card"#).contains("display: grid"));
        let wide = crate::elements::popover::tests::media_rule("(min-width: 48rem)", ".citation-card, .citation-card[data-sheet]");
        assert!(wide.contains("position: absolute") && wide.contains("translate: -50% 0"), "from 48rem it sits above its number: {wide}");
    }

    #[test]
    fn it_skips_the_fade_for_reduced_motion() {
        assert!(rule(".citation-card").contains("transition: opacity var(--dur-fast)"));
        let reduced = COMPONENTS_SRC
            .split("@media (prefers-reduced-motion: reduce) {")
            .skip(1)
            .map(|b| b.split("\n}").next().unwrap())
            .any(|b| b.contains(".citation-card { transition: visibility 0s linear; transform: none; }"));
        assert!(reduced, "a reduced-motion rule for the citation card");
    }
}
