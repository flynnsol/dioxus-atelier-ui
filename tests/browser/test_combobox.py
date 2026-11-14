"""Browser tests for Combobox (DAU-78, the WAI-ARIA 1.2 combobox with list autocomplete): typing filters and Enter
takes the highlighted match, the arrows, Home and End move with focus kept in the input, Escape closes then clears,
nothing matching shows the empty state, a click picks, Tab moves on without ever focusing the list, leaving settles
the text, free text is kept, a disabled one is skipped, and on a phone the list drops below the input on screen.
With `multiple` (DAU-179), picks toggle chips with the list kept open, Backspace removes the last, a chip's button
removes it and hands focus back, changes are announced, and the chips wrap on a phone with 44px remove targets.
In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_combobox.py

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

PAGE = "/elements/combobox"
CITY, TAG, TOPICS = "#combo-city", "#combo-tag", "#combo-topics"
VALUES = "#combo-values"
ACTIVE_TEXT = "sel => { const i = document.querySelector(sel), id = i.getAttribute('aria-activedescendant'); return id ? document.getElementById(id).textContent : null }"
VISIBLE_OPTIONS = "sel => [...document.querySelectorAll(sel + '-list [role=option]')].filter(o => o.offsetParent && getComputedStyle(o.parentElement).visibility === 'visible').map(o => o.textContent)"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Combobox(harness.BrowserCase):
    REDUCED = "reduce"

    def ready(self, br, width=1280, height=900, touch=False):
        pg = self.open(br, PAGE, width, height, touch=touch)
        pg.wait_for_selector(TAG + "[data-dioxus-id]")   # the inputs' listeners are attached
        return pg

    def status(self, pg, sel):
        return pg.locator(sel).locator("xpath=..").locator("[role=status]")

    def expanded(self, pg, sel, want):
        expect(pg.locator(sel)).to_have_attribute("aria-expanded", "true" if want else "false")

    def active(self, pg, sel, want):
        pg.wait_for_function(f"([sel, want]) => ({ACTIVE_TEXT})(sel) === want", arg=[sel, want])

    @per_browser
    def test_typing_filters_and_enter_takes_the_first_match(self, name, br):
        pg = self.ready(br)
        pg.click(CITY)
        pg.keyboard.type("lo")
        self.expanded(pg, CITY, True)
        pg.wait_for_function(f"sel => JSON.stringify(({VISIBLE_OPTIONS})(sel)) === JSON.stringify(['London', 'Oslo'])", arg=CITY)
        self.active(pg, CITY, "London")
        pg.keyboard.press("ArrowDown")
        self.active(pg, CITY, "Oslo")
        pg.keyboard.press("Enter")
        self.expanded(pg, CITY, False)
        expect(pg.locator(CITY)).to_have_value("Oslo")
        expect(pg.locator(CITY)).to_be_focused()
        expect(pg.locator(VALUES)).to_contain_text("City: “oslo”")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_arrows_home_and_end_move_and_escape_closes_then_clears(self, name, br):
        pg = self.ready(br)
        pg.focus(CITY)
        pg.keyboard.press("ArrowDown")
        self.expanded(pg, CITY, True)
        self.active(pg, CITY, "Amsterdam")
        pg.keyboard.press("ArrowDown")
        self.active(pg, CITY, "Berlin")
        pg.keyboard.press("End")
        self.active(pg, CITY, "Seoul")
        pg.keyboard.press("Home")
        self.active(pg, CITY, "Amsterdam")
        pg.keyboard.press("ArrowUp")
        self.active(pg, CITY, "Amsterdam")   # no wrap past the first
        pg.keyboard.press("Enter")
        expect(pg.locator(CITY)).to_have_value("Amsterdam")
        pg.keyboard.press("ArrowUp")
        self.active(pg, CITY, "Seoul")       # ArrowUp opens on the last
        pg.keyboard.press("Escape")
        self.expanded(pg, CITY, False)
        expect(pg.locator(CITY)).to_have_value("Amsterdam")   # Escape on an open list only closes it
        pg.keyboard.press("Escape")
        expect(pg.locator(CITY)).to_have_value("")             # and on a closed one empties the input
        expect(pg.locator(VALUES)).to_contain_text("City: nothing yet")
        expect(pg.locator(CITY)).to_be_focused()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_nothing_matching_shows_the_empty_state_and_a_click_picks(self, name, br):
        pg = self.ready(br)
        pg.click(CITY)
        pg.keyboard.type("zz")
        expect(pg.locator(CITY + "-list .combobox-empty")).to_be_visible()
        expect(pg.locator(CITY + "-list .combobox-empty")).to_have_text("No matches")
        self.assertIsNone(pg.evaluate(ACTIVE_TEXT, CITY))
        expect(self.status(pg, CITY)).to_have_text("No matches")   # once typing pauses
        for _ in range(2):
            pg.keyboard.press("Backspace")
        pg.locator(CITY + "-list [role=option]", has_text="Lisbon").click()
        expect(pg.locator(CITY)).to_have_value("Lisbon")
        expect(pg.locator(CITY)).to_be_focused()
        self.expanded(pg, CITY, False)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_tab_moves_on_without_focusing_the_list_and_leaving_settles_the_text(self, name, br):
        pg = self.ready(br)
        pg.click(CITY)
        pg.keyboard.type("Ber")
        self.expanded(pg, CITY, True)
        pg.keyboard.press("Tab")
        expect(pg.locator(TAG)).to_be_focused()                # the list is never a Tab stop
        self.expanded(pg, CITY, False)
        expect(pg.locator(CITY)).to_have_value("")             # a partial label goes back to the value
        pg.focus(CITY)
        pg.keyboard.type("berlin")
        pg.keyboard.press("Tab")
        expect(pg.locator(CITY)).to_have_value("Berlin")       # a label typed in full picks its option
        expect(pg.locator(VALUES)).to_contain_text("City: “berlin”")
        self.assertEqual(pg.evaluate("document.querySelector('#combo-team').disabled"), True)
        pg.focus(TAG)
        pg.keyboard.press("Tab")
        self.assertNotEqual(pg.evaluate("document.activeElement.id"), "combo-team", "a disabled one is skipped")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_after_typing_home_and_end_move_the_caret_until_an_arrow_moves_the_highlight(self, name, br):
        pg = self.ready(br)
        pg.click(CITY)
        pg.keyboard.type("lo")
        self.active(pg, CITY, "London")                        # typing highlights the first match
        caret = "sel => document.querySelector(sel).selectionStart"
        pg.keyboard.press("Home")
        self.assertEqual(pg.evaluate(caret, CITY), 0, "Home moved the caret")
        self.active(pg, CITY, "London")
        pg.keyboard.press("End")
        self.assertEqual(pg.evaluate(caret, CITY), 2, "End moved the caret")
        self.active(pg, CITY, "London")                        # and left the highlight alone
        expect(pg.locator(CITY)).to_have_value("lo")
        pg.keyboard.press("ArrowDown")                         # now the arrows own the highlight
        self.active(pg, CITY, "Oslo")
        pg.keyboard.press("Home")
        self.active(pg, CITY, "London")
        pg.keyboard.press("End")
        self.active(pg, CITY, "Oslo")
        pg.keyboard.press("Enter")
        expect(pg.locator(CITY)).to_have_value("Oslo")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_emptying_the_input_then_leaving_clears_the_value(self, name, br):
        pg = self.ready(br)
        pg.click(CITY)
        pg.keyboard.type("oslo")
        pg.keyboard.press("Enter")
        expect(pg.locator(VALUES)).to_contain_text("City: “oslo”")
        for _ in range(4):
            pg.keyboard.press("Backspace")
        pg.keyboard.press("Tab")
        expect(pg.locator(CITY)).to_have_value("")
        expect(pg.locator(VALUES)).to_contain_text("City: nothing yet")   # strict mode cleared, not reverted
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_keys_that_belong_to_an_ime_composition_are_left_alone(self, name, br):
        pg = self.ready(br)
        pg.click(CITY)
        pg.keyboard.type("lo")
        self.active(pg, CITY, "London")
        # As an IME sends them: composition events and an Enter that confirms the composed text.
        pg.evaluate("""sel => { const i = document.querySelector(sel);
          i.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true }));
          i.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', isComposing: true, bubbles: true, cancelable: true })) }""", CITY)
        self.expanded(pg, CITY, True)                          # the Enter did not take London
        expect(pg.locator(CITY)).to_have_value("lo")
        expect(self.status(pg, CITY)).to_have_text("")         # no count while composing
        pg.evaluate("sel => document.querySelector(sel).dispatchEvent(new CompositionEvent('compositionend', { bubbles: true }))", CITY)
        expect(self.status(pg, CITY)).to_have_text("2 results")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_free_text_is_kept(self, name, br):
        pg = self.ready(br)
        pg.click(TAG)
        pg.keyboard.type("Tooling")
        expect(pg.locator(TAG + "-list .combobox-empty")).to_have_text("No such tag yet")
        pg.keyboard.press("Enter")
        expect(pg.locator(VALUES)).to_contain_text("Tag: “Tooling”")
        expect(pg.locator(TAG)).to_have_value("Tooling")
        pg.keyboard.press("Control+a")
        pg.keyboard.type("do")
        pg.keyboard.press("ArrowDown")
        self.active(pg, TAG, "Docs")
        pg.keyboard.press("Enter")
        expect(pg.locator(VALUES)).to_contain_text("Tag: “docs”")
        self.assertEqual(pg.errs, [])

    def chips(self, pg):
        return pg.locator(TOPICS).locator("xpath=ancestor::div[@class='combobox-multi']").locator(".combobox-chips li")

    def note(self, pg):
        return pg.locator(TOPICS).locator("xpath=ancestor::div[@class='combobox-multi']").locator(".combobox-changes")

    @per_browser
    def test_multiple_enter_toggles_a_chip_keeps_the_list_open_and_backspace_removes_the_last(self, name, br):
        pg = self.ready(br)
        expect(self.chips(pg)).to_have_text(["Accessibility"])
        expect(pg.get_by_role("list", name="Selected Topics")).to_have_count(1)   # a named list, not a bare one
        expect(pg.locator(TOPICS + "-list")).to_have_attribute("aria-multiselectable", "true")
        pg.click(TOPICS)
        pg.keyboard.type("des")
        self.active(pg, TOPICS, "Design")
        pg.keyboard.press("Enter")
        expect(self.chips(pg)).to_have_text(["Accessibility", "Design"])
        self.expanded(pg, TOPICS, True)                        # the list stays open for the next pick
        expect(pg.locator(TOPICS)).to_have_value("")           # and the typed text is gone
        expect(pg.locator(TOPICS + "-list [role=option]", has_text="Design")).to_have_attribute("aria-selected", "true")
        expect(self.note(pg)).to_have_text("Design added")
        expect(pg.locator(VALUES)).to_contain_text("Topics: accessibility, design")
        self.active(pg, TOPICS, "Design")
        pg.keyboard.press("Enter")                             # Enter on a chosen option takes it out
        expect(self.chips(pg)).to_have_text(["Accessibility"])
        expect(self.note(pg)).to_have_text("Design removed")
        pg.keyboard.press("ArrowDown")
        pg.keyboard.press("Enter")
        expect(self.chips(pg)).to_have_count(2)
        pg.keyboard.press("Backspace")                         # in the empty input, the last chip goes
        expect(self.chips(pg)).to_have_text(["Accessibility"])
        pg.keyboard.press("Backspace")
        expect(self.chips(pg)).to_have_count(0)
        expect(self.note(pg)).to_have_text("Accessibility removed")
        expect(pg.locator(TOPICS)).to_be_focused()
        expect(pg.locator(CITY)).to_have_value("")             # the single-value boxes are untouched
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_multiple_a_click_adds_and_a_chip_button_removes_and_hands_focus_back(self, name, br):
        pg = self.ready(br)
        pg.click(TOPICS)
        pg.locator(TOPICS + "-list [role=option]", has_text="Motion").click()
        expect(self.chips(pg)).to_have_text(["Accessibility", "Motion"])
        self.expanded(pg, TOPICS, True)
        expect(pg.locator(TOPICS)).to_be_focused()
        remove = pg.get_by_role("button", name="Remove Accessibility")
        remove.focus()
        pg.keyboard.press("Enter")                             # keyboard operable
        expect(self.chips(pg)).to_have_text(["Motion"])
        expect(self.note(pg)).to_have_text("Accessibility removed")
        expect(pg.locator(TOPICS)).to_be_focused()             # focus does not fall to the page
        pg.get_by_role("button", name="Remove Motion").click()
        expect(self.chips(pg)).to_have_count(0)
        expect(pg.locator(VALUES)).to_contain_text("Topics: ")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_multiple_chips_wrap_on_a_phone_with_44px_remove_targets(self, name, br):
        for width in (390, 320):
            with self.subTest(width=width):
                pg = self.ready(br, width, 780, touch=True)
                pg.locator(TOPICS).scroll_into_view_if_needed()
                pg.tap(TOPICS)
                for label in ("Bug", "Design", "Docs", "Motion", "Performance"):
                    pg.locator(TOPICS + "-list [role=option]", has_text=label).tap()
                expect(self.chips(pg)).to_have_count(6)
                boxes = [c.bounding_box() for c in self.chips(pg).all()]
                self.assertGreater(len({round(b["y"]) for b in boxes}), 1, "the chips wrap onto more rows")
                for b in boxes:
                    self.assertLessEqual(b["x"] + b["width"], width)
                hit = pg.evaluate("() => [...document.querySelectorAll('#combo-topics-label ~ .combobox-multi .pill-remove')].map(b => { const r = b.getBoundingClientRect(), a = getComputedStyle(b, '::after'); return [r.width - 2 * parseFloat(a.left), r.height - 2 * parseFloat(a.top)] })")
                for w, h in hit:
                    self.assertGreaterEqual(min(w, h), 44)
                self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width)
                self.assertEqual(pg.errs, [])

    @per_browser
    def test_on_a_phone_the_list_drops_below_the_input_on_screen_with_44px_options(self, name, br):
        for width, height in ((390, 780), (320, 568)):
            with self.subTest(width=width):
                pg = self.ready(br, width, height, touch=True)
                pg.locator(CITY).scroll_into_view_if_needed()
                pg.tap(CITY)
                pg.keyboard.type("o")
                self.expanded(pg, CITY, True)
                lst = pg.locator(CITY + "-list")
                expect(lst).to_be_visible()
                box, field = lst.bounding_box(), pg.locator(CITY).bounding_box()
                self.assertTrue(box["x"] >= 0 and box["x"] + box["width"] <= width, f"{width}: {box}")
                self.assertTrue(box["y"] >= 0 and box["y"] + box["height"] <= height, f"{width}: {box}")
                self.assertTrue(box["y"] >= field["y"] + field["height"] or box["y"] + box["height"] <= field["y"], "beside the input, not over it")
                for o in pg.locator(CITY + "-list [role=option]").all()[:3]:
                    self.assertGreaterEqual(o.bounding_box()["height"], 44)
                self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width)
                self.assertEqual(pg.errs, [])


if __name__ == "__main__":
    unittest.main()
