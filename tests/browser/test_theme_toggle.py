"""Browser tests for ThemeToggle (DAU-113): the library toggle (also the gallery header's) switches the theme by mouse
and keyboard, is named for what it does, is remembered across a reload, keeps the palette, and is a 44px circle that
fits a phone. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_theme_toggle.py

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

PAGE = "/elements/theme-toggle"
DEMO = "#theme-toggle-demo"
STATE = "[document.documentElement.dataset.theme, localStorage.getItem('atelier-theme')]"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class ThemeToggle(harness.BrowserCase):
    def light_page(self, br, **kw):
        """The page with the system theme light, waiting until the theme is applied."""
        pg = self.open(br, PAGE, **kw)
        pg.wait_for_function("document.documentElement.dataset.theme === 'light'")
        return pg

    @per_browser
    def test_a_click_switches_the_theme_and_the_name_and_it_is_remembered(self, name, br):
        pg = self.light_page(br)
        toggle = pg.locator(DEMO)
        expect(toggle).to_have_accessible_name("Switch to dark theme")
        toggle.click()
        pg.wait_for_function("document.documentElement.dataset.theme === 'dark'")
        expect(toggle).to_have_accessible_name("Switch to light theme")
        expect(pg.locator("#theme-toggle-shown")).to_have_text("The dark theme is shown, here and in the header.")
        expect(pg.locator("header.nav .theme-toggle")).to_have_accessible_name("Switch to light theme")
        self.assertEqual(pg.evaluate(STATE), ["dark", "dark"])
        pg.reload()
        pg.wait_for_selector("main h1")
        pg.wait_for_function("document.documentElement.dataset.theme === 'dark'")
        expect(pg.locator(DEMO)).to_have_accessible_name("Switch to light theme")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_enter_and_space_switch_it_and_the_palette_stays(self, name, br):
        pg = self.light_page(br)
        pg.evaluate("localStorage.setItem('atelier-palette', 'plum-dusk')")
        pg.reload()
        pg.wait_for_function("document.documentElement.dataset.palette === 'plum-dusk'")
        toggle = pg.locator(DEMO)
        toggle.focus()
        pg.keyboard.press("Enter")
        pg.wait_for_function("document.documentElement.dataset.theme === 'dark'")
        pg.keyboard.press("Space")
        pg.wait_for_function("document.documentElement.dataset.theme === 'light'")
        expect(toggle).to_be_focused()
        self.assertEqual(pg.evaluate("document.documentElement.dataset.palette"), "plum-dusk")
        self.assertEqual(pg.evaluate(STATE), ["light", "light"])

    @per_browser
    def test_it_is_a_44px_circle_that_fits_a_phone(self, name, br):
        for width in (390, 320):
            pg = self.light_page(br, width=width, height=800)
            self.assert_demo_fits(pg, f"{name} {width}px")
            box = pg.locator(DEMO).bounding_box()
            self.assertEqual((round(box["width"]), round(box["height"])), (44, 44), box)
            radius = pg.evaluate(f"getComputedStyle(document.querySelector('{DEMO}')).borderTopLeftRadius")
            self.assertNotEqual(radius, "0px")


if __name__ == "__main__":
    unittest.main()
