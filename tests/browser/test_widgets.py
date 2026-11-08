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


def HEADER(pg):
    """The page's own header. The Elements page also shows a demo Nav, so a bare .nav-toggle would match two."""
    return pg.locator("header.nav").first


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


class Hover(BrowserCase):
    @per_browser
    def test_zoom_scales_the_image_inside_its_frame_and_the_demo_has_detail_to_show_it(self, name, br):
        pg = self.open(br, "/hover")
        frame = pg.locator(".zoom-frame"); frame.scroll_into_view_if_needed(); self.settle(pg, 300)
        scale = lambda: pg.evaluate("new DOMMatrix(getComputedStyle(document.querySelector('.zoom-target')).transform).a")
        width = lambda: pg.evaluate("Math.round(document.querySelector('.zoom-frame').getBoundingClientRect().width)")
        w0 = width()
        self.assertAlmostEqual(scale(), 1.0, places=2)
        frame.hover(); self.settle(pg, 1000)
        self.assertAlmostEqual(scale(), 1.08, places=2)
        self.assertEqual(width(), w0, "the frame stays the same size; the image is clipped by it")
        self.assertEqual(pg.evaluate("getComputedStyle(document.querySelector('.zoom-frame')).overflow"), "hidden")
        # Scaling a smooth gradient by 8% is nearly invisible, so the demo image needs hard edges to show it.
        image = pg.evaluate("getComputedStyle(document.querySelector('.zoom-target')).backgroundImage")
        self.assertIn("repeating-linear-gradient", image)
        self.assertGreaterEqual(image.count("radial-gradient"), 2)

    @per_browser
    def test_zoom_does_not_move_under_reduced_motion(self, name, br):
        pg = self.open(br, "/hover", reduced="reduce")
        frame = pg.locator(".zoom-frame"); frame.scroll_into_view_if_needed(); frame.hover(); self.settle(pg, 600)
        self.assertAlmostEqual(pg.evaluate("new DOMMatrix(getComputedStyle(document.querySelector('.zoom-target')).transform).a"), 1.0, places=2)


