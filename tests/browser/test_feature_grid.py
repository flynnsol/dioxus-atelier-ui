"""Browser tests for FeatureGrid (the features on /elements/feature-grid).

The grid is a named list of features with hidden icons; a linked feature is one focus target named by its title;
the grid shows up to three columns on a desktop and one on a phone without scrolling sideways; and the hover border
holds still for reduced motion. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_feature_grid.py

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

GRID = "#feature-list"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class FeatureGrid(harness.BrowserCase):
    @per_browser
    def test_it_is_a_named_list_whose_linked_features_are_one_focus_target_named_by_the_title(self, name, br):
        pg = self.open(br, "/elements/feature-grid")
        grid = pg.get_by_role("list", name="What you get")
        expect(grid.get_by_role("listitem")).to_have_count(6)
        expect(grid.get_by_role("heading", level=3)).to_have_count(6)
        self.assertEqual(pg.locator(f"{GRID} .feature-icon[aria-hidden=true]").count(), 6, name)
        links = grid.get_by_role("link")
        expect(links).to_have_count(3)
        palettes = grid.get_by_role("link", name="Seven palettes", exact=True)
        expect(palettes).to_have_attribute("href", "/foundations/theme-provider")
        expect(palettes).to_have_accessible_description("Light and dark versions of each, all drawn from the same tokens.")
        # One Tab stop per linked feature, in order, and nothing inside a feature takes focus of its own.
        palettes.focus()
        for title in ("Motion that calms down", "Tested in two browsers"):
            pg.keyboard.press("Tab")
            expect(grid.get_by_role("link", name=title, exact=True)).to_be_focused()
        self.assertEqual(pg.locator(f"{GRID} [tabindex], {GRID} button, {GRID} a a").count(), 0, name)
        palettes.click()
        pg.wait_for_url("**/foundations/theme-provider")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_columns_grow_with_the_width_up_to_three_and_nothing_scrolls_sideways(self, name, br):
        for width, columns in ((320, 1), (390, 1), (768, None), (1280, 3)):
            pg = self.open(br, "/elements/feature-grid", width=width, height=900, reduced="reduce")
            pg.locator(f"{GRID} .feature").first.wait_for()
            self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, f"{name} {width}")
            boxes = pg.evaluate(f"[...document.querySelectorAll('{GRID} .feature-main')].map(e => {{ const r = e.getBoundingClientRect(); return [Math.round(r.left), r.right, r.height] }})")
            self.assertLessEqual(max(b[1] for b in boxes), width, f"{name} {width}")
            got = len({b[0] for b in boxes})
            if columns:
                self.assertEqual(got, columns, f"{name} {width}: {boxes}")
            else:
                self.assertLessEqual(got, 3, f"{name} {width}")
            self.assertGreaterEqual(min(b[2] for b in boxes), 44, f"{name} {width}: a linked feature is a 44px target")
            self.assert_demo_fits(pg, f"{name} {width}")
            self.assertEqual(pg.evaluate(f"getComputedStyle(document.querySelector('{GRID} a.feature-main')).transitionDuration"), "0s", f"{name} {width}")


if __name__ == "__main__":
    unittest.main()
