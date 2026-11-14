"""Browser tests for PalettePicker (DAU-114): the library picker (also the gallery header's) lists the seven palettes
with their own accent swatches and the current one checked, chooses by keyboard and mouse, applies and remembers the
choice for the whole page, and fits a phone as a bottom sheet. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_palette_picker.py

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

PAGE = "/elements/palette-picker"
DEMO = "#palette-picker-demo"
OPTIONS = "#palette-picker-demo-list [role=option]"
STATE = "[document.documentElement.dataset.palette, localStorage.getItem('atelier-palette')]"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class PalettePicker(harness.BrowserCase):
    @per_browser
    def test_the_keyboard_chooses_a_palette_that_applies_and_is_remembered(self, name, br):
        pg = self.open(br, PAGE)
        pg.wait_for_function("document.documentElement.dataset.palette === 'emerald-lab'")
        button = pg.locator(DEMO)
        expect(button).to_have_accessible_name("Colour palette")
        button.focus()
        pg.keyboard.press("Enter")
        expect(button).to_have_attribute("aria-expanded", "true")
        expect(pg.locator(OPTIONS)).to_have_count(7)
        expect(pg.locator(OPTIONS + "[aria-selected=true]")).to_have_text("Emerald Lab")
        pg.keyboard.press("ArrowDown")
        pg.keyboard.press("Enter")
        pg.wait_for_function("document.documentElement.dataset.palette === 'ink-and-coral'")
        self.assertEqual(pg.evaluate(STATE), ["ink-and-coral", "ink-and-coral"])
        expect(pg.locator("#palette-picker-shown")).to_have_text("Ink and Coral is shown, here and in the header.")
        expect(pg.locator("header.nav #palette-picker .dropdown-label")).to_have_text("Ink and Coral")
        pg.reload()
        pg.wait_for_selector("main h1")
        pg.wait_for_function("document.documentElement.dataset.palette === 'ink-and-coral'")
        expect(pg.locator(DEMO + " .dropdown-label")).to_have_text("Ink and Coral")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_each_option_shows_its_own_accent_and_a_click_chooses_it(self, name, br):
        pg = self.open(br, PAGE)
        pg.locator(DEMO).click()
        expect(pg.locator(OPTIONS).first).to_be_visible()
        colours = pg.evaluate(f"[...document.querySelectorAll('{OPTIONS} .palette-swatch')].map(s => getComputedStyle(s).backgroundColor)")
        self.assertEqual(len(set(colours)), 7, colours)
        self.assertEqual(colours[5], "rgb(23, 102, 217)", "Ocean Glass's light accent")
        pg.locator(OPTIONS, has_text="Ocean Glass").click()
        pg.wait_for_function("document.documentElement.dataset.palette === 'ocean-glass'")
        swatch = pg.evaluate(f"getComputedStyle(document.querySelector('{DEMO} .palette-swatch')).backgroundColor")
        self.assertEqual(swatch, "rgb(23, 102, 217)", "the button's swatch is the current accent")

    @per_browser
    def test_on_a_phone_it_fits_and_opens_as_a_sheet(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=760, touch=True)
            self.assert_demo_fits(pg, f"{name} {width}px")
            pg.locator(DEMO).tap()
            expect(pg.locator(OPTIONS).first).to_be_visible()
            r = pg.evaluate("(() => { const l = document.querySelector('#palette-picker-demo-list').getBoundingClientRect(); return [l.top, l.bottom, innerHeight] })()")
            self.assertGreaterEqual(r[0], 0, r)
            self.assertGreater(r[1], r[2] - 40, f"{width}px: a sheet at the bottom: {r}")
            pg.locator(OPTIONS, has_text="Plum Dusk").tap()
            pg.wait_for_function("document.documentElement.dataset.palette === 'plum-dusk'")


if __name__ == "__main__":
    unittest.main()
