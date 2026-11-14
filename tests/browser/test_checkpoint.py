"""Browser tests for Checkpoint (DAU-108): past checkpoints are labelled groups with a Restore button, the current one
says so in words, Restore from the keyboard shows the demo's Confirmation and approving cuts the conversation back to
that checkpoint (which becomes current), denying leaves it, and it fits a phone with 44px buttons. In Chromium and
Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_checkpoint.py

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

PAGE = "/elements/checkpoint"
CHAT = "#checkpoint-chat"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Checkpoint(harness.BrowserCase):
    @per_browser
    def test_checkpoints_are_labelled_groups_and_the_current_one_has_no_button(self, name, br):
        pg = self.open(br, PAGE)
        marks = pg.locator(CHAT + " .checkpoint")
        expect(marks).to_have_count(3)
        for i in range(3):
            self.assertEqual(marks.nth(i).get_attribute("role"), "group")
        expect(pg.locator(CHAT + " [role=separator]")).to_have_count(0)
        expect(pg.get_by_role("group", name="Plan agreed")).to_have_attribute("data-state", "past")
        current = pg.get_by_role("group", name="Reader written")
        expect(current).to_have_attribute("data-state", "current")
        expect(current.locator(".checkpoint-current")).to_have_text("Current")
        expect(current.locator("button")).to_have_count(0)
        expect(pg.get_by_role("button", name="Restore Plan agreed")).to_be_visible()
        expect(pg.locator(CHAT + " time").first).to_have_attribute("datetime", "2026-11-14T10:31")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_restore_asks_first_and_approving_cuts_back_to_the_checkpoint(self, name, br):
        pg = self.open(br, PAGE)
        restore = pg.get_by_role("button", name="Restore Plan agreed")
        restore.focus()
        pg.keyboard.press("Enter")
        prompt = pg.locator("#checkpoint-confirm")
        expect(prompt).to_be_visible()
        expect(pg.locator("#checkpoint-confirm-title")).to_have_text("Restore to Plan agreed?")
        # Escape denies: the conversation stays as it was.
        pg.keyboard.press("Escape")
        expect(prompt).to_have_count(0)
        expect(pg.locator(CHAT + " .checkpoint")).to_have_count(3)
        expect(restore).to_be_focused()   # denied: focus goes back to the Restore button
        restore.focus()
        pg.keyboard.press("Space")
        expect(prompt).to_be_visible()
        pg.keyboard.press("Tab")
        pg.keyboard.press("Enter")   # Approve, from the keyboard
        expect(pg.locator(CHAT + " .checkpoint")).to_have_count(2)
        restored = pg.get_by_role("group", name="Plan agreed")
        expect(restored).to_have_attribute("data-state", "current")
        expect(restored).to_be_focused()   # the Approve button is gone: focus lands on the restored checkpoint
        pg.keyboard.press("Shift+Tab")
        expect(pg.get_by_role("button", name="Restore Started")).to_be_focused()   # and moves on from there
        expect(pg.locator(CHAT + " .message")).to_have_count(2)
        expect(pg.locator("p[role=status]", has_text="Restored to Plan agreed")).to_be_visible()
        pg.get_by_role("button", name="Reset the conversation").click()
        expect(pg.locator(CHAT + " .checkpoint")).to_have_count(3)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_it_fits_a_phone_with_44px_buttons(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800)
            self.assert_demo_fits(pg, f"{name} {width}px")
            pg.get_by_role("button", name="Restore Started").click()
            expect(pg.locator("#checkpoint-confirm")).to_be_visible()
            self.assert_demo_fits(pg, f"{name} {width}px asking")


if __name__ == "__main__":
    unittest.main()