class Elements(BrowserCase):
    @per_browser
    def test_buttons_work_by_mouse_and_keyboard_and_disabled_ones_do_not(self, name, br):
        pg = self.open(br, "/elements")
        counter = pg.locator("#counter")
        self.assertEqual(counter.inner_text().strip(), "Clicked 0 times")
        # An enabled button must not come out disabled: the browser treats the *presence* of a boolean
        # attribute as true, whatever its value.
        self.assertEqual(pg.evaluate("document.querySelector('#counter').disabled"), False)
        counter.click(); self.assertEqual(counter.inner_text().strip(), "Clicked 1 times")
        counter.focus(); pg.keyboard.press("Enter"); self.assertEqual(counter.inner_text().strip(), "Clicked 2 times")
        pg.keyboard.press("Space"); self.assertEqual(counter.inner_text().strip(), "Clicked 3 times")
        disabled = pg.locator("#disabled-button")
        self.assertTrue(disabled.is_disabled())
        disabled.click(force=True); self.assertEqual(counter.inner_text().strip(), "Clicked 3 times")
        ids = []
        counter.focus()
        for _ in range(16):
            pg.keyboard.press("Tab"); ids.append(pg.evaluate("document.activeElement.id"))
        self.assertNotIn("disabled-button", ids, "a disabled button is not in the tab order")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_link_button_follows_and_the_disabled_one_cannot(self, name, br):
        pg = self.open(br, "/elements")
        pg.locator("#link-button").click(); self.settle(pg, 300)
        self.assertIn("#main", pg.url)
        pg2 = self.open(br, "/elements")
        dl = pg2.locator("#disabled-link")
        self.assertIsNone(dl.get_attribute("href"))
        self.assertEqual(dl.get_attribute("aria-disabled"), "true")
        dl.click(force=True); self.settle(pg2, 300)
        self.assertNotIn("#", pg2.url.split("/elements")[-1])

    @per_browser
    def test_every_button_size_keeps_a_44px_touch_target(self, name, br):
        pg = self.open(br, "/elements")
        heights = pg.evaluate("[...document.querySelectorAll('.btn')].map(b => Math.round(b.getBoundingClientRect().height))")
        self.assertGreater(len(heights), 8)
        self.assertGreaterEqual(min(heights), 44, heights)

    @per_browser
    def test_textarea_works_and_keeps_its_state_and_size(self, name, br):
        pg = self.open(br, "/elements")
        pg.locator("label[for=message]").click()
        self.assertEqual(pg.evaluate("document.activeElement.id"), "message")
        pg.keyboard.type("Hello there"); self.settle(pg, 200)
        self.assertEqual(pg.locator("#message").input_value(), "Hello there")
        self.assertEqual(pg.evaluate("getComputedStyle(document.querySelector('#message')).resize"), "vertical")
        pg.locator("#email").fill("a@b.co"); self.settle(pg, 200)   # a re-render must not lose it
        self.assertEqual(pg.locator("#message").input_value(), "Hello there")
        m = pg.evaluate("(() => { const e = document.querySelector('#message'); return [e.getBoundingClientRect().height, parseFloat(getComputedStyle(e).fontSize)] })()")
        self.assertGreaterEqual(m[0], 44); self.assertGreaterEqual(m[1], 16)

    def dropdown(self, pg):
        d = {"button": pg.locator("#topic"), "list": pg.locator("#topic-list"), "options": pg.locator("#topic-list [role=option]")}
        d["label"] = lambda: pg.locator("#topic .dropdown-label").inner_text()
        d["open"] = lambda: d["button"].get_attribute("aria-expanded") == "true"
        d["active"] = lambda: pg.evaluate("(() => { const b = document.querySelector('#topic'); const a = b.getAttribute('aria-activedescendant'); return a ? document.getElementById(a).textContent.trim() : null })()")
        return d

    @per_browser
    def test_the_dropdown_works_by_mouse(self, name, br):
        pg = self.open(br, "/elements"); d = self.dropdown(pg)
        self.assertEqual(d["label"](), "Choose a topic"); self.assertFalse(d["open"]()); self.assertFalse(d["list"].is_visible())
        d["button"].click(); self.settle(pg, 300)
        self.assertTrue(d["open"]()); self.assertTrue(d["list"].is_visible()); self.assertEqual(d["options"].count(), 3)
        heights = pg.evaluate("[...document.querySelectorAll('#topic-list [role=option]')].map(e => e.getBoundingClientRect().height)")
        self.assertGreaterEqual(min(heights), 44, heights)
        d["options"].nth(1).click(); self.settle(pg, 300)
        self.assertEqual(d["label"](), "A bug"); self.assertFalse(d["open"]()); self.assertFalse(d["list"].is_visible())
        self.assertEqual(d["options"].nth(1).get_attribute("aria-selected"), "true")
        self.assertEqual(pg.evaluate("document.activeElement.id"), "topic", "focus stays on the button")
        # Clicking elsewhere closes it, and a re-render keeps the choice.
        d["button"].click(); self.settle(pg, 200); self.assertTrue(d["open"]())
        pg.locator("h2", has_text="Form fields").click(); self.settle(pg, 300)
        self.assertFalse(d["open"]())
        pg.locator("#email").fill("a@b.co"); self.settle(pg, 200)
        self.assertEqual(d["label"](), "A bug")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_dropdown_works_by_keyboard(self, name, br):
        pg = self.open(br, "/elements"); d = self.dropdown(pg)
        pg.locator("#nickname").focus(); pg.keyboard.press("Tab")           # Tab reaches it from the field before
        self.assertEqual(pg.evaluate("document.activeElement.id"), "topic")
        pg.keyboard.press("ArrowDown"); self.settle(pg, 200)
        self.assertTrue(d["open"]()); self.assertEqual(d["active"](), "A question")
        pg.keyboard.press("ArrowDown"); self.assertEqual(d["active"](), "A bug")
        pg.keyboard.press("End"); self.assertEqual(d["active"](), "An idea")
        pg.keyboard.press("ArrowDown"); self.assertEqual(d["active"](), "An idea", "no wrap past the end")
        pg.keyboard.press("Home"); self.assertEqual(d["active"](), "A question")
        pg.keyboard.press("ArrowDown"); pg.keyboard.press("Enter"); self.settle(pg, 300)
        self.assertEqual(d["label"](), "A bug"); self.assertFalse(d["open"]())
        # Reopening starts on the current choice; Escape closes without changing it and keeps focus.
        pg.keyboard.press("Enter"); self.settle(pg, 200)
        self.assertTrue(d["open"]()); self.assertEqual(d["active"](), "A bug")
        pg.keyboard.press("ArrowDown"); pg.keyboard.press("Escape"); self.settle(pg, 300)
        self.assertFalse(d["open"]()); self.assertEqual(d["label"](), "A bug")
        self.assertEqual(pg.evaluate("document.activeElement.id"), "topic")
        # Space opens and chooses, and its key-up does not toggle the list again.
        pg.keyboard.press("Space"); self.settle(pg, 200); self.assertTrue(d["open"]())
        pg.keyboard.press("ArrowDown"); pg.keyboard.press("Space"); self.settle(pg, 300)
        self.assertFalse(d["open"]()); self.assertEqual(d["label"](), "An idea")
        # Typing a letter opens the list at the next match; the same letter again cycles; Tab closes and moves on.
        pg.keyboard.press("a"); self.settle(pg, 200)
        self.assertTrue(d["open"]()); self.assertEqual(d["active"](), "A question")
        pg.keyboard.press("a"); self.assertEqual(d["active"](), "A bug")
        pg.keyboard.press("z"); self.assertEqual(d["active"](), "A bug", "no match leaves it where it is")
        pg.keyboard.press("Escape"); self.settle(pg, 200)
        pg.keyboard.press("Enter"); pg.keyboard.press("Tab"); self.settle(pg, 300)
        self.assertFalse(d["open"]()); self.assertEqual(pg.evaluate("document.activeElement.id"), "message")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_dropdown_label_click_chevron_click_and_touch_size(self, name, br):
        pg = self.open(br, "/elements"); d = self.dropdown(pg)
        pg.locator("label[for=topic]").click(); self.settle(pg, 200)
        self.assertEqual(pg.evaluate("document.activeElement.id"), "topic", "the label reaches the control")
        pg.keyboard.press("Escape"); self.settle(pg, 200)
        m = pg.evaluate("(() => { const e = document.querySelector('#topic'); return [e.getBoundingClientRect().height, parseFloat(getComputedStyle(e).fontSize)] })()")
        self.assertGreaterEqual(m[0], 44); self.assertGreaterEqual(m[1], 16)
        c = pg.evaluate("(() => { const r = document.querySelector('#topic .select-chevron').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2] })()")
        pg.mouse.click(c[0], c[1]); self.settle(pg, 300)
        self.assertTrue(d["open"](), "a click on the chevron opens the list")

    @per_browser
    def test_the_dropdown_list_follows_the_theme_and_flips_when_there_is_no_room(self, name, br):
        for scheme in ("light", "dark"):
            ctx = br.new_context(viewport={"width": 1280, "height": 900}, color_scheme=scheme, reduced_motion="reduce"); self.addCleanup(ctx.close)
            pg = ctx.new_page(); pg.goto(URL + "/elements"); pg.wait_for_selector("main h1"); pg.wait_for_timeout(800)
            d = self.dropdown(pg); d["button"].scroll_into_view_if_needed(); d["button"].click(); self.settle(pg, 300)
            info = pg.evaluate("""(() => { const l = document.querySelector('#topic-list'), s = getComputedStyle(l), b = document.querySelector('#topic').getBoundingClientRect(), r = l.getBoundingClientRect();
                return { bg: s.backgroundColor, surface: getComputedStyle(document.querySelector('.input')).backgroundColor, radius: s.borderTopLeftRadius, border: s.borderTopColor,
                         page: getComputedStyle(document.body).backgroundColor, below: r.top >= b.bottom - 1, width: Math.round(r.width), buttonWidth: Math.round(b.width) } })()""")
            self.assertEqual(info["bg"], info["surface"], f"{scheme}: {info}")
            self.assertNotEqual(info["radius"], "0px"); self.assertNotEqual(info["border"], info["bg"])
            self.assertTrue(info["below"], f"{scheme}: opens below with room: {info}")
            self.assertEqual(info["width"], info["buttonWidth"], "the list is as wide as the button")
            # The selected option is drawn in the text-safe accent.
            d["options"].nth(2).click(); self.settle(pg, 300); d["button"].click(); self.settle(pg, 300)
            sel = pg.evaluate("[getComputedStyle(document.querySelector('#topic-list [aria-selected=true]')).color, getComputedStyle(document.querySelector('.pill--accent')).color]")
            self.assertEqual(sel[0], sel[1], f"{scheme}: selected option uses the accent text colour")
            pg.keyboard.press("Escape")
        # Little room below: the list opens upward instead of running off the screen.
        ctx = br.new_context(viewport={"width": 1280, "height": 520}, reduced_motion="reduce"); self.addCleanup(ctx.close)
        pg = ctx.new_page(); pg.goto(URL + "/elements"); pg.wait_for_selector("main h1"); pg.wait_for_timeout(800)
        d = self.dropdown(pg)
        pg.evaluate("(() => { const b = document.querySelector('#topic'); window.scrollBy(0, b.getBoundingClientRect().bottom - innerHeight + 40) })()"); self.settle(pg, 200)
        d["button"].click(); self.settle(pg, 300)
        up = pg.evaluate("(() => { const l = document.querySelector('#topic-list').getBoundingClientRect(), b = document.querySelector('#topic').getBoundingClientRect(); return [l.bottom <= b.top + 1, l.top >= 0] })()")
        self.assertEqual(up, [True, True], "opens upward and stays on screen")

    @per_browser
    def test_on_a_phone_the_open_dropdown_is_a_sheet_at_the_bottom_of_the_screen(self, name, br):
        ctx = br.new_context(viewport={"width": 390, "height": 760}, has_touch=True, reduced_motion="reduce"); self.addCleanup(ctx.close)
        pg = ctx.new_page(); pg.goto(URL + "/elements"); pg.wait_for_selector("main h1"); pg.wait_for_timeout(800)
        d = self.dropdown(pg); d["button"].scroll_into_view_if_needed(); d["button"].tap(); self.settle(pg, 300)
        self.assertTrue(d["open"]())
        r = pg.evaluate("(() => { const l = document.querySelector('#topic-list').getBoundingClientRect(); return [l.left, l.right, l.bottom, innerWidth, innerHeight, document.documentElement.scrollWidth] })()")
        self.assertGreaterEqual(r[0], 8); self.assertLessEqual(r[1], r[3] - 8); self.assertLessEqual(r[2], r[4], r)
        self.assertGreater(r[2], r[4] - 40, f"sits at the bottom edge: {r}"); self.assertLessEqual(r[5], r[3], "no sideways scroll")
        d["options"].nth(0).tap(); self.settle(pg, 300)
        self.assertEqual(d["label"](), "A question"); self.assertFalse(d["open"]())

    @per_browser
    def test_the_primary_button_hover_uses_the_accent_hover_token_and_keeps_its_contrast(self, name, br):
        def lum(c):
            f = lambda v: (v / 255 / 12.92) if v / 255 <= 0.03928 else (((v / 255 + 0.055) / 1.055) ** 2.4)
            r, g, b = c; return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
        ratio = lambda a, b: (max(lum(a), lum(b)) + 0.05) / (min(lum(a), lum(b)) + 0.05)
        parse = lambda c: [float(x) for x in __import__("re").findall(r"[\d.]+", c)[:3]]
        for scheme in ("light", "dark"):
            ctx = br.new_context(viewport={"width": 1280, "height": 900}, color_scheme=scheme, reduced_motion="reduce"); self.addCleanup(ctx.close)
            pg = ctx.new_page(); pg.goto(URL + "/elements"); pg.wait_for_selector("main h1"); pg.wait_for_timeout(800)
            btn = pg.locator("#counter")
            rest = pg.evaluate("(() => { const s = getComputedStyle(document.querySelector('#counter')); return [s.backgroundColor, s.color] })()")
            btn.hover(); pg.wait_for_timeout(500)
            hov = pg.evaluate("getComputedStyle(document.querySelector('#counter')).backgroundColor")
            token = pg.evaluate("(() => { const p = document.createElement('span'); p.style.color = 'var(--color-accent-hover)'; document.body.appendChild(p); const c = getComputedStyle(p).color; p.remove(); return c })()")
            self.assertEqual(hov, token, f"{scheme}: the hover fill is the token")
            self.assertGreater(ratio(parse(hov), parse(rest[1])), ratio(parse(rest[0]), parse(rest[1])), f"{scheme}: hover must not lower the text contrast")

    @per_browser
    def test_the_examples_in_the_narrow_hover_cells_wrap_instead_of_scrolling(self, name, br):
        pg = self.open(br, "/hover")
        wide = pg.evaluate("[...document.querySelectorAll('.hover-cell pre.code')].filter(e => e.scrollWidth > e.clientWidth + 1).map(e => e.textContent.slice(0, 30))")
        self.assertEqual(wide, [], f"{name}: these examples need sideways scrolling in their cell")

    @per_browser
    def test_the_footer_link_underline_sits_under_the_words(self, name, br):
        # The links stretched to the height of the brand beside them, so the underline (at the bottom of the link) hung
        # far below the text. A link should be about one line tall.
        pg = self.open(br, "/elements")
        heights = pg.evaluate("[...document.querySelectorAll('.demo-frame .footer-links a')].map(a => [Math.round(a.getBoundingClientRect().height), parseFloat(getComputedStyle(a).fontSize)])")
        self.assertEqual(len(heights), 2, heights)
        for h, size in heights:
            self.assertLessEqual(h, size * 1.8 + 6, f"a footer link is {h}px tall at {size}px type")

    @per_browser
    def test_the_focus_ring_uses_the_text_safe_accent(self, name, br):
        # The plain accent is only about 2.4:1 on the light page; focus indicators need 3:1.
        pg = self.open(br, "/elements")
        pg.locator("#counter").focus(); pg.keyboard.press("Shift+Tab"); pg.keyboard.press("Tab")
        ring = pg.evaluate("""() => { const b = document.querySelector('#counter'); const s = getComputedStyle(b);
            const probe = document.createElement('span'); probe.style.color = 'var(--color-accent-text)'; document.body.appendChild(probe);
            const want = getComputedStyle(probe).color; probe.remove();
            return { outline: s.outlineColor, width: s.outlineWidth, want, focused: b.matches(':focus-visible') } }""")
        self.assertTrue(ring["focused"])
        self.assertEqual(ring["outline"], ring["want"])
        self.assertEqual(ring["width"], "2px")

    @per_browser
    def test_form_fields_are_labelled_validated_and_announced(self, name, br):
        pg = self.open(br, "/elements")
        email = pg.locator("#email")
        pg.locator("label[for=email]").click()
        self.assertEqual(pg.evaluate("document.activeElement.id"), "email", "clicking the label focuses the input")
        self.assertEqual(pg.evaluate("document.querySelector('#email').getAttribute('aria-describedby')"), "email-hint")
        self.assertIsNone(email.get_attribute("aria-invalid"))
        self.assertEqual(pg.evaluate("document.querySelector('#email-error').getAttribute('aria-live')"), "polite")
        self.assertEqual(pg.evaluate("document.querySelector('#email-error').textContent"), "", "empty until there is an error")
        pg.locator("#signup button[type=submit]").click(); self.settle(pg, 400)
        self.assertEqual(email.get_attribute("aria-invalid"), "true")
        self.assertEqual(email.get_attribute("aria-describedby"), "email-hint email-error")
        self.assertIn("Enter an email address", pg.locator("#email-error").inner_text())
        self.assertEqual(pg.evaluate("document.activeElement.id"), "email", "focus moves to the invalid field")
        self.assertEqual(pg.locator("#form-done").count(), 0)
        email.fill("not-an-email"); pg.locator("#signup button[type=submit]").click(); self.settle(pg, 300)
        self.assertEqual(email.get_attribute("aria-invalid"), "true")
        email.fill("a@b.co")
        self.assertIsNone(email.get_attribute("aria-invalid"), "typing clears the error")
        pg.locator("#signup button[type=submit]").click(); self.settle(pg, 300)
        self.assertEqual(pg.locator("#form-done").inner_text().strip(), "Thanks, a@b.co.")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_disabled_field_is_not_focusable_and_the_required_marker_is_decorative(self, name, br):
        pg = self.open(br, "/elements")
        self.assertTrue(pg.locator("#plan").is_disabled())
        pg.locator("#email").focus()
        ids = []
        for _ in range(6):
            pg.keyboard.press("Tab"); ids.append(pg.evaluate("document.activeElement.id"))
        self.assertNotIn("plan", ids)
        self.assertEqual(pg.evaluate("document.querySelector('label[for=email] .field-required').getAttribute('aria-hidden')"), "true")
        self.assertTrue(pg.evaluate("document.querySelector('#email').required"))
        self.assertFalse(pg.evaluate("document.querySelector('#nickname').required"), "optional fields are not required")
        self.assertFalse(pg.evaluate("document.querySelector('#nickname').disabled"), "an enabled field is not disabled")

    @per_browser
    def test_cards_and_badges_render_with_one_accent_card(self, name, br):
        pg = self.open(br, "/elements")
        self.assertEqual(pg.evaluate("document.querySelectorAll('.card--highlight').length"), 1)
        self.assertGreaterEqual(pg.evaluate("document.querySelectorAll('.pill').length"), 2)


