"""Browser tests for StackTrace (DAU-106): the reader's own frames are shown and marked, each run of library frames
unfolds and folds from the keyboard, Copy copies the trace as text and says so politely, and long names wrap on a
phone with 44px buttons. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_stack_trace.py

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

PAGE = "/elements/stack-trace"
BOX = "#stack-trace-demo"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class StackTrace(harness.BrowserCase):
    @per_browser
    def test_own_frames_show_and_library_frames_fold_from_the_keyboard(self, name, br):
        pg = self.open(br, PAGE)
        box = pg.locator(BOX)
        self.assertEqual(box.get_attribute("role"), "group")
        expect(pg.locator("#" + box.get_attribute("aria-labelledby"))).to_have_text("TypeError: Cannot read properties of undefined (reading 'id')")
        own = pg.locator(BOX + " .stack-trace-frame--own")
        expect(own.locator(".stack-trace-fn")).to_have_text(["renderRow", "loadPage"])
        expect(own.locator(".stack-trace-tag")).to_have_text(["Your code", "Your code"])
        expect(pg.locator(BOX + " .stack-trace-folded .stack-trace-frame").first).to_be_hidden()
        more = pg.locator(BOX + " .stack-trace-more").first
        expect(more).to_have_text("+3 more frames")
        folded = pg.locator("#" + more.get_attribute("aria-controls"))
        more.focus()
        pg.keyboard.press("Enter")
        expect(more).to_have_attribute("aria-expanded", "true")
        expect(more).to_have_text("Hide 3 frames")
        expect(folded.locator(".stack-trace-fn")).to_have_text(["Array.map", "renderList", "render"])
        expect(folded).to_be_visible()
        pg.keyboard.press("Space")
        expect(more).to_have_attribute("aria-expanded", "false")
        expect(folded).to_be_hidden()
        # Tab goes from one fold button to the next, past the hidden frames.
        pg.keyboard.press("Tab")
        expect(pg.locator(BOX + " .stack-trace-more").last).to_be_focused()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_copy_copies_the_trace_and_says_so(self, name, br):
        pg = self.open(br, PAGE)
        if name == "chromium":
            pg.context.grant_permissions(["clipboard-read", "clipboard-write"])
        copy = pg.locator(BOX + " .stack-trace-copy")
        copy.click()
        expect(copy).to_have_text("Copied")
        expect(copy).to_have_attribute("aria-label", "Copied stack trace")
        expect(pg.locator(BOX + " p.sr-only[aria-live=polite]")).to_have_text("Copied to the clipboard")
        if name == "chromium":
            text = pg.evaluate("navigator.clipboard.readText()")
            self.assertTrue(text.startswith("TypeError: Cannot read properties of undefined (reading 'id')\n    at renderRow (src/table.js:42:17)\n"), text)
            self.assertIn("    at renderList (node_modules/ui-lib/dist/list.js:120:5)", text, "folded frames are copied too")
        expect(copy).to_have_text("Copy", timeout=5000)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_it_fits_a_phone_with_44px_buttons_folded_and_open(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800)
            self.assert_demo_fits(pg, f"{name} {width}px")
            for more in pg.locator(BOX + " .stack-trace-more").all():
                more.click()
            expect(pg.locator(BOX + ' .stack-trace-more[aria-expanded="true"]')).to_have_count(2)
            self.assert_demo_fits(pg, f"{name} {width}px open")


if __name__ == "__main__":
    unittest.main()
