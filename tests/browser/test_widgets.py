"""Browser tests for the gallery: keyboard and ARIA behaviour of the widgets, and two layout guards.

Every test runs in Chromium and Firefox. Run from the repo root:

    python3 -m venv .venv && .venv/bin/pip install playwright
    .venv/bin/python -m playwright install chromium firefox     # once
    .venv/bin/python tests/browser/test_widgets.py

By default it builds a release gallery (`dx build --release --web`) and serves it with a fallback to
index.html, so deep links like /widgets work. To reuse a running `dx serve`, set
GALLERY_URL=http://localhost:8080. Other settings: ATELIER_UI_TARGET_DIR (build output, outside the repo),
ATELIER_CHROME (a Chromium binary), ATELIER_FIREFOX (a Firefox binary).

Why browser tests as well as the Rust ones: the Rust tests render on the host, and the browser differs.
For example `inert: false` is written as inert="false" there, which still means inert, so a carousel's
active slide could not take focus while every server-side test passed.
"""
import functools, glob, http.server, os, subprocess, sys, tempfile, threading, unittest
from pathlib import Path

try:
    from playwright.sync_api import sync_playwright
except ImportError:  # pragma: no cover
    sync_playwright = None

ROOT = Path(__file__).resolve().parents[2]
BROWSERS = {}
URL = None
_state = {}


def _find(patterns):
    for pattern in patterns:
        found = sorted(glob.glob(os.path.expanduser(pattern)))
        if found:
            return found[-1]
    return None


def setUpModule():
    global URL
    if sync_playwright is None:
        raise unittest.SkipTest("playwright is not installed (pip install playwright)")
    if os.environ.get("GALLERY_URL"):
        URL = os.environ["GALLERY_URL"].rstrip("/")
    else:
        target = Path(os.environ.get("ATELIER_UI_TARGET_DIR", Path(tempfile.gettempdir()) / "atelier-ui-target"))
        subprocess.run(["dx", "build", "--release", "--web"], cwd=ROOT / "gallery", check=True,
                       env={**os.environ, "CARGO_TARGET_DIR": str(target)},
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        public = next(target.glob("dx/gallery/release/web/public"))

        class SpaHandler(http.server.SimpleHTTPRequestHandler):
            def __init__(self, *a, **k):
                super().__init__(*a, directory=str(public), **k)

            def send_head(self):  # unknown paths without an extension are client-side routes
                path = self.translate_path(self.path)
                if not os.path.exists(path) and "." not in os.path.basename(self.path):
                    self.path = "/index.html"
                return super().send_head()

            def log_message(self, *a):
                pass

        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), SpaHandler)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        _state["server"] = server
        URL = f"http://127.0.0.1:{server.server_address[1]}"
    pw = sync_playwright().start()
    _state["pw"] = pw
    chrome = os.environ.get("ATELIER_CHROME") or _find(["~/.cache/ms-playwright/chromium-*/chrome-linux*/chrome"])
    # Real scrollbars: Playwright's default hides them, which hides the layout shift a modal can cause.
    kw = {"args": ["--no-sandbox"], "ignore_default_args": ["--hide-scrollbars"]}
    BROWSERS["chromium"] = pw.chromium.launch(executable_path=chrome, **kw) if chrome else pw.chromium.launch(**kw)
    firefox = os.environ.get("ATELIER_FIREFOX")
    BROWSERS["firefox"] = pw.firefox.launch(executable_path=firefox) if firefox else pw.firefox.launch()


def tearDownModule():
    for b in BROWSERS.values():
        b.close()
    if "pw" in _state:
        _state["pw"].stop()
    if "server" in _state:
        _state["server"].shutdown()


def per_browser(test):
    """Run a test method in every browser, reporting each as its own subtest: test(self, name, browser)."""
    @functools.wraps(test)
    def run(self):
        for name, browser in BROWSERS.items():
            with self.subTest(browser=name):
                test(self, name, browser)
    return run


