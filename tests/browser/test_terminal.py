"""Browser tests for Terminal (DAU-105): the output is a named, focusable log the keyboard can scroll; it sticks to the
bottom as output streams in until the reader scrolls up, and sticks again at the bottom; Copy copies the plain text,
reads "Copied" and says so politely, then goes back; long lines wrap, so a phone never scrolls sideways; and the caret
holds still for reduced motion. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_terminal.py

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

PAGE = "/elements/terminal"
LOG = "#terminal-demo-output"
POS_JS = "sel => { const e = document.querySelector(sel); return [e.scrollTop, e.scrollHeight - e.clientHeight, e.dataset.pinned] }"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Terminal(harness.BrowserCase):
    def at_bottom(self, pg):
        pg.wait_for_function("sel => { const e = document.querySelector(sel); return e.scrollHeight - e.clientHeight - e.scrollTop <= 2 }", arg=LOG)

    def lines(self, pg):
        return pg.locator(LOG + " .terminal-line").count()

    @per_browser
    def test_the_log_is_named_focusable_and_scrolls_from_the_keyboard(self, name, br):
        pg = self.open(br, PAGE, reduced="reduce")
        log = pg.locator(LOG)
        self.assertEqual((log.get_attribute("role"), log.get_attribute("aria-label"), log.get_attribute("tabindex")), ("log", "Shell output", "0"))
        top, bottom, _ = pg.evaluate(POS_JS, LOG)
        self.assertGreater(bottom, 0, "the demo overflows its 14rem")
        self.at_bottom(pg)
        log.focus()
        expect(log).to_be_focused()
        pg.keyboard.press("Home")
        pg.wait_for_function("sel => document.querySelector(sel).scrollTop === 0", arg=LOG)
        expect(log).to_have_attribute("data-pinned", "false")
        pg.keyboard.press("End")
        self.at_bottom(pg)
        expect(log).to_have_attribute("data-pinned", "true")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_it_sticks_to_the_bottom_while_streaming_unless_scrolled_up(self, name, br):
        pg = self.open(br, PAGE, reduced="reduce")
        self.at_bottom(pg)
        before = self.lines(pg)
        pg.click("#terminal-more")
        pg.wait_for_function("([sel, n]) => document.querySelectorAll(sel + ' .terminal-line').length > n", arg=[LOG, before])
        self.at_bottom(pg)
        # Scrolled up, new output arrives without moving the view.
        pg.locator(LOG).evaluate("e => e.scrollTo({ top: 40, behavior: 'instant' })")
        expect(pg.locator(LOG)).to_have_attribute("data-pinned", "false")
        before = self.lines(pg)
        pg.click("#terminal-more")
        pg.wait_for_function("([sel, n]) => document.querySelectorAll(sel + ' .terminal-line').length > n", arg=[LOG, before])
        pg.wait_for_function("sel => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(() => r(true))))", arg=LOG)
        self.assertEqual(pg.evaluate(POS_JS, LOG)[0], 40)
        # Back at the bottom by hand, it sticks again.
        pg.locator(LOG).evaluate("e => e.scrollTo({ top: e.scrollHeight, behavior: 'instant' })")
        expect(pg.locator(LOG)).to_have_attribute("data-pinned", "true")
        before = self.lines(pg)
        pg.click("#terminal-more")
        pg.wait_for_function("([sel, n]) => document.querySelectorAll(sel + ' .terminal-line').length > n", arg=[LOG, before])
        self.at_bottom(pg)
        # The run finishes: "Running" and the caret go; the escapes cut across chunks were put back together.
        # Stream the rest: each click waits for its lines before the next, until the button turns itself off.
        while pg.locator("#terminal-more").is_enabled():
            before = self.lines(pg)
            pg.click("#terminal-more")
            pg.wait_for_function("([sel, n]) => document.querySelectorAll(sel + ' .terminal-line').length > n || document.querySelector('#terminal-more').disabled", arg=[LOG, before])
        expect(pg.locator("#terminal-more")).to_be_disabled()
        expect(pg.locator("#terminal-demo .terminal-status")).to_have_count(0)
        expect(pg.locator(LOG + " .streaming-marker")).to_have_count(0)
        expect(pg.locator(LOG)).to_contain_text("test ansi::strips_unknown ... ok")
        self.assertNotIn("\x1b", pg.locator(LOG).inner_text())
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_copy_copies_the_plain_text_and_says_so(self, name, br):
        pg = self.open(br, PAGE, clipboard=True)
        copy = pg.locator("#terminal-demo .terminal-copy")
        expect(copy).to_have_attribute("aria-label", "Copy Shell output")
        copy.focus()
        pg.keyboard.press("Enter")
        expect(copy).to_have_text("Copied")
        expect(copy).to_have_attribute("aria-label", "Copied Shell output")
        expect(pg.locator("#terminal-demo p.sr-only[aria-live=polite]")).to_have_text("Copied to the clipboard")
        text = pg.evaluate("window.__copied")
        self.assertTrue(text.startswith("$ ./colours.sh\nblack red green"), text)
        self.assertIn("$ cargo test\n   Compiling atelier-ui", text)
        self.assertNotIn("\x1b", text)
        expect(copy).to_have_text("Copy", timeout=5000)
        expect(pg.locator("#terminal-demo p.sr-only[aria-live=polite]")).to_have_text("")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_long_lines_wrap_on_a_phone_with_44px_buttons(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800)
            self.assert_demo_fits(pg, f"{name} {width}px")
            wide = pg.evaluate("sel => { const e = document.querySelector(sel); return [e.scrollWidth, e.clientWidth] }", LOG)
            self.assertLessEqual(wide[0], wide[1], f"{name} {width}px: the log scrolls sideways {wide}")

    @per_browser
    def test_the_caret_holds_still_for_reduced_motion(self, name, br):
        for reduced, still in (("reduce", True), ("no-preference", False)):
            pg = self.open(br, PAGE, reduced=reduced)
            caret = pg.locator(LOG + " .streaming-marker")
            expect(caret).to_have_count(1)
            self.assertEqual(caret.evaluate("e => getComputedStyle(e).animationName") == "none", still, reduced)


if __name__ == "__main__":
    unittest.main()
