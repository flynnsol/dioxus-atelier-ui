"""Browser tests for Menubar (DAU-84), on the editor bar at /elements/menubar: the roving tabindex, arrow keys between
and within the menus, type-ahead, Enter and Escape with focus going back to the button, a press and hover, a press
outside (its document listener counted, as in test_outside_press.py), and the phone layout. In Chromium and Firefox.
Run from the repo root:

    .venv/bin/python tests/browser/test_menubar.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings). Every
check polls (expect or wait_for_function) rather than sleeping; each test starts once the bar has set data-ready.
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser
from test_outside_press import COUNT_LISTENERS

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

PAGE = "/elements/menubar"
BAR = "#editor-menubar"
TRIGGER = BAR + "-trigger-{}"
MENU = BAR + "-menu-{}"
ITEM = BAR + "-item-{}-{}"
LAST = "#editor-menubar-last"
MENUS = ("File", "Edit", "View", "Help")


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Menubar(harness.BrowserCase):
    REDUCED = "reduce"

    def bar(self, br, width=1280, height=900, reduced=None, counted=False):
        if counted:
            ctx = br.new_context(viewport={"width": width, "height": height}, reduced_motion="reduce")
            self.addCleanup(ctx.close)
            ctx.add_init_script(COUNT_LISTENERS)
            pg = ctx.new_page()
            pg.errs = []
            pg.on("pageerror", lambda e: pg.errs.append(str(e)))
            pg.goto(harness.url() + PAGE)
            pg.wait_for_selector("main h1")
        else:
            pg = self.open(br, PAGE, width=width, height=height, reduced=reduced)
        pg.wait_for_selector(BAR + "[data-ready]", state="attached")
        return pg

    def focused(self, pg, sel):
        expect(pg.locator(sel)).to_be_focused()

    def assert_open(self, pg, which):
        for i in range(len(MENUS)):
            expect(pg.locator(TRIGGER.format(i))).to_have_attribute("aria-expanded", "true" if i == which else "false")
            if i == which:
                expect(pg.locator(MENU.format(i))).to_be_visible()
            else:
                expect(pg.locator(MENU.format(i))).to_be_hidden()

    @per_browser
    def test_one_button_is_in_the_tab_order_and_the_arrows_home_end_and_letters_move_along_the_bar(self, name, br):
        pg = self.bar(br)
        expect(pg.get_by_role("menubar", name="Editor")).to_have_count(1)
        expect(pg.locator(f"{BAR} [role=menuitem][aria-haspopup=menu]")).to_have_count(4)
        pg.locator(TRIGGER.format(0)).focus()
        for key, at in (("ArrowRight", 1), ("ArrowRight", 2), ("ArrowLeft", 1), ("End", 3), ("ArrowRight", 0), ("ArrowLeft", 3), ("Home", 0), ("v", 2), ("h", 3), ("f", 0)):
            pg.keyboard.press(key)
            self.focused(pg, TRIGGER.format(at))
            expect(pg.locator(TRIGGER.format(at))).to_have_attribute("tabindex", "0")
        self.assertEqual(pg.locator(f"{BAR} [tabindex='0']").count(), 1, name)
        self.assert_open(pg, None)
        # Tab leaves the bar from its one tabbable button.
        pg.keyboard.press("Tab")
        self.assertFalse(pg.evaluate(f"document.querySelector('{BAR}').contains(document.activeElement)"), name)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_down_opens_a_menu_and_up_down_skip_separators_and_disabled_items_and_escape_returns_focus(self, name, br):
        pg = self.bar(br)
        pg.locator(TRIGGER.format(0)).focus()
        pg.keyboard.press("ArrowDown")
        self.assert_open(pg, 0)
        self.focused(pg, ITEM.format(0, 0))
        # New file, Open, Save, (separator), (Print, disabled), Close window.
        for key, at in (("ArrowDown", 1), ("ArrowDown", 2), ("ArrowDown", 5), ("ArrowDown", 0), ("ArrowUp", 5), ("Home", 0), ("End", 5), ("o", 1), ("p", 1)):
            pg.keyboard.press(key)
            self.focused(pg, ITEM.format(0, at))
        expect(pg.locator(ITEM.format(0, 4))).to_have_attribute("aria-disabled", "true")
        pg.keyboard.press("Escape")
        self.assert_open(pg, None)
        self.focused(pg, TRIGGER.format(0))
        # Up opens at the last item.
        pg.keyboard.press("ArrowUp")
        self.focused(pg, ITEM.format(0, 5))
        pg.keyboard.press("Escape")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_left_and_right_in_an_open_menu_open_the_neighbour_at_its_first_enabled_item(self, name, br):
        pg = self.bar(br)
        pg.locator(TRIGGER.format(0)).focus()
        pg.keyboard.press("Enter")
        self.focused(pg, ITEM.format(0, 0))
        pg.keyboard.press("ArrowRight")
        self.assert_open(pg, 1)
        self.focused(pg, ITEM.format(1, 3))   # Undo and Redo are disabled: Cut
        pg.keyboard.press("ArrowLeft")
        self.assert_open(pg, 0)
        pg.keyboard.press("ArrowLeft")
        self.assert_open(pg, 3)
        self.focused(pg, ITEM.format(3, 0))
        pg.keyboard.press("Tab")
        self.assert_open(pg, None)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_enter_space_and_a_press_choose_an_item_close_the_menu_and_return_focus(self, name, br):
        pg = self.bar(br)
        pg.locator(TRIGGER.format(0)).focus()
        # Each key waits for focus to land: a menu that has just opened takes focus on its next frame.
        for key, at in (("ArrowDown", ITEM.format(0, 0)), ("ArrowDown", ITEM.format(0, 1))):
            pg.keyboard.press(key)
            self.focused(pg, at)
        pg.keyboard.press("Enter")
        expect(pg.locator(LAST)).to_have_text("Last chosen: open")
        self.assert_open(pg, None)
        self.focused(pg, TRIGGER.format(0))
        # Space on View opens it at Word wrap; Space there flips the check box and closes the menu.
        pg.keyboard.press("v")
        self.focused(pg, TRIGGER.format(2))
        pg.keyboard.press(" ")
        self.focused(pg, ITEM.format(2, 0))
        expect(pg.locator(ITEM.format(2, 0))).to_have_attribute("aria-checked", "true")
        pg.keyboard.press(" ")
        expect(pg.locator(LAST)).to_have_text("Last chosen: wrap")
        self.focused(pg, TRIGGER.format(2))
        expect(pg.locator(ITEM.format(2, 0))).to_have_attribute("aria-checked", "false")
        self.assert_open(pg, None)
        # A press on a radio choice moves the choice.
        pg.click(TRIGGER.format(2))
        self.assert_open(pg, 2)
        pg.click(ITEM.format(2, 3))
        expect(pg.locator(LAST)).to_have_text("Last chosen: zoom-150")
        expect(pg.locator(ITEM.format(2, 3))).to_have_attribute("aria-checked", "true")
        expect(pg.locator(ITEM.format(2, 2))).to_have_attribute("aria-checked", "false")
        # A press on a disabled item does nothing.
        pg.click(TRIGGER.format(0))
        pg.click(ITEM.format(0, 4), force=True)   # aria-disabled: Playwright would wait for it to be enabled
        self.assert_open(pg, 0)
        expect(pg.locator(LAST)).to_have_text("Last chosen: zoom-150")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_a_press_toggles_a_menu_and_hover_switches_menus_only_while_one_is_open(self, name, br):
        pg = self.bar(br)
        pg.hover(TRIGGER.format(1))
        self.assert_open(pg, None)
        pg.click(TRIGGER.format(0))
        self.assert_open(pg, 0)
        pg.hover(TRIGGER.format(2))
        self.assert_open(pg, 2)
        self.focused(pg, TRIGGER.format(2))
        pg.click(TRIGGER.format(2))
        self.assert_open(pg, None)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_a_press_outside_closes_it_and_every_close_removes_the_listener(self, name, br):
        pg = self.bar(br, counted=True)
        live = lambda: pg.evaluate("() => liveOutsideListeners()")
        baseline = live()

        def settles(n, why):
            try:
                pg.wait_for_function("n => liveOutsideListeners() === n", arg=n, timeout=3000)
            except Exception:
                self.fail(f"{name} {why}: {live()} listeners, expected {n}")

        for how in ("outside", "Escape", "trigger", "choose"):
            pg.click(TRIGGER.format(0))
            expect(pg.locator(BAR)).to_have_attribute("data-listening", "1")
            settles(baseline + 1, f"open before {how}")
            if how == "outside":
                x, y = pg.evaluate("() => [document.documentElement.clientWidth - 4, document.documentElement.clientHeight - 4]")
                pg.mouse.click(x, y)
            elif how == "Escape":
                pg.keyboard.press("Escape")
            elif how == "trigger":
                pg.click(TRIGGER.format(0))
            else:
                pg.click(ITEM.format(0, 0))
            expect(pg.locator(BAR)).to_have_attribute("data-state", "closed")
            expect(pg.locator(BAR)).not_to_have_attribute("data-listening", "1")
            settles(baseline, f"after closing with {how}")
        # Switching menus keeps one listener; leaving the page with one open removes it.
        pg.click(TRIGGER.format(0))
        pg.hover(TRIGGER.format(1))
        self.assert_open(pg, 1)
        settles(baseline + 1, "after switching")
        pg.click('nav.sidebar a[href="/elements/button"]')
        expect(pg.locator("main h1")).to_have_text("Button")
        settles(baseline, "after leaving the page with a menu open")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_on_a_phone_the_bar_scrolls_inside_itself_a_menu_is_a_sheet_and_the_page_never_scrolls_sideways(self, name, br):
        for width in (390, 320):
            pg = self.bar(br, width=width, height=780)
            self.assert_demo_fits(pg, f"{name} {width}")
            bar = pg.evaluate(f"() => {{ const b = document.querySelector('{BAR} .menubar-bar'); return [b.scrollWidth, b.clientWidth, getComputedStyle(b).overflowX] }}")
            self.assertEqual(bar[2], "auto", f"{name} {width}")
            pg.locator(TRIGGER.format(3)).focus()   # the last button scrolls into view inside the bar
            pg.keyboard.press("ArrowDown")
            self.assert_open(pg, 3)
            box = pg.locator(MENU.format(3)).bounding_box()
            self.assertGreaterEqual(box["x"], 0, f"{name} {width}")
            self.assertLessEqual(box["x"] + box["width"], width, f"{name} {width}")
            self.assertLessEqual(box["y"] + box["height"], 780, f"{name} {width}")
            for item in pg.locator(f"{MENU.format(3)} [role=menuitem]").all():
                self.assertGreaterEqual(item.bounding_box()["height"], 43.99, f"{name} {width}")
            self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, f"{name} {width}")
            pg.keyboard.press("Escape")
            self.focused(pg, TRIGGER.format(3))

    @per_browser
    def test_wide_menus_drop_down_under_their_buttons_and_hold_still_for_reduced_motion(self, name, br):
        pg = self.bar(br, reduced="reduce")
        self.assert_demo_fits(pg, name)
        pg.click(TRIGGER.format(1))
        t, m = pg.locator(TRIGGER.format(1)).bounding_box(), pg.locator(MENU.format(1)).bounding_box()
        self.assertGreater(m["y"], t["y"] + t["height"] - 1, name)
        self.assertAlmostEqual(m["x"], t["x"], delta=1, msg=name)
        for item in pg.locator(f"{MENU.format(1)} [role=menuitem]").all():
            self.assertGreaterEqual(item.bounding_box()["height"], 43.99, name)
        self.assertEqual(pg.evaluate(f"getComputedStyle(document.querySelector('{TRIGGER.format(0)}')).transitionDuration"), "0s", name)
        self.assertEqual(pg.evaluate(f"getComputedStyle(document.querySelector('{ITEM.format(1, 3)}')).transitionDuration"), "0s", name)


if __name__ == "__main__":
    unittest.main()
