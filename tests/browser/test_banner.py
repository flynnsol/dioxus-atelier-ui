"""Browser tests for Banner (DAU-122): a named region with a live message, a 44px dismiss button that the keyboard
presses and that hides the banner only because the demo sets `open` to false, the tone told by more than colour, and
a bar that wraps on a phone. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_banner.py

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

PAGE = "/elements/banner"
DEMO = "#banner-demo"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Banner(harness.BrowserCase):
    @per_browser
    def test_it_is_a_named_region_with_a_live_message_and_its_tone_in_words_and_shape(self, name, br):
        pg = self.open(br, PAGE)
        expect(pg.get_by_role("region", name="Version 2 is out")).to_have_count(1)
        expect(pg.locator(DEMO + " .banner-message")).to_have_attribute("role", "status")
        expect(pg.locator("#banner-demo-warning .banner-message")).to_have_attribute("role", "alert")
        expect(pg.locator("#banner-demo-neutral")).to_have_attribute("aria-label", "Cookies")
        edge = pg.evaluate(f"getComputedStyle(document.querySelector('{DEMO}')).borderInlineStartWidth")
        self.assertEqual(edge, "4px")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_keyboard_dismisses_it_and_the_caller_brings_it_back(self, name, br):
        pg = self.open(br, PAGE)
        dismiss = pg.locator(DEMO + " .banner-dismiss")
        expect(dismiss).to_have_accessible_name("Dismiss")
        box = dismiss.bounding_box()
        self.assertGreaterEqual(min(box["width"], box["height"]), 43.99, box)
        dismiss.focus()
        pg.keyboard.press("Enter")
        expect(pg.locator(DEMO)).to_have_count(0)
        show = pg.locator("#banner-demo-show")
        expect(show).to_be_visible()
        show.focus()
        pg.keyboard.press("Space")
        expect(pg.locator(DEMO)).to_be_visible()
        pg.locator(DEMO + " .banner-dismiss").click()
        expect(pg.locator(DEMO)).to_have_count(0)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_it_wraps_on_a_phone_with_no_sideways_scroll(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800)
            self.assert_demo_fits(pg, f"{name} {width}px")
            r = pg.evaluate(f"""(() => {{ const b = document.querySelector('{DEMO}').getBoundingClientRect(),
                m = document.querySelector('{DEMO} .banner-message').getBoundingClientRect(),
                a = document.querySelector('{DEMO} .banner-action').getBoundingClientRect();
                return [b.right, document.documentElement.clientWidth, m.bottom, a.top] }})()""")
            self.assertLessEqual(r[0], r[1] + 0.5, f"{width}px: {r}")
            self.assertGreaterEqual(r[3], r[2] - 0.5, f"{width}px: the action wraps under the message: {r}")


if __name__ == "__main__":
    unittest.main()
