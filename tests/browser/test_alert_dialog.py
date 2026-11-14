"""Browser tests for AlertDialog (DAU-77): focus starts on the safe answer, Tab wraps inside it, a press on the
backdrop does nothing, Escape cancels and focus goes back to the opener, the action confirms, and on a phone it fits
the screen with 44px buttons. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_alert_dialog.py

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

PAGE = "/elements/alert-dialog"
DIALOG = "#delete-dialog"
OPENER = "#delete-project"
OUTCOME = "#alert-dialog-outcome"
IS_OPEN = "sel => document.querySelector(sel).open"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class AlertDialog(harness.BrowserCase):
    REDUCED = "reduce"

    def opened(self, br, width=1280, height=900, touch=False):
        pg = self.open(br, PAGE, width, height, touch=touch)
        pg.wait_for_selector(OPENER + "[data-dioxus-id]")   # its click listener is attached
        if touch:
            pg.tap(OPENER)
        else:
            pg.click(OPENER)
        pg.wait_for_function(IS_OPEN, arg=DIALOG)
        return pg

    def closed(self, pg):
        pg.wait_for_function("sel => !document.querySelector(sel).open", arg=DIALOG)

    @per_browser
    def test_focus_starts_on_the_safe_answer_and_tab_wraps_inside(self, name, br):
        pg = self.opened(br)
        dialog = pg.locator(DIALOG)
        expect(dialog).to_have_attribute("role", "alertdialog")
        self.assertEqual(pg.evaluate("sel => document.getElementById(document.querySelector(sel).getAttribute('aria-labelledby')).textContent", DIALOG), "Delete this project?")
        cancel, action = dialog.locator(".alert-dialog-cancel"), dialog.locator(".alert-dialog-action")
        expect(cancel).to_be_focused()
        expect(cancel).to_have_text("Keep project")
        pg.keyboard.press("Tab")
        expect(action).to_be_focused()
        pg.keyboard.press("Tab")
        expect(cancel).to_be_focused()   # wrapped from the last control to the first
        pg.keyboard.press("Shift+Tab")
        expect(action).to_be_focused()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_backdrop_does_nothing_and_escape_cancels_and_returns_focus(self, name, br):
        pg = self.opened(br)
        # A point beside the dialog box: the backdrop, whose clicks land on the dialog element itself.
        point = pg.evaluate("""sel => { const d = document.querySelector(sel), r = d.getBoundingClientRect(), p = [r.left / 2, (r.top + r.bottom) / 2];
          window.backdropClicks = 0; document.addEventListener('click', e => { if (e.target === d) window.backdropClicks++ }, true);
          return document.elementFromPoint(...p) === d ? p : null }""", DIALOG)
        self.assertTrue(point, "no backdrop beside the dialog")
        pg.mouse.click(*point)
        pg.wait_for_function("() => window.backdropClicks === 1")   # the click did reach the backdrop
        self.assertTrue(pg.evaluate(IS_OPEN, DIALOG), "a press outside must not dismiss it")
        self.assertEqual(pg.locator(OUTCOME).text_content(), "No answer yet.")
        pg.keyboard.press("Escape")
        self.closed(pg)
        expect(pg.locator(OUTCOME)).to_have_text("Kept the project.")
        expect(pg.locator(OPENER)).to_be_focused()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_close_the_browser_makes_on_its_own_is_the_safe_answer(self, name, br):
        pg = self.opened(br)
        pg.evaluate("sel => document.querySelector(sel).close()", DIALOG)
        self.closed(pg)
        expect(pg.locator(OUTCOME)).to_have_text("Kept the project.")   # oncancel ran, so open went back to false
        pg.click(OPENER)
        pg.wait_for_function(IS_OPEN, arg=DIALOG)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_action_confirms_and_the_plain_dialog_works_the_same(self, name, br):
        pg = self.opened(br)
        pg.click(DIALOG + " .alert-dialog-action")
        self.closed(pg)
        expect(pg.locator(OUTCOME)).to_have_text("Deleted the project.")
        pg.click("#sign-out")
        pg.wait_for_function(IS_OPEN, arg="#sign-out-dialog")
        expect(pg.locator("#sign-out-dialog .alert-dialog-cancel")).to_be_focused()
        pg.keyboard.press("Enter")   # Enter on the focused safe answer
        pg.wait_for_function("sel => !document.querySelector(sel).open", arg="#sign-out-dialog")
        expect(pg.locator(OUTCOME)).to_have_text("Stayed signed in.")
        expect(pg.locator("#sign-out")).to_be_focused()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_on_a_phone_it_fits_the_screen_with_44px_stacked_buttons(self, name, br):
        for width, height in ((390, 780), (320, 568)):
            with self.subTest(width=width):
                pg = self.opened(br, width, height, touch=True)
                box = pg.locator(DIALOG).bounding_box()
                self.assertTrue(box["x"] >= 0 and box["x"] + box["width"] <= width, f"{width}: {box}")
                self.assertTrue(box["y"] >= 0 and box["y"] + box["height"] <= height, f"{width}: {box}")
                cancel = pg.locator(DIALOG + " .alert-dialog-cancel").bounding_box()
                action = pg.locator(DIALOG + " .alert-dialog-action").bounding_box()
                for b in (cancel, action):
                    self.assertGreaterEqual(b["height"], 44)
                self.assertGreaterEqual(action["y"], cancel["y"] + cancel["height"], "stacked on a phone")
                self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width)
                self.assertEqual(pg.evaluate("sel => getComputedStyle(document.querySelector(sel)).transitionProperty", DIALOG), "none",
                                 "no fade or scale under reduced motion")
                self.assertEqual(pg.errs, [])


if __name__ == "__main__":
    unittest.main()
