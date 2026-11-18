//! Link clicks in a Dioxus desktop window (docs/desktop-fallbacks.md, DAU-206, DAU-208): dioxus-desktop hands every
//! link click to the system opener with its raw `href` (`#install` as `file:///<cwd>/%23install`), so an app that
//! renders the library's plain `<a href>` calls [`use_desktop_links`] once at its root to take them over.

use dioxus::prelude::*;

/// Takes link clicks over from dioxus-desktop for the whole window: a `#fragment` of the page scrolls in the window,
/// an off-origin `http`, `https`, `mailto` or `tel` link opens in the system browser (whatever its `target`), and
/// anything else does nothing. A router's `Link` prevents the default, so it is left alone. Call it once, at the
/// root component.
pub fn use_desktop_links() {
    use_desktop_links_with(|url| {
        document::eval(&opener_script(&url));
    });
}

/// [`use_desktop_links`], with `open` called for each off-origin link instead of opening the system browser (to ask
/// first, or, in a test, to record it).
pub fn use_desktop_links_with(mut open: impl FnMut(String) + 'static) {
    use_hook(move || {
        spawn(async move {
            let mut clicks = document::eval(LINKS_JS);
            loop {
                let (href, page) = match clicks.recv::<(String, String)>().await {
                    Ok(click) => click,
                    Err(e) if skip_bad_payload(&e) => continue,
                    Err(_) => break,
                };
                match link_action(&href, &page) {
                    LinkAction::System(url) => open(url),
                    LinkAction::Fragment(fragment) => drop(document::eval(&fragment_script(&fragment))),
                    LinkAction::Stay => {}
                }
            }
        });
    });
}

/// What a click on a link does in the desktop window: open an off-origin `http`, `https`, `mailto` or `tel` URL in
/// the system browser, go to a fragment of the page in the window, or nothing (another app path, which has no page
/// without a router, or a scheme such as `file:` or `javascript:`).
#[derive(Clone, Debug, PartialEq, Eq)]
enum LinkAction {
    System(String),
    Fragment(String),
    Stay,
}

/// `scheme://host` of an absolute URL, or `None` for one with no authority (`mailto:`).
fn origin(url: &str) -> Option<&str> {
    let (scheme, rest) = url.split_once("://")?;
    Some(&url[..scheme.len() + 3 + rest.find('/').unwrap_or(rest.len())])
}

/// What a click on a link to `href` does, from the page at `page` (both absolute, as the webview resolves them).
fn link_action(href: &str, page: &str) -> LinkAction {
    let document = |url: &str| url.split('#').next().unwrap_or_default().to_string();
    if let Some((_, fragment)) = href.split_once('#').filter(|_| document(href) == document(page)) {
        return LinkAction::Fragment(fragment.to_string());
    }
    if origin(href).is_some_and(|o| Some(o) == origin(page)) {
        return LinkAction::Stay;
    }
    match href.split_once(':').map(|(scheme, _)| scheme.to_ascii_lowercase()).as_deref() {
        Some("http" | "https" | "mailto" | "tel") => LinkAction::System(href.to_string()),
        _ => LinkAction::Stay,
    }
}

/// Stops dioxus-desktop sending link clicks to the system itself, and sends Rust `[href, page]` as two strings for
/// each primary click on a link nothing else handled (a router's `Link` prevents the default), except a `download`
/// link. An SVG link's `href` is an object, so it is resolved from its attribute; one that does not resolve is left
/// to the webview.
const LINKS_JS: &str = "if (window.interpreter) window.interpreter.intercept_link_redirects = false; \
    addEventListener('click', (e) => { if (e.defaultPrevented || e.button !== 0) return; \
    const a = e.target instanceof Element ? e.target.closest('a[href]') : null; if (!a || a.hasAttribute('download')) return; \
    let href; try { href = a instanceof HTMLAnchorElement ? a.href : new URL(a.getAttribute('href'), document.baseURI).href; } catch (_) { return; } \
    e.preventDefault(); dioxus.send([String(href), String(location.href)]); });";

