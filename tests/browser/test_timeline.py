"""Browser tests for Timeline (the release plan on /elements/timeline).

The timeline is a named ordered list of events with time elements, the current event is the current step, statuses
differ in shape and fill as well as colour, the switch shows the newest first, and it fits a 320px phone without
scrolling sideways. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_timeline.py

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

LIST = "#release-timeline"

# The style of the line under each event shown, to the next one (the last has none).
LINES_JS = f"() => [...document.querySelectorAll('{LIST} > li')].slice(0, -1).map(e => getComputedStyle(e, '::before').borderInlineStartStyle)"

MARKERS_JS = f"""() => [...document.querySelectorAll('{LIST} .timeline-marker')].map(m => {{ const s = getComputedStyle(m);
  return {{ fill: s.backgroundColor, style: s.borderTopStyle, halo: s.boxShadow !== 'none', glyph: m.querySelectorAll('svg').length }} }})"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Timeline(harness.BrowserCase):
    def titles(self, pg):
        return [t.strip() for t in pg.locator(f"{LIST} .timeline-title").all_inner_texts()]

    @per_browser
    def test_it_is_an_ordered_list_of_dated_events_with_the_current_step_marked(self, name, br):
        pg = self.open(br, "/elements/timeline")
        timeline = pg.get_by_role("list", name="Release 2.0")
        expect(timeline).to_have_count(1)
        self.assertEqual(pg.evaluate(f"document.querySelector('{LIST}').tagName"), "OL", name)
        expect(timeline.get_by_role("listitem")).to_have_count(5)
        current = pg.locator(f"{LIST} > li[aria-current=step]")
        expect(current).to_have_count(1)
        expect(current.locator(".timeline-title")).to_have_text("Current: Public beta")
        expect(pg.locator(f"{LIST} time").first).to_have_attribute("datetime", "2026-03-03")
        self.assertEqual(pg.locator(f"{LIST} .timeline-marker[aria-hidden=true]").count(), 5, name)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_statuses_differ_in_shape_and_fill_not_only_colour(self, name, br):
        pg = self.open(br, "/elements/timeline")
        done, _, current, upcoming, _ = pg.evaluate(MARKERS_JS)
        self.assertEqual((done["style"], done["glyph"]), ("solid", 1), f"{name}: done is solid with a tick")
        self.assertEqual((current["style"], current["glyph"], current["halo"]), ("solid", 1, True), f"{name}: current has a dot and a halo")
        self.assertEqual((upcoming["style"], upcoming["glyph"]), ("dashed", 0), f"{name}: upcoming is hollow and dashed")
        self.assertNotEqual(done["fill"], current["fill"], name)
        self.assertEqual(pg.evaluate(LINES_JS), ["solid", "solid", "dashed", "dashed"], name)

    @per_browser
    def test_the_switch_shows_the_newest_first_and_back(self, name, br):
        pg = self.open(br, "/elements/timeline")
        oldest_first = self.titles(pg)
        switch = pg.get_by_role("switch", name="Newest first")
        switch.click()
        expect(pg.locator(LIST)).to_have_attribute("reversed", "true")
        expect(pg.locator(f"{LIST} .timeline-title").first).to_have_text("Upcoming: Launch")
        # Newest first, the solid lines are still the stretches between done events (and from the current one back to
        # the last done), now at the foot.
        self.assertEqual(pg.evaluate(LINES_JS), ["dashed", "dashed", "solid", "solid"], name)
        self.assertEqual(self.titles(pg), oldest_first[::-1], name)
        expect(pg.locator(f"{LIST} > li[aria-current=step]")).to_have_count(1)
        switch.click()
        expect(pg.locator(f"{LIST} .timeline-title").first).to_have_text("Done: Kickoff")
        self.assertEqual(self.titles(pg), oldest_first, name)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_one_column_at_every_width_with_nothing_sideways(self, name, br):
        for width in (320, 390, 768, 1280):
            pg = self.open(br, "/elements/timeline", width=width, height=900, reduced="reduce")
            pg.locator(f"{LIST} li").first.wait_for()
            self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, f"{name} {width}")
            boxes = pg.evaluate(f"[...document.querySelectorAll('{LIST} .timeline-marker')].map(e => {{ const r = e.getBoundingClientRect(); return [Math.round(r.left), r.top] }})")
            self.assertEqual(len({b[0] for b in boxes}), 1, f"{name} {width}: one column")
            self.assertEqual([b[1] for b in boxes], sorted(b[1] for b in boxes), f"{name} {width}")
            right = pg.evaluate(f"Math.max(...[...document.querySelectorAll('{LIST} *')].map(e => e.getBoundingClientRect().right))")
            self.assertLessEqual(right, width, f"{name} {width}")
            self.assert_demo_fits(pg, f"{name} {width}")


if __name__ == "__main__":
    unittest.main()
