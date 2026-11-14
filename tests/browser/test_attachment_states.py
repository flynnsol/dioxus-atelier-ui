"""Browser tests for Attachment's loading and failed states (DAU-184): a loading chip says so in words, its progress bar
(indeterminate without a percent, still for reduced motion) hidden from screen readers; a failed chip says why in the
danger colour, and with announce a status region reads out a change from loading to failed; its 44px retry button works
by click, Enter and tap, with focus moving to the button that replaces it. In Chromium and Firefox.
Run from the repo root:

    .venv/bin/python tests/browser/test_attachment_states.py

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

PAGE = "/elements/attachment"
STATES = "#attachment-states"
BAR = '[role=progressbar][aria-label="Loading {}"]'


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class AttachmentStates(harness.BrowserCase):
    @per_browser
    def test_a_loading_chip_says_it_once_and_its_bar_holds_still_for_reduced_motion(self, name, br):
        pg = self.open(br, PAGE, reduced="reduce")
        bar = pg.locator(BAR.format("slides.pptx"))
        expect(bar).to_have_attribute("aria-valuenow", "42")
        # The words say it; the bar would say it again, so screen readers skip it, and nothing is aria-busy.
        expect(pg.locator(STATES).get_by_role("progressbar")).to_have_count(0)
        expect(pg.locator(STATES + " .attachment-progress[aria-hidden=true] [role=progressbar]")).to_have_count(2)
        expect(pg.locator(STATES + " [aria-busy]")).to_have_count(0)
        sweep = pg.locator(BAR.format("recording.wav"))
        self.assertIsNone(sweep.get_attribute("aria-valuenow"))
        self.assertEqual(sweep.locator(".progress-bar").evaluate("b => getComputedStyle(b).animationName"), "none")
        inside = pg.evaluate(f"""[...document.querySelectorAll('{STATES} .attachment--loading')].map(c => {{
          const r = c.getBoundingClientRect(), b = c.querySelector('.progress').getBoundingClientRect();
          return b.left >= r.left && b.right <= r.right }})""")
        self.assertEqual(inside, [True, True], f"{name}: each bar stays inside its chip")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_failed_chip_says_why_in_the_danger_colour(self, name, br):
        pg = self.open(br, PAGE)
        chip = pg.locator(STATES + " .attachment--error")
        expect(chip.locator(".attachment-meta")).to_have_text("Failed: over 25 MB")
        colours = chip.evaluate("c => [getComputedStyle(c).borderTopColor, getComputedStyle(c.querySelector('.attachment-meta')).color]")
        self.assertEqual(colours[0], colours[1], f"{name}: the border and the words share the danger colour")

    @per_browser
    def test_retry_and_cancel_work_by_keyboard_and_focus_follows(self, name, br):
        pg = self.open(br, PAGE)
        retry = pg.get_by_role("button", name="Retry dataset.csv")
        retry.focus()
        pg.keyboard.press("Enter")
        expect(pg.locator(BAR.format("dataset.csv"))).to_have_count(1)
        remove = pg.get_by_role("button", name="Remove dataset.csv")
        expect(remove).to_be_focused()
        status = pg.locator(STATES + " [role=status]")
        expect(status).to_have_text("")   # loading: the region waits, empty
        pg.keyboard.press("Space")
        expect(retry).to_be_focused()
        expect(status).to_have_text("Failed: over 25 MB")   # the same region, filled: read out
        self.assertEqual(pg.evaluate("document.querySelectorAll('#attachment-states [role=status]').length"), 1)
        retry.click()
        expect(remove).to_be_focused()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_on_a_phone_retry_is_a_44px_tap_target_and_the_demo_fits(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800, touch=True)
            retry = pg.get_by_role("button", name="Retry dataset.csv")
            box = retry.bounding_box()
            self.assertGreaterEqual(min(box["width"], box["height"]), 43.99, f"{name} {width}px: {box}")
            self.assert_demo_fits(pg, f"{name} {width}px")
            retry.tap()
            expect(pg.locator(BAR.format("dataset.csv"))).to_have_count(1)
            self.assert_demo_fits(pg, f"{name} {width}px loading")


if __name__ == "__main__":
    unittest.main()