/// Whether the link listener should go on after `error`: a payload that did not deserialize is skipped, while any
/// other error means the channel is gone.
fn skip_bad_payload(error: &dioxus::document::EvalError) -> bool {
    matches!(error, dioxus::document::EvalError::Serialization(_))
}

/// Goes to `fragment` without a navigation (which dioxus-desktop blocks once the page has loaded): the address gains
/// it (no new history entry when it already has it), and its element, or the top for an empty one, scrolls into
/// view. A fragment that is not valid percent-encoding is looked up as it is.
fn fragment_script(fragment: &str) -> String {
    format!(
        "const f = {fragment:?}; let id = f; try {{ id = decodeURIComponent(f); }} catch (_) {{}} \
         if (location.hash !== '#' + f) history.pushState(null, '', '#' + f); \
         const t = id && document.getElementById(id); if (t) t.scrollIntoView(); else if (!f) scrollTo(0, 0);"
    )
}

/// Hands `url` to dioxus-desktop's own opener (the system browser).
fn opener_script(url: &str) -> String {
    format!("window.interpreter.sendIpcMessage('browser_open', {{ href: {url:?} }})")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "dioxus://index.html/";

    #[test]
    fn off_origin_links_go_to_the_system_browser_page_links_stay_and_the_rest_do_nothing() {
        for url in ["https://atelier.example/docs", "http://example.com/x?y=1#z", "mailto:a@example.com", "tel:+15550100", "HTTPS://EXAMPLE.COM/"] {
            assert_eq!(link_action(url, PAGE), LinkAction::System(url.to_string()), "{url}");
        }
        assert_eq!(link_action("dioxus://index.html/#install", "dioxus://index.html/#other"), LinkAction::Fragment("install".into()));
        assert_eq!(link_action("dioxus://index.html/#", PAGE), LinkAction::Fragment(String::new()), "the top");
        // Windows and Android serve the app over http: its own origin is not off-origin.
        assert_eq!(link_action("http://dioxus.index.html/#a", "http://dioxus.index.html/"), LinkAction::Fragment("a".into()));
        for url in ["dioxus://index.html/docs", "dioxus://index.html/docs#a", "http://dioxus.index.html/x", "file:///etc/passwd", "javascript:alert(1)", ""] {
            let page = if url.starts_with("http") { "http://dioxus.index.html/" } else { PAGE };
            assert_eq!(link_action(url, page), LinkAction::Stay, "{url}");
        }
    }

    #[test]
    fn the_scripts_take_over_from_dioxus_and_leave_handled_clicks_alone() {
        for part in [
            "intercept_link_redirects = false",
            "e.defaultPrevented || e.button !== 0",
            "closest('a[href]')",
            "hasAttribute('download')",
            "a instanceof HTMLAnchorElement ? a.href : new URL(a.getAttribute('href'), document.baseURI).href; } catch (_) { return; }",
            "e.preventDefault(); dioxus.send([String(href), String(location.href)])",
        ] {
            assert!(LINKS_JS.contains(part), "{part}: {LINKS_JS}");
        }
        let js = fragment_script("a\"b%");
        for part in [r#"const f = "a\"b%"; let id = f; try { id = decodeURIComponent(f); } catch (_) {}"#, "if (location.hash !== '#' + f) history.pushState(null, '', '#' + f)", "document.getElementById(id)"] {
            assert!(js.contains(part), "{part}: {js}");
        }
        use dioxus::document::EvalError;
        assert!(!skip_bad_payload(&EvalError::Finished) && !skip_bad_payload(&EvalError::Communication("closed".into())), "a gone channel ends the loop");
        assert_eq!(opener_script("https://a.example/"), r#"window.interpreter.sendIpcMessage('browser_open', { href: "https://a.example/" })"#);
    }
}