class NavMenu(BrowserCase):
    def narrow(self, br, path="/elements"):
        ctx = br.new_context(viewport={"width": 390, "height": 800}, reduced_motion="reduce"); self.addCleanup(ctx.close)
        pg = ctx.new_page(); pg.errs = []; pg.on("pageerror", lambda e: pg.errs.append(str(e)))
        pg.goto(URL + path); pg.wait_for_selector("main h1"); pg.wait_for_timeout(900)
        return pg

    @per_browser
    def test_wide_screens_show_the_links_in_a_row_and_no_menu_button(self, name, br):
        pg = self.open(br, "/elements")
        self.assertFalse(HEADER(pg).locator(".nav-toggle").is_visible())
        tops = pg.evaluate("[...document.querySelector('header.nav').querySelectorAll('.nav-list a')].map(a => Math.round(a.getBoundingClientRect().top))")
        self.assertEqual(len(set(tops)), 1, f"links in one row: {tops}")
        self.assertTrue(all(HEADER(pg).locator(".nav-list a").nth(i).is_visible() for i in range(5)))

    @per_browser
    def test_narrow_screens_hide_the_links_until_the_menu_is_opened(self, name, br):
        pg = self.narrow(br)
        toggle = HEADER(pg).locator(".nav-toggle")
        self.assertTrue(toggle.is_visible())
        self.assertEqual(toggle.get_attribute("aria-expanded"), "false")
        self.assertFalse(HEADER(pg).locator(".nav-list a").first.is_visible())
        # Closed links must also be out of the tab order, not just out of sight.
        pg.locator(".skip-link").focus()
        seen = []
        for _ in range(3):
            pg.keyboard.press("Tab"); seen.append(pg.evaluate("document.activeElement.className"))
        self.assertFalse(any("link-draw" in c for c in seen), f"tabbed into a hidden link: {seen}")
        toggle.click(); self.settle(pg, 400)
        self.assertEqual(toggle.get_attribute("aria-expanded"), "true")
        self.assertTrue(HEADER(pg).locator(".nav-list a").first.is_visible())
        box = pg.evaluate("[...document.querySelector('header.nav').querySelectorAll('.nav-list a')].map(a => a.getBoundingClientRect().height)")
        self.assertTrue(all(h >= 44 for h in box), f"touch targets: {box}")
        self.assertEqual(pg.evaluate("document.documentElement.scrollWidth <= innerWidth"), True, "no sideways scroll")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_header_buttons_are_round_44px_and_clear_of_the_top_edge(self, name, br):
        # The theme button was a 60x53 oval and, in the narrow layout, sat flush against the top of the page.
        for pg in (self.narrow(br), self.open(br, "/elements")):
            for sel in (".theme-toggle", ".nav-toggle"):
                box = pg.evaluate(f"(() => {{ const e = document.querySelector('{sel}'); const r = e.getBoundingClientRect(); return [r.width, r.height, r.top] }})()")
                if box[0] == 0:
                    continue   # the menu button is hidden on wide screens
                self.assertEqual([round(box[0]), round(box[1])], [44, 44], f"{sel} {box}")
                self.assertGreaterEqual(box[2], 4, f"{sel} touches the top edge: {box}")

    @per_browser
    def test_escape_closes_the_menu_and_returns_focus_to_the_button(self, name, br):
        pg = self.narrow(br)
        toggle = HEADER(pg).locator(".nav-toggle")
        toggle.click(); HEADER(pg).locator(".nav-list a").nth(1).focus()
        pg.keyboard.press("Escape"); self.settle(pg, 300)
        self.assertEqual(toggle.get_attribute("aria-expanded"), "false")
        self.assertEqual(pg.evaluate("document.activeElement.classList.contains('nav-toggle')"), True)

    @per_browser
    def test_choosing_a_link_closes_the_menu_and_goes_there(self, name, br):
        pg = self.narrow(br)
        HEADER(pg).locator(".nav-toggle").click(); self.settle(pg, 300)
        HEADER(pg).locator(".nav-list a", has_text="Widgets").click(); pg.wait_for_selector("main h1"); self.settle(pg, 400)
        self.assertTrue(pg.url.endswith("/widgets"), pg.url)
        self.assertEqual(HEADER(pg).locator(".nav-toggle").get_attribute("aria-expanded"), "false")


