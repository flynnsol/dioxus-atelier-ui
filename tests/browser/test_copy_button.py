"""Browser tests for CopyButton (DAU-112): a click or the keyboard copies the text, the button reads its copied words
with a tick for about two seconds and a polite status says so once, a failed copy says how to get the text, the
icon-only button is a named 44px square, and the demo fits a phone. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_copy_button.py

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

PAGE = "/elements/copy-button"
LINK = "https://atelier.example/invite/7f3k"
# Both ways to copy refuse: the clipboard rejects and execCommand reports false.
REFUSE = """Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: () => Promise.reject(new Error('no')) } });
document.execCommand = () => false;"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


def status(pg, button):
    """The polite status beside a copy button."""
    return pg.locator(button).locator("xpath=following-sibling::span[@role='status']")


class CopyButton(harness.BrowserCase):
    @per_browser
    def test_a_click_copies_confirms_announces_and_resets(self, name, br):
        pg = self.open(br, PAGE, clipboard=True)
        button = pg.locator("#copy-button-demo")
        expect(button).to_have_text("Copy link")
        expect(status(pg, "#copy-button-demo")).to_have_text("")
        button.click()
        expect(button).to_have_attribute("data-state", "copied")
        expect(button).to_have_text("Link copied")
        expect(status(pg, "#copy-button-demo")).to_have_text("Link copied")
        self.assertEqual(pg.evaluate("window.__copied"), LINK)
        expect(pg.locator("#copy-button-count")).to_have_text("Links copied: 1")
        expect(button).to_have_attribute("data-state", "idle", timeout=5000)
        expect(button).to_have_text("Copy link")
        expect(status(pg, "#copy-button-demo")).to_have_text("")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_enter_and_space_copy_and_the_icon_only_button_is_named(self, name, br):
        pg = self.open(br, PAGE, clipboard=True)
        icon = pg.locator("#copy-button-icon-demo")
        self.assertEqual(icon.get_attribute("aria-label"), "Copy API key")
        icon.focus()
        pg.keyboard.press("Enter")
        expect(icon).to_have_attribute("aria-label", "Copied")
        self.assertEqual(pg.evaluate("window.__copied"), "sk_test_4eC39HqLyjWDarjtT1zdp7dc")
        small = pg.locator("#copy-button-small-demo")
        small.focus()
        pg.keyboard.press("Space")
        expect(small).to_have_text("Copied")
        self.assertEqual(pg.evaluate("window.__copied"), "cargo add atelier-ui")
        box = icon.bounding_box()
        self.assertGreaterEqual(min(box["width"], box["height"]), 43.99, box)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_refused_copy_says_to_select_the_text(self, name, br):
        ctx = br.new_context(viewport={"width": 1280, "height": 900})
        self.addCleanup(ctx.close)
        ctx.add_init_script(REFUSE)
        pg = ctx.new_page()
        pg.goto(harness.url() + PAGE)
        pg.wait_for_selector("main h1")
        button = pg.locator("#copy-button-demo")
        button.click()
        expect(button).to_have_attribute("data-state", "failed")
        expect(button).to_have_text("Copy failed")
        expect(status(pg, "#copy-button-demo")).to_have_text("Copy failed: select the text")
        expect(pg.locator("#copy-button-count")).to_have_text("Links copied: 0")

    @per_browser
    def test_it_fits_a_phone_with_44px_buttons(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800, touch=True, clipboard=True)
            self.assert_demo_fits(pg, f"{name} {width}px")
            pg.locator("#copy-button-demo").tap()
            expect(pg.locator("#copy-button-demo")).to_have_text("Link copied")
            self.assert_demo_fits(pg, f"{name} {width}px copied")


if __name__ == "__main__":
    unittest.main()