class BrowserCase(unittest.TestCase):
    def open(self, browser, path, reduced="no-preference"):
        ctx = browser.new_context(viewport={"width": 1280, "height": 900}, reduced_motion=reduced)
        self.addCleanup(ctx.close)
        pg = ctx.new_page()
        pg.errs = []
        pg.on("pageerror", lambda e: pg.errs.append(str(e)))
        pg.goto(URL + path)
        pg.wait_for_selector("main h1")
        pg.wait_for_timeout(900)
        return pg

    def settle(self, pg, ms=700):
        pg.wait_for_timeout(ms)


class Accordion(BrowserCase):
    @per_browser
    def test_a_group_opens_one_at_a_time_and_works_by_keyboard(self, name, br):
        pg = self.open(br, "/widgets")
        heads = pg.locator(".accordion-head")
        state = lambda: [heads.nth(i).get_attribute("aria-expanded") for i in range(3)]
        self.assertEqual(state(), ["true", "false", "false"])
        heads.nth(1).click(); self.settle(pg)
        self.assertEqual(state(), ["false", "true", "false"], "opening one closes the others")
        heads.nth(1).click(); self.settle(pg)
        self.assertEqual(state(), ["false", "false", "false"], "the open one can be closed")
        heads.nth(2).focus(); pg.keyboard.press("Enter"); self.settle(pg)
        self.assertEqual(state(), ["false", "false", "true"], "Enter toggles")
        pg.keyboard.press("Space"); self.settle(pg)
        self.assertEqual(state(), ["false", "false", "false"], "Space toggles")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_each_button_controls_a_labelled_region_and_closed_content_has_no_height(self, name, br):
        pg = self.open(br, "/widgets")
        wired = pg.evaluate("""[...document.querySelectorAll('.accordion')].map(a => {
            const h = a.querySelector('.accordion-head'), r = a.querySelector('[role=region]');
            return h.getAttribute('aria-controls') === r.id && r.getAttribute('aria-labelledby') === h.id })""")
        self.assertEqual(wired, [True, True, True])
        heights = pg.evaluate("[...document.querySelectorAll('.accordion-body')].map(b => Math.round(b.getBoundingClientRect().height))")
        self.assertGreater(heights[0], 20); self.assertEqual(heights[1:], [0, 0])

    @per_browser
    def test_motion_is_cut_under_reduced_motion(self, name, br):
        pg = self.open(br, "/widgets", reduced="reduce")
        duration = pg.evaluate("parseFloat(getComputedStyle(document.querySelector('.accordion-body')).transitionDuration)")
        self.assertLess(duration, 0.001)
        pg.locator(".accordion-head").nth(1).click(); self.settle(pg, 200)
        self.assertEqual(pg.locator(".accordion-head").nth(1).get_attribute("aria-expanded"), "true")