class Sections(BrowserCase):
    CONTRAST_JS = """() => {
      const rgb = c => { const m = c.match(/[\\d.]+/g).map(Number); return c.startsWith('color(') ? m.slice(-3).map(v => v * 255) : m.slice(0, 3); };
      const lum = ([r, g, b]) => { const f = v => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }; return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b); };
      const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
      const out = [];
      for (const sec of document.querySelectorAll('.section')) {
        const bg = rgb(getComputedStyle(sec).backgroundColor.startsWith('rgba(0, 0, 0, 0)') ? getComputedStyle(document.body).backgroundColor : getComputedStyle(sec).backgroundColor);
        for (const sel of ['.section-title', '.section-lede', '.pill', '.muted', 'h3']) {
          for (const e of sec.querySelectorAll(sel)) {
            if (e.closest('.card')) continue;   // cards bring their own surface
            out.push([sec.className, sel, +ratio(rgb(getComputedStyle(e).color), bg).toFixed(2)]);
          }
        }
      }
      return out;
    }"""

    def check_contrast(self, br, scheme):
        ctx = br.new_context(viewport={"width": 1280, "height": 900}, color_scheme=scheme, reduced_motion="reduce"); self.addCleanup(ctx.close)
        pg = ctx.new_page(); pg.goto(URL + "/"); pg.wait_for_selector("main h1"); pg.wait_for_timeout(900)
        rows = pg.evaluate(self.CONTRAST_JS)
        self.assertTrue(any("section--accent" in r[0] for r in rows) and any("section--surface" in r[0] for r in rows), rows)
        low = [r for r in rows if r[2] < 4.5]
        self.assertEqual(low, [], f"{scheme}: text under 4.5:1 on its section")

    @per_browser
    def test_text_in_every_section_tone_is_readable_in_light_and_dark(self, name, br):
        for scheme in ("light", "dark"):
            self.check_contrast(br, scheme)

    @per_browser
    def test_the_split_hero_is_stacked_on_a_phone_and_side_by_side_on_a_desktop(self, name, br):
        box = "(() => { const c = document.querySelector('.hero--split .hero-copy').getBoundingClientRect(), m = document.querySelector('.hero--split .hero-media').getBoundingClientRect(); return [c.left, c.top, c.right, c.bottom, m.left, m.top, m.right, m.bottom] })()"
        pg = self.open(br, "/elements")
        c = pg.evaluate(box)
        self.assertGreaterEqual(c[4], c[2], f"desktop: media starts right of the text: {c}")
        self.assertLess(abs((c[1] + c[3]) / 2 - (c[5] + c[7]) / 2), 200, "vertically aligned")
        ctx = br.new_context(viewport={"width": 390, "height": 800}, reduced_motion="reduce"); self.addCleanup(ctx.close)
        ph = ctx.new_page(); ph.goto(URL + "/elements"); ph.wait_for_selector("main h1"); ph.wait_for_timeout(800)
        p = ph.evaluate(box)
        self.assertGreaterEqual(p[5], p[3], f"phone: media is below the text: {p}")
        self.assertGreaterEqual(p[7] - p[5], 100, "the media has height")

    @per_browser
    def test_only_one_h1_and_the_empty_hero_actions_row_takes_no_space(self, name, br):
        pg = self.open(br, "/")
        self.assertEqual(pg.evaluate("document.querySelectorAll('h1').length"), 1)
        self.assertEqual(pg.evaluate("[...document.querySelectorAll('.hero-actions')].filter(e => !e.children.length).every(e => getComputedStyle(e).display === 'none')"), True)


