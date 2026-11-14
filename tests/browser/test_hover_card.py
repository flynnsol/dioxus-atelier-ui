"""Browser tests for HoverCard (DAU-75, WCAG 1.4.13): from 48rem the pointer opens it after the intent delay and focus
at once, the pointer can move onto the card and it stays, it closes once the pointer leaves both, Tab reaches the link
inside it, Escape dismisses it wherever focus is (focus in the card goes back to the trigger) and inside a dialog
closes only the card; narrower than 48rem hovering does nothing, and on a phone a tap opens it as a sheet on screen,
clear of its trigger, that a tap outside closes. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_hover_card.py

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

PAGE = "/elements/hover-card"
ADA, GRACE, ALAN = "#hc-ada", "#hc-grace", "#hc-alan"
RECT_JS = "s => { const r = document.querySelector(s).getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom] }"
# Records when the card's root first turns open, so the intent delay can be measured without sleeping.
WATCH_JS = """sel => { const w = document.querySelector(sel); window.openedAt = null;
  new MutationObserver(() => { if (w.dataset.state === 'open' && window.openedAt === null) window.openedAt = performance.now() })
    .observe(w, { attributes: true, attributeFilter: ['data-state'] }); return performance.now() }"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class HoverCard(harness.BrowserCase):
    REDUCED = "reduce"

    def state(self, pg, root, want):
        expect(pg.locator(root)).to_have_attribute("data-state", want)
        if want == "open":
            expect(pg.locator(root + "-card")).to_be_visible()
        else:
            expect(pg.locator(root + "-card")).to_be_hidden()

    def stays(self, pg, root, want, ms):
        """`root` keeps `data-state` `want` for `ms`: the opposite state must not turn up within that time."""
        other = "closed" if want == "open" else "open"
        with self.assertRaises(AssertionError, msg=f"{root} turned {other} within {ms}ms"):
            expect(pg.locator(root)).to_have_attribute("data-state", other, timeout=ms)

    def ready(self, br, width=1280, height=900, touch=False):
        pg = self.open(br, PAGE, width, height, touch=touch)
        pg.wait_for_selector(GRACE + "[data-dioxus-id]")   # the root's listeners are attached
        return pg

    @per_browser
    def test_the_pointer_opens_it_after_the_delay_and_can_move_onto_it(self, name, br):
        pg = self.ready(br)
        t0 = pg.evaluate(WATCH_JS, ADA)
        pg.hover(ADA + "-trigger")
        self.state(pg, ADA, "open")
        self.assertGreaterEqual(pg.evaluate("openedAt") - t0, 400, "it waited for the intent delay (500ms)")
        expect(pg.locator(ADA)).to_have_attribute("data-listening", "1")   # the Escape listener is in
        (l, t, r, b) = pg.evaluate(RECT_JS, ADA + "-card")
        pg.mouse.move((l + r) / 2, t + 4, steps=8)   # across the gap onto the card
        self.stays(pg, ADA, "open", 700)              # longer than the close delay
        pg.mouse.move(5, 890)                         # away from the trigger and the card
        self.state(pg, ADA, "closed")
        expect(pg.locator(ADA)).not_to_have_attribute("data-listening", "1")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_narrower_than_48rem_hovering_does_nothing_but_focus_opens_it(self, name, br):
        pg = self.ready(br, 700, 900)
        pg.hover(ADA + "-trigger")
        self.stays(pg, ADA, "closed", 900)            # the open delay has long run out
        pg.focus(ADA + "-trigger")
        self.state(pg, ADA, "open")
        self.assertEqual(pg.evaluate("sel => getComputedStyle(document.querySelector(sel)).position", ADA + "-card"), "fixed")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_focus_opens_it_at_once_tab_reaches_its_link_and_escape_returns_focus(self, name, br):
        pg = self.ready(br)
        pg.focus(GRACE + "-trigger")
        self.state(pg, GRACE, "open")
        pg.keyboard.press("Tab")
        expect(pg.locator(GRACE + "-card a")).to_be_focused()   # the card's link follows the trigger
        self.state(pg, GRACE, "open")                            # and focus inside keeps it open
        pg.keyboard.press("Escape")
        self.state(pg, GRACE, "closed")
        expect(pg.locator(GRACE + "-trigger")).to_be_focused()
        self.stays(pg, GRACE, "closed", 500)                     # focus coming back did not undo the dismissal
        pg.keyboard.press("Tab")                                 # on past the dismissed card
        pg.keyboard.press("Shift+Tab")                           # focus coming back brings it back
        self.state(pg, GRACE, "open")
        pg.keyboard.press("Tab")
        pg.keyboard.press("Tab")                                 # past the card: it closes
        self.state(pg, GRACE, "closed")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_escape_dismisses_it_while_focus_is_elsewhere(self, name, br):
        pg = self.ready(br)
        pg.hover(ADA + "-trigger")
        self.state(pg, ADA, "open")
        expect(pg.locator(ADA)).to_have_attribute("data-listening", "1")
        pg.locator("nav.sidebar a").first.focus()   # focus well away; the pointer stays on the trigger
        pg.keyboard.press("Escape")
        self.state(pg, ADA, "closed")
        self.stays(pg, ADA, "closed", 900)          # dismissed, not reopened by the resting pointer
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_in_a_dialog_escape_closes_the_card_and_then_the_dialog(self, name, br):
        pg = self.ready(br)
        pg.click("#hc-team-open")
        pg.wait_for_function("() => document.querySelector('dialog.modal').open")
        pg.focus(ALAN + "-trigger")
        self.state(pg, ALAN, "open")
        pg.keyboard.press("Escape")
        self.state(pg, ALAN, "closed")
        self.assertTrue(pg.evaluate("() => document.querySelector('dialog.modal').open"), "the card's Escape did not reach the dialog")
        expect(pg.locator(ALAN + "-trigger")).to_be_focused()
        pg.keyboard.press("Escape")
        pg.wait_for_function("() => !document.querySelector('dialog.modal').open")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_near_the_edge_the_card_stays_on_screen(self, name, br):
        pg = self.ready(br, 800, 600)
        for root, top in ((ADA, 480), (GRACE, 80)):   # Ada's card opens below, Grace's above: each near that edge
            pg.evaluate("([s, y]) => scrollBy({ top: document.querySelector(s).getBoundingClientRect().top - y, behavior: 'instant' })", [root + "-trigger", top])
            pg.focus(root + "-trigger")
            self.state(pg, root, "open")
            l, t, r, b = pg.evaluate(RECT_JS, root + "-card")
            vw = pg.evaluate("document.documentElement.clientWidth")
            self.assertTrue(0 <= l and r <= vw and 0 <= t and b <= 600, f"{root}: x {l}..{r}, y {t}..{b} in {vw}x600")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_on_a_phone_it_is_a_sheet_on_screen_clear_of_its_trigger_and_a_tap_outside_closes_it(self, name, br):
        for width, height in ((390, 780), (320, 568)):
            with self.subTest(width=width):
                pg = self.ready(br, width, height, touch=True)
                trigger = GRACE + "-trigger"
                pg.tap(trigger)   # a button: the tap focuses it, which opens the card
                self.state(pg, GRACE, "open")
                (l, t, r, b), (tl, tt, tr, tb) = pg.evaluate(RECT_JS, GRACE + "-card"), pg.evaluate(RECT_JS, trigger)
                self.assertTrue(0 <= l and r <= width and 0 <= t and b <= height, f"{width}: the sheet spans x {l}..{r}, y {t}..{b}")
                self.assertTrue(tb <= t or tt >= b, f"{width}: the sheet covers its trigger")
                self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width)
                # Clear of the trigger by more than a fingertip, or the browser's touch adjustment taps the trigger.
                spot = pg.evaluate("""sel => { const t = document.querySelector(sel + '-trigger').getBoundingClientRect();
                  for (const f of [0.5, 0.3, 0.7, 0.15, 0.85, 0.95]) { const x = innerWidth / 2, y = innerHeight * f, e = document.elementFromPoint(x, y);
                    if (e && Math.min(Math.abs(y - t.top), Math.abs(y - t.bottom)) > 48 && !document.querySelector(sel).contains(e)
                        && !e.closest('a, button, input, label, header, [tabindex]:not([tabindex="-1"])')) return [x, y] } return null }""", GRACE)
                self.assertTrue(spot, "no empty spot outside the card and trigger to tap")
                pg.touchscreen.tap(*spot)
                self.state(pg, GRACE, "closed")
                self.assertEqual(pg.errs, [])


if __name__ == "__main__":
    unittest.main()
