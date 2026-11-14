"""Browser tests for TestResults (DAU-107): the summary is announced once in a polite status region, the bar's parts
differ by pattern, suites with a failure start open and fold from the keyboard, a failure opens on its text (whitespace
kept) with a Copy button, the All/Failed filter narrows the list, and it fits a phone with 44px buttons. In Chromium and
Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_test_results.py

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

PAGE = "/elements/test-results"
BOX = "#test-results-demo"
SUMMARY = "6 passed, 2 failed, 1 skipped in 1.8s"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class TestResults(harness.BrowserCase):
    @per_browser
    def test_the_summary_is_a_polite_status_and_the_bar_parts_have_their_own_patterns(self, name, br):
        pg = self.open(br, PAGE)
        box = pg.locator(BOX)
        self.assertEqual(box.get_attribute("role"), "group")
        expect(pg.locator("#" + box.get_attribute("aria-labelledby"))).to_have_text("cargo test, main branch")
        expect(pg.locator(BOX + " .test-results-summary")).to_have_text(SUMMARY)
        status = pg.locator(BOX + " [role=status]")
        expect(status).to_have_attribute("aria-live", "polite")
        expect(status).to_have_text(SUMMARY)
        images = pg.eval_on_selector_all(BOX + " .test-results-segment", "els => els.map(e => getComputedStyle(e).backgroundImage)")
        self.assertEqual(len(images), 3, images)
        self.assertEqual(images[0], "none", "passed is solid")
        self.assertIn("repeating-linear-gradient", images[1])
        self.assertIn("repeating-linear-gradient", images[2])
        self.assertNotEqual(images[1], images[2], "failed and skipped have different patterns")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_suites_with_failures_start_open_and_fold_from_the_keyboard(self, name, br):
        pg = self.open(br, PAGE)
        toggles = pg.locator(BOX + " .test-results-suite-toggle")
        expect(toggles).to_have_count(3)
        for i, opened in enumerate(["true", "true", "false"]):
            expect(toggles.nth(i)).to_have_attribute("aria-expanded", opened)
        export = toggles.nth(2)
        panel = pg.locator("#" + export.get_attribute("aria-controls"))
        expect(panel).to_be_hidden()
        export.focus()
        pg.keyboard.press("Enter")
        expect(export).to_have_attribute("aria-expanded", "true")
        expect(panel.locator(".test-results-name")).to_have_text(["writes_csv", "writes_json"])
        pg.keyboard.press("Space")
        expect(panel).to_be_hidden()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_failure_opens_on_its_text_and_copies_it(self, name, br):
        pg = self.open(br, PAGE, clipboard=True)
        fail = pg.locator(BOX + " .test-results-failure-toggle").first
        expect(fail).to_have_attribute("aria-expanded", "false")
        expect(fail.locator(".sr-only")).to_have_text("Failed:")
        fail.focus()
        pg.keyboard.press("Enter")
        expect(fail).to_have_attribute("aria-expanded", "true")
        panel = pg.locator("#" + fail.get_attribute("aria-controls"))
        expect(panel).to_be_visible()
        text = panel.locator("pre code").inner_text()
        self.assertIn("  left: [\"a\", \"b\"]\n right: [\"a,b\"]", text, "whitespace kept")
        self.assertEqual(panel.locator("pre").evaluate("e => getComputedStyle(e).fontFamily").split(",")[0], "ui-monospace")
        copy = panel.locator(".code-block-copy")
        copy.click()
        expect(copy).to_have_text("Copied")
        self.assertTrue(pg.evaluate("window.__copied").startswith("assertion `left == right` failed\n  left:"))
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_failed_filter_shows_only_the_failures(self, name, br):
        pg = self.open(br, PAGE)
        group = pg.locator(BOX + " .toggle-group")
        self.assertEqual(group.get_attribute("aria-label"), "Show tests")
        all_, failed = group.locator("button").nth(0), group.locator("button").nth(1)
        expect(all_).to_have_text("All (9)")
        expect(failed).to_have_text("Failed (2)")
        all_.focus()
        pg.keyboard.press("ArrowRight")
        expect(failed).to_be_focused()
        pg.keyboard.press("Enter")
        expect(failed).to_have_attribute("aria-pressed", "true")
        expect(pg.locator(BOX + " .test-results-suite-toggle")).to_have_count(2)
        expect(pg.locator(BOX + " .test-results-test")).to_have_count(2)
        pg.keyboard.press("Enter")   # pressing the pressed one again keeps it
        expect(failed).to_have_attribute("aria-pressed", "true")
        pg.keyboard.press("ArrowLeft")
        pg.keyboard.press("Space")
        expect(all_).to_have_attribute("aria-pressed", "true")
        expect(pg.locator(BOX + " .test-results-suite-toggle")).to_have_count(3)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_it_fits_a_phone_with_44px_buttons_closed_and_open(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800)
            self.assert_demo_fits(pg, f"{name} {width}px")
            closed = pg.locator(BOX + ' button[aria-expanded="false"]')
            for left in range(closed.count(), 0, -1):
                closed.first.click()
                expect(closed).to_have_count(left - 1)
            self.assert_demo_fits(pg, f"{name} {width}px open")


if __name__ == "__main__":
    unittest.main()
