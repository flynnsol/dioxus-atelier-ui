"""Browser tests for Plan (DAU-100): as the demo finishes steps, the summary (the one polite live region), the
progress bar and the step marked aria-current="step" move on together; and on a phone it fits the screen. In
Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_plan.py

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

PAGE = "/elements/plan"
PLAN = "#plan-demo .plan"
CURRENT = PLAN + ' [aria-current="step"]'


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Plan(harness.BrowserCase):
    @per_browser
    def test_finishing_steps_moves_the_summary_the_bar_and_the_current_step(self, name, br):
        pg = self.open(br, PAGE)
        summary, bar = pg.locator(PLAN + " .plan-summary"), pg.locator(PLAN + " [role=progressbar]")
        self.assertEqual(pg.locator(PLAN + " [aria-live]").count(), 1)
        self.assertEqual(summary.get_attribute("aria-live"), "polite")
        for done, title in ((1, "Run the migration"), (2, "Check the row counts"), (3, "Switch the app over"), (4, "Remove the old tables")):
            expect(summary).to_have_text(f"{done} of 5 steps done")
            expect(bar).to_have_attribute("aria-valuenow", str(done))
            expect(pg.locator(CURRENT)).to_have_count(1)
            expect(pg.locator(CURRENT + " .task-title")).to_contain_text(title)
            expect(pg.locator(CURRENT + " .task")).to_have_class("task task--running")
            pg.click("#plan-next")
        expect(summary).to_have_text("5 of 5 steps done")
        expect(pg.locator(CURRENT)).to_have_count(0)
        expect(pg.locator("#plan-next")).to_be_disabled()
        pg.click("#plan-reset")
        expect(summary).to_have_text("1 of 5 steps done")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_current_step_is_marked_by_more_than_colour(self, name, br):
        pg = self.open(br, PAGE)
        now = pg.locator(CURRENT + " .plan-now")
        expect(now).to_have_text("Now")
        looks = pg.evaluate("""sel => [...document.querySelectorAll(sel + ' .plan-step')].map(li => {
            const s = getComputedStyle(li); return { current: li.getAttribute('aria-current'), edge: s.borderInlineStartColor, fill: s.backgroundColor } })""", PLAN)
        current = [l for l in looks if l["current"] == "step"]
        others = [l for l in looks if l["current"] is None]
        self.assertEqual(len(current), 1, looks)
        for other in others:   # an accent edge and a raised fill that no other step has
            self.assertNotEqual(current[0]["edge"], other["edge"], looks)
            self.assertNotEqual(current[0]["fill"], other["fill"], looks)

    @per_browser
    def test_on_a_phone_it_fits_the_screen_with_44px_targets(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=780)
            pg.locator(CURRENT).wait_for()
            self.assert_demo_fits(pg, f"{name} {width}px")


if __name__ == "__main__":
    unittest.main()