class Phone(BrowserCase):
    PAGES = ["/", "/foundations", "/motion", "/hover", "/widgets", "/elements"]

    def phone(self, br, width):
        # The firefox driver does not support is_mobile, so ask only chromium for it.
        kw = {"is_mobile": True} if br.browser_type.name == "chromium" else {}
        ctx = br.new_context(viewport={"width": width, "height": 780}, has_touch=True, reduced_motion="reduce", **kw)
        self.addCleanup(ctx.close)
        return ctx.new_page()

    @per_browser
    def test_no_page_scrolls_sideways_at_390_or_320(self, name, br):
        for width in (390, 320):
            for path in self.PAGES:
                pg = self.phone(br, width); pg.goto(URL + path); pg.wait_for_selector("main h1"); pg.wait_for_timeout(700)
                wide = pg.evaluate("[document.documentElement.scrollWidth, innerWidth]")
                self.assertLessEqual(wide[0], wide[1], f"{name} {path} at {width}px scrolls sideways: {wide}")

    @per_browser
    def test_the_nav_goes_inline_at_768_and_is_a_menu_at_767(self, name, br):
        for width, inline in ((768, True), (767, False)):
            pg = self.phone(br, width); pg.goto(URL + "/elements"); pg.wait_for_selector("main h1"); pg.wait_for_timeout(700)
            self.assertEqual(HEADER(pg).locator(".nav-toggle").is_visible(), not inline, f"{width}px menu button")
            self.assertEqual(HEADER(pg).locator(".nav-list a").first.is_visible(), inline, f"{width}px links")

    @per_browser
    def test_sections_use_less_padding_on_a_phone(self, name, br):
        pg = self.phone(br, 390); pg.goto(URL + "/elements"); pg.wait_for_selector("main h1"); pg.wait_for_timeout(700)
        self.assertEqual(pg.evaluate("parseFloat(getComputedStyle(document.querySelector('.section')).paddingTop)"), 56)
        wide = self.open(br, "/elements")
        self.assertEqual(wide.evaluate("parseFloat(getComputedStyle(document.querySelector('.section')).paddingTop)"), 96)


