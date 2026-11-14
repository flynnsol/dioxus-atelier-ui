"""Browser tests for Sidebar (DAU-83): the sticky column and its rail from 48rem, the keyboard, choosing an item, and
the phone menu with Escape and focus return, in Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_sidebar.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
Every check polls (expect or wait_for_function) rather than sleeping, and each test starts once the sidebar has set
data-ready, that is once its event handlers are live.
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

PAGE = "/elements/sidebar"
NAV = "#docs-sidebar"
ITEMS = ("Install", "Theming", "Layout", "Forms", "Motion", "Accessibility")
ITEM = NAV + "-item-{}"
ACTIVE_ID = "() => document.activeElement && document.activeElement.id"
EXTENT_JS = """() => {
  const clipped = e => { for (let p = e.parentElement; p && p !== document.body; p = p.parentElement) if (getComputedStyle(p).overflowX !== 'visible') return true; return false };
  let right = document.documentElement.scrollWidth;
  for (const e of document.querySelectorAll('body *')) { const r = e.getBoundingClientRect(); if (r.width > 0 && r.right > right && !clipped(e)) right = r.right }
  return Math.round(right) }"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Sidebar(harness.BrowserCase):
    REDUCED = "reduce"

    def sidebar(self, br, width=1280, height=900, reduced=None, path=PAGE, nav=NAV):
        """The demo page, once the sidebar is live."""
        pg = self.open(br, path, width=width, height=height, reduced=reduced)
        pg.wait_for_selector(nav + "[data-ready]", state="attached")
        return pg

    def focused(self, pg, wanted, what):
        pg.wait_for_function("id => document.activeElement && document.activeElement.id === id", arg=wanted, timeout=3000)
        self.assertEqual(pg.evaluate(ACTIVE_ID), wanted, what)

    @per_browser
    def test_from_48rem_it_is_a_sticky_column_below_the_header_with_44px_items_and_no_menu_button(self, name, br):
        pg = self.sidebar(br)
        nav = pg.locator(NAV)
        expect(pg.locator(NAV + "-toggle")).to_be_hidden()
        expect(pg.locator(NAV + "-panel")).to_be_visible()
        expect(nav).to_have_css("position", "sticky")
        expect(nav).to_have_css("overflow-y", "auto")
        header = pg.evaluate("() => document.querySelector('header.nav').getBoundingClientRect().height")
        self.assertAlmostEqual(float(nav.evaluate("e => parseFloat(getComputedStyle(e).top)")), header, delta=2, msg=name)
        for i in range(len(ITEMS)):
            self.assertGreaterEqual(pg.locator(ITEM.format(i)).bounding_box()["height"], 44, f"{name} item {i}")
        expect(nav.locator('[aria-current="page"]')).to_have_count(1)
        expect(pg.locator(ITEM.format(0))).to_have_attribute("aria-current", "page")

    @per_browser
    def test_up_down_home_and_end_move_between_items_and_stop_at_the_ends(self, name, br):
        pg = self.sidebar(br)
        pg.focus(ITEM.format(0))
        pg.keyboard.press("ArrowUp")
        self.focused(pg, ITEM.format(0)[1:], f"{name}: the first item stays")
        pg.keyboard.press("ArrowDown")
        self.focused(pg, ITEM.format(1)[1:], f"{name}: down")
        pg.keyboard.press("End")
        self.focused(pg, ITEM.format(len(ITEMS) - 1)[1:], f"{name}: End, across the sections")
        pg.keyboard.press("ArrowDown")
        self.focused(pg, ITEM.format(len(ITEMS) - 1)[1:], f"{name}: the last item stays")
        pg.keyboard.press("Home")
        self.focused(pg, ITEM.format(0)[1:], f"{name}: Home")
        self.assertEqual(pg.evaluate("() => scrollY"), 0, f"{name}: the keys do not scroll the page")

    @per_browser
    def test_choosing_an_item_marks_it_current_without_leaving_the_page(self, name, br):
        pg = self.sidebar(br)
        pg.click(ITEM.format(4))
        expect(pg.locator(ITEM.format(4))).to_have_attribute("aria-current", "page")
        expect(pg.locator(NAV).locator('[aria-current="page"]')).to_have_count(1)
        expect(pg.locator(".sidebar-demo-title")).to_have_text("Motion")
        self.assertTrue(pg.url.endswith(PAGE), f"{name}: {pg.url}")
        pg.focus(ITEM.format(1)); pg.keyboard.press("Enter")
        expect(pg.locator(ITEM.format(1))).to_have_attribute("aria-current", "page")

    @per_browser
    def test_the_rail_shows_44px_icons_and_keeps_each_label_as_the_links_name(self, name, br):
        pg = self.sidebar(br)
        button = pg.locator(NAV + " .sidebar-nav-collapse")
        expect(button).to_have_accessible_name("Sidebar labels")
        expect(button).to_have_attribute("aria-expanded", "true")
        expect(button).to_have_attribute("aria-controls", NAV[1:] + "-panel")
        wide = pg.locator(NAV).bounding_box()["width"]
        button.click()
        expect(pg.locator(NAV)).to_have_class("sidebar-nav sidebar-nav--collapsed")
        expect(button).to_have_attribute("aria-expanded", "false")
        expect(button).to_have_accessible_name("Sidebar labels")
        box = pg.locator(ITEM.format(0)).bounding_box()
        self.assertEqual((round(box["width"]), round(box["height"])), (44, 44), name)
        self.assertLess(pg.locator(NAV).bounding_box()["width"], wide / 2, f"{name}: the rail is narrow")
        for item in ITEMS:
            expect(pg.locator(NAV).get_by_role("link", name=item, exact=True)).to_have_count(1)
        expect(pg.locator(NAV + " .sidebar-nav-label").first).to_have_css("position", "absolute")
        button.focus(); pg.keyboard.press("Enter")
        expect(pg.locator(NAV)).to_have_class("sidebar-nav")
        expect(button).to_have_attribute("aria-expanded", "true")

    @per_browser
    def test_in_the_rail_an_item_with_no_icon_shows_its_initial_and_keeps_its_name(self, name, br):
        pg = self.sidebar(br, path="/elements/sidebar-item", nav="#rail-sidebar")
        rail = pg.locator("#rail-sidebar")
        for label, letter in (("Clients", "C"), ("Receipts", "R")):
            link = rail.get_by_role("link", name=label, exact=True)
            expect(link).to_have_count(1)
            initial = link.locator(".sidebar-nav-initial")
            expect(initial).to_be_visible()
            expect(initial).to_have_text(letter)
            expect(initial).to_have_attribute("aria-hidden", "true")
            box = link.bounding_box()
            self.assertEqual((round(box["width"]), round(box["height"])), (44, 44), f"{name} {label}")
        # Outside the rail the initial is not shown.
        expect(pg.locator("#mail-sidebar .sidebar-nav-initial").first).to_be_hidden()

    @per_browser
    def test_keys_with_a_modifier_and_modified_clicks_are_left_to_the_browser(self, name, br):
        pg = self.sidebar(br)
        pg.evaluate("() => { window.__keys = []; addEventListener('keydown', (e) => __keys.push([e.key, e.altKey || e.shiftKey || e.ctrlKey, e.defaultPrevented])) }")
        pg.focus(ITEM.format(1))
        for key in ("Alt+ArrowDown", "Shift+End", "Control+Home"):
            pg.keyboard.press(key)
        pg.keyboard.press("ArrowDown")   # a real move after them, so a late reaction to them would show
        self.focused(pg, ITEM.format(2)[1:], f"{name}: only the plain key moved")
        presses = pg.evaluate("() => __keys.filter(([k]) => k !== 'Alt' && k !== 'Shift' && k !== 'Control')")
        self.assertEqual([p[2] for p in presses], [False, False, False, True], f"{name}: {presses}")
        # A Control click goes to the browser (a new tab), not to onnavigate: the current item stays.
        pg.click(ITEM.format(3), modifiers=["Control"])
        pg.click(ITEM.format(4))   # then a plain one, which onnavigate takes
        expect(pg.locator(ITEM.format(4))).to_have_attribute("aria-current", "page")
        expect(pg.locator(ITEM.format(3))).not_to_have_attribute("aria-current", "page")
        self.assertTrue(pg.url.endswith(PAGE), f"{name}: {pg.url}")

    @per_browser
    def test_from_48rem_escape_leaves_focus_on_the_item(self, name, br):
        # Opened on a phone, then the window grew past 48rem: the menu is still open, its button no longer shown.
        pg = self.sidebar(br, width=390, height=844)
        pg.click(NAV + "-toggle")
        expect(pg.locator(NAV + "-toggle")).to_have_attribute("aria-expanded", "true")
        pg.set_viewport_size({"width": 1280, "height": 900})
        expect(pg.locator(NAV + "-toggle")).to_be_hidden()
        pg.focus(ITEM.format(2))
        pg.keyboard.press("Escape")
        expect(pg.locator(NAV + "-toggle")).to_have_attribute("aria-expanded", "false")
        pg.keyboard.press("ArrowDown")
        self.focused(pg, ITEM.format(3)[1:], f"{name}: focus was not sent to the hidden menu button")

    @per_browser
    def test_right_to_left_the_current_bar_and_the_rail_arrow_follow_the_direction(self, name, br):
        pg = self.sidebar(br)
        bar = "([sel, side]) => getComputedStyle(document.querySelector(sel), '::before')[side]"
        self.assertEqual(pg.evaluate(bar, [ITEM.format(0), "left"]), "0px", f"{name}: on the left, left to right")
        pg.evaluate("() => { document.documentElement.dir = 'rtl' }")
        self.assertEqual(pg.evaluate(bar, [ITEM.format(0), "right"]), "0px", f"{name}: on the right, right to left")
        expect(pg.locator(NAV + " .sidebar-nav-collapse-icon")).to_have_css("scale", "-1 1")

    def test_in_forced_colours_the_current_item_keeps_an_outline(self):
        pg = self.sidebar(harness.BROWSERS["chromium"])
        pg.emulate_media(forced_colors="active")
        self.assertTrue(pg.evaluate("() => matchMedia('(forced-colors: active)').matches"), "forced colours emulated")
        expect(pg.locator(ITEM.format(0))).to_have_css("outline-style", "solid")
        expect(pg.locator(ITEM.format(1))).to_have_css("outline-style", "none")

    @per_browser
    def test_on_a_phone_it_is_a_menu_that_escape_closes_with_focus_back_on_its_button(self, name, br):
        pg = self.sidebar(br, width=390, height=844)
        toggle, panel = pg.locator(NAV + "-toggle"), pg.locator(NAV + "-panel")
        expect(toggle).to_be_visible()
        expect(toggle).to_have_attribute("aria-expanded", "false")
        expect(panel).to_have_css("display", "none")
        expect(pg.locator(NAV + " .sidebar-nav-collapse")).to_be_hidden()
        self.assertGreaterEqual(toggle.bounding_box()["height"], 44, name)
        toggle.click()
        expect(toggle).to_have_attribute("aria-expanded", "true")
        expect(panel).to_be_visible()
        pg.focus(ITEM.format(2))
        pg.keyboard.press("Escape")
        expect(toggle).to_have_attribute("aria-expanded", "false")
        expect(panel).to_be_hidden()
        self.focused(pg, NAV[1:] + "-toggle", f"{name}: Escape returns focus to the menu button")
        pg.keyboard.press("Enter")
        expect(panel).to_be_visible()
        pg.click(ITEM.format(3))
        expect(panel).to_be_hidden()
        expect(toggle).to_have_attribute("aria-expanded", "false")
        expect(pg.locator(ITEM.format(3))).to_have_attribute("aria-current", "page")

    @per_browser
    def test_no_sidebar_page_scrolls_sideways_on_a_phone_even_open(self, name, br):
        for path, nav in ((PAGE, NAV), ("/elements/sidebar-section", "#team-sidebar"), ("/elements/sidebar-item", "#rail-sidebar")):
            for width in (390, 320):
                pg = self.sidebar(br, width=width, height=780, path=path, nav=nav)
                pg.click(nav + "-toggle")
                expect(pg.locator(nav + "-panel")).to_be_visible()
                self.assertLessEqual(pg.evaluate(EXTENT_JS), width, f"{name} {path} at {width}px")

    @per_browser
    def test_reduced_motion_turns_the_chevron_and_tints_at_once(self, name, br):
        pg = self.sidebar(br, width=390, height=844, reduced="reduce")
        for sel in (NAV + " .sidebar-nav-chevron", ITEM.format(0)):
            expect(pg.locator(sel)).to_have_css("transition-duration", "0s")
        pg = self.sidebar(br, width=390, height=844, reduced="no-preference")
        self.assertNotEqual(pg.locator(NAV + " .sidebar-nav-chevron").evaluate("e => getComputedStyle(e).transitionDuration"), "0s", name)


if __name__ == "__main__":
    unittest.main(verbosity=2)
