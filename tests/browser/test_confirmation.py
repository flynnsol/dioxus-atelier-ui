"""Browser tests for Confirmation (DAU-104): Deny comes first from the keyboard, a decision is shown in words, then
the buttons keep focus but do nothing, the polite live region announces it once, Escape denies, a stray Enter off the
buttons does nothing with no default, and the demo fits a phone with 44px buttons. In Chromium and Firefox. Run from
the repo root:

    .venv/bin/python tests/browser/test_confirmation.py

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

PAGE = "/elements/confirmation"
BOX = "#confirmation-demo .confirmation"

# Counts every change to the live region's text from now on, in window.__liveChanges.
WATCH_JS = """sel => { window.__liveChanges = []; const live = document.querySelector(sel + ' [aria-live=polite]');
  new MutationObserver(() => window.__liveChanges.push(live.textContent)).observe(live, { childList: true, subtree: true, characterData: true }) }"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Confirmation(harness.BrowserCase):
    def button(self, pg, text):
        return pg.locator(BOX + " .confirmation-actions button", has_text=text)

    @per_browser
    def test_deny_comes_first_and_a_decision_is_shown_announced_once_and_final(self, name, br):
        pg = self.open(br, PAGE)
        box = pg.locator(BOX)
        expect(box).to_have_attribute("data-state", "pending")
        self.assertEqual(box.get_attribute("role"), "group")
        expect(pg.locator("#" + box.get_attribute("aria-labelledby"))).to_have_text("Run this command?")
        expect(pg.locator(BOX + " .confirmation-actions button")).to_have_text(["Deny", "Always allow", "Approve"])
        pg.evaluate(WATCH_JS, BOX)
        self.button(pg, "Deny").focus()
        pg.keyboard.press("Tab")
        expect(self.button(pg, "Always allow")).to_be_focused()
        pg.keyboard.press("Tab")
        approve = self.button(pg, "Approve")
        expect(approve).to_be_focused()
        pg.keyboard.press("Enter")
        expect(box).to_have_attribute("data-state", "approved")
        expect(pg.locator(BOX + " .confirmation-state")).to_have_text("Approved")
        expect(pg.locator(BOX + " [aria-live=polite]")).to_have_text("Approved: Run this command?")
        expect(approve).to_be_focused()
        expect(pg.locator(BOX + ' .confirmation-actions button[aria-disabled="true"]')).to_have_count(3)
        expect(pg.locator("#confirmation-told")).to_have_text("The agent may run it this once.")
        # No more input: Deny, Escape and Enter change nothing, and nothing more is announced.
        self.button(pg, "Deny").click(force=True)   # aria-disabled: Playwright would wait for it to be enabled
        pg.keyboard.press("Escape")
        pg.keyboard.press("Enter")
        expect(box).to_have_attribute("data-state", "approved")
        self.assertEqual(pg.evaluate("window.__liveChanges.filter(t => t.trim())"), ["Approved: Run this command?"])
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_escape_denies_and_a_stray_enter_does_nothing(self, name, br):
        pg = self.open(br, PAGE)
        # An Enter that reaches the prompt from outside its buttons (a focusable diff, say) makes no decision.
        pg.locator(BOX + " .confirmation-body").evaluate("e => e.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))")
        expect(pg.locator(BOX)).to_have_attribute("data-state", "pending")
        self.button(pg, "Always allow").focus()
        pg.keyboard.press("Escape")
        expect(pg.locator(BOX)).to_have_attribute("data-state", "denied")
        expect(pg.locator(BOX + " .confirmation-state")).to_have_text("Denied")
        expect(pg.locator("#confirmation-told")).to_have_text("The agent will not run it.")
        # Ask again draws a new prompt; Always allow is a decision of its own.
        pg.click("#confirmation-again")
        expect(pg.locator(BOX)).to_have_attribute("data-state", "pending")
        self.button(pg, "Always allow").click()
        expect(pg.locator(BOX)).to_have_attribute("data-state", "always")
        expect(pg.locator(BOX + " [aria-live=polite]")).to_have_text("Always allowed: Run this command?")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_keys_in_the_children_are_theirs_and_enter_on_the_group_does_nothing_without_a_default(self, name, br):
        pg = self.open(br, PAGE)
        # A field in the children (added here; the demo's are not interactive): Enter and Escape there are its own.
        pg.locator(BOX + " .confirmation-body").evaluate("e => { const i = document.createElement('input'); i.id = 'confirmation-child'; e.appendChild(i) }")
        child = pg.locator("#confirmation-child")
        child.focus()
        pg.keyboard.press("Enter")
        pg.keyboard.press("Escape")
        self.assertFalse(child.evaluate("e => { const ev = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }); e.dispatchEvent(ev); return ev.defaultPrevented }"), "Escape in a child is not swallowed")
        expect(pg.locator(BOX)).to_have_attribute("data-state", "pending")
        # Enter on the group itself, with no default, decides nothing.
        pg.locator(BOX).focus()
        pg.keyboard.press("Enter")
        expect(pg.locator(BOX)).to_have_attribute("data-state", "pending")
        # Escape on the group denies; afterwards keys are no longer caught.
        pg.keyboard.press("Escape")
        expect(pg.locator(BOX)).to_have_attribute("data-state", "denied")
        prevented = pg.locator(BOX).evaluate("e => { const ev = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }); e.dispatchEvent(ev); return ev.defaultPrevented }")
        self.assertFalse(prevented)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_it_fits_a_phone_with_44px_buttons(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800)
            self.assert_demo_fits(pg, f"{name} {width}px")
            self.button(pg, "Approve").click()
            expect(pg.locator(BOX)).to_have_attribute("data-state", "approved")
            self.assert_demo_fits(pg, f"{name} {width}px decided")


if __name__ == "__main__":
    unittest.main()
