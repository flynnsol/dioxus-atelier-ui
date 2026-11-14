"""Browser tests for RadioGroup's arrow keys after its options change order (the Size demo on /elements/radio-group).

Each radio's focus target is kept by option value, so once the "Move the first size to the end" button has
reordered the options, an arrow key still checks the next radio in the order shown and moves focus to that same
radio, not to whichever radio was mounted at that index. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_radio_group.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

ORDER = "[...document.querySelectorAll('#size [role=radio]')].map(r => r.textContent.trim())"
CHECKED = "document.querySelector('#size [aria-checked=true]')?.textContent.trim()"
FOCUSED = "document.activeElement.textContent.trim()"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class RadioGroupOrder(harness.BrowserCase):
    def sizes(self, browser):
        pg = self.open(browser, "/elements/radio-group")
        pg.wait_for_selector("#size [role=radio]")
        pg.wait_for_timeout(600)
        return pg

    def press(self, pg, key, expect, why):
        pg.keyboard.press(key); pg.wait_for_timeout(200)
        self.assertEqual(pg.evaluate(CHECKED), expect, f"{why}: checked")
        self.assertEqual(pg.evaluate(FOCUSED), expect, f"{why}: focused")

    @per_browser
    def test_arrows_follow_the_order_shown_before_any_reorder(self, name, browser):
        pg = self.sizes(browser)
        self.assertEqual(pg.evaluate(ORDER), ["Small", "Medium", "Large"])
        pg.locator("#size [aria-checked=true]").focus()
        self.press(pg, "ArrowDown", "Large", f"{name}: Medium to Large")
        self.press(pg, "ArrowDown", "Small", f"{name}: wraps to Small")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_arrows_move_by_value_after_the_options_are_reordered(self, name, browser):
        pg = self.sizes(browser)
        pg.locator("#rotate-sizes").click(); pg.wait_for_timeout(200)
        self.assertEqual(pg.evaluate(ORDER), ["Medium", "Large", "Small"])
        pg.locator("#size [aria-checked=true]").focus()
        self.press(pg, "ArrowDown", "Large", f"{name}: Medium to Large in the new order")
        self.press(pg, "ArrowDown", "Small", f"{name}: Large to Small in the new order")
        self.press(pg, "ArrowDown", "Medium", f"{name}: wraps to Medium, now first")
        self.press(pg, "ArrowUp", "Small", f"{name}: back to Small, now last")
        self.press(pg, "Home", "Medium", f"{name}: Home is the first shown")
        self.press(pg, "End", "Small", f"{name}: End is the last shown")
        pg.locator("#rotate-sizes").click(); pg.wait_for_timeout(200)
        self.assertEqual(pg.evaluate(ORDER), ["Large", "Small", "Medium"])
        pg.locator("#size [aria-checked=true]").focus()
        self.press(pg, "ArrowDown", "Medium", f"{name}: Small to Medium after a second reorder")
        self.press(pg, "ArrowDown", "Large", f"{name}: wraps to Large, now first")
        self.assertEqual(pg.errs, [], name)


if __name__ == "__main__":
    unittest.main()
