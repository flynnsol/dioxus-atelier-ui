"""Browser tests for Checkbox's hit area (DAU-181): the box stays small, but the 44px square round it is the box's own
target, so a tap near its corner toggles it; neighbouring squares stay apart and inside their own labels' rows, and
nothing touches. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_checkbox.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser
import test_widgets   # the touching guard; a module import, so its test classes do not run here

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

PAGES = ("/elements/checkbox",)   # the Questionnaire shows its checkboxes only on a later step

# For each Checkbox: its box's size, whether every edge point of the 44px square round its centre hits the box, and
# the square with the label that holds it.
HIT_JS = """() => [...document.querySelectorAll('.checkbox > .checkbox-box')].map(b => {
  b.scrollIntoView({ block: 'center' });
  const r = b.getBoundingClientRect(), cx = r.left + r.width / 2, cy = r.top + r.height / 2, h = 21.5;
  const points = [[cx - h, cy - h], [cx + h, cy - h], [cx - h, cy + h], [cx + h, cy + h], [cx, cy - h], [cx, cy + h], [cx - h, cy], [cx + h, cy]];
  const label = b.parentElement.getBoundingClientRect(), y = window.scrollY;
  return { name: b.parentElement.textContent.trim(), w: r.width, hit: points.every(([x, y]) => { const e = document.elementFromPoint(x, y); return !!e && b.contains(e) }),
    l: cx - 22, r: cx + 22, t: cy - 22 + y, b: cy + 22 + y, labelTop: label.top + y, labelBottom: label.bottom + y } })"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Checkbox(harness.BrowserCase):
    REDUCED = "reduce"

    @per_browser
    def test_the_small_box_owns_a_44px_square_that_stays_clear_of_its_neighbours(self, name, br):
        for path in PAGES:
            for width in (1280, 390, 320):
                pg = self.open(br, path, width=width, height=800, touch=width < 1280)
                pg.wait_for_selector(".checkbox")
                boxes = pg.evaluate(HIT_JS)
                where = f"{name} {path} {width}px"
                self.assertGreater(len(boxes), 0, where)
                for box in boxes:
                    self.assertLess(box["w"], 44, f"{where}: the box stays small: {box}")
                    self.assertTrue(box["hit"], f"{where}: the 44px square round the box is not all its own: {box}")
                    self.assertGreaterEqual(box["t"], box["labelTop"] - 0.5, f"{where}: it stays in its row: {box}")
                    self.assertLessEqual(box["b"], box["labelBottom"] + 0.5, f"{where}: it stays in its row: {box}")
                for i, a in enumerate(boxes):
                    for b in boxes[i + 1:]:
                        apart = a["r"] <= b["l"] or b["r"] <= a["l"] or a["b"] <= b["t"] or b["b"] <= a["t"]
                        self.assertTrue(apart, f"{where}: {a['name']} and {b['name']} overlap")
                pg.evaluate("window.scrollTo(0, 0)")   # as the Layout guard sees it: the sticky header is over the title once scrolled
                pg.wait_for_timeout(100)
                self.assertEqual(pg.evaluate(test_widgets.Layout.TOUCHING_JS), [], where)
                self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_tap_near_the_corner_of_the_square_toggles_the_box(self, name, br):
        pg = self.open(br, PAGES[0], width=390, height=800, touch=True)
        box = pg.get_by_role("checkbox", name="Olives")
        expect(box).to_have_attribute("aria-checked", "false")
        r = box.bounding_box()
        pg.touchscreen.tap(r["x"] + r["width"] / 2 - 20, r["y"] + r["height"] / 2 - 20)
        expect(box).to_have_attribute("aria-checked", "true")
        expect(pg.get_by_role("checkbox", name="Both toppings")).to_have_attribute("aria-checked", "true")


if __name__ == "__main__":
    unittest.main()
