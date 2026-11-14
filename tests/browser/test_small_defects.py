"""Browser tests for small visual defects (DAU-185): an avatar group's initials are not covered by the next circle at
any width; a wrapped attached button group rounds the ends of every line, not only the first and last button. (The
soft accent badge's contrast on the page is in the contrast audit in test_widgets.) In Chromium and Firefox. Run
from the repo root:

    .venv/bin/python tests/browser/test_small_defects.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

# For each avatar in a group that the next one overlaps: the right edge of its letters and the left edge of the next
# circle with its ring (the ring is drawn in the page colour, so it hides what it covers too).
COVERED_JS = """() => [...document.querySelectorAll('.avatar-group > .avatar + .avatar')].map(next => {
  const prev = next.previousElementSibling, range = document.createRange(); range.selectNodeContents(prev);
  const text = range.getBoundingClientRect();
  return { letters: prev.textContent.trim(), right: text.right, next: next.getBoundingClientRect().left - 2, image: !!prev.querySelector('img') } })
  .filter(a => !a.image && a.letters)"""

# For each attached row: each button's box and its four corner radii (start-start, start-end, end-start, end-end).
CORNERS_JS = """() => [...document.querySelectorAll('.button-group--horizontal.button-group--attached')].map(g => [...g.children].map(b => {
  const s = getComputedStyle(b), r = b.getBoundingClientRect();
  return { name: b.textContent.trim(), top: Math.round(r.top + r.height / 2),
    ss: parseFloat(s.borderStartStartRadius), se: parseFloat(s.borderStartEndRadius), es: parseFloat(s.borderEndStartRadius), ee: parseFloat(s.borderEndEndRadius) } }))"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class SmallDefects(harness.BrowserCase):
    @per_browser
    def test_no_avatar_group_covers_the_initials_of_the_circle_before(self, name, br):
        for width in (1280, 390, 320):
            pg = self.open(br, "/elements/avatar-group", width=width, height=800, touch=width < 1280)
            rows = pg.evaluate(COVERED_JS)
            self.assertTrue(rows, f"{name} {width}px: no overlapping initials to check")
            for row in rows:
                self.assertLessEqual(row["right"], row["next"] + 0.5, f"{name} {width}px: {row['letters']} is covered: {row}")

    @per_browser
    def test_a_wrapped_attached_group_rounds_the_ends_of_every_line(self, name, br):
        wrapped = 0
        for width in (1280, 390, 320):
            pg = self.open(br, "/elements/button-group", width=width, height=800, touch=width < 1280)
            pg.wait_for_timeout(200)
            for group in pg.evaluate(CORNERS_JS):
                for i, b in enumerate(group):
                    starts = i == 0 or abs(group[i - 1]["top"] - b["top"]) > 4
                    ends = i == len(group) - 1 or abs(group[i + 1]["top"] - b["top"]) > 4
                    wrapped += starts and i > 0
                    where = f"{name} {width}px {b['name']}: {b}"
                    self.assertEqual(starts, b["ss"] > 0 and b["es"] > 0, f"line start rounded, others square: {where}")
                    self.assertEqual(ends, b["se"] > 0 and b["ee"] > 0, f"line end rounded, others square: {where}")
        self.assertGreater(wrapped, 0, f"{name}: no attached group wrapped at any width, so nothing was checked")

    @per_browser
    def test_detaching_a_wrapped_group_stops_the_script_and_attaching_it_again_restarts_it(self, name, br):
        pg = self.open(br, "/elements/button-group", width=320, height=800, touch=True)
        group = pg.get_by_role("group", name="Text alignment")
        marks = "g => [g.querySelectorAll('[data-line-start], [data-line-end]').length, Object.keys(window.__atelierLines || {}).length]"
        pg.wait_for_function("() => document.querySelector('[data-line-end]')")
        self.assertEqual(group.evaluate(marks), [3, 1], f"{name}: wrapped in two lines, all three buttons start or end one")
        pg.locator("#button-group-attach").tap()
        pg.wait_for_function("() => !document.querySelector('.button-group--attached')")
        pg.wait_for_timeout(100)
        self.assertEqual(group.evaluate(marks), [0, 0], f"{name}: detached, no marks and no observers are left")
        pg.locator("#button-group-attach").tap()
        pg.wait_for_function("() => document.querySelector('.button-group--attached [data-line-end]')")
        self.assertEqual(group.evaluate(marks), [3, 1], f"{name}: attached again, the lines are marked again")
        pg.evaluate("() => { history.pushState(null, '', '/elements/badge'); dispatchEvent(new PopStateEvent('popstate')) }")
        pg.wait_for_function("() => location.pathname === '/elements/badge' && !document.querySelector('.button-group')")
        pg.wait_for_timeout(100)
        self.assertEqual(pg.evaluate("Object.keys(window.__atelierLines || {}).length"), 0, f"{name}: unmounted, the observers stop")
        self.assertEqual(pg.errs, [])


if __name__ == "__main__":
    unittest.main()
