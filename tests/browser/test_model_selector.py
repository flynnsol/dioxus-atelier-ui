"""Browser tests for ModelSelector (DAU-110): two labelled menus in a named group, each chosen from the keyboard and by
the pointer with the descriptions in the open list, controlled values said back by the demo, and a row that wraps on a
phone with 44px buttons. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_model_selector.py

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

PAGE = "/elements/model-selector"
BOX = "#model-selector-demo"
CHOICE = "#model-selector-choice"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class ModelSelector(harness.BrowserCase):
    @per_browser
    def test_two_labelled_menus_in_a_named_group(self, name, br):
        pg = self.open(br, PAGE)
        expect(pg.get_by_role("group", name="Model settings")).to_be_visible()
        model, effort = pg.get_by_role("combobox", name="Model"), pg.get_by_role("combobox", name="Effort")
        expect(model).to_have_text("Sonnet")
        expect(effort).to_have_text("Medium")
        model.click()
        options = pg.locator("#model-selector-demo-model-list [role=option]")
        expect(options.locator(".dropdown-option-description")).to_have_text(["Most capable, for hard problems", "Fast and capable", "Fastest, for quick answers"])
        expect(options.nth(1)).to_have_attribute("aria-selected", "true")
        # Named by the label alone, described by the line under it.
        opus = pg.get_by_role("option", name="Opus", exact=True)
        expect(opus).to_have_accessible_name("Opus")
        expect(opus).to_have_accessible_description("Most capable, for hard problems")
        options.nth(0).click()
        expect(model).to_have_text("Opus")
        expect(pg.locator(CHOICE)).to_have_text("Replies use Opus at medium effort.")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_effort_is_chosen_from_the_keyboard(self, name, br):
        pg = self.open(br, PAGE)
        effort = pg.get_by_role("combobox", name="Effort")
        effort.focus()
        pg.keyboard.press("ArrowDown")
        expect(effort).to_have_attribute("aria-expanded", "true")
        pg.keyboard.press("ArrowDown")
        pg.keyboard.press("Enter")
        expect(effort).to_have_attribute("aria-expanded", "false")
        expect(effort).to_have_text("High")
        expect(pg.locator(CHOICE)).to_have_text("Replies use Sonnet at high effort.")
        pg.keyboard.press("Home")
        pg.keyboard.press("Escape")
        expect(effort).to_have_attribute("aria-expanded", "false")
        expect(effort).to_have_text("High", timeout=1000)
        # Clicking the label opens the menu it names.
        pg.locator(BOX + " label", has_text="Model").click()
        expect(pg.get_by_role("combobox", name="Model")).to_have_attribute("aria-expanded", "true")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_it_wraps_on_a_phone_with_44px_buttons(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800)
            self.assert_demo_fits(pg, f"{name} {width}px")
            model = pg.get_by_role("combobox", name="Model").bounding_box()
            effort = pg.get_by_role("combobox", name="Effort").bounding_box()
            if width == 320:
                self.assertGreater(effort["y"], model["y"] + model["height"] - 1, f"{width}px: the effort menu wraps under: {model} {effort}")
            pg.get_by_role("combobox", name="Model").click()
            expect(pg.locator("#model-selector-demo-model-list")).to_be_visible()
            self.assert_demo_fits(pg, f"{name} {width}px open")


if __name__ == "__main__":
    unittest.main()
