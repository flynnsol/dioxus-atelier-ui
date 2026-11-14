"""Browser tests for Questionnaire (DAU-103): the steps are answered from the keyboard, focus moves to each new
step's heading, Next stops on an unanswered step and says why, the Other box takes Enter, Back keeps the answers,
the review's Edit buttons return to a step and back, Submit hands the answers on, and the demo fits a phone with
44px buttons. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_questionnaire.py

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

PAGE = "/elements/questionnaire"
FORM = "#questionnaire-demo"
HEADING = FORM + " .questionnaire-title"
ACTIVE_JS = "() => document.activeElement.id"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Questionnaire(harness.BrowserCase):
    REDUCED = "reduce"

    def focused_heading(self, pg, text):
        """Waits until focus is on the step heading and it reads `text`."""
        expect(pg.locator(HEADING)).to_have_text(text)
        pg.wait_for_function("id => document.activeElement && document.activeElement.id === id", arg="questionnaire-demo-heading")

    def next(self, pg):
        return pg.locator(FORM + " .questionnaire-actions button[type=submit]")

    @per_browser
    def test_every_step_is_answered_from_the_keyboard_and_focus_follows_the_heading(self, name, br):
        pg = self.open(br, PAGE)
        expect(pg.locator(FORM + " .questionnaire-step")).to_have_text("Step 1 of 4")
        # The radio group: arrows choose; Tab leaves it for Next; Enter goes on.
        pg.locator(FORM + " [role=radio]").first.focus()
        pg.keyboard.press("ArrowDown")
        expect(pg.locator(FORM + " [role=radio][aria-checked=true]")).to_have_text("TypeScript")
        pg.keyboard.press("Tab")
        expect(self.next(pg)).to_be_focused()
        pg.keyboard.press("Enter")
        self.focused_heading(pg, "Which checks should run?")
        expect(pg.locator(FORM + " .questionnaire-step")).to_have_text("Step 2 of 4")
        self.assertEqual(pg.locator(HEADING).get_attribute("aria-describedby"), "questionnaire-demo-step")
        expect(pg.locator(FORM + " [role=progressbar]")).to_have_attribute("aria-valuenow", "2")
        # Next with nothing ticked stays and says why.
        self.next(pg).focus()
        pg.keyboard.press("Enter")
        expect(pg.locator(FORM + " .questionnaire-error")).to_have_text("Choose an answer to go on.")
        expect(pg.locator(FORM + " .questionnaire-step")).to_have_text("Step 2 of 4")
        # Space ticks a box; ticking Other opens its text box, where Enter goes on once there is text.
        pg.locator(FORM + " [role=checkbox]").first.focus()
        pg.keyboard.press("Space")
        expect(pg.locator(FORM + " .questionnaire-error")).to_have_text("")
        pg.locator(FORM + " [role=checkbox]").last.focus()
        pg.keyboard.press("Space")
        other = pg.locator("#questionnaire-demo-other")
        expect(other).to_be_visible()
        other.focus()
        pg.keyboard.press("Enter")
        expect(pg.locator(FORM + " .questionnaire-error")).to_have_text("Write your answer, or choose another option.")
        pg.keyboard.type("Docs")
        pg.keyboard.press("Enter")
        self.focused_heading(pg, "Which licence?")
        # Back keeps what was chosen.
        pg.locator(FORM + " .questionnaire-actions button", has_text="Back").click()
        self.focused_heading(pg, "Which checks should run?")
        expect(pg.locator(FORM + " [role=checkbox][aria-checked=true]")).to_have_count(2)
        expect(other).to_have_value("Docs")
        self.next(pg).click()
        self.focused_heading(pg, "Which licence?")
        pg.locator(FORM + " [role=radio]").first.click()
        self.next(pg).click()
        self.focused_heading(pg, "Review your answers")
        expect(pg.locator(FORM + " .questionnaire-review dd")).to_have_text(["TypeScriptEdit", "Tests, Other: DocsEdit", "MITEdit"])
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_edit_returns_to_a_step_and_submit_sends_the_answers(self, name, br):
        pg = self.open(br, PAGE)
        pg.locator(FORM + " [role=radio]").first.click(); self.next(pg).click()
        self.focused_heading(pg, "Which checks should run?")
        pg.locator(FORM + " [role=checkbox]").nth(1).click(); self.next(pg).click()
        self.focused_heading(pg, "Which licence?")
        pg.locator(FORM + " [role=radio]").last.click(); self.next(pg).click()
        self.focused_heading(pg, "Review your answers")
        pg.get_by_role("button", name="Edit: Which language is the project in?").click()
        self.focused_heading(pg, "Which language is the project in?")
        pg.locator(FORM + " [role=radio]", has_text="Something else").click()
        pg.locator("#questionnaire-demo-other").fill("Zig")
        expect(self.next(pg)).to_have_text("Back to the review")
        self.next(pg).click()
        self.focused_heading(pg, "Review your answers")
        expect(pg.locator(FORM + " .questionnaire-review dd").first).to_have_text("Something else: ZigEdit")
        submit = self.next(pg)
        expect(submit).to_have_text("Submit")
        submit.focus()
        pg.keyboard.press("Enter")
        done = pg.locator(FORM + " .questionnaire-done")
        expect(done).to_have_text("Your answers were sent.")
        expect(done).to_be_focused()
        expect(pg.locator("#questionnaire-sent")).to_have_text("Sent: language=other:Zig; checks=lint; licence=apache")
        expect(pg.locator(FORM + " .questionnaire-edit")).to_have_count(0)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_each_failure_is_announced_and_tied_to_its_control_and_back_ends_an_edit(self, name, br):
        pg = self.open(br, PAGE)
        error = pg.locator(FORM + " .questionnaire-error")
        # Count the nodes put into the live region: one per failed attempt, even with the same message.
        pg.evaluate("""() => { window.__errs = 0; new MutationObserver(m => m.forEach(r => window.__errs += r.addedNodes.length))
            .observe(document.querySelector('#questionnaire-demo .questionnaire-error'), { childList: true }) }""")
        # Enter on a radio chooses nothing and does not go on.
        pg.locator(FORM + " [role=radio]").first.focus()
        pg.keyboard.press("Enter")
        expect(pg.locator(FORM + " .questionnaire-step")).to_have_text("Step 1 of 4")
        for n in (1, 2):
            self.next(pg).click()
            expect(error).to_have_text("Choose an answer to go on.")
            pg.wait_for_function("n => window.__errs === n", arg=n)
        group = pg.locator(FORM + " [role=radiogroup]")
        expect(group).to_have_attribute("aria-invalid", "true")
        expect(group).to_have_attribute("aria-describedby", "questionnaire-demo-error")
        # Other left blank: the box is marked and described; its draft survives choosing away and back.
        pg.locator(FORM + " [role=radio]", has_text="Something else").click()
        expect(group).not_to_have_attribute("aria-invalid", "true")
        self.next(pg).click()
        other = pg.locator("#questionnaire-demo-other")
        expect(other).to_have_attribute("aria-invalid", "true")
        expect(other).to_have_attribute("aria-describedby", "questionnaire-demo-error")
        other.fill("  Zig  ")
        pg.locator(FORM + " [role=radio]").first.click()
        expect(other).to_have_count(0)
        pg.locator(FORM + " [role=radio]", has_text="Something else").click()
        expect(other).to_have_value("  Zig  ")
        self.next(pg).click()
        self.focused_heading(pg, "Which checks should run?")
        pg.locator(FORM + " [role=checkbox]").first.click(); self.next(pg).click()
        self.focused_heading(pg, "Which licence?")
        pg.locator(FORM + " [role=radio]").first.click(); self.next(pg).click()
        self.focused_heading(pg, "Review your answers")
        # Edit the licence, then Back: the edit shortcut ends, so Next walks on step by step.
        pg.get_by_role("button", name="Edit: Which licence?").click()
        self.focused_heading(pg, "Which licence?")
        expect(self.next(pg)).to_have_text("Back to the review")
        pg.locator(FORM + " .questionnaire-actions").get_by_role("button", name="Back", exact=True).click()
        self.focused_heading(pg, "Which checks should run?")
        expect(self.next(pg)).to_have_text("Next")
        self.next(pg).click()
        self.focused_heading(pg, "Which licence?")
        self.next(pg).click()
        self.focused_heading(pg, "Review your answers")
        self.next(pg).click()
        expect(pg.locator("#questionnaire-sent")).to_have_text("Sent: language=other:Zig; checks=tests; licence=mit")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_each_step_fits_a_phone_with_44px_buttons(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800)
            self.assert_demo_fits(pg, f"{name} {width}px step 1")
            pg.locator(FORM + " [role=radio]", has_text="Something else").click()
            pg.locator("#questionnaire-demo-other").fill("A rather long language name that has to wrap")
            self.next(pg).click()
            self.focused_heading(pg, "Which checks should run?")
            # A Checkbox's 44px target is its whole label: the box inside is a small button, so assert_demo_fits
            # (which measures every button) does not apply to this step. The width and the labels are checked here.
            fit = pg.evaluate(harness.FIT_JS)
            self.assertLessEqual(fit["right"], fit["width"] + 0.5, f"{name} {width}px step 2: {fit}")
            for label in pg.locator(FORM + " label.checkbox").all():
                self.assertGreaterEqual(label.bounding_box()["height"], 43.99)
            pg.locator(FORM + " [role=checkbox]").first.click(); self.next(pg).click()
            self.focused_heading(pg, "Which licence?")
            pg.locator(FORM + " [role=radio]").first.click(); self.next(pg).click()
            self.focused_heading(pg, "Review your answers")
            self.assert_demo_fits(pg, f"{name} {width}px review")
            for box in pg.locator(FORM + " .questionnaire-edit").all():
                self.assertGreaterEqual(box.bounding_box()["height"], 43.99)


if __name__ == "__main__":
    unittest.main()
