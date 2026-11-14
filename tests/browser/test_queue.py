"""Browser tests for Task and Queue (DAU-99): a task's state changes its icon and the words read before its title;
a queue moves steps from remaining to done as the demo advances, with one polite summary as its only live region;
its done section folds from the keyboard; and on a phone it fits the screen with 44px targets. In Chromium and
Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_queue.py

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

QUEUE = "#queue-demo .queue"
TOGGLE = QUEUE + " .queue-toggle"

# The furthest right edge of anything in the demo, and the shortest button in it.
FIT_JS = """() => { const fill = document.querySelector('.component-page-demo-fill');
  const right = Math.max(...[...fill.querySelectorAll('*')].map(e => e.getBoundingClientRect().right));
  const heights = [...fill.querySelectorAll('button')].map(b => b.getBoundingClientRect().height);
  return { right, width: document.documentElement.clientWidth, scroll: document.documentElement.scrollWidth, shortest: Math.min(...heights) } }"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Task(harness.BrowserCase):
    @per_browser
    def test_the_demo_button_moves_a_task_through_its_states(self, name, br):
        pg = self.open(br, "/elements/task")
        task = pg.locator("#task-live .task")
        for state in ("pending", "running", "done", "failed", "pending"):
            expect(task).to_have_class(f"task task--{state}")
            expect(task.locator(".sr-only")).to_have_text(f"{state.capitalize()}: ")
            pg.click("#task-next")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_running_icon_holds_still_for_reduced_motion(self, name, br):
        for reduced, moving in (("no-preference", True), ("reduce", False)):
            pg = self.open(br, "/elements/task", reduced=reduced)
            svg = pg.locator(".task-icon--running svg").first
            self.assertEqual(svg.evaluate("e => getComputedStyle(e).animationName") != "none", moving, reduced)


class Queue(harness.BrowserCase):
    def sections(self, pg):
        """The titles in the remaining list and in the done list."""
        return pg.evaluate("""q => [...document.querySelectorAll(q + ' .queue-section')].map(s =>
            [...s.querySelectorAll('.task-title')].map(t => t.lastChild.textContent))""", QUEUE)

    @per_browser
    def test_advancing_moves_steps_to_done_and_updates_the_one_live_summary(self, name, br):
        pg = self.open(br, "/elements/queue")
        summary = pg.locator(QUEUE + " .queue-summary")
        expect(summary).to_have_text("4 remaining, 1 done")
        self.assertEqual(pg.locator(QUEUE + " [aria-live]").count(), 1)
        self.assertEqual(summary.get_attribute("aria-live"), "polite")
        self.assertEqual(self.sections(pg), [["Run the tests", "Build the docs", "Tag the release", "Announce it"], ["Bump the version"]])
        pg.click("#queue-advance")
        expect(summary).to_have_text("3 remaining, 2 done")
        pg.click("#queue-advance")
        pg.click("#queue-advance")
        expect(summary).to_have_text("1 remaining, 3 done, 1 failed")
        self.assertEqual(self.sections(pg), [["Announce it"], ["Bump the version", "Run the tests", "Build the docs", "Tag the release"]])
        expect(pg.locator(QUEUE + " .task--failed .task-title")).to_contain_text("Build the docs")
        pg.click("#queue-advance")
        expect(summary).to_have_text("0 remaining, 4 done, 1 failed")
        expect(pg.locator(QUEUE + " .queue-empty")).to_have_text("Nothing left to do")
        expect(pg.locator("#queue-advance")).to_be_disabled()
        pg.click("#queue-reset")
        expect(summary).to_have_text("4 remaining, 1 done")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_done_section_folds_and_unfolds_from_the_keyboard(self, name, br):
        pg = self.open(br, "/elements/queue")
        toggle = pg.locator(TOGGLE)
        done = pg.locator("#" + toggle.get_attribute("aria-controls"))
        expect(toggle).to_have_attribute("aria-expanded", "true")
        expect(done).to_be_visible()
        toggle.focus()
        pg.keyboard.press("Enter")
        expect(toggle).to_have_attribute("aria-expanded", "false")
        expect(done).to_be_hidden()
        pg.keyboard.press("Space")
        expect(toggle).to_have_attribute("aria-expanded", "true")
        expect(done).to_be_visible()
        # The reader's choice sticks as the queue changes.
        pg.keyboard.press("Enter")
        pg.click("#queue-advance")
        expect(pg.locator(QUEUE + " .queue-summary")).to_have_text("3 remaining, 2 done")
        expect(toggle).to_have_attribute("aria-expanded", "false")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_on_a_phone_it_fits_the_screen_with_44px_targets(self, name, br):
        for path in ("/elements/queue", "/elements/task"):
            for width in (390, 320):
                pg = self.open(br, path, width=width, height=780)
                pg.wait_for_selector(".component-page-demo-fill .task")
                fit = pg.evaluate(FIT_JS)
                where = f"{name} {path} {width}px: {fit}"
                self.assertLessEqual(fit["right"], fit["width"] + 0.5, where)
                self.assertLessEqual(fit["scroll"], fit["width"], where)
                self.assertGreaterEqual(round(fit["shortest"]), 44, where)


if __name__ == "__main__":
    unittest.main()
