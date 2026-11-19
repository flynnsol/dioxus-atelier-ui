"""Browser tests for Marquee (DAU-123): it moves, and stops while the pointer is over it, while anything in it has
focus and with its Pause button (which then reads Play); its looping copy is hidden from screen readers and out of
the tab order; under reduced motion it never moves, the copy and button are gone and the items wrap; on a phone it
fits the screen. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_marquee.py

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

PAGE = "/elements/marquee"
M = "#marquee-demo .marquee"
TRACK = M + " .marquee-track"
STATE_JS = "sel => getComputedStyle(document.querySelector(sel)).animationPlayState"
X_JS = "sel => new DOMMatrix(getComputedStyle(document.querySelector(sel)).transform).m41"
CLOCK_JS = "sel => document.querySelector(sel).getAnimations()[0].currentTime"
# How far the track travels in two 60 Hz frames: half its width (one loop) over the loop's duration in seconds.
TWO_FRAMES_JS = "sel => { const t = document.querySelector(sel); return t.offsetWidth / 2 / parseFloat(getComputedStyle(t).animationDuration) * 2 / 60 }"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Marquee(harness.BrowserCase):
    def play_state(self, pg):
        return pg.evaluate(STATE_JS, TRACK)

    def wait_state(self, pg, state):
        pg.wait_for_function(f"sel => getComputedStyle(document.querySelector(sel)).animationPlayState === '{state}'", arg=TRACK)

    @per_browser
    def test_it_moves_and_its_button_pauses_and_plays_it(self, name, br):
        pg = self.open(br, PAGE)
        self.assertEqual(pg.locator(M).get_attribute("role"), "region")
        self.assertEqual(pg.locator(M).get_attribute("aria-label"), "Teams that build with Atelier")
        self.assertEqual(self.play_state(pg), "running")
        start = pg.evaluate(X_JS, TRACK)
        pg.wait_for_function(f"([sel, x]) => new DOMMatrix(getComputedStyle(document.querySelector(sel)).transform).m41 !== x", arg=[TRACK, start])
        button = pg.locator(M + " .marquee-toggle")
        expect(button).to_have_text("❚❚Pause")
        box = button.bounding_box()
        self.assertGreaterEqual(min(box["width"], box["height"]), 43.99, box)
        button.click()
        expect(pg.locator(M)).to_have_attribute("data-state", "paused")
        expect(button).to_have_text("▶Play")
        self.wait_state(pg, "paused")
        # The pause takes hold when the animation is ready; from then its clock must not move at all.
        pg.evaluate("sel => document.querySelector(sel).getAnimations()[0].ready.then(() => true)", TRACK)
        clock, held = pg.evaluate(CLOCK_JS, TRACK), pg.evaluate(X_JS, TRACK)
        pg.wait_for_timeout(300)   # a still frame must stay still: nothing to wait on but time
        self.assertEqual(pg.evaluate(CLOCK_JS, TRACK), clock)
        # Firefox can keep reporting the transform it sampled a few ms after the held time, then correct it to the held
        # time at some later restyle (measured: 2-11 ms, up to 0.16px back). So allow two frames' travel; moving, the
        # track would go about nine times that in 300 ms.
        self.assertAlmostEqual(pg.evaluate(X_JS, TRACK), held, delta=pg.evaluate(TWO_FRAMES_JS, TRACK))
        # Play takes effect at once, with the pointer still over the button and focus still on it.
        button.click()
        expect(button).to_have_text("❚❚Pause")
        expect(button).to_be_focused()
        self.wait_state(pg, "running")
        # And by keyboard: Space on the focused button pauses and plays.
        pg.keyboard.press(" ")
        self.wait_state(pg, "paused")
        pg.keyboard.press(" ")
        self.wait_state(pg, "running")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_it_pauses_under_the_pointer_and_while_something_in_it_has_focus(self, name, br):
        pg = self.open(br, PAGE)
        self.wait_state(pg, "running")
        pg.locator(M + " .marquee-viewport").hover()
        self.wait_state(pg, "paused")
        pg.locator(M + " .marquee-toggle").hover()   # over the button it keeps going
        self.wait_state(pg, "running")
        pg.locator(M + " .marquee-group").first.locator("a").focus()
        self.wait_state(pg, "paused")
        pg.keyboard.press("Tab")                      # on to the button: it moves again
        expect(pg.locator(M + " .marquee-toggle")).to_be_focused()
        self.wait_state(pg, "running")

    @per_browser
    def test_the_copy_is_hidden_and_tab_never_reaches_it(self, name, br):
        pg = self.open(br, PAGE)
        copy = pg.locator(M + ' .marquee-group[aria-hidden="true"]')
        expect(copy).to_have_count(1)
        self.assertIsNotNone(copy.get_attribute("inert"))
        # Tab from the first copy's link goes to the Pause button, past the copy's link.
        pg.locator(M + " .marquee-group").first.locator("a").focus()
        pg.keyboard.press("Tab")
        expect(pg.locator(M + " .marquee-toggle")).to_be_focused()
        self.assertEqual(pg.evaluate("sel => document.querySelector(sel).querySelector('[aria-hidden=true] a') === document.activeElement", M), False)

    @per_browser
    def test_under_reduced_motion_it_holds_still_and_the_items_wrap(self, name, br):
        for width in (1280, 320):
            pg = self.open(br, PAGE, width=width, reduced="reduce")
            pg.locator(M).wait_for()
            look = pg.evaluate("""sel => { const m = document.querySelector(sel), t = m.querySelector('.marquee-track');
                const g = m.querySelectorAll('.marquee-group');
                return { name: getComputedStyle(t).animationName, copy: getComputedStyle(g[1]).display, button: getComputedStyle(m.querySelector('.marquee-toggle')).display,
                         wrap: getComputedStyle(g[0]).flexWrap, right: g[0].getBoundingClientRect().right, view: m.getBoundingClientRect().right } }""", M)
            self.assertEqual(look["name"], "none", look)
            self.assertEqual(look["copy"], "none", look)
            self.assertEqual(look["button"], "none", look)
            self.assertEqual(look["wrap"], "wrap", look)
            self.assertLessEqual(look["right"], look["view"] + 0.5, f"the items wrap inside it: {look}")

    @per_browser
    def test_on_a_phone_it_fits_the_screen(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=780)
            pg.locator(M).wait_for()
            # Not assert_demo_fits: the moving track is wider than the screen on purpose, clipped by the viewport.
            fit = pg.evaluate("""() => ({ scroll: document.documentElement.scrollWidth, width: document.documentElement.clientWidth,
                right: Math.max(...[...document.querySelectorAll('.marquee')].map(m => m.getBoundingClientRect().right)) })""")
            self.assertLessEqual(fit["scroll"], fit["width"], fit)
            self.assertLessEqual(fit["right"], fit["width"] + 0.5, fit)


if __name__ == "__main__":
    unittest.main()
