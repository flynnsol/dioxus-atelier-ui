"""Browser tests for controlled text controls whose value is changed from code after the user has typed.

A textarea's text content is only its default value: once the user types, changing the text no longer changes
what the box shows. Textarea binds `value` as a property too, so the Clear button on /elements/textarea empties
the Message box after typing, and typing again starts from empty. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_text_controls.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

BOX = "document.querySelector('#message').value"
COUNT = "document.querySelector('#message-count').textContent"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class TextControls(harness.BrowserCase):
    @per_browser
    def test_clearing_a_textarea_from_code_after_typing_empties_the_box(self, name, browser):
        pg = self.open(browser, "/elements/textarea")
        pg.wait_for_selector("#message")
        pg.wait_for_timeout(600)
        pg.locator("#message").click()
        pg.keyboard.type("Hello there"); pg.wait_for_timeout(200)
        self.assertEqual(pg.evaluate(BOX), "Hello there", name)
        self.assertEqual(pg.evaluate(COUNT), "11 of 280 characters", name)
        pg.locator("#message-clear").click(); pg.wait_for_timeout(200)
        self.assertEqual(pg.evaluate(COUNT), "0 of 280 characters", f"{name}: the signal is empty")
        self.assertEqual(pg.evaluate(BOX), "", f"{name}: the box shows the cleared value")
        pg.locator("#message").click()
        pg.keyboard.type("Hi"); pg.wait_for_timeout(200)
        self.assertEqual(pg.evaluate(BOX), "Hi", f"{name}: typing again starts from empty")
        self.assertEqual(pg.evaluate(COUNT), "2 of 280 characters", name)
        self.assertEqual(pg.errs, [], name)


if __name__ == "__main__":
    unittest.main()