class Motion(BrowserCase):
    @per_browser
    def test_each_replay_button_remounts_only_its_own_section(self, name, br):
        pg = self.open(br, "/motion")
        # Keep a reference to one element in each section; a remount replaces the element, so it disconnects.
        pg.evaluate("""() => { window.__stat = document.querySelector('.stat-number'); window.__card = document.querySelector('.reveal-row .card'); }""")
        alive = lambda: pg.evaluate("[window.__stat.isConnected, window.__card.isConnected]")
        self.assertEqual(alive(), [True, True])
        pg.get_by_role("button", name="Replay the count-up").click(); self.settle(pg, 300)
        self.assertEqual(alive(), [False, True], "the count-up replay must leave the reveal section alone")
        pg.evaluate("window.__stat = document.querySelector('.stat-number')")
        pg.get_by_role("button", name="Replay the reveal").click(); self.settle(pg, 300)
        self.assertEqual(alive(), [True, False], "the reveal replay must leave the count-up section alone")
        self.assertEqual(pg.evaluate("document.querySelectorAll('button').length && [...document.querySelectorAll('button')].filter(b => b.textContent.trim() === 'Replay').length"), 2)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_slow_normal_and_fast_reveals_look_finished_at_clearly_different_times(self, name, br):
        # A tall window so all three rows are in view at once and start together.
        ctx = br.new_context(viewport={"width": 1280, "height": 1900}, reduced_motion="no-preference"); self.addCleanup(ctx.close)
        pg = ctx.new_page(); pg.goto(URL + "/motion"); pg.wait_for_selector("main h1"); pg.wait_for_timeout(2500)
        pg.get_by_role("button", name="Replay the reveal").click()
        done = pg.evaluate("""() => new Promise(resolve => {
            const t0 = performance.now(), done = {};
            (function tick() {
              [...document.querySelectorAll('.reveal-row')].forEach((row, i) => {
                const last = row.querySelectorAll('.reveal')[2];
                if (last && !(i in done) && parseFloat(getComputedStyle(last).opacity) >= 0.9) done[i] = Math.round(performance.now() - t0);
              });
              if (Object.keys(done).length === 3 || performance.now() - t0 > 4000) resolve(done); else requestAnimationFrame(tick);
            })();
        })""")
        slow, normal, fast = (done.get(str(i)) for i in range(3))
        self.assertTrue(all(v is not None for v in (slow, normal, fast)), f"{name}: a row never finished: {done}")
        self.assertGreaterEqual(normal - fast, 150, f"{name}: fast looked done at {fast}ms and normal at {normal}ms")
        self.assertGreaterEqual(slow - normal, 400, f"{name}: normal looked done at {normal}ms and slow at {slow}ms")
        print(f"  {name}: fast {fast}ms, normal {normal}ms, slow {slow}ms to reach 90% on the last card")


class Palettes(BrowserCase):
    # The first frame the browser paints. Until the app and the font gate let the content show, a reader sees only the
    # page background, so the stored theme and palette must already be applied by then, not after the app starts.
    SAMPLER = """
      window.__first = null;
      requestAnimationFrame(() => {
        const root = document.documentElement, s = getComputedStyle(root);
        window.__first = { palette: root.dataset.palette || null, theme: root.dataset.theme || null,
                           accent: s.getPropertyValue('--color-accent').trim(), bg: s.getPropertyValue('--color-bg').trim() };
      });"""

    def visit(self, br, stored, scheme="light"):
        ctx = br.new_context(viewport={"width": 1280, "height": 900}, color_scheme=scheme, reduced_motion="reduce"); self.addCleanup(ctx.close)
        pg = ctx.new_page()
        seed = "".join(f"localStorage.setItem({k!r}, {v!r});" for k, v in stored.items())
        pg.add_init_script("try {" + seed + "} catch (e) {}" + self.SAMPLER)
        pg.goto(URL + "/foundations"); pg.wait_for_selector("main h1"); pg.wait_for_timeout(1500)
        root = pg.evaluate("(() => { const r = document.documentElement, s = getComputedStyle(r); return { palette: r.dataset.palette, theme: r.dataset.theme, accent: s.getPropertyValue('--color-accent').trim() } })()")
        return pg.evaluate("window.__first"), root

    @per_browser
    def test_a_stored_palette_and_theme_are_applied_from_the_first_visible_frame(self, name, br):
        first, settled = self.visit(br, {"atelier-palette": "ocean-glass", "atelier-theme": "dark"})
        self.assertEqual(first["palette"], "ocean-glass"); self.assertEqual(first["theme"], "dark")
        self.assertEqual((first["accent"], first["bg"]), ("#4a9bff", "#08121b"), "Ocean Glass dark")
        self.assertEqual((settled["palette"], settled["theme"], settled["accent"]), ("ocean-glass", "dark", "#4a9bff"), "and it stays that way after the app starts")
        first, settled = self.visit(br, {"atelier-palette": "plum-dusk", "atelier-theme": "light"})
        self.assertEqual((first["accent"], settled["accent"]), ("#8b2fc9", "#8b2fc9"), "Plum Dusk light")

    @per_browser
    def test_the_default_is_emerald_lab_and_an_unknown_stored_palette_falls_back_to_it(self, name, br):
        first, settled = self.visit(br, {})
        self.assertEqual((first["accent"], settled["accent"], settled["palette"]), ("#0fb58a", "#0fb58a", "emerald-lab"))
        first, settled = self.visit(br, {"atelier-palette": "neon"})
        self.assertEqual((first["accent"], settled["accent"], settled["palette"]), ("#0fb58a", "#0fb58a", "emerald-lab"), "an unknown name is ignored")

    @per_browser
    def test_a_stored_system_theme_follows_the_operating_system_from_the_first_frame(self, name, br):
        first, settled = self.visit(br, {"atelier-theme": "system"}, scheme="dark")
        self.assertEqual((first["theme"], settled["theme"]), ("dark", "dark"))
        first, settled = self.visit(br, {}, scheme="dark")
        self.assertEqual(first["theme"], "dark", "no stored choice also follows the system")

    @per_browser
    def test_every_palette_applies_in_both_themes_with_its_own_colours(self, name, br):
        expected = {"olive-mist": ("#667713", "#a6bd3a"), "ember-night": ("#f2c200", "#ffd400"), "meadow-cream": ("#1fc45a", "#3fdc7a"),
                    "emerald-lab": ("#0fb58a", "#2fe0b0"), "ink-and-coral": ("#d63a1c", "#ff7a5e"), "ocean-glass": ("#1766d9", "#4a9bff"),
                    "plum-dusk": ("#8b2fc9", "#c26bff")}
        for slug, (light, dark) in expected.items():
            for theme, accent in (("light", light), ("dark", dark)):
                first, settled = self.visit(br, {"atelier-palette": slug, "atelier-theme": theme})
                self.assertEqual((first["accent"], settled["accent"]), (accent, accent), f"{slug} {theme}")


