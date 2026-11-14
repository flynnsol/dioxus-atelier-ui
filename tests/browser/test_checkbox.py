"""Browser tests for Checkbox's hit area (DAU-181): the box stays small, but a 44px square level with it, from its start
edge over the gap towards the text, is the box's own target, so a tap near its corner toggles it. The square stays
inside its label (a point 4px outside the label on any side is never the box), neighbouring squares stay apart, and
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

# For each Checkbox: its box's size; whether every edge point of the 44px square from the box's start edge, level with
# it, hits the box; whether any point 4px outside the label (beside the box, and above and below it) hits the box; and
# the square with the label that holds it.
HIT_JS = """() => [...document.querySelectorAll('.checkbox > .checkbox-box')].map(b => {
  b.scrollIntoView({ block: 'center' });
  const r = b.getBoundingClientRect(), x0 = r.left, cx = r.left + 22, cy = r.top + r.height / 2, h = 21.5;
  const points = [[x0 + 0.5, cy - h], [x0 + 43.5, cy - h], [x0 + 0.5, cy + h], [x0 + 43.5, cy + h], [cx, cy - h], [cx, cy + h], [x0 + 0.5, cy], [x0 + 43.5, cy]];
  const label = b.parentElement.getBoundingClientRect(), y = window.scrollY;
  const outside = [[label.left - 4, cy], [label.right + 4, cy], [x0 + 10, label.top - 4], [x0 + 10, label.bottom + 4], [x0 + 40, label.top - 4], [x0 + 40, label.bottom + 4]];
  const mine = ([x, y]) => { const e = document.elementFromPoint(x, y); return !!e && b.contains(e) };
  return { name: b.parentElement.textContent.trim(), w: r.width, hit: points.every(mine), leaks: outside.filter(mine),
    l: x0, r: x0 + 44, t: cy - 22 + y, b: cy + 22 + y, labelLeft: label.left, labelRight: label.right, labelTop: label.top + y, labelBottom: label.bottom + y } })"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Checkbox(harness.BrowserCase):
    REDUCED = "reduce"

    @per_browser
    def test_the_small_box_owns_a_44px_square_inside_its_label_clear_of_its_neighbours(self, name, br):
        for path in PAGES:
            for width in (1280, 390, 320):
                pg = self.open(br, path, width=width, height=800, touch=width < 1280)
                pg.wait_for_selector(".checkbox")
                boxes = pg.evaluate(HIT_JS)
                where = f"{name} {path} {width}px"
                self.assertGreater(len(boxes), 0, where)
                for box in boxes:
                    self.assertLess(box["w"], 44, f"{where}: the box stays small: {box}")
                    self.assertTrue(box["hit"], f"{where}: the 44px square is not all the box's own: {box}")
                    self.assertEqual(box["leaks"], [], f"{where}: the box takes points outside its label: {box}")
                    self.assertGreaterEqual(box["l"], box["labelLeft"] - 0.5, f"{where}: it stays in its label: {box}")
                    self.assertLessEqual(box["r"], box["labelRight"] + 0.5, f"{where}: it stays in its label: {box}")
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
        pg.touchscreen.tap(r["x"] + 2, r["y"] + r["height"] / 2 - 20)   # the square's top start corner, 12px above the box
        expect(box).to_have_attribute("aria-checked", "true")
        expect(pg.get_by_role("checkbox", name="Both toppings")).to_have_attribute("aria-checked", "true")


if __name__ == "__main__":
    unittest.main()
