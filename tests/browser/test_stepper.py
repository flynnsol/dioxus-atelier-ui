"""Browser tests for Stepper (DAU-121): the done, current and upcoming states in words, in data-state and by marker
shape; Next and Back move the current step; only done steps are buttons, chosen by click or by keyboard to go back;
a horizontal stepper is a row on a wide screen and a column on a phone that fits the screen. In Chromium and Firefox.
Run from the repo root:

    .venv/bin/python tests/browser/test_stepper.py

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

PAGE = "/elements/stepper"
ROW = "#stepper-demo .stepper"
STEPS = ROW + " > li"

STATES_JS = """sel => [...document.querySelectorAll(sel)].map(li => ({
  state: li.dataset.state, current: li.getAttribute('aria-current'), word: li.querySelector('.sr-only').textContent,
  marker: li.querySelector('.stepper-marker').textContent, button: !!li.querySelector('button'),
  fill: getComputedStyle(li.querySelector('.stepper-marker')).backgroundColor }))"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Stepper(harness.BrowserCase):
    def states(self, pg):
        return pg.evaluate(STATES_JS, STEPS)

    @per_browser
    def test_each_step_says_its_state_and_shows_it_by_shape(self, name, br):
        pg = self.open(br, PAGE)
        expect(pg.locator(STEPS)).to_have_count(4)
        s = self.states(pg)
        self.assertEqual([x["state"] for x in s], ["done", "current", "upcoming", "upcoming"], s)
        self.assertEqual([x["current"] for x in s], [None, "step", None, None], s)
        self.assertEqual([x["word"] for x in s], [", completed", ", current", ", upcoming", ", upcoming"], s)
        self.assertEqual([x["marker"] for x in s], ["✓", "2", "3", "4"], "a check mark, then numbers")
        self.assertEqual([x["button"] for x in s], [True, False, False, False], "only the done step is a button")
        transparent = ("rgba(0, 0, 0, 0)", "transparent")
        self.assertNotIn(s[1]["fill"], transparent, "the current marker is filled")
        self.assertIn(s[2]["fill"], transparent, "an upcoming marker is hollow")
        self.assertEqual(pg.locator(ROW).get_attribute("aria-label"), "Checkout steps")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_next_and_back_move_the_current_step_and_a_done_step_goes_back(self, name, br):
        pg = self.open(br, PAGE)
        current = pg.locator(ROW + ' > li[aria-current="step"] .stepper-title')
        expect(current).to_have_text("Shipping")
        pg.click("#stepper-next")
        pg.click("#stepper-next")
        expect(current).to_have_text("Review")
        expect(pg.locator(ROW + " button.stepper-target")).to_have_count(3)
        expect(pg.locator("#stepper-vertical [aria-current=step] .stepper-title")).to_have_text("Review")
        pg.click("#stepper-next")
        expect(pg.locator(ROW + ' [aria-current="step"]')).to_have_count(0)
        expect(pg.locator("#stepper-status")).to_have_text("All steps done")
        pg.locator(ROW + " button.stepper-target").nth(1).click()
        expect(current).to_have_text("Shipping")
        pg.click("#stepper-back")
        expect(current).to_have_text("Account")
        expect(pg.locator(ROW + " button")).to_have_count(0)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_done_step_is_reached_by_tab_and_chosen_by_enter(self, name, br):
        pg = self.open(br, PAGE)
        pg.click("#stepper-next")   # Review is current: Account and Shipping are done
        pg.click("#stepper-next")
        first = pg.locator(ROW + " button.stepper-target").first
        first.focus()
        expect(first).to_be_focused()
        pg.keyboard.press("Tab")
        expect(pg.locator(ROW + " button.stepper-target").nth(1)).to_be_focused()
        pg.keyboard.press("Enter")
        expect(pg.locator(ROW + ' > li[aria-current="step"] .stepper-title')).to_have_text("Shipping")
        self.assertGreaterEqual(first.bounding_box()["height"], 43.99, "a 44px target")

    @per_browser
    def test_a_row_on_a_wide_screen_and_a_column_that_fits_a_phone(self, name, br):
        pg = self.open(br, PAGE)
        tops = pg.evaluate("sel => [...document.querySelectorAll(sel)].map(li => li.getBoundingClientRect().top)", STEPS)
        self.assertEqual(len(set(round(t) for t in tops)), 1, f"one row: {tops}")
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=780)
            pg.locator(ROW).wait_for()
            tops = pg.evaluate("sel => [...document.querySelectorAll(sel)].map(li => li.getBoundingClientRect().top)", STEPS)
            self.assertEqual(tops, sorted(tops), tops)
            self.assertEqual(len(set(round(t) for t in tops)), 4, f"stacked: {tops}")
            self.assert_demo_fits(pg, f"{name} {width}px")

    @per_browser
    def test_under_reduced_motion_nothing_transitions(self, name, br):
        pg = self.open(br, PAGE, reduced="reduce")
        pg.click("#stepper-next")
        pg.click("#stepper-next")
        dur = pg.eval_on_selector(ROW + " button.stepper-target", "b => getComputedStyle(b).transitionDuration")
        self.assertIn(dur, ("0s", "0ms"), dur)


if __name__ == "__main__":
    unittest.main()
