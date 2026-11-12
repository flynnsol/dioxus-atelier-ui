"""Browser tests for Popover: a press outside closes it, Escape closes it and returns focus to its trigger, and it
reopens and closes again each time (the outside-press listener is installed afresh and removed on every close). In
Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_popover.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
Its scripts are shared with NavigationMenu (popover.rs: js_str, outside_press_script, focus_back_script).
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

PAGE = "/elements/popover"
WRAP = "#share-popover"
TRIGGER = WRAP + "-trigger"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Popover(harness.BrowserCase):
    def away(self, pg):
        """An empty spot near the bottom right of the page, from the root element's client box (so never on a
        scrollbar), checked to be outside the popover."""
        x, y = pg.evaluate("() => [document.documentElement.clientWidth - 4, document.documentElement.clientHeight - 4]")
        self.assertFalse(pg.evaluate("([x, y, sel]) => document.querySelector(sel).contains(document.elementFromPoint(x, y))", [x, y, WRAP]))
        return x, y

    def state(self, pg, want):
        expect(pg.locator(WRAP)).to_have_attribute("data-state", want)
        expect(pg.locator(TRIGGER)).to_have_attribute("aria-expanded", "true" if want == "open" else "false")

    @per_browser
    def test_a_press_outside_closes_it_every_time_it_reopens(self, name, br):
        pg = self.open(br, PAGE)
        for round in range(3):
            with self.subTest(round=round):
                pg.click(TRIGGER)
                self.state(pg, "open")
                expect(pg.locator(WRAP)).to_have_attribute("data-listening", "1")   # the outside-press listener is in
                pg.mouse.click(*self.away(pg))
                self.state(pg, "closed")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_press_inside_keeps_it_open(self, name, br):
        pg = self.open(br, PAGE)
        pg.click(TRIGGER)
        self.state(pg, "open")
        pg.click(WRAP + "-panel p")
        self.state(pg, "open")

    @per_browser
    def test_escape_closes_it_and_returns_focus_to_the_trigger_twice(self, name, br):
        pg = self.open(br, PAGE)
        for round in range(2):
            with self.subTest(round=round):
                pg.click(TRIGGER)
                self.state(pg, "open")
                expect(pg.locator(WRAP + "-panel button").first).to_be_focused()   # focus moved in on opening
                pg.keyboard.press("Escape")
                self.state(pg, "closed")
                expect(pg.locator(TRIGGER)).to_be_focused()
        self.assertEqual(pg.errs, [])


if __name__ == "__main__":
    unittest.main()
