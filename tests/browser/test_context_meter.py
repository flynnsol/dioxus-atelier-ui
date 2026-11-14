"""Browser tests for ContextMeter (DAU-109): the meter is focusable with its values and text, the breakdown shows on
hover and on focus and Escape hides it, the segments differ by pattern, the thresholds say so in words, and the open
breakdown fits a phone. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_context_meter.py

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

PAGE = "/elements/context-meter"
BOX = "#context-meter-demo"
METER = BOX + " [role=meter]"
TIP = "#context-meter-demo-breakdown"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class ContextMeter(harness.BrowserCase):
    @per_browser
    def test_the_meter_has_its_values_and_opens_its_breakdown_on_focus_until_escape(self, name, br):
        pg = self.open(br, PAGE)
        meter = pg.locator(METER)
        for attr, value in (("aria-label", "Context"), ("aria-valuemin", "0"), ("aria-valuemax", "200000"), ("aria-valuenow", "124200"),
                            ("aria-valuetext", "124k of 200k tokens used (62.1%)"), ("aria-describedby", "context-meter-demo-breakdown")):
            expect(meter).to_have_attribute(attr, value)
        tip = pg.locator(TIP)
        expect(tip).to_be_hidden()
        expect(meter).to_have_attribute("tabindex", "0")   # a tab stop
        meter.focus()
        expect(tip).to_be_visible()
        expect(tip.locator(".context-meter-name")).to_have_text(["System prompt", "Tools", "Files", "Messages", "Free"])
        expect(tip.locator(".context-meter-count")).to_have_text(["3.2k", "18k", "24k", "78k", "75k"])
        pg.keyboard.press("Escape")
        expect(tip).to_be_hidden()
        expect(meter).to_be_focused()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_hover_opens_it_escape_hides_it_and_the_segments_differ_by_pattern(self, name, br):
        pg = self.open(br, PAGE)
        pg.locator(METER).hover()
        tip = pg.locator(TIP)
        expect(tip).to_be_visible()
        images = pg.eval_on_selector_all(TIP + " .context-meter-segment", "els => els.map(e => getComputedStyle(e).backgroundImage)")
        self.assertEqual(len(images), 4)
        self.assertEqual(images[0], "none")
        self.assertEqual(len(set(images[1:])), 3, f"each striped differently: {images}")
        tip.hover()   # the pointer can move onto the breakdown
        expect(tip).to_be_visible()
        pg.keyboard.press("Escape")
        expect(tip).to_be_hidden()
        pg.mouse.move(0, 0)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_thresholds_say_so_in_words(self, name, br):
        pg = self.open(br, PAGE)
        box, add = pg.locator(BOX), pg.get_by_role("button", name="Add a long reply")
        expect(box).to_have_attribute("data-level", "ok")
        expect(box.locator(".context-meter-level")).to_have_count(0)
        add.click(); add.click()
        expect(box).to_have_attribute("data-level", "warn")
        expect(box.locator(".context-meter-level")).to_have_text("Nearly full")
        expect(pg.locator(METER)).to_have_attribute("aria-valuetext", "164k of 200k tokens used (82.1%), nearly full")
        add.click(); add.click()
        expect(box).to_have_attribute("data-level", "danger")
        expect(box.locator(".context-meter-level")).to_have_text("Full")
        expect(pg.locator(METER)).to_have_attribute("aria-valuenow", "200000")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_at_the_end_of_a_row_on_a_360px_phone_the_breakdown_stays_on_screen(self, name, br):
        pg = self.open(br, PAGE, width=360, height=800)
        expect(pg.locator(BOX)).to_have_class("context-meter context-meter--end")
        meter = pg.locator(METER)
        meter.focus()
        tip = pg.locator(TIP)
        expect(tip).to_be_visible()
        vw = pg.evaluate("document.documentElement.clientWidth")
        m, t = meter.bounding_box(), tip.bounding_box()
        self.assertGreater(m["x"] + m["width"], vw / 2, f"the meter sits at the end of its row: {m}")
        self.assertGreaterEqual(t["x"], 0, f"{name}: {t}")
        self.assertLessEqual(t["x"] + t["width"], vw + 0.5, f"{name}: {t} in {vw}")
        self.assertAlmostEqual(t["x"] + t["width"], m["x"] + m["width"], delta=1, msg="it ends at the meter's end edge")
        self.assertEqual(pg.evaluate("document.documentElement.scrollWidth"), vw, "no sideways scroll")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_it_fits_a_phone_open_and_a_tap_opens_it(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800, touch=True)
            self.assert_demo_fits(pg, f"{name} {width}px")
            box = pg.locator(METER).bounding_box()
            self.assertGreaterEqual(box["height"], 43.99)
            pg.locator(METER).tap()
            expect(pg.locator(TIP)).to_be_visible()
            self.assert_demo_fits(pg, f"{name} {width}px open")


if __name__ == "__main__":
    unittest.main()
