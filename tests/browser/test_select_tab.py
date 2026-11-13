"""Browser tests for Tab around a Select whose list is long enough to scroll (the ten-city demo on /elements/select).

A scrollable region is a Tab stop unless it says otherwise, and a closing list stays visible for its fade, so an
immediate Tab could land on the list instead of the next control. Tab must always go from the City button to the
next enabled control (the toolbar's Sort by: Region is disabled), whether the list was just closed, just picked
from, or is still open. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_select_tab.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

FOCUSED = "(() => { const a = document.activeElement; return a.getAttribute('aria-label') || a.id || a.tagName })()"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class SelectTab(harness.BrowserCase):
    def city(self, browser):
        pg = self.open(browser, "/elements/select")
        pg.wait_for_selector("#city")
        pg.wait_for_timeout(900)
        pg.locator("#city").focus()
        return pg

    def open_list(self, pg):
        pg.keyboard.press("ArrowDown"); pg.wait_for_timeout(300)
        self.assertEqual(pg.locator("#city").get_attribute("aria-expanded"), "true")
        scrolls = pg.evaluate("(() => { const l = document.querySelector('#city-list'); return l.scrollHeight > l.clientHeight })()")
        self.assertTrue(scrolls, "the city list is long enough to scroll, which is what makes it a Tab stop")

    def assert_moved_on(self, pg, why):
        self.assertEqual(pg.evaluate(FOCUSED), "Sort by", why)
        self.assertEqual(pg.locator("#city").get_attribute("aria-expanded"), "false", why)
        self.assertEqual(pg.errs, [], why)

    @per_browser
    def test_tab_straight_after_escape_goes_to_the_next_control(self, name, browser):
        pg = self.city(browser); self.open_list(pg)
        pg.keyboard.press("Escape"); pg.keyboard.press("Tab")
        self.assert_moved_on(pg, f"{name}: Tab straight after Escape")

    @per_browser
    def test_tab_straight_after_a_pick_goes_to_the_next_control(self, name, browser):
        pg = self.city(browser); self.open_list(pg)
        pg.keyboard.press("ArrowDown"); pg.keyboard.press("Enter"); pg.keyboard.press("Tab")
        self.assert_moved_on(pg, f"{name}: Tab straight after Enter")
        pg.locator("#city").focus(); pg.locator("#city").click(); pg.wait_for_timeout(300)
        pg.locator("#city-list [role=option]").nth(3).click(); pg.keyboard.press("Tab")
        self.assert_moved_on(pg, f"{name}: Tab straight after a click on an option")

    @per_browser
    def test_tab_with_the_list_open_closes_it_and_moves_on(self, name, browser):
        pg = self.city(browser); self.open_list(pg)
        pg.keyboard.press("Tab")
        self.assert_moved_on(pg, f"{name}: Tab with the list open")
        pg.wait_for_timeout(300)
        self.assertEqual(pg.evaluate(FOCUSED), "Sort by", f"{name}: focus did not move on to the list afterwards")

    @per_browser
    def test_the_list_takes_no_pointer_once_closed(self, name, browser):
        pg = self.city(browser); self.open_list(pg)
        pg.keyboard.press("Escape")
        self.assertEqual(pg.evaluate("getComputedStyle(document.querySelector('#city-list')).pointerEvents"), "none",
                         f"{name}: a closing list cannot be clicked while it fades")


if __name__ == "__main__":
    unittest.main()
