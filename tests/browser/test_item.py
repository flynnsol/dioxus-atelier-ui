"""Browser tests for Item and ItemGroup (the inbox on /elements/item and the settings on /elements/item-group).

A click, Enter or Space on a button row selects it (aria-current moves), the disabled row cannot be reached or chosen,
rows are 44px targets with their actions beside them, the groups are lists named by their labels, and neither page
scrolls sideways on a phone. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_item.py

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

LIST = "#inbox-items"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Item(harness.BrowserCase):
    def row(self, pg, title):
        return pg.locator(f"{LIST} .item-main", has_text=title)

    @per_browser
    def test_a_click_enter_or_space_selects_a_row_and_the_disabled_row_is_out_of_reach(self, name, br):
        pg = self.open(br, "/elements/item")
        ada, grace = self.row(pg, "Ada Lovelace"), self.row(pg, "Grace Hopper")
        expect(ada).to_have_attribute("aria-current", "true")
        grace.click()
        expect(grace).to_have_attribute("aria-current", "true")
        expect(ada).not_to_have_attribute("aria-current", "true")
        expect(pg.locator(f"{LIST} .item--selected")).to_have_count(1)
        ada.focus()
        pg.keyboard.press("Enter")
        expect(ada).to_have_attribute("aria-current", "true")
        grace.focus()
        pg.keyboard.press(" ")
        expect(grace).to_have_attribute("aria-current", "true")
        archived = self.row(pg, "Archived thread")
        expect(archived).to_be_disabled()
        # Tab order: Ada, Reply, Grace, the link; never the disabled row.
        ada.focus()
        for target in (pg.locator(f"{LIST} .item-actions button"), grace, self.row(pg, "Release notes")):
            pg.keyboard.press("Tab")
            expect(target).to_be_focused()
        pg.keyboard.press("Tab")
        self.assertFalse(pg.evaluate(f"document.querySelector('{LIST}').contains(document.activeElement)"), f"{name}: the disabled row took focus")
        self.assertEqual(self.row(pg, "Release notes").get_attribute("href"), "/elements/item-group")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_rows_are_44px_with_actions_beside_them_and_hold_still_for_reduced_motion(self, name, br):
        pg = self.open(br, "/elements/item", reduced="reduce")
        for main in pg.locator(f"{LIST} .item-main").all():
            self.assertGreaterEqual(round(main.bounding_box()["height"]), 44, name)
        reply = pg.locator(f"{LIST} .item-actions button").bounding_box()
        ada = self.row(pg, "Ada Lovelace").bounding_box()
        self.assertGreaterEqual(reply["x"], ada["x"] + ada["width"] - 1, f"{name}: the action is beside the row, not in it")
        self.assertGreaterEqual(round(reply["height"]), 44, name)
        self.assertEqual(pg.evaluate("getComputedStyle(document.querySelector('#inbox-items .item-main')).transitionDuration"), "0s", name)

    # The focus ring's outer box (outline width plus offset around the border box) and the list's box.
    RING_JS = """sel => { const e = document.activeElement, s = getComputedStyle(e), r = e.getBoundingClientRect();
      const out = parseFloat(s.outlineWidth) + parseFloat(s.outlineOffset), l = document.querySelector(sel).getBoundingClientRect();
      return { style: s.outlineStyle, ring: [r.left - out, r.top - out, r.right + out, r.bottom + out], list: [l.left, l.top, l.right, l.bottom] } }"""

    def assert_ring_inside_the_list(self, pg, what):
        got = pg.evaluate(self.RING_JS, LIST)
        self.assertNotEqual(got["style"], "none", f"{what}: no ring")
        (l, t, r, b), (ll, lt, lr, lb) = got["ring"], got["list"]
        self.assertTrue(l >= ll - 0.5 and t >= lt - 0.5 and r <= lr + 0.5 and b <= lb + 0.5, f"{what}: the ring {got['ring']} is clipped by the list {got['list']}")

    @per_browser
    def test_focus_rings_of_rows_and_actions_are_not_clipped_by_the_list(self, name, br):
        pg = self.open(br, "/elements/item")
        self.row(pg, "Ada Lovelace").focus()
        pg.keyboard.press("Tab")   # keyboard focus, so :focus-visible applies
        expect(pg.locator(f"{LIST} .item-actions button")).to_be_focused()
        self.assert_ring_inside_the_list(pg, f"{name} the Reply action")
        pg.keyboard.press("Shift+Tab")
        expect(self.row(pg, "Ada Lovelace")).to_be_focused()
        self.assert_ring_inside_the_list(pg, f"{name} the selected row")
        # The accent bar is under the row's ring: the ring's left edge is drawn over the bar, not hidden by it.
        z = pg.evaluate("getComputedStyle(document.querySelector('#inbox-items .item--selected .item-main'), '::before').position")
        self.assertEqual(z, "absolute", name)
        self.assertEqual(pg.evaluate("document.querySelector('#inbox-items .item--selected .item-main') === document.activeElement"), True, name)

    @per_browser
    def test_the_avatar_of_the_selected_row_stands_out_from_its_fill(self, name, br):
        pg = self.open(br, "/elements/item")
        row, avatar = pg.evaluate("""() => { const i = document.querySelector('#inbox-items .item--selected');
          return [getComputedStyle(i).backgroundColor, getComputedStyle(i.querySelector('.avatar')).backgroundColor] }""")
        self.assertNotEqual(row, avatar, f"{name}: the avatar circle vanishes into the selected fill")

    @per_browser
    def test_groups_are_lists_named_by_their_labels(self, name, br):
        pg = self.open(br, "/elements/item-group")
        account = pg.get_by_role("list", name="Account")
        expect(account).to_have_count(1)
        expect(account.get_by_role("listitem")).to_have_count(3)
        expect(account.get_by_role("link", name="Profile Name, photo and bio")).to_have_attribute("href", "/elements/avatar")
        expect(pg.get_by_role("list", name="Danger zone").get_by_role("button", name="Delete")).to_have_count(1)
        top = pg.evaluate("getComputedStyle(document.querySelector('#settings-account .item + .item')).borderTopWidth")
        self.assertEqual(top, "1px", name)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_neither_page_scrolls_sideways_on_a_phone(self, name, br):
        for path in ("/elements/item", "/elements/item-group"):
            for width in (390, 320):
                pg = self.open(br, path, width=width, height=800)
                pg.locator(".item").first.wait_for()
                self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, f"{name} {path} {width}")
                right = pg.evaluate("Math.max(...[...document.querySelectorAll('.item')].map(e => e.getBoundingClientRect().right))")
                self.assertLessEqual(right, width, f"{name} {path} {width}")


if __name__ == "__main__":
    unittest.main()
