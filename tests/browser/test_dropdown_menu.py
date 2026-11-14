"""Browser tests for DropdownMenu and its parts: the keyboard (roving focus, wrapping, disabled items skipped,
typeahead, Escape and Tab), a submenu by keyboard and by mouse, checkbox and radio items, a press outside (with the
listener counter on the root), flipping, the phone sheet, reduced motion and 44px targets. In Chromium and Firefox.
Run from the repo root:

    .venv/bin/python tests/browser/test_dropdown_menu.py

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

PAGE = "/elements/dropdown-menu"
ROOT = "#actions-menu"
TRIGGER = ROOT + "-trigger"
MENU = ROOT + "-menu"


def item(n, menu=MENU):
    return f"{menu}-item-{n}"


SHARE_MENU = item(3) + "-menu"
PARTS = ("/elements/dropdown-menu", "/elements/dropdown-menu-item", "/elements/dropdown-menu-checkbox-item",
         "/elements/dropdown-menu-radio-item", "/elements/dropdown-menu-separator", "/elements/dropdown-menu-group",
         "/elements/dropdown-menu-sub")


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class DropdownMenu(harness.BrowserCase):
    REDUCED = "reduce"

    def state(self, pg, want, root=ROOT):
        expect(pg.locator(root)).to_have_attribute("data-state", want)
        expect(pg.locator(root + "-trigger")).to_have_attribute("aria-expanded", "true" if want == "open" else "false")

    def focused(self, pg, sel):
        expect(pg.locator(sel)).to_be_focused()
        expect(pg.locator(sel)).to_have_attribute("tabindex", "0")

    def quiet(self, pg, root=ROOT):
        """The root's outside-press listener is gone (data-listening back to its baseline: absent)."""
        pg.wait_for_function("s => !document.querySelector(s).hasAttribute('data-listening')", arg=root)

    def away(self, pg, root=ROOT):
        x, y = pg.evaluate("() => [document.documentElement.clientWidth - 4, document.documentElement.clientHeight - 4]")
        self.assertFalse(pg.evaluate("([x, y, sel]) => document.querySelector(sel).contains(document.elementFromPoint(x, y))", [x, y, root]))
        return x, y

    @per_browser
    def test_the_keys_rove_wrap_skip_disabled_items_and_search(self, name, br):
        pg = self.open(br, PAGE)
        pg.focus(TRIGGER)
        pg.keyboard.press("Enter")
        self.state(pg, "open")
        self.focused(pg, item(0))
        self.assertEqual(pg.locator(f"{MENU} [tabindex='0']").count(), 1, "one item in the tab order")
        pg.keyboard.press("ArrowDown")
        self.focused(pg, item(1))
        pg.keyboard.press("ArrowDown")
        self.focused(pg, item(3))   # past the disabled Archive
        pg.keyboard.press("End")
        self.focused(pg, item(4))
        pg.keyboard.press("ArrowDown")
        self.focused(pg, item(0))   # wraps
        pg.keyboard.press("ArrowUp")
        self.focused(pg, item(4))
        pg.keyboard.press("Home")
        self.focused(pg, item(0))
        pg.keyboard.press("d")
        self.focused(pg, item(1))   # Duplicate
        pg.keyboard.press("d")
        self.focused(pg, item(4))   # Delete: the same letter cycles on, past the disabled Archive
        expect(pg.locator(ROOT)).to_have_attribute("data-listening", "1")
        pg.keyboard.press("Escape")
        self.state(pg, "closed")
        expect(pg.locator(TRIGGER)).to_be_focused()
        self.quiet(pg)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_up_on_the_trigger_opens_at_the_last_item_and_enter_on_an_item_chooses_it(self, name, br):
        pg = self.open(br, PAGE)
        pg.focus(TRIGGER)
        pg.keyboard.press("ArrowUp")
        self.state(pg, "open")
        self.focused(pg, item(4))
        pg.keyboard.press("Home")
        pg.keyboard.press("ArrowDown")
        self.focused(pg, item(1))
        pg.keyboard.press("Enter")
        self.state(pg, "closed")
        expect(pg.locator("#actions-menu-chose")).to_have_text("Chose: Duplicate")
        expect(pg.locator(TRIGGER)).to_be_focused()
        pg.keyboard.press("Space")
        self.state(pg, "open")   # Space clicks the trigger, which opens it at the first item
        self.focused(pg, item(0))
        pg.keyboard.press("Space")
        self.state(pg, "closed")
        expect(pg.locator("#actions-menu-chose")).to_have_text("Chose: Edit")

    @per_browser
    def test_an_item_shown_later_is_reached_in_its_place_by_the_keys_and_typeahead(self, name, br):
        pg = self.open(br, "/elements/dropdown-menu-item")
        root, menu = "#file-menu", "#file-menu-menu"
        revert = pg.locator(f"{menu} [role=menuitem]", has_text="Revert")
        for round in range(2):   # shown, hidden and shown again: a new id each time, in the same place
            with self.subTest(round=round):
                pg.click("#file-menu-changes")
                pg.click(root + "-trigger")
                self.focused(pg, item(0, menu))
                pg.keyboard.press("ArrowDown")
                pg.keyboard.press("ArrowDown")
                expect(revert).to_be_focused()   # third, between Open and Save, though rendered last
                pg.keyboard.press("ArrowDown")
                expect(pg.locator(f"{menu} [role=menuitem]", has_text="Save").first).to_be_focused()
                pg.keyboard.press("Home")
                pg.keyboard.press("r")
                expect(revert).to_be_focused()
                pg.keyboard.press("Enter")
                self.state(pg, "closed", root)
                expect(pg.locator("#file-menu-last")).to_have_text("Last action: Revert")
                # Hidden again: Down from Open goes straight to Save, and typing r finds nothing.
                pg.click("#file-menu-changes")
                pg.click(root + "-trigger")
                self.focused(pg, item(0, menu))
                pg.keyboard.press("ArrowDown")
                pg.keyboard.press("ArrowDown")
                expect(pg.locator(f"{menu} [role=menuitem]", has_text="Save").first).to_be_focused()
                pg.keyboard.press("r")
                expect(pg.locator(f"{menu} [role=menuitem]", has_text="Save").first).to_be_focused()
                self.assertEqual(revert.count(), 0)
                pg.keyboard.press("Escape")
                self.state(pg, "closed", root)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_space_during_typeahead_searches_rather_than_chooses(self, name, br):
        pg = self.open(br, "/elements/dropdown-menu-sub")
        root, menu = "#message-menu", "#message-menu-menu"
        pg.click(root + "-trigger")
        self.focused(pg, item(0, menu))
        pg.keyboard.type("mark ")   # "Mark as read": the space is part of the search
        expect(pg.locator(f"{menu} [role=menuitem]", has_text="Mark as read")).to_be_focused()
        self.state(pg, "open", root)

    @per_browser
    def test_right_to_left_the_left_arrow_opens_the_submenu_on_the_left(self, name, br):
        pg = self.open(br, PAGE)
        pg.evaluate("() => document.documentElement.setAttribute('dir', 'rtl')")
        pg.click(TRIGGER)
        self.focused(pg, item(0))
        pg.keyboard.press("ArrowDown")
        pg.keyboard.press("ArrowDown")
        self.focused(pg, item(3))
        pg.keyboard.press("ArrowRight")   # the back key right to left: nothing to close here
        expect(pg.locator(item(3))).to_have_attribute("aria-expanded", "false")
        pg.keyboard.press("ArrowLeft")
        expect(pg.locator(item(3))).to_have_attribute("aria-expanded", "true")
        self.focused(pg, item(0, SHARE_MENU))
        sub, share = pg.locator(SHARE_MENU).bounding_box(), pg.locator(item(3)).bounding_box()
        self.assertLessEqual(sub["x"] + sub["width"], share["x"] + 1, f"on the left of its item: {sub} {share}")
        pg.keyboard.press("ArrowRight")
        expect(pg.locator(item(3))).to_have_attribute("aria-expanded", "false")
        self.focused(pg, item(3))
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_tab_closes_the_menu_and_moves_on(self, name, br):
        pg = self.open(br, PAGE)
        pg.click(TRIGGER)
        self.focused(pg, item(0))
        expect(pg.locator(ROOT)).to_have_attribute("data-listening", "1")
        pg.keyboard.press("Tab")
        self.state(pg, "closed")
        self.assertFalse(pg.evaluate(f"() => document.querySelector('{MENU}').contains(document.activeElement)"))
        self.quiet(pg)

    @per_browser
    def test_right_opens_the_submenu_and_left_and_escape_go_back(self, name, br):
        pg = self.open(br, PAGE)
        pg.click(TRIGGER)
        self.focused(pg, item(0))
        pg.keyboard.press("ArrowDown")
        pg.keyboard.press("ArrowDown")
        self.focused(pg, item(3))
        pg.keyboard.press("ArrowRight")
        expect(pg.locator(item(3))).to_have_attribute("aria-expanded", "true")
        self.focused(pg, item(0, SHARE_MENU))
        pg.keyboard.press("ArrowDown")
        self.focused(pg, item(1, SHARE_MENU))
        pg.keyboard.press("m")
        self.focused(pg, item(2, SHARE_MENU))   # typeahead in the submenu: Message
        pg.keyboard.press("ArrowLeft")
        expect(pg.locator(item(3))).to_have_attribute("aria-expanded", "false")
        self.focused(pg, item(3))
        pg.keyboard.press("Enter")
        self.focused(pg, item(0, SHARE_MENU))
        pg.keyboard.press("Escape")
        expect(pg.locator(item(3))).to_have_attribute("aria-expanded", "false")
        self.state(pg, "open")   # Escape closes only the submenu
        self.focused(pg, item(3))
        pg.keyboard.press("ArrowRight")
        self.focused(pg, item(0, SHARE_MENU))   # the submenu shows on the next frame; then focus goes in
        pg.keyboard.press("End")
        self.focused(pg, item(2, SHARE_MENU))
        pg.keyboard.press("Enter")
        self.state(pg, "closed")   # choosing in a submenu closes every menu
        expect(pg.locator("#actions-menu-chose")).to_have_text("Chose: Message")
        expect(pg.locator(TRIGGER)).to_be_focused()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_pointer_opens_the_submenu_beside_its_item_and_a_click_chooses(self, name, br):
        pg = self.open(br, PAGE)
        pg.click(TRIGGER)
        pg.hover(item(3))
        expect(pg.locator(item(3))).to_have_attribute("aria-expanded", "true")
        sub = pg.locator(SHARE_MENU).bounding_box()
        share = pg.locator(item(3)).bounding_box()
        self.assertGreaterEqual(sub["x"], share["x"] + share["width"] - 1, f"beside its item: {sub} {share}")
        pg.hover(item(1, SHARE_MENU))
        self.focused(pg, item(1, SHARE_MENU))
        pg.hover(item(4))
        expect(pg.locator(item(3))).to_have_attribute("aria-expanded", "false")   # another item closes it
        pg.hover(item(3))
        pg.click(item(1, SHARE_MENU))
        self.state(pg, "closed")
        expect(pg.locator("#actions-menu-chose")).to_have_text("Chose: Copy link")
        pg.click(TRIGGER)
        self.focused(pg, item(0))
        pg.click(item(2), force=True)   # disabled (Playwright waits for an aria-disabled item unless forced): nothing happens
        self.state(pg, "open")
        expect(pg.locator("#actions-menu-chose")).to_have_text("Chose: Copy link")

    @per_browser
    def test_a_press_outside_closes_it_every_time_it_reopens(self, name, br):
        pg = self.open(br, PAGE)
        for round in range(3):
            with self.subTest(round=round):
                pg.click(TRIGGER)
                self.state(pg, "open")
                expect(pg.locator(ROOT)).to_have_attribute("data-listening", "1")
                pg.mouse.click(*self.away(pg))
                self.state(pg, "closed")
                expect(pg.locator(ROOT)).not_to_have_attribute("data-listening", "1")
        pg.click(TRIGGER)
        pg.click(TRIGGER)   # the trigger toggles it shut
        self.state(pg, "closed")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_it_flips_below_when_there_is_no_room_above_and_stays_on_screen(self, name, br):
        pg = self.open(br, PAGE)
        more = "#more-menu"
        # The trigger 20px from the top (under the sticky header, so it is opened from the keyboard).
        pg.evaluate("() => { const r = document.querySelector('#more-menu').getBoundingClientRect(); scrollTo({ top: scrollY + r.top - 20, behavior: 'instant' }) }")
        pg.focus(more + "-trigger")
        pg.keyboard.press("Enter")
        self.state(pg, "open", more)
        expect(pg.locator(more)).to_have_class("dropdown-menu dropdown-menu--bottom")
        box = pg.locator(more + "-menu").bounding_box()
        self.assertGreaterEqual(box["y"], 0, box)
        pg.keyboard.press("Escape")
        pg.evaluate("() => { const r = document.querySelector('#more-menu').getBoundingClientRect(); scrollTo({ top: scrollY + r.top - innerHeight / 2, behavior: 'instant' }) }")
        pg.click(more + "-trigger")
        expect(pg.locator(more)).to_have_class("dropdown-menu dropdown-menu--top")
        box = pg.locator(more + "-menu").bounding_box()
        trigger = pg.locator(more + "-trigger").bounding_box()
        self.assertLessEqual(box["y"] + box["height"], trigger["y"], f"above its trigger: {box} {trigger}")

    @per_browser
    def test_checkbox_items_switch_and_keep_the_menu_open(self, name, br):
        pg = self.open(br, "/elements/dropdown-menu-checkbox-item")
        root, menu = "#view-menu", "#view-menu-menu"
        pg.click(root + "-trigger")
        self.focused(pg, item(0, menu))
        expect(pg.locator(item(0, menu))).to_have_attribute("aria-checked", "true")
        pg.keyboard.press("Space")
        expect(pg.locator(item(0, menu))).to_have_attribute("aria-checked", "false")
        self.state(pg, "open", root)
        self.focused(pg, item(0, menu))
        pg.keyboard.press("w")
        pg.keyboard.press("Enter")
        expect(pg.locator(item(3, menu))).to_have_attribute("aria-checked", "true")
        expect(pg.locator("#view-menu-shown")).to_have_text("Showing: line numbers, word wrap")
        pg.keyboard.press("End")
        self.focused(pg, item(3, menu))   # Minimap, the last, is disabled
        pg.keyboard.press("Escape")
        self.state(pg, "closed", root)

    @per_browser
    def test_a_radio_item_chooses_one_in_its_group(self, name, br):
        pg = self.open(br, "/elements/dropdown-menu-radio-item")
        root, menu = "#sort-menu", "#sort-menu-menu"
        pg.click(root + "-trigger")
        self.focused(pg, item(0, menu))
        pg.keyboard.press("s")
        self.focused(pg, item(2, menu))
        pg.keyboard.press("Enter")
        self.state(pg, "closed", root)
        expect(pg.locator(root + "-trigger")).to_contain_text("Sort: Size, Ascending")
        expect(pg.locator(item(2, menu))).to_have_attribute("aria-checked", "true")
        expect(pg.locator(item(0, menu))).to_have_attribute("aria-checked", "false")

    @per_browser
    def test_on_a_phone_the_menu_is_a_sheet_and_a_submenu_opens_in_place(self, name, br):
        pg = self.open(br, PAGE, 390, 760, touch=True)
        pg.locator(TRIGGER).tap()
        self.state(pg, "open")
        r = pg.evaluate(f"() => {{ const p = document.querySelector('{MENU}'), r = p.getBoundingClientRect(); return [getComputedStyle(p).position, r.left, r.right, r.top, r.bottom, innerHeight, innerWidth] }}")
        self.assertEqual(r[0], "fixed", r)
        self.assertAlmostEqual(r[1], 16, delta=1, msg=r)
        self.assertAlmostEqual(r[2], r[6] - 16, delta=1, msg=r)
        self.assertTrue(r[4] <= r[5] and (r[4] > r[5] - 40 or r[3] < 40), f"at the bottom (or the top) edge: {r}")
        pg.locator(item(3)).tap()
        expect(pg.locator(item(3))).to_have_attribute("aria-expanded", "true")
        self.assertEqual(pg.evaluate(f"() => getComputedStyle(document.querySelector('{SHARE_MENU}')).position"), "static")
        sub, share = pg.locator(SHARE_MENU).bounding_box(), pg.locator(item(3)).bounding_box()
        self.assertGreaterEqual(sub["y"], share["y"] + share["height"] - 1, f"under its item: {sub} {share}")
        pg.locator(item(0, SHARE_MENU)).tap()
        self.state(pg, "closed")
        expect(pg.locator("#actions-menu-chose")).to_have_text("Chose: Email")

    @per_browser
    def test_reduced_motion_drops_the_fade_and_slide(self, name, br):
        pg = self.open(br, PAGE)
        pg.click(TRIGGER)
        self.state(pg, "open")
        t = pg.evaluate(f"() => {{ const s = getComputedStyle(document.querySelector('{MENU}')); return [s.transitionProperty, s.transform] }}")
        self.assertEqual(t, ["visibility", "none"])

    @per_browser
    def test_every_page_fits_a_phone_with_44px_targets_open_and_closed(self, name, br):
        for path in PARTS:
            for width in (1280, 390, 320):
                with self.subTest(path=path, width=width):
                    pg = self.open(br, path, width, 800, touch=width < 1280)
                    self.assert_demo_fits(pg, f"{path} at {width}")
                    pg.locator(".component-page-demo .dropdown-menu-trigger").first.click()
                    expect(pg.locator(".component-page-demo .dropdown-menu").first).to_have_attribute("data-state", "open")
                    heights = pg.evaluate("() => [...document.querySelectorAll('.component-page-demo .dropdown-menu[data-state=open] > [role=menu] > [role^=menuitem], .component-page-demo .dropdown-menu[data-state=open] [role=group] > [role^=menuitem]')].map(e => e.getBoundingClientRect().height)")
                    self.assertTrue(heights and min(heights) >= 43.99, heights)
                    scroll = pg.evaluate("() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]")
                    self.assertLessEqual(scroll[0], scroll[1], f"open, it does not widen the page: {scroll}")
                    pg.close()


if __name__ == "__main__":
    unittest.main()
