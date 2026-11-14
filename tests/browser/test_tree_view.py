"""Browser tests for TreeView (DAU-126): the WAI-ARIA tree keyboard map (Up/Down, Home/End, Right opens or enters,
Left closes or climbs, * opens siblings, type-ahead, Enter and Space activate and select) with one row in the tab
order; the levels and positions counted from the data after expanding; a click selects and toggles; 44px rows; on a
phone it fits the screen. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_tree_view.py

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

PAGE = "/elements/tree-view"
TREE = "#tree-demo"


def item(node):
    return f"#tree-demo-item-{node}"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class TreeView(harness.BrowserCase):
    def focused(self, pg):
        return pg.evaluate("document.activeElement.id")

    def press(self, pg, key, node):
        pg.keyboard.press(key)
        expect(pg.locator(item(node))).to_be_focused()

    def tab_in(self, pg):
        pg.locator(item("src")).focus()
        expect(pg.locator(item("src"))).to_be_focused()

    @per_browser
    def test_the_arrows_home_and_end_move_through_the_visible_rows(self, name, br):
        pg = self.open(br, PAGE)
        self.tab_in(pg)
        self.press(pg, "ArrowDown", "main")
        self.press(pg, "ArrowDown", "lib")
        self.press(pg, "ArrowDown", "ui")
        self.press(pg, "ArrowDown", "docs")     # ui is closed: its children are skipped
        self.press(pg, "ArrowUp", "ui")
        self.press(pg, "End", "readme")
        pg.keyboard.press("ArrowDown")          # the end: it stays
        expect(pg.locator(item("readme"))).to_be_focused()
        self.press(pg, "Home", "src")
        self.assertEqual(pg.locator(TREE + ' [tabindex="0"]').count(), 1)
        expect(pg.locator(item("src"))).to_have_attribute("tabindex", "0")
        # An open parent is named by its own label, not by the rows inside it.
        expect(pg.locator(item("src"))).to_have_accessible_name("src")
        expect(pg.get_by_role("treeitem", name="src", exact=True)).to_have_count(1)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_right_opens_then_enters_and_left_closes_then_climbs(self, name, br):
        pg = self.open(br, PAGE)
        self.tab_in(pg)
        self.press(pg, "End", "readme")
        self.press(pg, "Home", "src")
        for _ in range(3):
            pg.keyboard.press("ArrowDown")
        expect(pg.locator(item("ui"))).to_be_focused()
        ui = pg.locator(item("ui"))
        expect(ui).to_have_attribute("aria-expanded", "false")
        pg.keyboard.press("ArrowRight")
        expect(ui).to_have_attribute("aria-expanded", "true")
        expect(ui).to_be_focused()
        expect(pg.locator(item("ui") + ' > [role="group"] > [role="treeitem"]')).to_have_count(3)
        self.press(pg, "ArrowRight", "button")
        b = pg.locator(item("button"))
        self.assertEqual([b.get_attribute(a) for a in ("aria-level", "aria-posinset", "aria-setsize")], ["3", "1", "3"])
        expect(pg.locator(item("forms"))).to_have_attribute("aria-posinset", "3")
        self.press(pg, "ArrowLeft", "ui")
        pg.keyboard.press("ArrowLeft")
        expect(ui).to_have_attribute("aria-expanded", "false")
        expect(pg.locator(item("button"))).to_have_count(0)
        self.press(pg, "ArrowLeft", "src")
        pg.keyboard.press("ArrowLeft")
        expect(pg.locator(item("src"))).to_have_attribute("aria-expanded", "false")
        expect(pg.locator(TREE + ' [role="treeitem"]')).to_have_count(5)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_star_opens_the_siblings_and_letters_jump_to_a_label(self, name, br):
        pg = self.open(br, PAGE)
        self.tab_in(pg)
        pg.keyboard.press("*")
        for parent in ("docs", "tests"):
            expect(pg.locator(item(parent))).to_have_attribute("aria-expanded", "true")
        expect(pg.locator(item("ui"))).to_have_attribute("aria-expanded", "false")   # not a sibling of src
        self.press(pg, "c", "changelog")       # CHANGELOG.md is the first row after src that starts with c
        self.press(pg, "a", "cargo")           # "ca" typed together: Cargo.toml
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_enter_space_and_a_click_activate_select_and_toggle(self, name, br):
        pg = self.open(br, PAGE)
        self.tab_in(pg)
        opened = pg.locator("#tree-demo-opened")
        self.press(pg, "End", "readme")
        pg.keyboard.press("Enter")
        expect(opened).to_have_text("Activated: readme")
        expect(pg.locator(item("readme"))).to_have_attribute("aria-selected", "true")
        self.press(pg, "ArrowUp", "cargo")
        pg.keyboard.press(" ")
        expect(opened).to_have_text("Activated: cargo")
        expect(pg.locator(item("readme"))).to_have_attribute("aria-selected", "false")
        self.assertEqual(pg.locator(TREE + ' [aria-selected="true"]').count(), 1)
        pg.locator(item("docs") + " > .tree-row").click()
        expect(pg.locator(item("docs"))).to_have_attribute("aria-expanded", "true")
        expect(pg.locator(item("docs"))).to_be_focused()
        expect(opened).to_have_text("Activated: docs")
        pg.locator(item("docs") + " > .tree-row").click()
        expect(pg.locator(item("docs"))).to_have_attribute("aria-expanded", "false")
        # Tab leaves the tree from the one row in the tab order, and Shift+Tab comes back to it.
        pg.keyboard.press("Tab")
        self.assertNotEqual(pg.evaluate("document.activeElement.closest('#tree-demo') !== null"), True)
        pg.keyboard.press("Shift+Tab")
        expect(pg.locator(item("docs"))).to_be_focused()

    @per_browser
    def test_rows_are_44px_and_a_phone_never_scrolls_sideways(self, name, br):
        pg = self.open(br, PAGE)
        heights = pg.evaluate("sel => [...document.querySelectorAll(sel + ' .tree-row')].map(r => r.getBoundingClientRect().height)", TREE)
        self.assertGreaterEqual(min(heights), 43.99, heights)
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=780)
            pg.locator(item("src")).focus()
            pg.keyboard.press("*")
            for node in ("ui", "forms"):
                pg.locator(item(node) + " > .tree-row").click()
                expect(pg.locator(item(node))).to_have_attribute("aria-expanded", "true")
            self.assert_demo_fits(pg, f"{name} {width}px")


if __name__ == "__main__":
    unittest.main()