class Tabs(BrowserCase):
    def snapshot(self, pg):
        tabs = pg.locator(".tab")
        return pg.evaluate("""() => {
            const tabs = [...document.querySelectorAll('.tab')];
            const panels = [...document.querySelectorAll('.tab-panel')];
            const vis = panels.map(p => { const s = getComputedStyle(p); return s.visibility === 'visible' && parseFloat(s.opacity) > 0.99 });
            const list = document.querySelector('.tab-list').getBoundingClientRect(), ind = document.querySelector('.tab-indicator').getBoundingClientRect();
            return { selected: tabs.findIndex(t => t.getAttribute('aria-selected') === 'true'),
                     tabindex: tabs.map(t => t.getAttribute('tabindex')),
                     focus: tabs.findIndex(t => t === document.activeElement),
                     visible: vis.indexOf(true), indicator: Math.round((ind.left - list.left) / (list.width / tabs.length) * 100) / 100 } }""")

    @per_browser
    def test_click_and_arrow_keys_move_selection_focus_panel_and_indicator_together(self, name, br):
        pg = self.open(br, "/widgets")
        tabs = pg.locator(".tab")
        s = self.snapshot(pg)
        self.assertEqual((s["selected"], s["visible"], s["indicator"], s["tabindex"]), (0, 0, 0, ["0", "-1", "-1"]))
        tabs.nth(1).click(); self.settle(pg)
        s = self.snapshot(pg); self.assertEqual((s["selected"], s["focus"], s["visible"], s["indicator"]), (1, 1, 1, 1))
        for key, want in [("ArrowRight", 2), ("ArrowRight", 0), ("ArrowLeft", 2), ("Home", 0), ("End", 2)]:
            pg.keyboard.press(key); self.settle(pg)
            s = self.snapshot(pg)
            self.assertEqual((s["selected"], s["focus"], s["visible"], s["indicator"]), (want, want, want, want), key)
            roving = ["0" if i == want else "-1" for i in range(3)]
            self.assertEqual(s["tabindex"], roving, f"only the selected tab is in the tab order after {key}")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_tab_key_goes_from_the_selected_tab_into_its_panel(self, name, br):
        pg = self.open(br, "/widgets")
        pg.locator(".tab").nth(1).click(); pg.keyboard.press("Tab")
        self.assertEqual(pg.evaluate("document.activeElement.getAttribute('role')"), "tabpanel")

    @per_browser
    def test_tabs_and_panels_point_at_each_other(self, name, br):
        pg = self.open(br, "/widgets")
        ok = pg.evaluate("""[...document.querySelectorAll('.tab')].every(t => {
            const p = document.getElementById(t.getAttribute('aria-controls')); return p && p.getAttribute('aria-labelledby') === t.id })""")
        self.assertTrue(ok)


class Modal(BrowserCase):
    @per_browser
    def test_opens_traps_focus_scroll_locks_and_closes_every_way(self, name, br):
        pg = self.open(br, "/widgets")
        opener = pg.locator("button:has-text('Open modal')")
        opener.scroll_into_view_if_needed(); self.settle(pg, 300)
        is_open = lambda: pg.evaluate("document.querySelector('dialog.modal').open")
        inside = lambda: pg.evaluate("document.querySelector('dialog.modal').contains(document.activeElement)")
        h1_left = lambda: pg.evaluate("document.querySelector('h1').getBoundingClientRect().left")
        left0 = h1_left()
        opener.click(); self.settle(pg, 600)
        self.assertTrue(is_open()); self.assertTrue(inside())
        self.assertEqual(pg.evaluate("document.activeElement.getAttribute('aria-label')"), "Close", "first focus is the close button")
        self.assertEqual(pg.evaluate("document.getElementById(document.querySelector('dialog.modal').getAttribute('aria-labelledby')).textContent"), "Unlock higher limits")
        for i in range(9):
            pg.keyboard.press("Tab"); self.assertTrue(inside(), f"Tab {i + 1} left the dialog")
        for i in range(5):
            pg.keyboard.press("Shift+Tab"); self.assertTrue(inside(), f"Shift+Tab {i + 1} left the dialog")
        y = pg.evaluate("scrollY"); pg.mouse.move(640, 400); pg.mouse.wheel(0, 600); self.settle(pg, 300)
        self.assertEqual(pg.evaluate("scrollY"), y, "the page behind does not scroll")
        self.assertAlmostEqual(h1_left(), left0, delta=0.5, msg="opening does not shift the layout")
        pg.locator(".modal-body h2").click(); self.settle(pg, 300)
        self.assertTrue(is_open(), "a click inside does not close it")
        pg.keyboard.press("Escape"); self.settle(pg, 500)
        self.assertFalse(is_open())
        self.assertTrue(pg.evaluate("document.activeElement.textContent.trim().startsWith('Open modal')"), "focus returns to the opener")
        pg.mouse.wheel(0, 300); self.settle(pg, 300)
        self.assertNotEqual(pg.evaluate("scrollY"), y, "the page scrolls again once it is closed")
        for how in ("backdrop", "close button", "Not now"):
            opener.scroll_into_view_if_needed(); opener.click(); self.settle(pg, 500)
            self.assertTrue(is_open(), f"reopens before {how}")
            if how == "backdrop":
                pg.mouse.click(5, 5)
            elif how == "close button":
                pg.locator(".modal-close").click()
            else:
                pg.locator("button:has-text('Not now')").click()
            self.settle(pg, 500)
            self.assertFalse(is_open(), f"{how} closes it")
        self.assertEqual(pg.errs, [])