class PalettePicker(BrowserCase):
    ACCENT = {"olive-mist": "#667713", "ember-night": "#f2c200", "meadow-cream": "#1fc45a", "emerald-lab": "#0fb58a",
              "ink-and-coral": "#d63a1c", "ocean-glass": "#1766d9", "plum-dusk": "#8b2fc9"}
    ROOT = "(() => { const r = document.documentElement, s = getComputedStyle(r); return [r.dataset.palette, s.getPropertyValue('--color-accent').trim(), localStorage.getItem('atelier-palette')] })()"

    @per_browser
    def test_choosing_a_palette_by_mouse_changes_the_page_and_survives_a_reload(self, name, br):
        pg = self.open(br, "/elements")
        self.assertEqual(pg.evaluate(self.ROOT)[0], "emerald-lab")
        pg.locator("#palette-picker").click(); self.settle(pg, 300)
        self.assertEqual(pg.locator("#palette-picker-list [role=option]").count(), 7)
        pg.locator("#palette-picker-list [role=option]", has_text="Ocean Glass").click(); self.settle(pg, 400)
        self.assertEqual(pg.evaluate(self.ROOT), ["ocean-glass", self.ACCENT["ocean-glass"], "ocean-glass"], "applied and remembered")
        swatch = pg.evaluate("getComputedStyle(document.querySelector('.palette-swatch')).backgroundColor")
        accent = pg.evaluate("(() => { const p = document.createElement('i'); p.style.color = 'var(--color-accent)'; document.body.appendChild(p); const c = getComputedStyle(p).color; p.remove(); return c })()")
        self.assertEqual(swatch, accent, "the swatch shows the current accent")
        pg.reload(); pg.wait_for_selector("main h1"); self.settle(pg, 800)
        self.assertEqual(pg.evaluate(self.ROOT), ["ocean-glass", self.ACCENT["ocean-glass"], "ocean-glass"], "still chosen after a reload")
        self.assertEqual(pg.locator("#palette-picker").get_attribute("aria-label"), "Palette")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_choosing_a_palette_by_keyboard_works_and_the_choice_is_independent_of_the_theme(self, name, br):
        pg = self.open(br, "/elements")
        pg.locator("#palette-picker").focus(); pg.keyboard.press("End"); pg.keyboard.press("Enter"); self.settle(pg, 300)
        self.assertEqual(pg.evaluate(self.ROOT)[:2], ["plum-dusk", self.ACCENT["plum-dusk"]], "End then Enter picks the last palette")
        pg.keyboard.press("Enter"); pg.keyboard.press("Home"); pg.keyboard.press("Enter"); self.settle(pg, 300)
        self.assertEqual(pg.evaluate(self.ROOT)[:2], ["olive-mist", self.ACCENT["olive-mist"]])
        pg.locator(".theme-toggle").click(); self.settle(pg, 500)   # switching to dark keeps the palette
        self.assertEqual(pg.evaluate("[document.documentElement.dataset.palette, document.documentElement.dataset.theme]"), ["olive-mist", "dark"])
        self.assertEqual(pg.evaluate("getComputedStyle(document.documentElement).getPropertyValue('--color-accent').trim()"), "#a6bd3a", "Olive Mist dark")

    @per_browser
    def test_the_header_never_overflows_or_overlaps_from_320_to_1280(self, name, br):
        for width in (320, 390, 600, 767, 768, 800, 1023, 1024, 1280):
            ctx = br.new_context(viewport={"width": width, "height": 800}, reduced_motion="reduce"); self.addCleanup(ctx.close)
            pg = ctx.new_page(); pg.goto(URL + "/elements"); pg.wait_for_selector("main h1"); pg.wait_for_timeout(700)
            info = pg.evaluate("""() => {
              const vis = e => { const r = e.getBoundingClientRect(), s = getComputedStyle(e); return r.width > 2 && r.height > 2 && s.visibility !== 'hidden' && s.display !== 'none' };
              const parts = [...document.querySelectorAll('.nav-brand a, .nav-toggle, .palette-picker .dropdown-button, .theme-toggle, .nav-list a')].filter(vis)
                .map(e => { const r = e.getBoundingClientRect(); return { n: (e.id || e.className || e.tagName).toString().split(' ')[0], l: r.left, r: r.right, t: r.top, b: r.bottom } });
              const overlaps = [];
              for (let i = 0; i < parts.length; i++) for (let j = i + 1; j < parts.length; j++) { const a = parts[i], b = parts[j];
                if (a.l < b.r - 1 && b.l < a.r - 1 && a.t < b.b - 1 && b.t < a.b - 1) overlaps.push(a.n + ' x ' + b.n) }
              return { overflow: document.documentElement.scrollWidth - innerWidth, off: parts.filter(p => p.r > innerWidth + 0.5 || p.l < -0.5).map(p => p.n), overlaps,
                       height: Math.round(document.querySelector('.nav').getBoundingClientRect().height) } }""")
            self.assertEqual((info["overflow"] <= 0, info["off"], info["overlaps"]), (True, [], []), f"{name} {width}px: {info}")

    @per_browser
    def test_on_a_phone_the_open_palette_list_is_a_sheet_at_the_bottom_of_the_screen_not_pinned_to_the_header(self, name, br):
        # A position: fixed child is placed against the nearest ancestor with a backdrop-filter, filter or transform,
        # so a blur on the header put this sheet at the top of the page, cut off above the screen.
        for width, height in ((390, 760), (320, 640)):
            ctx = br.new_context(viewport={"width": width, "height": height}, has_touch=True, reduced_motion="reduce"); self.addCleanup(ctx.close)
            pg = ctx.new_page(); pg.goto(URL + "/elements"); pg.wait_for_selector("main h1"); pg.wait_for_timeout(800)
            pg.locator("#palette-picker").tap(); self.settle(pg, 400)
            r = pg.evaluate("(() => { const l = document.querySelector('#palette-picker-list').getBoundingClientRect(); return [l.top, l.bottom, innerHeight] })()")
            self.assertGreaterEqual(r[0], 0, f"{width}px: the sheet runs off the top of the screen: {r}")
            self.assertLessEqual(r[1], r[2], f"{width}px: {r}")
            self.assertGreater(r[1], r[2] - 40, f"{width}px: it sits at the bottom edge: {r}")
            pg.locator("#palette-picker-list [role=option]", has_text="Plum Dusk").tap(); self.settle(pg, 400)
            self.assertEqual(pg.evaluate("document.documentElement.dataset.palette"), "plum-dusk")

    @per_browser
    def test_nothing_touches_by_accident_in_other_palettes(self, name, br):
        for slug, scheme in (("ink-and-coral", "dark"), ("ember-night", "light")):
            ctx = br.new_context(viewport={"width": 1280, "height": 900}, color_scheme=scheme, reduced_motion="reduce"); self.addCleanup(ctx.close)
            for path in Layout.PAGES:
                pg = ctx.new_page(); pg.add_init_script(f"localStorage.setItem('atelier-palette','{slug}')")
                pg.goto(URL + path); pg.wait_for_selector("main h1"); pg.wait_for_timeout(900)
                self.assertEqual(pg.evaluate(Layout.TOUCHING_JS), [], f"{name} {slug} {path}")
                pg.close()

    CONTRAST_AUDIT = """() => {
      const nums = c => c.match(/-?[\\d.]+(?:e-?\\d+)?/g).map(Number);
      const parse = c => { const m = nums(c); return c.startsWith('color(') ? [m[0] * 255, m[1] * 255, m[2] * 255, m.length > 3 ? m[3] : 1] : [m[0], m[1], m[2], m.length > 3 ? m[3] : 1] };
      const over = (f, b) => { const a = f[3]; return [0, 1, 2].map(i => f[i] * a + b[i] * (1 - a)).concat([1]) };
      const lin = v => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4 };
      const lum = c => 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2]);
      const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05) };
      const out = [];
      const root = parse(getComputedStyle(document.body).backgroundColor);
      for (const el of document.querySelectorAll('main *, .nav *, .footer *')) {
        const own = [...el.childNodes].some(n => n.nodeType === 3 && n.textContent.trim());
        if (!own) continue;
        const r = el.getBoundingClientRect(), cs = getComputedStyle(el);
        if (r.width < 2 || r.height < 2 || cs.visibility === 'hidden' || el.closest('[aria-hidden=true], .sr-only, :disabled, [aria-disabled=true], .dropdown-list, dialog:not([open])')) continue;
        if (parseFloat(cs.opacity) < 0.95) continue;
        let bg = [255, 255, 255, 1];
        const chain = []; for (let e = el; e; e = e.parentElement) chain.unshift(e);
        let base = root.slice(); for (const e of chain) { const c = parse(getComputedStyle(e).backgroundColor); if (c[3] > 0) base = over(c, base) }
        const fg = over(parse(cs.color), base);
        const size = parseFloat(cs.fontSize), bold = parseInt(cs.fontWeight) >= 700;
        const need = (size >= 24 || (size >= 18.66 && bold)) ? 3 : 4.5;
        const got = ratio(fg, base);
        if (got < need) out.push([(el.className && el.className.toString().split(' ')[0]) || el.tagName.toLowerCase(), el.textContent.trim().slice(0, 24), +got.toFixed(2), need]);
      }
      return out }"""

    def test_rendered_text_has_enough_contrast_in_every_palette_and_theme(self):
        # The contrast test on the CSS values cannot see text drawn over a surface, a gradient or a filled card.
        br = BROWSERS["chromium"]
        for slug in PalettePicker.ACCENT:
            for scheme in ("light", "dark"):
                ctx = br.new_context(viewport={"width": 1280, "height": 900}, color_scheme=scheme, reduced_motion="reduce"); self.addCleanup(ctx.close)
                for path in ("/", "/elements", "/widgets", "/foundations"):
                    pg = ctx.new_page(); pg.add_init_script(f"localStorage.setItem('atelier-palette','{slug}')")
                    pg.goto(URL + path); pg.wait_for_selector("main h1"); pg.wait_for_timeout(900)
                    self.assertEqual(pg.evaluate(self.CONTRAST_AUDIT), [], f"{slug} {scheme} {path}")
                    pg.close()


