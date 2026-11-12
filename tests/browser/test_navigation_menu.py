"""Browser tests for NavigationMenu (DAU-82): hover intent, click outside, Escape focus return, the keyboard, panels
that stay inside the viewport, and the phone fallback, in Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_navigation_menu.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
Why in a browser: hover timing, focus, outside presses, measured placement and the 48rem layout switch only exist
there. Every check polls (expect or wait_for_function) rather than sleeping, and each test starts once the menu has
set data-ready, that is once its event handlers are live.
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

PAGE = "/elements/navigation-menu"
MENU = "#site-menu"
TRIGGERS = (0, 1)   # item 2 is a plain link
CLOSE_MS = 300      # navigation_menu.rs: how long a hover-opened panel waits after the pointer leaves
ITEM = MENU + "-item-{}"
PANEL = MENU + "-panel-{}"
FOCUS_IN = "sel => !!document.querySelector(sel)?.contains(document.activeElement)"
EXTENT_JS = """() => {
  const clipped = e => { for (let p = e.parentElement; p && p !== document.body; p = p.parentElement) if (getComputedStyle(p).overflowX !== 'visible') return true; return false };
  let right = document.documentElement.scrollWidth;
  for (const e of document.querySelectorAll('body *')) { const r = e.getBoundingClientRect(); if (r.width > 0 && r.right > right && !clipped(e)) right = r.right }
  return Math.round(right) }"""
INSIDE_JS = """sel => { const r = document.querySelector(sel).getBoundingClientRect(), vw = document.documentElement.clientWidth;
  return r.width > 0 && r.left >= 0 && r.right <= vw && r.top >= 0 && r.bottom <= innerHeight }"""
RECT_JS = "sel => { const r = document.querySelector(sel).getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom, document.documentElement.clientWidth, innerHeight].map(Math.round) }"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class NavigationMenu(harness.BrowserCase):
    REDUCED = "reduce"

    def menu(self, br, width=1280, height=900, reduced=None):
        """The demo page, once the menu is live."""
        pg = self.open(br, PAGE, width=width, height=height, reduced=reduced)
        pg.wait_for_selector(MENU + "[data-ready]", state="attached")
        return pg

    def away(self, pg):
        """An empty spot near the bottom right of the page, from the root element's client box (so never on a
        scrollbar), checked to be outside the menu and its panels."""
        x, y = pg.evaluate("() => [document.documentElement.clientWidth - 4, document.documentElement.clientHeight - 4]")
        self.assertFalse(pg.evaluate("([x, y, sel]) => document.querySelector(sel).contains(document.elementFromPoint(x, y))", [x, y, MENU]))
        return x, y

    def assert_open(self, pg, which):
        """Panel `which` (or none) is open and every other trigger is closed, polling until it settles."""
        for i in TRIGGERS:
            expect(pg.locator(ITEM.format(i))).to_have_attribute("aria-expanded", "true" if i == which else "false")
            if i == which:
                expect(pg.locator(PANEL.format(i))).to_be_visible()
            else:
                expect(pg.locator(PANEL.format(i))).to_be_hidden()

    @per_browser
    def test_triggers_are_buttons_and_closed_panels_are_out_of_the_tab_order(self, name, br):
        pg = self.menu(br)
        trigger = pg.locator(ITEM.format(0))
        expect(trigger).to_have_js_property("tagName", "BUTTON")
        expect(trigger).to_have_attribute("aria-controls", "site-menu-panel-0")
        expect(pg.locator(PANEL.format(0))).to_have_css("display", "none")
        expect(pg.locator(PANEL.format(0))).to_have_css("visibility", "hidden")
        for i in (0, 1, 2):
            self.assertGreaterEqual(pg.locator(ITEM.format(i)).bounding_box()["height"], 44, i)
        trigger.focus()
        pg.keyboard.press("Tab")   # skips the closed panel's links
        expect(pg.locator(ITEM.format(1))).to_be_focused()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_hover_opens_after_a_rest_switches_between_triggers_and_closes_on_leaving(self, name, br):
        pg = self.menu(br)
        # Record every time trigger 0 opens, so a pass that does not rest can be shown to open nothing.
        pg.evaluate("""sel => { window.opened0 = 0; new MutationObserver(() => { if (document.querySelector(sel).getAttribute('aria-expanded') === 'true') window.opened0++ })
                          .observe(document.querySelector(sel), { attributes: true }) }""", ITEM.format(0))
        box0, box1 = (pg.locator(ITEM.format(i)).bounding_box() for i in TRIGGERS)
        pg.mouse.move(box0["x"] + 4, box0["y"] + box0["height"] / 2)
        pg.mouse.move(box1["x"] + box1["width"] / 2, box1["y"] + box1["height"] / 2)   # rest on trigger 1
        self.assert_open(pg, 1)
        self.assertEqual(pg.evaluate("() => window.opened0"), 0, "passing over trigger 0 opened it")
        pg.hover(ITEM.format(0))   # moving between triggers keeps a panel open, now trigger 0's
        self.assert_open(pg, 0)
        pg.mouse.move(*self.away(pg))
        self.assert_open(pg, None)

    @per_browser
    def test_a_click_opens_and_pins_and_a_press_outside_closes(self, name, br):
        pg = self.menu(br)
        pg.click(ITEM.format(0))
        self.assert_open(pg, 0)
        pg.mouse.move(*self.away(pg))   # pinned by the click: leaving does not close it
        # The one fixed wait. A pinned panel ignores the leave timer, and a timer that changes nothing leaves no trace to
        # wait for, so proving it stays open needs the close delay (CLOSE_MS, 300ms) to pass, with a margin.
        pg.wait_for_timeout(2 * CLOSE_MS)
        self.assert_open(pg, 0)
        expect(pg.locator(MENU)).to_have_attribute("data-listening", "1")   # the outside-press listener is in
        pg.mouse.click(*self.away(pg))
        self.assert_open(pg, None)
        pg.click(ITEM.format(0))
        pg.click(ITEM.format(1))   # only one panel is open
        self.assert_open(pg, 1)

    @per_browser
    def test_keys_open_into_the_panel_and_escape_returns_focus_to_the_trigger(self, name, br):
        pg = self.menu(br)
        for key in ("Enter", " ", "ArrowDown"):
            with self.subTest(key=key):
                pg.focus(ITEM.format(0))
                pg.keyboard.press(key)
                self.assert_open(pg, 0)
                expect(pg.locator(PANEL.format(0) + " a.navigation-link-card").first).to_be_focused()
                pg.keyboard.press("Escape")
                self.assert_open(pg, None)
                expect(pg.locator(ITEM.format(0))).to_be_focused()

    @per_browser
    def test_arrows_move_between_items_and_tabbing_out_closes(self, name, br):
        pg = self.menu(br)
        pg.focus(ITEM.format(0))
        for key, lands in (("ArrowRight", 1), ("ArrowRight", 2), ("ArrowRight", 0), ("ArrowLeft", 2), ("Home", 0), ("End", 2)):
            pg.keyboard.press(key)
            expect(pg.locator(ITEM.format(lands)), f"{key} lands on item {lands}").to_be_focused()
        pg.focus(ITEM.format(1))
        pg.keyboard.press("Enter")
        self.assert_open(pg, 1)
        expect(pg.locator(PANEL.format(1) + " a.navigation-link-card").first).to_be_focused()
        pg.keyboard.press("Tab")
        pg.keyboard.press("Tab")   # past the panel's last link, onto the next item
        expect(pg.locator(ITEM.format(2))).to_be_focused()
        self.assert_open(pg, None)

    @per_browser
    def test_every_panel_stays_inside_the_viewport(self, name, br):
        for width in (768, 960, 1280):
            pg = self.menu(br, width=width)
            for i in TRIGGERS:
                with self.subTest(width=width, panel=i):
                    pg.evaluate("sel => { const t = document.querySelector(sel); scrollBy(0, t.getBoundingClientRect().top - 120) }", ITEM.format(i))
                    pg.click(ITEM.format(i))
                    self.assert_open(pg, i)
                    try:
                        pg.wait_for_function(INSIDE_JS, arg=PANEL.format(i), timeout=3000)
                    except Exception:
                        self.fail(f"{name} {width}px panel {i} [left, top, right, bottom, viewport w, h]: {pg.evaluate(RECT_JS, PANEL.format(i))}")
                    pg.keyboard.press("Escape")
                    self.assert_open(pg, None)

    @per_browser
    def test_the_groups_and_featured_block_wrap_inside_the_panel(self, name, br):
        for width in (768, 1280):
            with self.subTest(width=width):
                pg = self.menu(br, width=width)
                pg.click(ITEM.format(0))
                self.assert_open(pg, 0)
                pg.wait_for_function("sel => { const p = document.querySelector(sel); return p.scrollWidth <= p.clientWidth }", arg=PANEL.format(0), timeout=3000)
                inside = pg.evaluate("""sel => { const p = document.querySelector(sel).getBoundingClientRect();
                    return [...document.querySelectorAll(sel + ' .navigation-menu-group, ' + sel + ' .navigation-menu-featured')]
                      .every(c => { const r = c.getBoundingClientRect(); return r.left >= p.left && r.right <= p.right }) }""", PANEL.format(0))
                self.assertTrue(inside, f"{width}px: a group or the featured block sticks out of the panel")

    @per_browser
    def test_on_a_phone_it_is_a_disclosure_list_with_the_same_links_and_keys(self, name, br):
        for width in (390, 320):
            with self.subTest(width=width):
                pg = self.menu(br, width=width, height=780)
                tops = [pg.locator(ITEM.format(i)).bounding_box()["y"] for i in (0, 1, 2)]
                self.assertTrue(tops[0] < tops[1] < tops[2], f"stacked: {tops}")
                pg.click(ITEM.format(0))
                self.assert_open(pg, 0)
                expect(pg.locator(PANEL.format(0))).to_have_css("position", "static")
                expect(pg.locator(PANEL.format(0) + " a.navigation-link-card")).to_have_count(4)
                self.assertLessEqual(pg.evaluate(EXTENT_JS), width, "no sideways scroll with the panel open")
                pg.click(ITEM.format(0))
                self.assert_open(pg, None)
                pg.focus(ITEM.format(1))
                pg.keyboard.press("ArrowDown")
                self.assert_open(pg, 1)
                expect(pg.locator(PANEL.format(1) + " a.navigation-link-card").first).to_be_focused()
                pg.keyboard.press("Escape")
                self.assert_open(pg, None)
                expect(pg.locator(ITEM.format(1))).to_be_focused()
                self.assertLessEqual(pg.evaluate(EXTENT_JS), width, "no sideways scroll when closed")

    @per_browser
    def test_reduced_motion_opens_with_no_transition_at_all(self, name, br):
        pg = self.menu(br, reduced="reduce")
        pg.click(ITEM.format(0))
        self.assert_open(pg, 0)
        panel = pg.locator(PANEL.format(0))
        expect(panel).to_have_css("transition-duration", "0s")
        expect(panel).to_have_css("opacity", "1")
        expect(panel).to_have_css("transform", "none")

    @per_browser
    def test_without_reduced_motion_the_panel_fades_in_and_ends_visible(self, name, br):
        pg = self.menu(br, reduced="no-preference")
        panel = pg.locator(PANEL.format(0))
        pg.click(ITEM.format(0))
        self.assert_open(pg, 0)
        self.assertGreater(pg.evaluate("sel => parseFloat(getComputedStyle(document.querySelector(sel)).transitionDuration)", PANEL.format(0)), 0)
        expect(panel).to_have_css("opacity", "1")
        expect(panel).to_have_css("transform", "none")


if __name__ == "__main__":
    unittest.main()