class Carousel(BrowserCase):
    def snapshot(self, pg):
        return pg.evaluate("""() => {
            const cards = [...document.querySelectorAll('.carousel-card')];
            const nxt = document.querySelector("button[aria-label='Next slide']"), prev = document.querySelector("button[aria-label='Previous slide']");
            const c = document.querySelector('.carousel').getBoundingClientRect(), a = document.querySelector('.carousel-card.active').getBoundingClientRect();
            return { active: cards.findIndex(x => x.classList.contains('active')),
                     live: document.querySelector('.carousel .sr-only').textContent,
                     prevDisabled: prev.getAttribute('aria-disabled') === 'true', nextDisabled: nxt.getAttribute('aria-disabled') === 'true',
                     centre: Math.round((a.left + a.width / 2) - (c.left + c.width / 2)) } }""")

    @per_browser
    def test_buttons_keys_and_the_ends(self, name, br):
        pg = self.open(br, "/widgets")
        pg.locator(".carousel").scroll_into_view_if_needed(); self.settle(pg, 300)
        nxt = pg.locator("button[aria-label='Next slide']")
        s = self.snapshot(pg)
        self.assertEqual((s["active"], s["live"], s["prevDisabled"], s["nextDisabled"]), (0, "Slide 1 of 5", True, False))
        nxt.click(); self.settle(pg, 900)
        s = self.snapshot(pg); self.assertEqual((s["active"], s["live"], s["centre"]), (1, "Slide 2 of 5", 0))
        for key, want in [("ArrowRight", 2), ("End", 4), ("ArrowRight", 4), ("Home", 0), ("ArrowLeft", 0)]:
            pg.keyboard.press(key); self.settle(pg, 900)
            s = self.snapshot(pg)
            self.assertEqual((s["active"], s["centre"]), (want, 0), key)
            self.assertEqual(s["live"], f"Slide {want + 1} of 5")
        self.assertEqual(pg.evaluate("document.activeElement.getAttribute('aria-label')"), "Next slide", "focus stays on the control, even at the ends")
        pg.keyboard.press("End"); self.settle(pg, 900)
        s = self.snapshot(pg); self.assertTrue(s["nextDisabled"] and not s["prevDisabled"])
        self.assertEqual(pg.evaluate("document.activeElement.getAttribute('aria-label')"), "Next slide", "aria-disabled keeps focus")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_only_the_active_slide_can_take_focus(self, name, br):
        # Regression: inert="false" still means inert in the browser, which made the active slide inert too.
        pg = self.open(br, "/widgets")
        r = pg.evaluate("""[...document.querySelectorAll('.carousel-card')].map(c => {
            const a = c.querySelector('a'); a.focus(); return [c.hasAttribute('inert'), c.getAttribute('aria-hidden'), document.activeElement === a] })""")
        self.assertEqual(r[0], [False, "false", True], "the active slide's link takes focus")
        for slide in r[1:]:
            self.assertEqual(slide, [True, "true", False], "inactive slides are hidden and inert")

    @per_browser
    def test_labels_and_roles(self, name, br):
        pg = self.open(br, "/widgets")
        info = pg.evaluate("""() => { const c = document.querySelector('.carousel'); return {
            role: c.getAttribute('aria-roledescription'), label: c.getAttribute('aria-label'),
            slides: [...document.querySelectorAll('.carousel-card')].map(s => [s.getAttribute('aria-roledescription'), s.getAttribute('aria-label')]),
            live: document.querySelector('.carousel [aria-live]').getAttribute('aria-live') } }""")
        self.assertEqual((info["role"], info["label"], info["live"]), ("carousel", "Customer stories", "polite"))
        self.assertEqual(info["slides"], [["slide", f"{i} of 5"] for i in range(1, 6)])

    @per_browser
    def test_dragging_swipes_and_taps_do_nothing(self, name, br):
        pg = self.open(br, "/widgets")
        pg.locator(".carousel").scroll_into_view_if_needed(); self.settle(pg, 300)
        box = pg.locator(".carousel-track").bounding_box(); y = box["y"] + 150
        def drag(x0, x1):
            pg.mouse.move(x0, y); pg.mouse.down(); pg.mouse.move((x0 + x1) / 2, y); pg.mouse.move(x1, y); pg.mouse.up(); self.settle(pg, 900)
        drag(800, 600); self.assertEqual(self.snapshot(pg)["active"], 1, "dragging left shows the next slide")
        drag(600, 800); self.assertEqual(self.snapshot(pg)["active"], 0, "dragging right goes back")
        link = pg.locator(".carousel-card.active a").bounding_box()
        lx, ly = link["x"] + link["width"] / 2, link["y"] + link["height"] / 2
        pg.mouse.move(lx, ly); pg.mouse.down(); pg.mouse.move(lx - 100, ly); pg.mouse.move(lx - 200, ly); pg.mouse.up(); self.settle(pg, 900)
        self.assertEqual(self.snapshot(pg)["active"], 1, "a drag that starts on a link still swipes (a native link drag would cancel it)")
        self.assertEqual(pg.evaluate("getSelection().toString()"), "", "swiping does not select text")
        drag(600, 800); self.assertEqual(self.snapshot(pg)["active"], 0)
        drag(700, 690); self.assertEqual(self.snapshot(pg)["active"], 0, "a small drag does nothing")
        pg.mouse.click(700, y); self.settle(pg, 400); self.assertEqual(self.snapshot(pg)["active"], 0, "a tap does nothing")

    @per_browser
    def test_a_swipe_that_starts_on_a_link_does_not_follow_it(self, name, br):
        pg = self.open(br, "/widgets")
        pg.locator(".carousel").scroll_into_view_if_needed(); self.settle(pg, 300)
        link = pg.locator(".carousel-card.active a").bounding_box()
        lx, ly = link["x"] + link["width"] / 2, link["y"] + link["height"] / 2
        pg.mouse.move(lx, ly); pg.mouse.down(); pg.mouse.move(lx - 100, ly); pg.mouse.move(lx - 200, ly); pg.mouse.up(); self.settle(pg, 900)
        self.assertEqual(self.snapshot(pg)["active"], 1, "the swipe works")
        self.assertNotIn("#main", pg.url, "swiping from a link must not follow it")
        pg.locator(".carousel-card.active a").click(); self.settle(pg, 300)
        self.assertIn("#main", pg.url, "a plain click on the link still follows it")

    @per_browser
    def test_the_base_corners_are_really_rounded(self, name, br):
        # A radius that does not fit makes the browser scale every corner down; hit testing respects radii.
        pg = self.open(br, "/widgets", reduced="reduce")
        pg.locator(".carousel").scroll_into_view_if_needed(); self.settle(pg, 300)
        hit = pg.evaluate("""() => { const b = document.querySelector('.carousel-card.active').getBoundingClientRect();
            const inside = (x, y) => { const e = document.elementFromPoint(x, y); return !!(e && e.closest('.carousel-card.active')) };
            return { corner: inside(b.left + 3, b.bottom - 3), base: inside(b.left + b.width / 2, b.bottom - 3), apex: inside(b.left + b.width / 2, b.top + 3) } }""")
        self.assertEqual(hit, {"corner": False, "base": True, "apex": True})