class Layout(BrowserCase):
    PAGES = ["/", "/foundations", "/motion", "/hover", "/widgets", "/elements"]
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
    def test_the_first_frame_with_content_is_already_styled(self, name, br):
        # The stylesheets used to be added by the app after it started, so the first frames were unstyled and
        # the nav jumped from about 65px to 6px as the CSS arrived. Sample every frame and compare the first
        # one that has content with the settled page.
        sampler = """
          window.__frames = []; const t0 = performance.now();
          const top = e => { let y = 0; for (; e; e = e.offsetParent) y += e.offsetTop; return y };   // layout position, not the slide-in animation
          const snap = () => { const n = document.querySelector('.nav'), h = document.querySelector('main h1');
            if (!n || !h || getComputedStyle(h).visibility === 'hidden') return null;   // only frames the reader can see
            const r = e => { const b = e.getBoundingClientRect(); return [Math.round(b.left), top(e), Math.round(b.width), Math.round(b.height)] };
            return { nav: r(n), h1: r(h), font: getComputedStyle(h).fontFamily.slice(0, 14), pos: getComputedStyle(n).position, links: [...document.querySelectorAll('link[rel=stylesheet]')].map(l => l.href.split('/').pop().split('-dxh')[0]) } };
          (function tick() { const f = snap(); if (f) window.__frames.push(f);
            if (performance.now() - t0 < 2500) requestAnimationFrame(tick); })();"""
        for path in ("/", "/foundations"):
            ctx = br.new_context(viewport={"width": 1280, "height": 900}, reduced_motion="reduce"); self.addCleanup(ctx.close)
            pg = ctx.new_page(); pg.add_init_script(sampler)
            pg.goto(URL + path); pg.wait_for_selector("main h1"); pg.wait_for_timeout(2800)
            frames = pg.evaluate("window.__frames")
            self.assertTrue(frames, f"{path}: the page never showed content")
            first, last = frames[0], frames[-1]
            self.assertEqual(first["links"][:4], ["atelier-fonts", "atelier-palettes", "atelier-tokens", "atelier-ui"], f"{path}: the stylesheets must be linked in cascade order from the first frame: {first['links']}")
            self.assertEqual(first["pos"], "sticky", f"{path}: the first frame with content had no component styles: {first}")
            self.assertEqual([first["nav"][2:], first["h1"][2:]], [last["nav"][2:], last["h1"][2:]], f"{path}: sizes changed after first paint: {first} -> {last}")
            self.assertEqual(first["font"], last["font"], f"{path}: the heading font changed after first paint")
            self.assertEqual(first["h1"][1], last["h1"][1], f"{path}: the heading moved after first paint: {first} -> {last}")

    @per_browser
    def test_the_current_nav_underline_is_there_from_the_first_styled_frame(self, name, br):
        # It used to be applied as a transition on load: it drew in, and in Firefox sat along the top edge first.
        sampler = """
          window.__nav = []; const t0 = performance.now();
          (function tick() {
            const a = document.querySelector('.nav-list a[aria-current="page"]');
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
