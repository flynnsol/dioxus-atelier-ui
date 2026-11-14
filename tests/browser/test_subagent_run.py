"""Browser tests for SubagentRun (DAU-101): the header folds the run from the keyboard; the demo moves it from
running (open, busy) to done or failed (closed, with a result and a time); a closed run keeps its nested run's
controls out of reach; and on a phone it fits the screen with 44px targets. In Chromium and Firefox. Run from the
repo root:

    .venv/bin/python tests/browser/test_subagent_run.py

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

PAGE = "/elements/subagent-run"
OUTER = "#subagent-demo > .subagent"
OUTER_HEAD = OUTER + " > .subagent-head .subagent-toggle"
INNER = OUTER + " .subagent-steps > .subagent"
INNER_HEAD = INNER + " > .subagent-head .subagent-toggle"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class SubagentRun(harness.BrowserCase):
    @per_browser
    def test_the_header_folds_the_run_from_the_keyboard(self, name, br):
        pg = self.open(br, PAGE)
        head = pg.locator(OUTER_HEAD)
        body = pg.locator("#" + head.get_attribute("aria-controls"))
        expect(head).to_have_attribute("aria-expanded", "true")
        expect(body.locator(".tool-call-toggle").first).to_be_visible()
        head.focus()
        pg.keyboard.press("Enter")
        expect(head).to_have_attribute("aria-expanded", "false")
        expect(body.locator(".tool-call-toggle").first).to_be_hidden()
        pg.keyboard.press("Tab")   # the closed run's own controls are skipped
        self.assertFalse(pg.evaluate("sel => document.querySelector(sel).contains(document.activeElement)", OUTER + " > .subagent-body"))
        head.focus()
        pg.keyboard.press("Space")
        expect(head).to_have_attribute("aria-expanded", "true")
        expect(body.locator(".tool-call-toggle").first).to_be_visible()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_folded_run_hides_an_open_tool_call_inside_it(self, name, br):
        pg = self.open(br, PAGE)
        call = pg.locator(OUTER + " .tool-call").first
        call.locator(".tool-call-toggle").click()
        expect(call).to_have_class("tool-call tool-call--done open")
        expect(call.locator("pre").first).to_be_visible()
        pg.locator(OUTER_HEAD).click()
        expect(pg.locator(OUTER_HEAD)).to_have_attribute("aria-expanded", "false")
        expect(call.locator("pre").first).to_be_hidden()
        body = OUTER + " > .subagent-body"
        shown = pg.evaluate("""sel => [...document.querySelector(sel).querySelectorAll('*')]
            .filter(e => getComputedStyle(e).visibility !== 'hidden').map(e => e.className.baseVal ?? e.className)""", body)
        self.assertEqual(shown, [], f"{name}: shown inside a folded run")
        pg.locator(OUTER_HEAD).focus()
        for _ in range(4):   # the run's toggle, then on past it: never into the folded body
            pg.keyboard.press("Tab")
            self.assertFalse(pg.evaluate("sel => document.querySelector(sel).contains(document.activeElement)", body))
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_finishing_or_failing_closes_it_and_shows_the_result(self, name, br):
        pg = self.open(br, PAGE)
        run, head = pg.locator(OUTER), pg.locator(OUTER_HEAD)
        expect(run).to_have_class("subagent subagent--running open")
        expect(pg.locator(OUTER + " > .subagent-body")).to_have_attribute("aria-busy", "true")
        pg.click("#subagent-done")
        expect(run).to_have_class("subagent subagent--done")
        expect(head).to_have_attribute("aria-expanded", "false")
        expect(pg.locator(OUTER + " > .subagent-head .subagent-status")).to_contain_text("Done")
        expect(pg.locator(OUTER + " > .subagent-head .subagent-duration")).to_have_text("12s")
        head.click()
        result = pg.locator(OUTER + " > .subagent-body > .subagent-inner > .subagent-content > [role=group][aria-label=Result]")
        expect(result).to_contain_text("a fake clock fixes it")
        pg.click("#subagent-fail")
        expect(run).to_have_class("subagent subagent--failed open")   # the reader opened it, so it stays open
        expect(result).to_contain_text("Stopped")
        expect(pg.locator(INNER)).to_have_class("subagent subagent--failed")
        self.assertEqual(pg.locator(INNER).get_attribute("data-depth"), "1")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_on_a_phone_it_fits_the_screen_with_44px_targets(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=780)
            pg.locator(INNER_HEAD).wait_for()
            self.assert_demo_fits(pg, f"{name} {width}px")

    @per_browser
    def test_an_open_runs_header_keeps_the_layout_gap_above_its_first_step(self, name, br):
        # The body had no top padding, so the first ToolCall's toggle sat 1px (its card border) under the run's
        # header toggle, closer than the 4px the Layout guard allows (test_widgets.Layout).
        for width in (1280, 390):
            pg = self.open(br, PAGE, width=width, height=900, reduced="reduce")
            for head in (OUTER_HEAD, INNER_HEAD):
                run = head.rsplit(" > .subagent-head", 1)[0]
                step = pg.locator(run + " > .subagent-body .subagent-steps > * button").first
                step.wait_for()
                gap = step.bounding_box()["y"] - (lambda b: b["y"] + b["height"])(pg.locator(head).bounding_box())
                self.assertGreaterEqual(round(gap, 2), 4, f"{name} {width}px {head}: {gap:.2f}px")

    @per_browser
    def test_the_running_icon_holds_still_for_reduced_motion(self, name, br):
        pg = self.open(br, PAGE, reduced="reduce")
        svg = pg.locator(OUTER + " > .subagent-head .task-icon--running svg")
        expect(svg).to_be_visible()
        self.assertEqual(svg.evaluate("e => getComputedStyle(e).animationName"), "none")


if __name__ == "__main__":
    unittest.main()
