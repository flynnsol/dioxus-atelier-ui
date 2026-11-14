"""Browser tests for Drawer focus (DAU-139): it shares Modal's dialog helpers (widgets/modal.rs: use_native_dialog,
trap_tab), so Tab on its last control wraps to the first and Shift+Tab on the first wraps to the last, and Escape
closes it and returns focus to the opener. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_drawer.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

PAGE = "/elements/drawer"
DIALOG = "dialog.drawer"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Drawer(harness.BrowserCase):
    REDUCED = "reduce"

    def opened(self, br):
        pg = self.open(br, PAGE)
        opener = pg.locator("button:has-text('From End')")
        expect(opener).to_be_visible()
        pg.wait_for_function("() => !!document.querySelector('dialog.drawer')")   # the dialog is mounted
        opener.click()
        pg.wait_for_function("() => document.querySelector('dialog.drawer').open")
        return pg, opener

    @per_browser
    def test_tab_wraps_at_both_ends_of_the_panel(self, name, br):
        pg, _ = self.opened(br)
        close, done = pg.locator(DIALOG + " .drawer-close"), pg.locator(DIALOG + " button:has-text('Done')")
        done.focus()
        pg.keyboard.press("Tab")
        expect(close).to_be_focused()   # wrapped from the last control to the first
        pg.keyboard.press("Shift+Tab")
        expect(done).to_be_focused()    # and back from the first to the last
        pg.keyboard.press("Tab")
        expect(close).to_be_focused()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_close_it_did_not_ask_for_is_reported_so_it_opens_again(self, name, br):
        pg, opener = self.opened(br)
        pg.evaluate("() => document.querySelector('dialog.drawer').close()")   # as a browser close request would
        pg.wait_for_function("() => !document.querySelector('dialog.drawer').open")
        opener.click()   # the owner heard about it, so open goes false then true again
        pg.wait_for_function("() => document.querySelector('dialog.drawer').open")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_escape_closes_it_and_focus_returns_to_the_opener(self, name, br):
        pg, opener = self.opened(br)
        pg.keyboard.press("Escape")
        pg.wait_for_function("() => !document.querySelector('dialog.drawer').open")
        expect(opener).to_be_focused()
        self.assertEqual(pg.errs, [])


if __name__ == "__main__":
    unittest.main()
