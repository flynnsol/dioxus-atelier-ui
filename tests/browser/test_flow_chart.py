"""Browser tests for FlowChart (the budget flow on /elements/flow-chart: five sources into five kinds of spending).

One Tab reaches the chart; Up and Down move along a column and Right and Left follow a flow; hovering or focusing a
node lights its bands and dims the rest; the hidden table lists every flow; on a phone the drawing fits (or scrolls in
its own named region) and the page does not scroll sideways. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_flow_chart.py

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

PAGE = "/elements/flow-chart"
CHART = "#budget-flow"
ACTIVE_ID = "document.activeElement && document.activeElement.id"
# Nodes are numbered in the order given: 0 Salary .. 4 Gifts, 5 Rent .. 9 Leisure; bands in link order.
LIT_JS = f"() => [...document.querySelectorAll('{CHART} .flow-item[data-lit]')].map(e => e.id).sort()"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class FlowChart(harness.BrowserCase):
    def ready(self, br, **kw):
        pg = self.open(br, PAGE, **kw)
        # data-ready is set by the chart's first effect: the app has hydrated and its handlers are live.
        pg.locator(f"{CHART}[data-ready]").wait_for(state="attached")
        return pg

    def focused(self, pg, item):
        pg.wait_for_function(f"() => ({ACTIVE_ID}) === 'budget-flow-{item}'")

    @per_browser
    def test_one_tab_reaches_the_chart_and_the_arrow_keys_follow_the_flows(self, name, br):
        pg = self.ready(br)
        self.assertEqual(pg.locator(f"{CHART} [tabindex='0']").count(), 1, name)
        pg.locator(f"{CHART}-n0").focus()
        expect(pg.locator(f"{CHART}-n0")).to_have_attribute("aria-label", "Wages (main job), $2,900, flows to Mortgage payments, Groceries and Savings")
        pg.keyboard.press("ArrowDown")
        self.focused(pg, "n1")
        pg.keyboard.press("ArrowUp")
        self.focused(pg, "n0")
        pg.keyboard.press("ArrowRight")
        self.focused(pg, "b0")   # wages to the mortgage, the top band out of wages
        expect(pg.locator(f"{CHART}-b0")).to_have_attribute("aria-label", "Wages (main job) to Mortgage payments, $1,400")
        expect(pg.locator(f"{CHART} .flow-chart-readout")).to_have_text("Wages (main job) to Mortgage payments: $1,400")
        pg.keyboard.press("ArrowDown")
        self.focused(pg, "b1")
        pg.keyboard.press("ArrowRight")
        self.focused(pg, "n6")   # Groceries
        pg.keyboard.press("ArrowLeft")
        self.focused(pg, "b1")   # the top band into Groceries is the wages'
        pg.keyboard.press("Shift+Tab")
        pg.keyboard.press("Tab")
        self.focused(pg, "b1")   # the last item visited stays the tab stop
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_hovering_a_node_lights_its_flows_and_dims_the_other_shapes_but_no_label(self, name, br):
        pg = self.ready(br)
        figure = pg.locator(CHART)
        expect(figure).to_have_class("flow-chart")
        pg.locator(f"{CHART}-n4 rect").hover()   # Gifts: to Transport and Savings
        expect(figure).to_have_class("flow-chart flow-chart--focus")
        self.assertEqual(pg.evaluate(LIT_JS), sorted(["budget-flow-n4", "budget-flow-n7", "budget-flow-n8", "budget-flow-b9", "budget-flow-b10"]), name)
        opacity = lambda sel: float(pg.evaluate(f"getComputedStyle(document.querySelector('{sel}')).opacity"))
        pg.wait_for_function(f"() => getComputedStyle(document.querySelector('{CHART}-b0 .flow-band')).opacity < 0.5")
        self.assertLess(opacity(f"{CHART}-n0 .flow-node"), 0.5, f"{name}: an unlit node dims")
        self.assertEqual(opacity(f"{CHART}-b9 .flow-band"), 1, name)
        for item in ("n0", "n5"):   # unlit, but their labels keep full contrast
            self.assertEqual(opacity(f"{CHART}-{item} .flow-label"), 1, f"{name} {item}")
            self.assertEqual(opacity(f"{CHART}-{item}"), 1, f"{name} {item}: the item itself does not fade")
        pg.mouse.move(2, 2)
        expect(figure).to_have_class("flow-chart")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_the_hidden_table_lists_every_flow(self, name, br):
        pg = self.ready(br)
        table = pg.locator(f"{CHART} table.chart-table")
        self.assertEqual(table.locator("tbody tr").count(), 11, name)
        self.assertEqual(table.locator("tbody tr").first.locator("td").all_inner_texts(), ["Wages (main job)", "Mortgage payments", "$1,400"], name)
        hidden = table.evaluate("t => { const s = getComputedStyle(t); return [s.position, s.clip] }")
        self.assertEqual(hidden, ["absolute", "rect(0px, 0px, 0px, 0px)"], name)
        svg = pg.locator(f"{CHART} svg")
        self.assertEqual([svg.get_attribute("role"), svg.get_attribute("aria-labelledby")], ["group", "budget-flow-title"], name)

    @per_browser
    def test_long_and_wide_labels_are_whole_and_apart_at_every_width_and_the_page_never_scrolls_sideways(self, name, br):
        for width, height in ((1280, 900), (390, 800), (320, 640)):
            pg = self.ready(br, width=width, height=height)
            where = f"{name} {width}"
            pg.wait_for_function(f"""() => {{ const s = document.querySelector('{CHART} svg');
              return Math.abs(s.viewBox.baseVal.width - s.getBoundingClientRect().width) < 1 }}""")
            self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, where)
            region = pg.locator(f"{CHART} .flow-chart-scroll")
            box = region.bounding_box()
            self.assertLessEqual(box["x"] + box["width"], width, where)
            size = pg.evaluate(f"parseFloat(getComputedStyle(document.querySelector('{CHART} .flow-label')).fontSize)")
            self.assertGreaterEqual(size, 11.5, where)
            svg = pg.evaluate(f"(() => {{ const r = document.querySelector('{CHART} svg').getBoundingClientRect(); return [r.left, r.right] }})()")
            labels = pg.evaluate(f"[...document.querySelectorAll('{CHART} .flow-label')].map(t => {{ const r = t.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom, t.textContent] }})")
            for i, a in enumerate(labels):
                self.assertTrue(a[0] >= svg[0] - 0.5 and a[2] <= svg[1] + 0.5, f"{where}: {a[4]!r} is cut off {a} in {svg}")
                for b in labels[i + 1:]:
                    apart = a[2] <= b[0] or b[2] <= a[0] or a[3] <= b[1] or b[3] <= a[1]
                    self.assertTrue(apart, f"{where}: labels overlap {a} {b}")
            if region.get_attribute("data-scrolls") == "true":
                # Too narrow for the columns and labels: the drawing scrolls in its named region, a tab stop.
                self.assertEqual([region.get_attribute("tabindex"), region.get_attribute("aria-labelledby")], ["0", "budget-flow-title"], where)
            else:
                self.assert_demo_fits(pg, where)
            self.assertEqual(pg.errs, [], where)

    @per_browser
    def test_a_narrow_box_scrolls_the_chart_inside_a_named_tab_stop(self, name, br):
        pg = self.ready(br, width=320, height=640)
        pg.evaluate(f"document.querySelector('{CHART}').style.width = '180px'")   # narrower than its columns need
        region = pg.locator(f"{CHART} .flow-chart-scroll")
        expect(region).to_have_attribute("data-scrolls", "true")
        expect(region).to_have_attribute("tabindex", "0")
        self.assertEqual([region.get_attribute("role"), region.get_attribute("aria-labelledby")], ["region", "budget-flow-title"], name)
        self.assertTrue(region.evaluate("r => r.scrollWidth > r.clientWidth"), name)
        self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), 320, name)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_the_dimming_holds_still_under_reduced_motion(self, name, br):
        pg = self.ready(br, reduced="reduce")
        self.assertEqual(pg.evaluate(f"getComputedStyle(document.querySelector('{CHART}-b0 .flow-band')).transitionProperty"), "none", name)



if __name__ == "__main__":
    unittest.main()
