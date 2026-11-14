"""Browser tests for Trace (DAU-102): each span with children folds and unfolds from the keyboard; the bars are drawn
to one scale and rescale when the demo slows the search down; the bars and names line up from 48rem and stack on a
phone without sideways scroll; and the bars hold still for reduced motion. In Chromium and Firefox. Run from the
repo root:

    .venv/bin/python tests/browser/test_trace.py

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

PAGE = "/elements/trace"
TRACE = "#trace-demo .trace"

# Each bar's left edge and width as fractions of its track, by span name.
BARS_JS = """sel => Object.fromEntries([...document.querySelectorAll(sel + ' .trace-row')].map(row => {
  const t = row.querySelector('.trace-track').getBoundingClientRect(), b = row.querySelector('.trace-bar').getBoundingClientRect();
  return [row.querySelector('.trace-name').textContent, [(b.left - t.left) / t.width, b.width / t.width, t.left, t.width]] }))"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Trace(harness.BrowserCase):
    REDUCED = "reduce"   # nothing moves, so geometry can be read as soon as the bars have their new sizes

    def bar_settles(self, pg, span, width):
        """Waits until `span`'s bar is `width` of its track: the new scale has been laid out."""
        pg.wait_for_function("""([sel, span, width]) => { const row = [...document.querySelectorAll(sel + ' .trace-row')]
            .find(r => r.querySelector('.trace-name').textContent === span); if (!row) return false;
            const t = row.querySelector('.trace-track').getBoundingClientRect(), b = row.querySelector('.trace-bar').getBoundingClientRect();
            return Math.abs(b.width / t.width - width) < 0.01 }""", arg=[TRACE, span, width])

    def toggle(self, pg, name):
        return pg.locator(TRACE + " .trace-toggle", has=pg.locator(".trace-name", has_text=name))

    @per_browser
    def test_a_span_folds_and_unfolds_from_the_keyboard(self, name, br):
        pg = self.open(br, PAGE)
        search = self.toggle(pg, "search_docs")
        children = pg.locator("#" + search.get_attribute("aria-controls"))
        expect(search).to_have_attribute("aria-expanded", "true")
        expect(children.locator(".trace-name", has_text="fetch")).to_be_visible()
        search.focus()
        pg.keyboard.press("Enter")
        expect(search).to_have_attribute("aria-expanded", "false")
        expect(children).to_be_hidden()
        pg.keyboard.press("Space")
        expect(search).to_have_attribute("aria-expanded", "true")
        expect(children.locator(".trace-name", has_text="rank")).to_be_visible()
        # Folding the root hides everything under it; Tab then skips the hidden toggles.
        root = self.toggle(pg, "agent")
        root.focus()
        pg.keyboard.press("Enter")
        expect(search).to_be_hidden()
        pg.keyboard.press("Tab")
        self.assertFalse(pg.evaluate("sel => document.querySelector(sel).contains(document.activeElement)", TRACE + " .trace-list .trace-list"))
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_bars_share_one_scale_and_rescale_when_the_search_slows(self, name, br):
        pg = self.open(br, PAGE, reduced=self.REDUCED)
        expect(pg.locator(TRACE + " .trace-summary")).to_have_text("6 steps in 3.4s")
        self.bar_settles(pg, "search_docs", 1180 / 3400)
        bars = pg.evaluate(BARS_JS, TRACE)
        self.assertAlmostEqual(bars["agent"][1], 1.0, delta=0.01)
        self.assertAlmostEqual(bars["search_docs"][0], 420 / 3400, delta=0.01)
        self.assertAlmostEqual(bars["search_docs"][1], 1180 / 3400, delta=0.01)
        self.assertAlmostEqual(bars["answer"][0], 1600 / 3400, delta=0.01)
        self.assertEqual(len({round(b[2]) for b in bars.values()}), 1, f"every track starts at one x: {bars}")
        pg.click("#trace-slow")
        expect(pg.locator(TRACE + " .trace-summary")).to_have_text("6 steps in 5.8s")
        self.bar_settles(pg, "search_docs", 3540 / 5760)
        bars = pg.evaluate(BARS_JS, TRACE)
        self.assertAlmostEqual(bars["search_docs"][1], 3540 / 5760, delta=0.01)
        self.assertAlmostEqual(bars["plan"][1], 420 / 5760, delta=0.01)
        expect(self.toggle(pg, "search_docs").locator("xpath=..").locator(".trace-duration")).to_contain_text("3.5s")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_bar_sits_beside_the_name_from_48rem_and_under_it_on_a_phone(self, name, br):
        for width, beside in ((1280, True), (390, False), (320, False)):
            pg = self.open(br, PAGE, width=width, height=800)
            row = pg.locator(TRACE + " .trace-row").first
            name_box, track = row.locator(".trace-name").bounding_box(), row.locator(".trace-track").bounding_box()
            self.assertEqual(track["y"] < name_box["y"] + name_box["height"], beside, f"{name} {width}px: {name_box} {track}")
            self.assert_demo_fits(pg, f"{name} {width}px")

    @per_browser
    def test_the_bars_never_animate(self, name, br):
        pg = self.open(br, PAGE, reduced="no-preference")
        bar = pg.locator(TRACE + " .trace-bar").first
        self.assertEqual(bar.evaluate("e => getComputedStyle(e).transitionProperty"), "all")
        self.assertEqual(bar.evaluate("e => getComputedStyle(e).transitionDuration"), "0s")

    @per_browser
    def test_the_title_is_a_heading(self, name, br):
        pg = self.open(br, PAGE)
        heading = pg.locator(TRACE + " h2.trace-title")
        expect(heading).to_have_text("Agent run")
        self.assertEqual(pg.locator(TRACE).get_attribute("aria-labelledby"), heading.get_attribute("id"))


if __name__ == "__main__":
    unittest.main()
