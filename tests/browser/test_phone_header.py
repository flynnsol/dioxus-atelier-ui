"""Browser tests for the phone header (DAU-164), in Chromium and Firefox, from the repo root:
.venv/bin/python tests/browser/test_phone_header.py (harness.py builds and serves the gallery)."""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness
from harness import per_browser
from playwright.sync_api import expect

setUpModule, tearDownModule = harness.start, harness.stop
PAGES = ("/", "/elements/button")
CONTROLS = ("#search-open", "#palette-picker", ".theme-toggle", ".nav-toggle")
MEASURE_JS = """sels => {
  const box = e => { const r = e.getBoundingClientRect(); return { l: r.left, r: r.right, t: r.top, b: r.bottom, w: r.width, h: r.height } };
  const nav = document.querySelector('header.nav'), inner = nav.querySelector('.nav-inner');
  return { header: nav.getBoundingClientRect().height, inner: inner.getBoundingClientRect().height,
           vw: document.documentElement.clientWidth,
           brand: box(nav.querySelector('.nav-brand a')), controls: sels.map(s => [s, box(nav.querySelector(s))]) } }"""


class PhoneHeader(harness.BrowserCase):
    REDUCED = "reduce"

    def page(self, br, path, width):
        pg = self.open(br, path, width=width, height=844)
        pg.evaluate("document.fonts.ready.then(() => true)")
        return pg

    def assert_one_row(self, pg, where):
        m = pg.evaluate(MEASURE_JS, list(CONTROLS))
        where = f"{where}: {m}"
        # 64px of content and the 1px bottom border (the --sidebar-top the shell already assumes).
        self.assertLessEqual(round(m["inner"]), 64, where)
        self.assertLessEqual(round(m["header"]), 65, where)
        parts = [("brand", m["brand"])] + m["controls"]
        for label, b in parts:
            self.assertGreaterEqual(b["l"], 1, f"{label} touches the left edge: {where}")
            self.assertLessEqual(b["r"], m["vw"] - 1, f"{label} touches the right edge: {where}")
            self.assertGreaterEqual(b["t"], 0, where)
            self.assertLessEqual(b["b"], m["header"], f"{label} is below the first row: {where}")
        for label, b in m["controls"]:
            self.assertGreaterEqual(round(b["w"]), 44, f"{label} target: {where}")
            self.assertGreaterEqual(round(b["h"]), 44, f"{label} target: {where}")
        # Left to right with a positive gap: brand, then the controls in order, none overlapping.
        for (a, x), (c, y) in zip(parts, parts[1:]):
            self.assertGreaterEqual(round(y["l"] - x["r"]), 4, f"{a} and {c} touch or overlap: {where}")
        return m

    @per_browser
    def test_the_phone_header_is_one_row_of_brand_and_compact_controls(self, name, br):
        for width in (390, 320):
            for path in PAGES:
                pg = self.page(br, path, width)
                self.assert_one_row(pg, f"{name} {path} {width}px")
                expect(pg.locator("#search-open")).to_have_accessible_name("Search")
                expect(pg.locator("#search-open .search-open-keys")).to_be_hidden()

    @per_browser
    def test_it_still_fits_in_303px_beside_a_classic_scrollbar(self, name, br):
        # 320px less a 17px classic scrollbar leaves 303px. The browser may draw a scrollbar of its own, so the
        # viewport is widened by that much to leave exactly 303px for the page.
        pg = self.page(br, "/elements/button", 303)
        own = pg.evaluate("innerWidth - document.documentElement.clientWidth")
        if own:
            pg = self.page(br, "/elements/button", 303 + own)
        self.assertEqual(pg.evaluate("document.documentElement.clientWidth"), 303)
        self.assert_one_row(pg, f"{name} 303px")

    @per_browser
    def test_at_767_it_is_still_the_phone_row(self, name, br):
        pg = self.page(br, "/elements/button", 767)
        self.assert_one_row(pg, f"{name} 767px")
        expect(pg.locator("#search-open .search-open-icon")).to_be_visible()

    @per_browser
    def test_from_768_search_is_the_pill_with_its_label_and_shortcut(self, name, br):
        for width in (768, 1280):
            pg = self.page(br, "/elements/button", width)
            s = pg.evaluate("""() => { const b = document.querySelector('#search-open'), l = b.querySelector('.search-open-label'), cs = getComputedStyle(b);
              return { w: b.getBoundingClientRect().width, pl: cs.paddingLeft, pr: cs.paddingRight, pos: getComputedStyle(l).position } }""")
            where = f"{name} {width}px: {s}"
            self.assertEqual((s["pl"], s["pr"], s["pos"]), ("24px", "24px", "static"), where)
            self.assertGreater(s["w"], 100, where)
            expect(pg.locator("#search-open")).to_have_accessible_name("Search")
            expect(pg.locator("#search-open")).to_contain_text("Search")
            expect(pg.locator("#search-open .search-open-icon")).to_be_hidden()
            expect(pg.locator("#search-open .search-open-keys")).to_be_visible()
            expect(pg.locator(".nav-toggle")).to_be_hidden()

    @per_browser
    def test_the_open_menu_leaves_room_between_the_row_and_the_first_link(self, name, br):
        pg = self.page(br, "/", 390)
        pg.click(".nav-toggle")
        expect(pg.locator(".nav-toggle")).to_have_attribute("aria-expanded", "true")
        r = pg.evaluate("""() => { const row = document.querySelector('.nav-toggle').getBoundingClientRect(), a = document.querySelector('.nav-list a'),
          t = document.createRange(); t.selectNodeContents(a); return { row: row.bottom, link: a.getBoundingClientRect().top, text: t.getBoundingClientRect().top } }""")
        # As before DAU-164: the library's 12px row gap, then the link's own 16px padding.
        self.assertGreaterEqual(round(r["link"] - r["row"]), 12, f"{name}: the first link is cramped against the row: {r}")
        self.assertGreaterEqual(round(r["text"] - r["row"]), 28, f"{name}: the first link's text is cramped against the row: {r}")


if __name__ == "__main__":
    unittest.main(verbosity=2)
