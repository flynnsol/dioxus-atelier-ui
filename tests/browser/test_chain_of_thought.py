"""Browser tests for ChainOfThought (DAU-98): the summary is a disclosure button that opens and closes with the
keyboard, it reads "Thinking..." with a spinner until the demo finishes it and then "Thought for 12s" and closes,
and on a phone it fits the screen with 44px targets. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_chain_of_thought.py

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

PAGE = "/elements/chain-of-thought"
LIVE = "#chain-demo .chain-of-thought >> nth=0"
DONE = "#chain-demo .chain-of-thought >> nth=1"
FINISH = "#chain-finish"

# The furthest right edge of anything in the demo, and the shortest button in it.
FIT_JS = """() => { const fill = document.querySelector('.component-page-demo-fill');
  const right = Math.max(...[...fill.querySelectorAll('*')].map(e => e.getBoundingClientRect().right));
  const heights = [...fill.querySelectorAll('button')].map(b => b.getBoundingClientRect().height);
  return { right, width: document.documentElement.clientWidth, scroll: document.documentElement.scrollWidth, shortest: Math.min(...heights) } }"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class ChainOfThought(harness.BrowserCase):
    def head(self, pg, which):
        return pg.locator(which).locator(".reasoning-head")

    @per_browser
    def test_the_summary_opens_and_closes_from_the_keyboard(self, name, br):
        pg = self.open(br, PAGE)
        head = self.head(pg, DONE)
        body = pg.locator(DONE).locator(".chain-of-thought-steps")
        expect(head).to_have_attribute("aria-expanded", "false")
        expect(body).to_be_hidden()
        self.assertEqual(pg.locator("#" + head.get_attribute("aria-controls")).get_attribute("role"), "region")
        head.focus()
        pg.keyboard.press("Enter")
        expect(head).to_have_attribute("aria-expanded", "true")
        expect(body).to_be_visible()
        pg.keyboard.press("Space")
        expect(head).to_have_attribute("aria-expanded", "false")
        expect(body).to_be_hidden()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_it_says_thinking_until_finished_then_how_long_and_closes(self, name, br):
        pg = self.open(br, PAGE)
        head = self.head(pg, LIVE)
        expect(head).to_contain_text("Thinking...")
        expect(head.locator(".spinner-ring")).to_be_visible()
        expect(head).to_have_attribute("aria-expanded", "true")
        expect(pg.locator(LIVE).locator(".reasoning-body")).to_have_attribute("aria-busy", "true")
        pg.click(FINISH)
        expect(head).to_contain_text("Thought for 12s")
        expect(head.locator(".spinner-ring")).to_have_count(0)
        expect(head).to_have_attribute("aria-expanded", "false")
        expect(pg.locator(LIVE).locator(".reasoning-body")).to_have_attribute("aria-busy", "false")
        # The reader's own choice sticks when it streams again.
        head.click()
        expect(head).to_have_attribute("aria-expanded", "true")
        pg.click(FINISH)
        expect(head).to_contain_text("Thinking...")
        pg.click(FINISH)
        expect(head).to_contain_text("Thought for 12s")
        expect(head).to_have_attribute("aria-expanded", "true")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_spinner_holds_still_for_reduced_motion(self, name, br):
        pg = self.open(br, PAGE, reduced="reduce")
        ring = self.head(pg, LIVE).locator(".spinner-ring")
        expect(ring).to_be_visible()
        self.assertEqual(ring.evaluate("e => getComputedStyle(e).animationName"), "none")

    @per_browser
    def test_on_a_phone_it_fits_the_screen_with_44px_targets(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=780)
            self.head(pg, DONE).click()
            expect(self.head(pg, DONE)).to_have_attribute("aria-expanded", "true")
            fit = pg.evaluate(FIT_JS)
            self.assertLessEqual(fit["right"], fit["width"] + 0.5, f"{name} {width}px: {fit}")
            self.assertLessEqual(fit["scroll"], fit["width"], f"{name} {width}px: {fit}")
            self.assertGreaterEqual(round(fit["shortest"]), 44, f"{name} {width}px: {fit}")


if __name__ == "__main__":
    unittest.main()
