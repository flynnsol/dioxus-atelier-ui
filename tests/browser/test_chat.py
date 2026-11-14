"""Browser tests for the Chat page (DAU-71): a fake conversation composed from the conversation components. A
suggestion or the prompt box sends a prompt, which appears as the person's message, and the reply streams in after
the caret until it is whole; a second prompt finishes the first reply at once. The parts work in place, the page
has no errors and it fits a phone without sideways scrolling. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_chat.py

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

PAGE = "/elements/chat"
LOG = "#chat-demo"
FIX = "The runner lacked the wasm32 target. Installing it with rustup before the build fixes the failure."
FALLBACK = "This is a demo with a few canned replies, so try one of the suggestions under the conversation."

# Shown parts of the demo whose right edge is past the screen with no clipping or scrolling box round them.
OUTSIDE_JS = """() => { const fill = document.querySelector('.component-page-demo-fill'), w = document.documentElement.clientWidth;
  const held = e => { for (let p = e.parentElement; p && p !== fill; p = p.parentElement) if (getComputedStyle(p).overflowX !== 'visible') return true; return false };
  return [...fill.querySelectorAll('*')].filter(e => getComputedStyle(e).visibility === 'visible' && e.getBoundingClientRect().right > w + 0.5 && !held(e))
    .map(e => e.tagName.toLowerCase() + '.' + e.className) }"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Chat(harness.BrowserCase):
    @per_browser
    def test_the_opening_exchange_shows_every_part(self, name, br):
        pg = self.open(br, PAGE)
        log = pg.get_by_role("region", name="Conversation with Atelier")
        expect(log.get_by_role("article", name="You")).to_have_count(1)
        expect(log.get_by_role("article", name="Atelier")).to_have_count(1)
        expect(log.get_by_role("list", name="Attached files")).to_have_count(1)
        expect(log.locator(".tool-call--done")).to_have_count(1)
        expect(log.locator(".citation")).to_have_count(1)
        expect(log.locator("#chat-demo-sources .sources-item")).to_have_count(2)
        expect(log.get_by_role("button", name="Copy")).to_have_count(1)
        expect(pg.get_by_role("group", name="Try asking").get_by_role("button")).to_have_count(3)
        expect(pg.get_by_role("textbox", name="Message Atelier")).to_have_count(1)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_suggestion_sends_and_the_reply_streams_in_after_the_caret(self, name, br):
        pg = self.open(br, PAGE)
        replies = pg.locator(LOG + " .message--assistant")
        pg.get_by_role("button", name="Summarise the fix").click()
        expect(pg.locator(LOG + " .message--user").last).to_have_text("Summarise the fix")
        expect(replies).to_have_count(2)
        expect(replies.last.locator(".streaming-marker")).to_have_count(1)
        partial = replies.last.locator(".bubble").inner_text()
        self.assertLess(len(partial), len(FIX), f"{name}: the reply arrived whole: {partial!r}")
        expect(replies.last.locator(".bubble")).to_have_text(FIX, timeout=10000)
        expect(replies.last.locator(".streaming-marker")).to_have_count(0)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_prompt_box_sends_on_enter_and_a_new_prompt_finishes_the_last_reply(self, name, br):
        pg = self.open(br, PAGE)
        box = pg.get_by_role("textbox", name="Message Atelier")
        replies = pg.locator(LOG + " .message--assistant")
        pg.get_by_role("button", name="Summarise the fix").click()
        box.fill("Hello there")
        box.press("Enter")
        expect(box).to_have_value("")
        expect(pg.locator(LOG + " .message--user").last).to_have_text("Hello there")
        expect(replies.nth(1).locator(".bubble")).to_have_text(FIX)
        expect(replies.nth(1).locator(".streaming-marker")).to_have_count(0)
        expect(replies.last.locator(".bubble")).to_have_text(FALLBACK, timeout=10000)
        expect(replies).to_have_count(3)
        self.assertEqual(pg.errs, [])

    def assert_fits(self, pg, where):
        """Nothing in the demo reaches past the screen unless a box that scrolls or clips holds it (the shell command
        scrolls sideways inside its code block, as code blocks do), the page does not scroll sideways, and every
        button is a 44px target."""
        fit = pg.evaluate(harness.FIT_JS)
        self.assertLessEqual(fit["scroll"], fit["width"], f"{where}: {fit}")
        self.assertGreaterEqual(fit["shortest"], 43.99, f"{where}: {fit}")
        loose = pg.evaluate(OUTSIDE_JS)
        self.assertEqual(loose, [], f"{where}: past the right edge")

    @per_browser
    def test_it_fits_a_phone_with_no_sideways_scroll(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800, touch=True)
            self.assert_fits(pg, f"{name} {width}px")
            pg.get_by_role("button", name="Will this slow the build down?").tap()
            expect(pg.locator(LOG + " .message--assistant")).to_have_count(2)
            pg.wait_for_timeout(200)
            self.assert_fits(pg, f"{name} {width}px after a reply")
            self.assertEqual(pg.errs, [])


if __name__ == "__main__":
    unittest.main()