class Layout(BrowserCase):
    PAGES = ["/", "/foundations", "/motion", "/hover", "/widgets"]
    TOUCHING_JS = """() => {
      const sel = 'button, a, input, [role=tab], .card, .swatch, .hover-cell, .carousel-card, .carousel-track, .carousel-controls, .row-hover, .pill, .btn, p, h1, h2, h3';
      // Flush by design: shared dividers, one tab indicator and equal-width segments.
      const flush = e => e.closest('.accordion, .tabs');
      const vis = e => { const r = e.getBoundingClientRect(), s = getComputedStyle(e);
        return r.width > 2 && r.height > 2 && s.visibility !== 'hidden' && s.display !== 'none' && parseFloat(s.opacity) > 0.05
          && !e.closest('[aria-hidden=true]:not(.carousel-card)') && !e.closest('.sr-only') && !e.closest('dialog:not([open])'); };
      const els = [...document.querySelectorAll(sel)].filter(vis).filter(e => !flush(e));
      const name = e => e.tagName.toLowerCase() + (typeof e.className === 'string' && e.className.trim() ? '.' + e.className.trim().split(/\\s+/)[0] : '') + '("' + e.textContent.trim().slice(0, 14) + '")';
      const ov = (a0, a1, b0, b1) => Math.max(0, Math.min(a1, b1) - Math.max(a0, b0));
      const out = [];
      for (let i = 0; i < els.length; i++) for (let j = i + 1; j < els.length; j++) {
        const a = els[i], b = els[j]; if (a.contains(b) || b.contains(a)) continue;
        const A = a.getBoundingClientRect(), B = b.getBoundingClientRect();
        for (const [t, u, ta, ub] of [[A, B, a, b], [B, A, b, a]]) {
          const gap = u.top - t.bottom;
          if (gap >= -1 && gap < 4 && ov(A.left, A.right, B.left, B.right) > 0.4 * Math.min(A.width, B.width)) out.push('vertical ' + gap.toFixed(1) + 'px: ' + name(ta) + ' / ' + name(ub));
          const hgap = u.left - t.right;
          if (hgap >= -1 && hgap < 4 && ov(A.top, A.bottom, B.top, B.bottom) > 0.4 * Math.min(A.height, B.height)) out.push('horizontal ' + hgap.toFixed(1) + 'px: ' + name(ta) + ' / ' + name(ub));
        }
      }
      return [...new Set(out)];
    }"""

    @per_browser
    def test_nothing_touches_by_accident(self, name, br):
        # The carousel buttons sat flush under the cards (0px) and list rows ran together.
        for path in self.PAGES:
            pg = self.open(br, path, reduced="reduce")
            self.assertEqual(pg.evaluate(self.TOUCHING_JS), [], f"{name} {path}")

    @per_browser
    def test_the_current_nav_underline_is_there_from_the_first_styled_frame(self, name, br):
        # It used to be applied as a transition on load: it drew in, and in Firefox sat along the top edge first.
        sampler = """
          window.__nav = []; const t0 = performance.now();
          (function tick() {
            const a = document.querySelector('.site-nav a[aria-current="page"]');
            if (a) { const s = getComputedStyle(a); window.__nav.push([s.backgroundSize, s.backgroundPosition]); }
            if (performance.now() - t0 < 2000) requestAnimationFrame(tick);
          })();"""
        ctx = br.new_context(viewport={"width": 1280, "height": 900}); self.addCleanup(ctx.close)
        pg = ctx.new_page(); pg.add_init_script(sampler)
        pg.goto(URL + "/foundations"); pg.wait_for_selector("main h1"); pg.wait_for_timeout(2300)
        frames = pg.evaluate("window.__nav")
        styled = [f for f in frames if f[0] != "auto"]   # before the stylesheet arrives the link has no underline at all
        self.assertTrue(styled, "the underline never appeared")
        self.assertEqual(set(map(tuple, styled)), {("100% 2px", "0px 100%")}, "the underline must not animate in")


if __name__ == "__main__":
    unittest.main(verbosity=2)
