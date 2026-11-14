"""Browser tests for Field's maxlength and count (DAU-182): the native limit stops typing past it, the visible count
follows every key without being live, and the polite announcement speaks only on reaching 20 left and none left.
In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_field.py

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

NICK = "#nickname"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Field(harness.BrowserCase):
    @per_browser
    def test_the_count_follows_each_key_and_is_spoken_only_at_the_thresholds(self, name, br):
        pg = self.open(br, "/elements/field")
        pg.wait_for_selector(NICK + "[data-dioxus-id]")
        count = pg.locator("#nickname-count")
        spoken = count.locator("xpath=following-sibling::span[@aria-live='polite']")
        expect(count).to_have_text("24 characters left")
        self.assertIsNone(count.get_attribute("aria-live"), "the count changes at every key, so it is not live")
        pg.locator(NICK).click()
        pg.keyboard.type("Ada")
        expect(count).to_have_text("21 characters left")
        expect(spoken).to_have_text("")
        pg.keyboard.type("L")
        expect(count).to_have_text("20 characters left")
        expect(spoken).to_have_text("20 characters left")       # the first threshold
        pg.keyboard.type("ovelace")
        expect(count).to_have_text("13 characters left")
        expect(spoken).to_have_text("20 characters left")       # not again at every key
        pg.keyboard.type(" Countess of Lovelace")                # 32 characters, past the limit
        expect(pg.locator(NICK)).to_have_value("AdaLovelace Countess of ")   # the native maxlength stops at 24
        expect(count).to_have_text("No characters left")
        expect(spoken).to_have_text("No characters left")
        for _ in range(10):
            pg.keyboard.press("Backspace")
        expect(count).to_have_text("10 characters left")
        expect(spoken).to_have_text("")                          # moving away is not announced
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_announcement_waits_for_an_ime_composition_to_end(self, name, br):
        pg = self.open(br, "/elements/field")
        pg.wait_for_selector(NICK + "[data-dioxus-id]")
        count = pg.locator("#nickname-count")
        spoken = count.locator("xpath=following-sibling::span[@aria-live='polite']")
        pg.locator(NICK).click()
        pg.keyboard.type("Ada")
        # As an IME sends it: a composition around the text that crosses 20 left. Dispatched by hand, as Firefox's
        # driver wraps insert_text in a composition of its own that ends at once.
        pg.evaluate("""sel => { const i = document.querySelector(sel);
          i.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true }));
          i.value += 'L';
          i.dispatchEvent(new InputEvent('input', { bubbles: true, isComposing: true, data: 'L', inputType: 'insertCompositionText' })) }""", NICK)
        expect(count).to_have_text("20 characters left")       # the count still follows
        pg.wait_for_timeout(300)
        expect(spoken).to_have_text("")                          # but nothing is said mid-composition
        pg.evaluate("sel => document.querySelector(sel).dispatchEvent(new CompositionEvent('compositionend', { bubbles: true }))", NICK)
        expect(spoken).to_have_text("20 characters left")       # said once it ends
        self.assertEqual(pg.errs, [])


if __name__ == "__main__":
    unittest.main()
