//! The page the desktop smoke app shows: one section per curated component, covering every category (elements,
//! widgets, motion), with the library styles inlined.
//!
//! The gallery's own demos are not reused: the gallery is a web-only binary and its page modules reach into its
//! router, registry and test helpers, so this page is a curated set written from the gallery's code examples.

use atelier_ui::prelude::*;
use atelier_ui::styles::{COMPONENTS_SRC, PALETTES_SRC, TOKENS_SRC};
use dioxus::prelude::*;

/// Every section on the page, by its `data-smoke` name, with markup only that component renders (read by the tests
/// and checked again in the webview by the binary).
pub const SECTIONS: &[(&str, &str)] = &[
    ("reveal", r#"class="reveal"#),
    ("button", r#"class="btn btn--primary""#),
    ("badge", r#"class="pill pill--success""#),
    ("rating", r#"role="radiogroup""#),
    ("select", r#"class="input dropdown-button""#),
    ("combobox", r#"class="input combobox-input""#),
    ("code-block", r#"class="code-block-pre""#),
    ("copy-button", r#"class="btn copy-button-btn""#),
    ("dropzone", r#"class="dropzone-area""#),
    ("tabs", r#"role="tablist""#),
    ("accordion", r#"class="accordion-head""#),
    ("modal", r#"<dialog class="modal""#),
    ("modal-open", r#"<dialog class="modal""#),
    ("popover", r#"class="popover-panel""#),
    ("dropdown-menu", r#"aria-haspopup="menu""#),
    ("command-palette", r#"class="command-palette-host""#),
    ("toast", r#"class="toast-region""#),
    ("data-table", r#"class="data-table-sortable""#),
    ("calendar", r#"class="calendar""#),
    ("date-picker", r#"class="input date-picker-input""#),
    ("tree-view", r#"role="tree""#),
    ("count-up", r#"data-target="12500""#),
    ("stat-tile", r#"class="stat-tile""#),
    ("marquee", r#"class="marquee""#),
    ("carousel", r#"aria-roledescription="carousel""#),
    ("sidebar", r#"class="sidebar-nav""#),
    ("resizable", r#"class="resizable resizable--horizontal""#),
    ("pointer-vars", r#"class="spotlight card""#),
    ("drawer", r#"<dialog class="drawer drawer--end""#),
];

/// Link clicks in the desktop window (docs/desktop-fallbacks.md, DAU-206): dioxus-desktop hands every link click to
/// the system opener with its raw `href` (`#install` as `file:///<cwd>/%23install`), so the app takes them over.
pub mod links {
    /// What a click on a link does in the desktop window: open an off-origin `http`, `https`, `mailto` or `tel` URL
    /// in the system browser (whatever its `target`), go to a fragment of the page in the window, or nothing (another
    /// app path, which has no page without a router, or a scheme such as `file:` or `javascript:`).
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum LinkAction {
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
    pub fn link_action(href: &str, page: &str) -> LinkAction {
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

    /// Installed once by the app: stops dioxus-desktop sending link clicks to the system itself, and sends Rust
    /// `[href, page]` as two strings for each primary click on a link nothing else handled (a router's `Link`
    /// prevents the default), except a `download` link. An SVG link's `href` is an object, so it is resolved from
    /// its attribute; one that does not resolve is left to the webview.
    pub const LINKS_JS: &str = "if (window.interpreter) window.interpreter.intercept_link_redirects = false; \
        addEventListener('click', (e) => { if (e.defaultPrevented || e.button !== 0) return; \
        const a = e.target instanceof Element ? e.target.closest('a[href]') : null; if (!a || a.hasAttribute('download')) return; \
        let href; try { href = a instanceof HTMLAnchorElement ? a.href : new URL(a.getAttribute('href'), document.baseURI).href; } catch (_) { return; } \
        e.preventDefault(); dioxus.send([String(href), String(location.href)]); });";

    /// Whether the link listener should go on after `error`: a payload that did not deserialize is skipped, while
    /// any other error means the channel is gone.
    pub fn skip_bad_payload(error: &dioxus::document::EvalError) -> bool {
        matches!(error, dioxus::document::EvalError::Serialization(_))
    }

    /// Goes to `fragment` without a navigation (which dioxus-desktop blocks once the page has loaded): the address
    /// gains it (no new history entry when it already has it), and its element, or the top for an empty one,
    /// scrolls into view. A fragment that is not valid percent-encoding is looked up as it is.
    pub fn fragment_script(fragment: &str) -> String {
        format!(
            "const f = {fragment:?}; let id = f; try {{ id = decodeURIComponent(f); }} catch (_) {{}} \
             if (location.hash !== '#' + f) history.pushState(null, '', '#' + f); \
             const t = id && document.getElementById(id); if (t) t.scrollIntoView(); else if (!f) scrollTo(0, 0);"
        )
    }

    /// Hands `url` to dioxus-desktop's own opener (the system browser), or with `record` (smoke mode) only records
    /// it on `<html data-opened>`, so a check never opens a browser.
    pub fn opener_script(url: &str, record: bool) -> String {
        if record { format!("(d => {{ d.opened = (d.opened ? d.opened + ' ' : '') + {url:?}; }})(document.documentElement.dataset)") } else { format!("window.interpreter.sendIpcMessage('browser_open', {{ href: {url:?} }})") }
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
            assert_eq!(opener_script("https://a.example/", false), r#"window.interpreter.sendIpcMessage('browser_open', { href: "https://a.example/" })"#);
            assert!(opener_script("https://a.example/", true).contains(r#"+ "https://a.example/";"#) && !opener_script("x", true).contains("browser_open"));
        }
    }
}

/// The smallest the window may be made, in logical pixels (width, height): the library's phone layouts start at
/// 320px wide, and below 480px tall a Modal or the command palette has little room left to scroll in.
pub const MIN_WINDOW: (f64, f64) = (360.0, 480.0);

/// What the minimum-size check found, from the window's settled size `before` and `after` it was asked to shrink below
/// `min`: `FAILED` if it went below, `unverified` if it did not change at all (a window manager that ignores the
/// request, or one that keeps the window maximized, proves nothing), and `ok` if it shrank and stopped at the minimum.
pub fn min_size_verdict(before: (f64, f64), after: (f64, f64), min: (f64, f64)) -> &'static str {
    if after.0 < min.0 || after.1 < min.1 {
        "FAILED"
    } else if after == before {
        "unverified"
    } else {
        "ok"
    }
}

#[test]
fn the_size_check_fails_below_the_minimum_and_says_when_the_window_manager_ignored_it() {
    let min = (360.0, 480.0);
    assert_eq!(min_size_verdict((800.0, 600.0), (360.0, 480.0), min), "ok");
    assert_eq!(min_size_verdict((800.0, 600.0), (264.0, 339.0), min), "FAILED");
    assert_eq!(min_size_verdict((800.0, 600.0), (800.0, 470.0), min), "FAILED", "one side below is enough");
    assert_eq!(min_size_verdict((1920.0, 1121.0), (1920.0, 1121.0), min), "unverified", "never resized");
}

/// The end states the desktop fallbacks must reach in the real window with no user input (docs/desktop-fallbacks.md);
/// a few script their own clicks and keys in the page. Each is a name and a JS expression that is true once it holds. `q(name, selector)` finds `selector` in that section.
pub const END_STATES: &[(&str, &str)] = &[
    // The motion tween is wasm32-only: on desktop the number is the final one from the first render.
    ("count-up-final", "q('count-up', '.stat-number > [aria-hidden=true]')?.textContent === '12,500'"),
    // `onvisible` must fire in the webview, or the content stays at opacity 0.
    ("reveal-shown", "(e => e && e.classList.contains('in') && getComputedStyle(e).opacity === '1')(q('reveal', '.reveal'))"),
    ("marquee-visible", "(e => e && e.offsetWidth > 0 && getComputedStyle(e).visibility === 'visible')(q('marquee', '.marquee-group'))"),
    ("carousel-active", "(e => e && e.offsetWidth > 0 && getComputedStyle(e).opacity !== '0')(q('carousel', '.carousel-card.active'))"),
    // Opening the native <dialog> is web-sys on the web; on desktop it must go through the webview.
    ("modal-opens", "q('modal-open', 'dialog.modal')?.open === true"),
    // ThemeProvider's stored-preference and matchMedia scripts run in the webview.
    ("theme-applied", "['light', 'dark'].includes(document.documentElement.dataset.theme)"),
    // Natively the clock gives the UTC date. The Calendar has no value, so it opens on today: the local day's cell
    // must be drawn and be the one marked today. Only meaningful when the two dates differ (`utc-differs`).
    ("calendar-local-today", "(() => { const n = new Date(), p = (v) => String(v).padStart(2, '0'); \
        const t = document.getElementById(`smoke-calendar-${n.getFullYear()}-${p(n.getMonth() + 1)}-${p(n.getDate())}`); \
        return !!t && q('calendar', '[aria-current=date]') === t; })()"),
    // Dioxus does not carry `keyCode` to Rust, so on desktop the palette saw no 229 (WebKit's Enter that confirms an
    // IME composition comes after `compositionend`, with `isComposing` false and key code 229). Open the palette,
    // send a composition and that Enter: nothing may run. Then a plain Enter must run the first command.
    ("palette-ime-enter", "(() => { const s = (window.__smokeIme ||= { step: 0 }), ran = () => q('command-palette', '[data-ran]')?.dataset.ran; \
        if (s.step === 0) { q('command-palette', 'button')?.click(); s.step = 1; return false; } \
        if (s.step === 3) return s.composed === '' && ran() === 'new'; \
        const i = q('command-palette', 'dialog[open] .command-palette-input'); if (!i) return false; \
        const enter = (init, code) => { const e = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true, ...init }); \
            if (code) Object.defineProperty(e, 'keyCode', { value: code }); i.dispatchEvent(e); }; \
        if (s.step === 1) { i.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true, data: '' })); enter({ isComposing: true }, 229); \
            i.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true, data: 'に' })); enter({}, 229); s.at = Date.now(); s.step = 2; return false; } \
        if (Date.now() - s.at < 300) return false; s.composed = ran(); enter({}, 13); s.step = 3; return false; })()"),
    // The copy goes through the webview's clipboard. Never the real one: both ways to copy are stubbed, and nothing is
    // clicked unless both stubs took. A copy reads Copied and reports true; a refused one (a clipboard that rejects
    // and an `execCommand` that fails) reads Copy failed, says so and reports false.
    ("copy-button-stub", "(() => { const s = (window.__smokeCopy ||= { step: 0 }), b = q('copy-button', 'button.copy-button-btn'); if (!b) return false; \
        const stub = (writeText) => { Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText } }); \
            document.execCommand = (c) => { (window.__execCopies ||= []).push(c); return false; }; return navigator.clipboard?.writeText === writeText; }; \
        const said = () => q('copy-button', '[role=status]')?.textContent.trim(), words = () => b.textContent.trim(); \
        if (s.step === 0) { if (!stub((t) => { window.__copied = t; return Promise.resolve(); })) return false; b.click(); s.step = 1; return false; } \
        if (s.step === 1) { if (b.dataset.state !== 'copied') return false; s.ok = [window.__copied, words(), said()]; \
            if (!stub(() => Promise.reject(new Error('refused')))) return false; b.click(); s.step = 2; return false; } \
        if (s.step === 2) { if (b.dataset.state !== 'failed') return false; s.refused = [words(), said()]; s.step = 3; } \
        return JSON.stringify([s.ok, s.refused, window.__execCopies, q('copy-button', '[data-results]')?.dataset.results]) === \
            JSON.stringify([['https://atelier.example/invite/7f3k', 'Copied', 'Copied'], ['Copy failed', 'Copy failed: select the text'], ['copy'], 'true,false']); })()"),
    // DAU-207: a pick hands Rust the full path. The native dialog cannot be driven, so the check sends the change its
    // answer becomes (the interpreter's own `sendSerializedEvent`, the file named by its path), with a real file.
    ("dropzone-picked-path", "(() => { const s = window.__smokePick ??= {}, i = q('dropzone', '.dropzone-input'), out = q('dropzone', '[data-want]'); \
        if (!i || !out) return false; \
        if (!s.sent) { s.sent = true; window.interpreter.sendSerializedEvent({ name: 'change', element: +i.getAttribute('data-dioxus-id'), bubbles: true, \
          data: { value: '', valid: true, values: [{ key: '', file: { path: out.dataset.want, size: 0, last_modified: 0, content_type: '' } }] } }); return false; } \
        return out.dataset.paths === out.dataset.want || `paths:${out.dataset.paths || 'none-reported'}`; })()"),
    // dioxus-desktop sent every link to the system opener (`#install` as a file URL). Only the two off-origin links
    // may reach it (recorded on `<html data-opened>` in smoke mode), and `#smoke` must stay in the window.
    ("links-stay-in-window", "(() => { const s = (window.__smokeLinks ||= { step: 0 }); \
        if (s.step === 0) { s.path = location.pathname; for (const h of ['#install', 'https://atelier.example/docs', 'https://atelier.example/blog', '/elsewhere', '#smoke']) \
            q('sidebar', `a[href=\"${h}\"]`).click(); \
            const ns = 'http://www.w3.org/2000/svg', svg = document.createElementNS(ns, 'svg'), a = document.createElementNS(ns, 'a'); \
            a.setAttribute('href', 'https://atelier.example/svg'); svg.appendChild(a); q('sidebar', 'p').appendChild(svg); \
            a.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true })); svg.remove(); s.at = Date.now(); s.step = 1; return false; } \
        return Date.now() - s.at > 500 && document.documentElement.dataset.opened === 'https://atelier.example/docs https://atelier.example/blog https://atelier.example/svg' \
            && location.hash === '#smoke' && location.pathname === s.path; })()"),
    // Measuring the panels is web-sys on the web; on desktop it goes through the webview. The check itself presses
    // the handle and moves the pointer 80px right (a poll at a time, until the measurement has arrived), so the
    // panel before it must grow by exactly 80px in percent of the two panels, and the drag must end on release. The
    // window manager may make the window narrower than 48rem, where the panels stack and the handle is hidden; the
    // events and the measuring work the same there, so the check does not need the handle shown.
    ("resizable-drag", "(() => { const h = q('resizable', '.resizable-handle'), s = window.__smokeDrag ??= {}; \
        if (!h || !q('resizable', '.resizable[data-ready]')) return false; \
        const send = (type) => h.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 1, \
          pointerType: 'mouse', isPrimary: true, button: type === 'pointermove' ? -1 : 0, buttons: type === 'pointerup' ? 0 : 1, \
          clientX: s.x + (type === 'pointerdown' ? 0 : 80), clientY: s.y })); \
        if (s.want === undefined) { const r = h.getBoundingClientRect(), w = (i) => q('resizable', `#smoke-split-panel-${i}`).getBoundingClientRect().width; \
          Object.assign(s, { x: r.left + r.width / 2, y: r.top + r.height / 2, want: String(Math.round(50 + 8000 / (w(0) + w(1)))) }); \
          send('pointerdown'); return false; } \
        if (!s.done && h.getAttribute('aria-valuenow') !== s.want) { send('pointermove'); return false; } \
        if (!s.done) { send('pointerup'); s.done = true; } \
        return h.getAttribute('aria-valuenow') === s.want && !q('resizable', '.resizable[data-dragging]'); })()"),
    // Pointer capture is web-sys on the web; on desktop the webview must be asked to capture on the track. Script-made
    // events never hold a real capture, so the check watches `setPointerCapture`: a press on a slide must capture that
    // pointer on the track. Then a release 80px to the left, on the track, must show the second slide.
    ("carousel-swipe", "(() => { const t = q('carousel', '.carousel-track'), s = window.__smokeSwipe ??= {}; \
        if (!t || !q('carousel', '.carousel-card.active p')) return false; \
        const send = (type, el, dx) => el.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 7, \
          pointerType: 'touch', isPrimary: true, button: 0, buttons: type === 'pointerup' ? 0 : 1, clientX: s.x + dx, clientY: s.y })); \
        if (!s.x) { const r = t.getBoundingClientRect(), own = Element.prototype.setPointerCapture; \
          Object.assign(s, { x: r.left + r.width / 2, y: r.top + r.height / 2, own }); \
          Element.prototype.setPointerCapture = function (id) { if (this === t && id === 7) s.captured = true; return own.call(this, id); }; \
          send('pointerdown', q('carousel', '.carousel-card.active p'), 0); return false; } \
        if (!s.captured) return false; \
        if (!s.up) { Element.prototype.setPointerCapture = s.own; send('pointerup', t, -80); s.up = true; } \
        return q('carousel', '.carousel-card.active')?.getAttribute('aria-label') === '2 of 2'; })()"),
    // PointerVars writes its variables with web-sys on the web; on desktop a listener in the webview must. The check
    // moves a script-made pointer to a quarter across and three quarters down (each poll, until the listener is in);
    // the variables must say so, in pointer_vars' format (to the pixel the event's whole coordinates allow).
    ("pointer-vars-follow", "(() => { const e = q('pointer-vars', '.spotlight'); if (!e) return false; \
        const r = e.getBoundingClientRect(), v = (n) => e.style.getPropertyValue(n), near = (n, re, want, by) => \
          re.test(v(n)) && Math.abs(parseFloat(v(n)) - want) <= by; \
        const done = near('--mx', /^-?\\d+\\.\\d%$/, 25, 1) && near('--my', /^-?\\d+\\.\\d%$/, 75, 1) \
          && near('--px', /^-?\\d\\.\\d{3}$/, -0.5, 0.02) && near('--py', /^-?\\d\\.\\d{3}$/, 0.5, 0.02); \
        if (!done) e.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, pointerId: 1, pointerType: 'mouse', \
          isPrimary: true, clientX: Math.round(r.left + r.width / 4), clientY: Math.round(r.top + r.height * 3 / 4) })); \
        return done; })()"),
    // The Drawer's size is web-sys on the web; on desktop the webview measures it when the handle is pressed. The
    // check presses the open-on-load Drawer's handle, waits 1.5s and releases a third of the panel plus 20px towards
    // its edge: far too slow for a flick, so only the measured size can close it.
    ("drawer-drag", "(() => { const d = q('drawer', 'dialog.drawer'), s = window.__smokeDrawer ??= {}; if (!d) return false; \
        const send = (type, dx) => s.h.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 3, \
          pointerType: 'touch', isPrimary: true, button: 0, buttons: type === 'pointerup' ? 0 : 1, clientX: s.x + dx, clientY: s.y })); \
        if (!s.t) { const h = d.querySelector('.drawer-handle'); if (!d.open || !h) return false; const r = h.getBoundingClientRect(); \
          Object.assign(s, { h, x: r.left + r.width / 2, y: r.top + r.height / 2, far: d.getBoundingClientRect().width / 3 + 20, t: Date.now() }); \
          send('pointerdown', 0); return false; } \
        if (!s.up) { if (Date.now() - s.t < 1500) return false; send('pointerup', s.far); s.up = true; } \
        return !d.open; })()"),
    // DAU-198: inside an open DropdownMenu the keys and hover read the items and `data-pointer` from the webview.
    // Each poll checks where focus landed after the last step, then takes the next: open, End, Home, Down, type `d`,
    // an unmarked hover, which must still leave focus alone 300ms later (long after its read has answered), then a
    // marked one. It needs focus, so it starts 500ms after `palette-ime-enter` is done and no dialog outside the
    // open-on-load Modal is open (the palette's, or the open-on-load Drawer's until `drawer-drag` closes it): any of
    // them makes the Modal holding this menu inert. While it waits it says what for, so a failure there shows here.
    ("dropdown-menu-keys", "(() => { const s = window.__smokeKeys ??= { step: 0 }, m = 'smoke-keys-menu'; \
        if (s.step === 0) { const ime = (window.__smokeIme?.step ?? 3) === 3, blocking = [...document.querySelectorAll('dialog[open]')] \
            .filter((d) => !d.closest('[data-smoke=\"modal-open\"]')).map((d) => d.closest('[data-smoke]')?.dataset.smoke ?? 'a-dialog'); \
          const free = ime && !blocking.length; s.since = free ? (s.since ?? Date.now()) : undefined; \
          if (!free) return `waits-for:${[...(ime ? [] : ['palette-ime-enter']), ...blocking.map((b) => `${b}-dialog-open`)].join('+')}`; \
          if (Date.now() - s.since < 500) return false; } \
        const at = (n) => document.activeElement?.id === `${m}-item-${n}`, item = (n) => document.getElementById(`${m}-item-${n}`), \
          key = (k) => { document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true })); return true; }, \
          hover = (n) => { item(n).dispatchEvent(new PointerEvent('pointermove', { pointerType: 'mouse', bubbles: true })); return true; }; \
        const steps = [() => (q('menu-keys', '#smoke-keys-trigger').click(), true), () => at(0) && key('End'), () => at(2) && key('Home'), \
          () => at(0) && key('ArrowDown'), () => at(1) && key('d'), () => at(2) && hover(0) && ((s.hovered = Date.now()), true), \
          () => { if (!at(2)) return (s.failed = 'an-unmarked-hover-moved-focus'), false; return Date.now() - s.hovered >= 300; }, \
          () => { document.getElementById(m).dataset.pointer = 'moved'; return hover(0); }, () => at(0)]; \
        if (s.failed) return s.failed; \
        if (s.step < steps.length && steps[s.step]() === true) s.step += 1; return s.step === steps.length || s.failed || false; })()"),
    // DAU-199: off the browser each component reads its direction from the webview once, on mount, and marks the
    // element (`data-direction`) once Rust holds the answer. When all four are marked, Left goes once to each
    // right-to-left part; mirrored, it moves forward (the Resizable's first panel grows).
    ("rtl-arrows", "(() => { const s = window.__smokeRtl ??= {}, el = (id) => document.getElementById(id); \
        if (!s.sent) { const unmarked = ['rating', 'tree', 'bar', 'split-handle-1'].filter((p) => !el(`smoke-rtl-${p}`)?.dataset.direction); \
          if (unmarked.length) return `direction-not-read:${unmarked.join('+')}`; \
          s.sent = true; for (const id of ['smoke-rtl-rating-2', 'smoke-rtl-tree-item-src', 'smoke-rtl-bar-trigger-0', 'smoke-rtl-split-handle-1']) \
          el(id).dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true })); return false; } \
        const wrong = Object.entries({ rating: el('smoke-rtl-rating-3')?.getAttribute('aria-checked') === 'true', \
          tree: el('smoke-rtl-tree-item-main')?.tabIndex === 0, bar: el('smoke-rtl-bar-trigger-1')?.tabIndex === 0, \
          split: +el('smoke-rtl-split-handle-1')?.getAttribute('aria-valuenow') > 50 }).filter(([, ok]) => !ok).map(([p]) => p); \
        return wrong.length ? `not-mirrored:${wrong.join('+')}` : true; })()"),
    // A drag mirrors too (`Drag.rtl` comes from the same cached direction): once `rtl-arrows` has moved the handle,
    // a press and a move 80px to the left must grow the first panel, which right to left is the one on the right.
    // The move is sent again on each poll until the webview has measured the panels.
    ("rtl-resizable-drag", "(() => { const h = document.getElementById('smoke-rtl-split-handle-1'), s = window.__smokeRtlDrag ??= {}; \
        if (!h || !window.__smokeRtl?.sent || h.getAttribute('aria-valuenow') === '50') return 'waits-for:rtl-arrows'; \
        const send = (type, dx) => h.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 2, \
          pointerType: 'mouse', isPrimary: true, button: type === 'pointermove' ? -1 : 0, buttons: type === 'pointerup' ? 0 : 1, \
          clientX: s.x + dx, clientY: s.y })); \
        if (s.from === undefined) { const r = h.getBoundingClientRect(); Object.assign(s, { x: r.left + r.width / 2, y: r.top + r.height / 2, \
          from: +h.getAttribute('aria-valuenow') }); send('pointerdown', 0); return false; } \
        const now = +h.getAttribute('aria-valuenow'); \
        if (!s.up) { if (now <= s.from) { send('pointermove', -80); return false; } send('pointerup', -80); s.up = true; } \
        return now > s.from || `not-grown:from-${s.from}-now-${now}`; })()"),
    // DAU-200: from 48rem a mouse opens a HoverCard, the width read from the webview ahead of the pointer. A mouse
    // that enters and leaves at once must not open it (no answer arriving after the leave); one that stays must.
    // It starts counting once the window is wide (after the page's resize), so the card's answer is in by the moves.
    ("hover-card-opens", "(() => { const s = window.__smokeHover ??= { n: 0 }, w = document.getElementById('smoke-hover'), \
        move = (type) => w.dispatchEvent(new PointerEvent(type, { pointerType: 'mouse' })); \
        if (!matchMedia('(min-width: 48rem)').matches) return `narrower-than-48rem:${innerWidth}px`; s.n += 1; \
        if (s.n === 3) { move('pointerenter'); move('pointerleave'); } \
        if (s.n === 6) { s.passed = w.dataset.state === 'closed'; move('pointerenter'); } \
        if (s.n <= 6) return false; if (!s.passed) return 'a-mouse-that-left-opened-it'; \
        return w.dataset.state === 'open' || 'a-resting-mouse-did-not-open-it'; })()"),
];

/// The script the binary runs in the webview once the page is up: how many sections hold their marker, whether
/// the tokens stylesheet applies (a token resolves on `<html>`), how many [`END_STATES`] hold, and whether the
/// webview's local date differs from the UTC date. Returns `"found/total styled held/total missing utc-differs"`,
/// where `missing` lists the end states that do not hold (or `-`). An end state that returns a string does not hold
/// and says why: it is listed as `name(why)`.
pub fn check_script() -> String {
    let sections: Vec<String> = SECTIONS.iter().map(|(name, marker)| format!("[{name:?}, {marker:?}]")).collect();
    let ends: Vec<String> = END_STATES.iter().map(|(name, test)| format!("[{name:?}, () => {test}]")).collect();
    format!(
        "const all = [{}];\n\
         const found = all.filter(([n, m]) => {{ const s = document.querySelector(`[data-smoke=\"${{n}}\"]`); return s && s.innerHTML.includes(m); }});\n\
         const styled = getComputedStyle(document.documentElement).getPropertyValue('--space-4').trim() !== '';\n\
         const q = (n, sel) => document.querySelector(`[data-smoke=\"${{n}}\"] ${{sel}}`);\n\
         const ends = [{}];\n\
         const missing = ends.map(([n, t]) => {{ try {{ const r = t(); return typeof r === 'string' ? `${{n}}(${{r.replace(/\\s+/g, '_')}})` : (r ? null : n); }} catch (e) {{ return n; }} }}).filter(Boolean);\n\
         const now = new Date(), differs = now.getUTCDate() !== now.getDate();\n\
         return `${{found.length}}/${{all.length}} ${{styled}} ${{ends.length - missing.length}}/${{ends.length}} ${{missing.join(',') || '-'}} ${{differs}}`;",
        sections.join(", "),
        ends.join(", ")
    )
}

/// A labelled section the webview check counts.
#[component]
fn Smoke(name: &'static str, children: Element) -> Element {
    rsx! {
        section { "data-smoke": name, style: "margin-block: var(--space-6)",
            h2 { "{name}" }
            {children}
        }
    }
}

/// The whole page. The stylesheets are inlined from the crate's raw sources: a plain `cargo run` has no dx bundle to
/// serve `asset!` files from.
#[component]
pub fn Showcase() -> Element {
    // At least 48rem wide whatever the display's scale, so a HoverCard opens beside its trigger (`hover-card-opens`).
    #[cfg(not(target_arch = "wasm32"))]
    use_hook(|| {
        if let Some(window) = try_consume_context::<dioxus::desktop::DesktopContext>() {
            window.set_inner_size(dioxus::desktop::LogicalSize::new(1024.0, 800.0));
        }
    });
    rsx! {
        style { {PALETTES_SRC} }
        style { {TOKENS_SRC} }
        style { {COMPONENTS_SRC} }
        ThemeProvider {
            main { id: "smoke", style: "padding: var(--space-6)",
                h1 { "Atelier UI desktop smoke" }
                // First, so it is in view at load: a Reveal shows once it is scrolled into view.
                Smoke { name: "reveal", Reveal { p { "Revealed on load." } } }
                Elements {}
                Overlays {}
                Data {}
                Motion {}
                Navigation {}
            }
        }
    }
}

#[component]
fn Elements() -> Element {
    let mut clicks = use_signal(|| 0u32);
    let mut stars = use_signal(|| 3u8);
    let options = vec![SelectOption::new("question", "A question"), SelectOption::new("bug", "A bug")];
    let cities = ["Berlin", "Lagos", "Lisbon", "Osaka"].map(|c| SelectOption::new(c.to_lowercase(), c)).to_vec();
    let mut topic = use_signal(String::new);
    let mut city = use_signal(String::new);
    let mut copies = use_signal(Vec::<bool>::new);
    let mut picked = use_signal(Vec::<DroppedFile>::new);
    rsx! {
        Smoke { name: "button",
            Button { variant: ButtonVariant::Primary, onclick: move |_| clicks += 1, "Clicked {clicks} times" }
            Button { variant: ButtonVariant::Ghost, disabled: true, "Disabled" }
        }
        Smoke { name: "badge", Badge { tone: BadgeTone::Success, "Shipped" } }
        Smoke { name: "rating",
            Rating { label: "Your rating", value: stars() as f64, onchange: move |v: u8| stars.set(v) }
        }
        Smoke { name: "select",
            label { r#for: "smoke-topic", "Topic" }
            Select { id: "smoke-topic", options, placeholder: "Choose a topic", value: topic(), oninput: move |v: String| topic.set(v) }
        }
        Smoke { name: "combobox",
            label { id: "smoke-city-label", r#for: "smoke-city", "City" }
            Combobox { id: "smoke-city", label_id: "smoke-city-label", options: cities, value: city(), oninput: move |v: String| city.set(v) }
        }
        Smoke { name: "code-block", CodeBlock { language: "Rust", code: "let total = price * qty;" } }
        Smoke { name: "copy-button",
            CopyButton { text: "https://atelier.example/invite/7f3k", label: "Copy link", onresult: move |ok: bool| copies.push(ok) }
            // Each copy's reported result, read by `copy-button-stub`.
            p { "data-results": copies.iter().map(|ok| ok.to_string()).collect::<Vec<_>>().join(","), "Copies: {copies.len()}" }
        }
        Smoke { name: "dropzone",
            Dropzone { label: "Drop PDFs, images or TOML here, or choose them", accept: ".pdf,image/*,.toml", onfiles: move |list: Vec<DroppedFile>| picked.set(list) }
            // The paths the Dropzone reported and the real file `dropzone-picked-path` picks, read by that check.
            p { "data-want": concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
                "data-paths": picked.iter().map(|f| f.path.as_ref().map_or("none".into(), |p| p.display().to_string())).collect::<Vec<_>>().join(","),
                "Picked: {picked.len()}"
            }
        }
    }
}

#[component]
fn Overlays() -> Element {
    let mut modal_open = use_signal(|| false);
    let shown_modal = use_signal(|| true);
    let mut shown_drawer = use_signal(|| true);
    let mut rtl_stars = use_signal(|| 2u8);
    let mut palette_open = use_signal(|| false);
    let mut ran = use_signal(String::new);
    let groups = vec![
        CommandGroup::new("Files", vec![CommandItem::new("new", "New file"), CommandItem::new("rename", "Rename file")]),
        CommandGroup::new("Theme", vec![CommandItem::new("dark", "Switch to dark theme")]),
    ];
    rsx! {
        Smoke { name: "tabs",
            Tabs { labels: vec!["Overview".to_string(), "Specifications".to_string()],
                TabPanel { index: 0, p { "What it is." } }
                TabPanel { index: 1, p { "What it is made of." } }
            }
        }
        Smoke { name: "accordion",
            Accordion { title: "Order #1042", ul { li { "Linen shirt, size M" } li { "Canvas tote" } } }
        }
        Smoke { name: "modal",
            Button { onclick: move |_| modal_open.set(true), "Open the modal" }
            Modal { open: modal_open, title: "Unlock higher limits", p { "One clear action per modal." } }
        }
        // Open from the start, so the window shows that a dialog opens on desktop without a click.
        Smoke { name: "modal-open",
            Modal { open: shown_modal, title: "Opened on load", p { "Close it to see the page." }
                // Inside the open modal, as the page around it is inert: driven by `dropdown-menu-keys`.
                Smoke { name: "menu-keys",
                    DropdownMenu { id: "smoke-keys", trigger: rsx! { "Edit" },
                        DropdownMenuItem { label: "Edit" }
                        DropdownMenuItem { label: "Duplicate" }
                        DropdownMenuSeparator {}
                        DropdownMenuItem { label: "Delete" }
                    }
                }
                // Driven by `hover-card-opens`.
                Smoke { name: "hover-card",
                    HoverCard { id: "smoke-hover", label: "Ada Lovelace", open_delay_ms: 50, trigger: rsx! { "@ada" }, p { "Writes about engines." } }
                }
                // Right to left, driven by `rtl-arrows`.
                Smoke { name: "rtl",
                    div { dir: "rtl",
                        Rating { id: "smoke-rtl-rating", label: "Mirrored", value: rtl_stars() as f64, onchange: move |v: u8| rtl_stars.set(v) }
                        TreeView { id: "smoke-rtl-tree", label: "Mirrored files", default_expanded: vec!["src".to_string()],
                            nodes: vec![TreeNode::folder("src", "src", vec![TreeNode::file("main", "main.rs")])],
                        }
                        Menubar { id: "smoke-rtl-bar", label: "Mirrored",
                            menus: ["File", "Edit", "View"].map(|m| MenubarMenu::new(m, vec![MenubarItem::action(m, m)])).to_vec(),
                        }
                        Resizable { id: "smoke-rtl-split",
                            ResizablePanel { label: "Files", p { "Files" } }
                            ResizablePanel { label: "Editor", p { "Editor" } }
                        }
                    }
                }
            }
        }
        // Open from the start, and dragged closed by the `drawer-drag` end state.
        Smoke { name: "drawer",
            Drawer { open: shown_drawer(), onclose: move |_| shown_drawer.set(false), label: "Opened on load", p { "Drag the handle." } }
        }
        Smoke { name: "popover",
            Popover { label: "Share this page", trigger: rsx! { "Share" }, p { "Anyone with the link can view this page." } }
        }
        Smoke { name: "dropdown-menu",
            DropdownMenu { trigger: rsx! { "Actions" },
                DropdownMenuItem { label: "Edit" }
                DropdownMenuSeparator {}
                DropdownMenuItem { label: "Delete" }
            }
        }
        Smoke { name: "command-palette",
            Button { onclick: move |_| palette_open.set(true), "Open the commands" }
            CommandPalette { id: "smoke-commands", open: palette_open, groups, onrun: move |id| ran.set(id) }
            // The last command run, read by `palette-ime-enter`.
            p { "data-ran": "{ran}", "Last run: {ran}" }
        }
        Smoke { name: "toast",
            ToastRegion { label: "Notifications", ToastButton {} }
        }
    }
}

/// Inside the region, so it can push to it.
#[component]
fn ToastButton() -> Element {
    let toasts = use_toasts();
    rsx! {
        Button {
            onclick: move |_| {
                toasts.push(Toast::new("Saved").body("Your draft is safe."));
            },
            "Show a toast"
        }
    }
}

#[component]
fn Data() -> Element {
    // No value, so it opens on today (on desktop, the webview's local date): see `calendar-local-today`.
    let mut visit = use_signal(|| None::<CivilDate>);
    let mut departure = use_signal(|| None::<CivilDate>);
    rsx! {
        Smoke { name: "data-table",
            DataTable {
                caption: "Deployments",
                columns: vec![DataColumn::text("Service"), DataColumn::number("Requests"), DataColumn::date("Deployed")],
                rows: vec![
                    TableRow::new("api", ["api-gateway", "12,840", "2026-11-12"]),
                    TableRow::new("search", ["search", "3,410", "2026-11-09"]),
                ],
            }
        }
        Smoke { name: "calendar",
            Calendar { id: "smoke-calendar", value: visit(), onchange: move |day| visit.set(Some(day)) }
        }
        Smoke { name: "date-picker",
            DatePicker { id: "smoke-departure", value: departure(), onchange: move |day: Option<CivilDate>| departure.set(day) }
        }
        Smoke { name: "tree-view",
            TreeView {
                label: "Project files",
                nodes: vec![
                    TreeNode::folder("src", "src", vec![TreeNode::file("main", "main.rs")]),
                    TreeNode::file("readme", "README.md"),
                ],
                default_expanded: vec!["src".to_string()],
            }
        }
    }
}

#[component]
fn Motion() -> Element {
    rsx! {
        Smoke { name: "count-up", CountUp { target: 12500 } }
        Smoke { name: "stat-tile",
            StatTile { label: "Revenue", value: 48200, prefix: "$", trend: Trend::up("12% vs last week") }
        }
        Smoke { name: "marquee",
            Marquee { label: "Teams that build with Atelier", span { "Northwind" } span { "Globex" } span { "Initech" } }
        }
        // Followed by the `pointer-vars-follow` end state.
        Smoke { name: "pointer-vars",
            PointerVars { class: "spotlight card", p { "Spotlight" } }
        }
        Smoke { name: "carousel",
            Carousel {
                label: "Customer stories",
                items: vec![rsx! { p { "First story" } }, rsx! { p { "Second story" } }],
            }
        }
    }
}

#[component]
fn Navigation() -> Element {
    rsx! {
        Smoke { name: "sidebar",
            Sidebar { label: "Documentation",
                SidebarSection { title: "Get started",
                    SidebarItem { href: "#install", current: true, "Install" }
                    SidebarItem { href: "#theming", "Theming" }
                }
            }
            // Read by `links-stay-in-window`: two off-origin links, another app path and the top of the page.
            p { a { href: "https://atelier.example/docs", "Docs " } a { href: "https://atelier.example/blog", target: "_blank", rel: "noopener", "Blog " }
                a { href: "/elsewhere", "Elsewhere " } a { href: "#smoke", "Back to the top" } }
        }
        // Dragged by the `resizable-drag` end state.
        Smoke { name: "resizable",
            Resizable { id: "smoke-split", default_sizes: vec![50.0, 50.0],
                ResizablePanel { label: "Files", p { "Files" } }
                ResizablePanel { label: "Editor", p { "Editor" } }
            }
        }
    }
}
