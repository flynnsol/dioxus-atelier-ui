"""Browser tests for BarChart, LineChart and AreaChart (/elements/bar-chart, /line-chart and /area-chart).

One Tab reaches a chart; the arrow keys move between its points (Left and Right along a series, Up and Down between
series, Home and End to a series' ends); the focused or hovered point shows a tooltip that Escape dismisses; the
hidden table holds the data; the viewBox follows the measured width so the axis text keeps its size on a phone, and
nothing is wider than the screen. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_chart.py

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

BAR, LINE, AREA = "/elements/bar-chart", "/elements/line-chart", "/elements/area-chart"
ACTIVE_ID = "document.activeElement && document.activeElement.id"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Charts(harness.BrowserCase):
    def ready(self, br, path, chart, **kw):
        pg = self.open(br, path, **kw)
        # data-ready is set by the chart's first effect: the app has hydrated and its handlers are live.
        pg.locator(f"#{chart}[data-ready]").wait_for(state="attached")
        return pg

    def focused(self, pg, point):
        pg.wait_for_function(f"() => ({ACTIVE_ID}) === '{point}'")

    @per_browser
    def test_one_tab_reaches_the_chart_and_the_arrow_keys_move_between_bars(self, name, br):
        pg = self.ready(br, BAR, "signups-chart")
        pg.locator("button[role=switch]").focus()
        pg.keyboard.press("Tab")
        self.focused(pg, "signups-chart-s0-p0")
        self.assertEqual(pg.locator("#signups-chart [tabindex='0']").count(), 1, name)
        tip = pg.locator("#signups-chart-tip")
        expect(tip).to_contain_text("Mon")
        expect(tip).to_contain_text("Web: 120")
        pg.keyboard.press("ArrowRight")
        self.focused(pg, "signups-chart-s0-p1")
        pg.keyboard.press("ArrowDown")
        self.focused(pg, "signups-chart-s1-p1")
        pg.keyboard.press("ArrowDown")
        self.focused(pg, "signups-chart-s2-p1")
        pg.keyboard.press("ArrowRight")   # Wednesday is missing for Referral: skipped
        self.focused(pg, "signups-chart-s2-p3")
        pg.keyboard.press("End")
        self.focused(pg, "signups-chart-s2-p6")
        expect(tip).to_contain_text("Referral: 88")
        pg.keyboard.press("Shift+Tab")
        pg.keyboard.press("Tab")   # back in: the last point visited is the tab stop
        self.focused(pg, "signups-chart-s2-p6")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_escape_dismisses_the_tooltip_and_hover_shows_it(self, name, br):
        pg = self.ready(br, LINE, "latency-chart")
        pg.locator("#latency-chart-s1-p3").hover()
        tip = pg.locator("#latency-chart-tip")
        expect(tip).to_have_attribute("role", "tooltip")
        expect(tip).to_contain_text("12:00")
        expect(tip).to_contain_text("95th percentile: 171 ms")
        pg.keyboard.press("Escape")
        expect(tip).to_have_count(0)
        pg.mouse.move(2, 2)
        pg.locator("#latency-chart-s0-p0").focus()
        expect(tip).to_contain_text("Median: 42 ms")
        pg.keyboard.press("Escape")
        expect(tip).to_have_count(0)
        self.focused(pg, "latency-chart-s0-p0")   # Escape leaves focus where it was
        pg.keyboard.press("ArrowRight")
        expect(tip).to_contain_text("Median: 45 ms")   # the next point shows its tip again
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_points_are_named_and_the_hidden_table_holds_the_data(self, name, br):
        pg = self.ready(br, AREA, "storage-chart")
        svg = pg.locator("#storage-chart svg.chart-svg")
        self.assertEqual(svg.get_attribute("role"), "group", name)
        self.assertEqual(svg.get_attribute("aria-labelledby"), "storage-chart-title", name)
        self.assertEqual(pg.locator("#storage-chart-s2-p5").get_attribute("aria-label"), "Documents, Jun, 3.4 GB", name)
        table = pg.locator("#storage-chart table.chart-table")
        self.assertEqual(table.locator("tbody tr").count(), 6, name)
        self.assertEqual(table.locator("thead th").all_inner_texts(), ["Label", "Photos", "Video", "Documents"], name)
        hidden = table.evaluate("t => { const s = getComputedStyle(t); return [s.position, s.clip, s.overflow] }")
        self.assertEqual(hidden, ["absolute", "rect(0px, 0px, 0px, 0px)", "hidden"], f"{name}: the table is visually hidden")
        self.assertLess(table.bounding_box()["width"], 160, f"{name}: and does not grow to its content")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_stacking_the_bars_moves_them_onto_each_other(self, name, br):
        pg = self.ready(br, BAR, "signups-chart")
        mark = pg.locator("#signups-chart-s1-p0 .chart-mark")
        before = mark.get_attribute("x")
        pg.locator("button[role=switch]").click()
        expect(pg.locator("button[role=switch]")).to_have_attribute("aria-checked", "true")
        pg.wait_for_function("x => document.querySelector('#signups-chart-s1-p0 .chart-mark').getAttribute('x') !== x", arg=before)
        first = pg.locator("#signups-chart-s0-p0 .chart-mark")
        self.assertEqual(mark.get_attribute("x"), first.get_attribute("x"), f"{name}: stacked bars share their slot")
        top_of_first = float(first.get_attribute("y"))
        bottom_of_second = float(mark.get_attribute("y")) + float(mark.get_attribute("height"))
        self.assertAlmostEqual(bottom_of_second, top_of_first, delta=0.05, msg=f"{name}: App sits on Web")
        # Each stacked segment is hit on its own span: pointing at the lowest one names it, not the top series.
        tip = pg.locator("#signups-chart-tip")
        first.hover()
        expect(tip).to_contain_text("Web: 120")
        mark.hover()
        expect(tip).to_contain_text("App: 220")
        pg.locator("#signups-chart-s2-p0 .chart-mark").hover()
        expect(tip).to_contain_text("Referral: 40")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_on_a_phone_the_charts_fit_and_keep_their_text_readable(self, name, br):
        for width, height in ((390, 800), (320, 640)):
            for path, chart in ((BAR, "signups-chart"), (LINE, "latency-chart"), (AREA, "storage-chart")):
                pg = self.ready(br, path, chart, width=width, height=height)
                where = f"{name} {path} {width}"
                # The viewBox follows the measured width, so one unit is one pixel and the ticks are at the label size.
                pg.wait_for_function("""c => { const s = document.querySelector('#' + c + ' svg.chart-svg');
                  return Math.abs(s.viewBox.baseVal.width - s.getBoundingClientRect().width) < 1 }""", arg=chart)
                size = pg.evaluate(f"parseFloat(getComputedStyle(document.querySelector('#{chart} .chart-tick')).fontSize)")
                self.assertGreaterEqual(size, 11.5, where)
                ticks = pg.evaluate(f"[...document.querySelectorAll('#{chart} .chart-axes > text')].map(t => t.getBoundingClientRect()).map(r => [r.left, r.right])")
                for (l1, r1), (l2, r2) in zip(ticks, ticks[1:]):
                    self.assertLess(r1, l2, f"{where}: bottom labels overlap {ticks}")
                svg = pg.locator(f"#{chart} svg.chart-svg").bounding_box()
                self.assertLessEqual(svg["x"] + svg["width"], width, where)
                self.assert_demo_fits(pg, where)
                pg.locator(f"#{chart}-s0-p0").focus()
                tip = pg.locator(f"#{chart}-tip").bounding_box()
                self.assertTrue(tip["x"] >= 0 and tip["x"] + tip["width"] <= width, f"{where}: the tip is off the screen {tip}")
                self.assertEqual(pg.errs, [], where)

    @per_browser
    def test_nothing_moves_under_reduced_motion(self, name, br):
        pg = self.ready(br, LINE, "latency-chart", reduced="reduce")
        moving = pg.evaluate("""() => [...document.querySelectorAll('#latency-chart *')].filter(e => { const s = getComputedStyle(e);
          return s.animationName !== 'none' || parseFloat(s.transitionDuration) > 0.001 }).length""")
        self.assertEqual(moving, 0, name)


if __name__ == "__main__":
    unittest.main()
