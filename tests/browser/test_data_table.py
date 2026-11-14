"""Browser tests for DataTable (the Deployments table on /elements/data-table).

Header buttons cycle ascending, descending and unsorted with aria-sort on the th, by keyboard and by mouse; numbers
and dates sort by value; row checkboxes, Shift-click ranges and the mixed select-all box change the selection, which
a polite count reports; the paused row cannot be picked; the switch empties the table into its empty state; on a
phone the table scrolls sideways in its own named region with the header still sticky and the page not wider than the
screen. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_data_table.py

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

PAGE = "/elements/data-table"
TABLE = "#deployments"
COUNT = "#deployments-count"
ALL = "#deployments-all"
FIRST_COLUMN = f"() => [...document.querySelectorAll('{TABLE} tbody th')].map(t => t.textContent)"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class DataTable(harness.BrowserCase):
    def ready(self, br, **kw):
        pg = self.open(br, PAGE, **kw)
        pg.locator(TABLE).wait_for()
        return pg

    def services(self, pg):
        return pg.evaluate(FIRST_COLUMN)

    def th(self, pg, i):
        return pg.locator(f"{TABLE} thead th").nth(i + 1)   # after the select-all cell

    @per_browser
    def test_header_buttons_cycle_the_sort_by_keyboard_and_mouse(self, name, br):
        pg = self.ready(br)
        given = self.services(pg)
        requests = pg.locator("#deployments-sort-2")
        requests.focus()
        pg.keyboard.press("Enter")
        expect(self.th(pg, 2)).to_have_attribute("aria-sort", "ascending")
        self.assertEqual(self.services(pg), ["mailer", "billing", "search", "auth", "api-gateway", "cdn-edge"], f"{name}: by number, not as text")
        pg.keyboard.press("Space")
        expect(self.th(pg, 2)).to_have_attribute("aria-sort", "descending")
        self.assertEqual(self.services(pg)[0], "cdn-edge", name)
        requests.click()
        expect(self.th(pg, 2)).to_have_attribute("aria-sort", "none")
        self.assertEqual(self.services(pg), given, f"{name}: back to the given order")
        pg.locator("#deployments-sort-3").click()
        expect(self.th(pg, 3)).to_have_attribute("aria-sort", "ascending")
        expect(self.th(pg, 2)).to_have_attribute("aria-sort", "none")
        self.assertEqual(self.services(pg)[0], "mailer", f"{name}: the earliest date first")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_rows_select_by_checkbox_range_and_select_all_with_a_polite_count(self, name, br):
        pg = self.ready(br)
        count, all_box = pg.locator(COUNT), pg.locator(ALL)
        expect(count).to_have_attribute("aria-live", "polite")
        expect(count).to_have_text("1 of 5 rows selected")
        expect(all_box).to_have_attribute("aria-checked", "mixed")
        api = pg.locator("#deployments-row-api")
        api.focus()
        pg.keyboard.press("Space")
        expect(api).to_have_attribute("aria-checked", "true")
        expect(pg.locator(f"{TABLE} tbody tr").first).to_have_attribute("aria-selected", "true")
        expect(count).to_have_text("2 of 5 rows selected")
        pg.locator("#deployments-row-mail").click(modifiers=["Shift"])   # api to mailer: auth, billing, cdn too
        expect(count).to_have_text("All 5 rows selected")
        expect(all_box).to_have_attribute("aria-checked", "true")
        expect(pg.locator("#deployments-row-search")).to_be_disabled()
        all_box.click()
        expect(all_box).to_have_attribute("aria-checked", "false")
        expect(count).to_have_text("No rows selected")
        all_box.click()
        expect(count).to_have_text("All 5 rows selected")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_with_no_rows_it_shows_its_empty_state(self, name, br):
        pg = self.ready(br)
        pg.locator("button[role=switch]").click()
        empty = pg.locator(f"{TABLE} .data-table-empty")
        expect(empty).to_contain_text("No failing deployments")
        self.assertEqual(empty.locator("td").get_attribute("colspan"), "5", name)
        expect(pg.locator(ALL)).to_be_disabled()
        expect(pg.locator(COUNT)).to_have_text("No rows selected")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_controls_are_44px_and_the_demo_fits_a_desktop(self, name, br):
        pg = self.ready(br)
        self.assert_demo_fits(pg, name)
        for sel in (ALL, "#deployments-row-api", "#deployments-sort-0"):
            box = pg.locator(sel).bounding_box()
            self.assertGreaterEqual(min(box["width"], box["height"]), 43.99, f"{name} {sel}: {box}")

    @per_browser
    def test_on_a_phone_the_table_scrolls_in_its_region_with_a_sticky_header(self, name, br):
        for width, height in ((390, 800), (320, 640)):
            pg = self.ready(br, width=width, height=height)
            where = f"{name} {width}"
            region = pg.locator(f"{TABLE}").locator("xpath=..")
            self.assertEqual([region.get_attribute("role"), region.get_attribute("aria-labelledby"), region.get_attribute("tabindex")], ["region", "deployments-caption", "0"], where)
            self.assertTrue(region.evaluate("r => r.scrollWidth > r.clientWidth"), f"{where}: the table is wider than a phone")
            self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, f"{where}: the page itself does not scroll sideways")
            box = region.bounding_box()
            self.assertLessEqual(box["x"] + box["width"], width, where)
            self.assertEqual(pg.evaluate(f"getComputedStyle(document.querySelector('{TABLE} thead th')).position"), "sticky", where)
            region.focus()
            pg.keyboard.press("ArrowRight")
            pg.wait_for_function(f"() => document.querySelector('{TABLE}').parentElement.scrollLeft > 0")
            self.assertEqual(pg.errs, [], where)

    @per_browser
    def test_the_rows_hold_still_under_reduced_motion(self, name, br):
        pg = self.ready(br, reduced="reduce")
        moving = pg.evaluate(f"""() => [...document.querySelectorAll('{TABLE} *')].filter(e => parseFloat(getComputedStyle(e).transitionDuration) > 0.001).length""")
        self.assertEqual(moving, 0, name)


if __name__ == "__main__":
    unittest.main()
