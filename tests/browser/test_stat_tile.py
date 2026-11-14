"""Browser tests for StatTile (the dashboard row on /elements/stat-tile).

Each tile is a group named by its label, its figure counts up to the final number (straight there for reduced
motion), the trend reads as a word and its text, and the row fits every width from a 320px phone to a desktop
without scrolling sideways. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_stat_tile.py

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

ROW = "#stat-tiles"

# Records every number each tile's animated figure shows, from the first frame, in window.__seen[label], and when it
# first left 0 and last changed (ms) in window.__span[label].
RECORD_JS = """(() => { window.__seen = {}; window.__span = {};
  const note = () => document.querySelectorAll('.stat-tile').forEach(t => {
    const n = t.querySelector('.stat-number > [aria-hidden=true]'); if (!n) return;
    const k = t.querySelector('.stat-tile-label').textContent, v = n.textContent, seen = (window.__seen[k] = window.__seen[k] || new Set());
    if (v !== '0' && !seen.has(v)) { const s = (window.__span[k] = window.__span[k] || [performance.now(), 0]); s[1] = performance.now() }
    seen.add(v) });
  new MutationObserver(note).observe(document, { subtree: true, childList: true, characterData: true }) })()"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class StatTile(harness.BrowserCase):
    def open_recording(self, br, reduced):
        ctx = br.new_context(viewport={"width": 1280, "height": 900}, reduced_motion=reduced)
        self.addCleanup(ctx.close)
        ctx.add_init_script(RECORD_JS)
        pg = ctx.new_page()
        pg.errs = []
        pg.on("pageerror", lambda e: pg.errs.append(str(e)))
        pg.goto(harness.url() + "/elements/stat-tile")
        pg.wait_for_selector("main h1")
        return pg

    def seen(self, pg, label):
        return pg.evaluate(f"[...(window.__seen[{label!r}] || [])]")

    def span(self, pg, label):
        """How long (ms) the figure took from first leaving 0 to its last change."""
        return pg.evaluate(f"(s => s[1] - s[0])(window.__span[{label!r}])")

    @per_browser
    def test_each_tile_is_a_group_named_by_its_label_with_its_trend_in_words(self, name, br):
        pg = self.open(br, "/elements/stat-tile")
        for label in ("Revenue", "Error rate", "Active sessions"):
            expect(pg.get_by_role("group", name=label, exact=True)).to_have_count(1)
        revenue = pg.get_by_role("group", name="Revenue")
        expect(revenue.locator(".stat-tile-trend")).to_have_text("Up 12% vs last week")
        expect(pg.get_by_role("group", name="Error rate").locator(".stat-tile-trend")).to_have_text("Down 0.4 points vs yesterday")
        expect(pg.get_by_role("group", name="Active sessions").locator(".stat-tile-trend")).to_have_text("No change same as last hour")
        # The direction is a word and an arrow, not only a colour: the rise and the fall are both good, so the same colour.
        colours = pg.evaluate(f"[...document.querySelectorAll('{ROW} .stat-tile-trend')].map(e => getComputedStyle(e).color)")
        self.assertEqual(colours[0], colours[1], name)
        self.assertNotEqual(colours[0], colours[2], name)
        self.assertEqual(pg.locator(f"{ROW} .stat-tile-arrow[aria-hidden=true]").count(), 3, name)
        self.assertEqual(pg.locator(f"{ROW} .stat-tile-icon[aria-hidden=true]").count(), 3, name)
        expect(revenue.locator(".stat-number .sr-only")).to_have_text("48,200")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_the_figure_counts_up_to_its_final_number(self, name, br):
        pg = self.open_recording(br, "no-preference")
        figure = pg.locator(f"{ROW} .stat-tile").first.locator(".stat-number > [aria-hidden=true]")
        expect(figure).to_have_text("48,200", timeout=10000)
        expect(pg.locator(f"{ROW} .stat-tile").nth(2).locator(".stat-number > [aria-hidden=true]")).to_have_text("1,284", timeout=10000)
        between = [v for v in self.seen(pg, "Revenue") if v not in ("0", "48,200")]
        self.assertTrue(between, f"{name}: the figure jumped without counting: {self.seen(pg, 'Revenue')}")
        self.assertGreaterEqual(self.span(pg, "Revenue"), 500, f"{name}: the count is over too soon to be seen")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_under_reduced_motion_the_figure_goes_straight_to_its_number(self, name, br):
        pg = self.open_recording(br, "reduce")
        figure = pg.locator(f"{ROW} .stat-tile").first.locator(".stat-number > [aria-hidden=true]")
        expect(figure).to_have_text("48,200", timeout=3000)
        # The tween is cut to 1ms, so the number lands within a frame or two of leaving 0 (a slow frame may still show
        # one value on the way, so the time is checked, not the values).
        self.assertLessEqual(self.span(pg, "Revenue"), 250, f"{name}: {self.seen(pg, 'Revenue')}")

    @per_browser
    def test_the_row_fits_every_width_one_column_on_a_phone_and_several_on_a_desktop(self, name, br):
        for width, columns in ((320, 1), (390, 1), (768, None), (1280, 3)):
            pg = self.open(br, "/elements/stat-tile", width=width, height=900)
            pg.locator(f"{ROW} .stat-tile").first.wait_for()
            self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, f"{name} {width}")
            right = pg.evaluate(f"Math.max(...[...document.querySelectorAll('{ROW} .stat-tile, {ROW} .stat-tile *')].map(e => e.getBoundingClientRect().right))")
            self.assertLessEqual(right, width, f"{name} {width}")
            lefts = pg.evaluate(f"new Set([...document.querySelectorAll('{ROW} .stat-tile')].map(e => Math.round(e.getBoundingClientRect().left))).size")
            if columns:
                self.assertEqual(lefts, columns, f"{name} {width}")
            else:
                self.assertGreaterEqual(lefts, 1, f"{name} {width}")
            self.assert_demo_fits(pg, f"{name} {width}")


if __name__ == "__main__":
    unittest.main()
