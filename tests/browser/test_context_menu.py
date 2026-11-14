"""Browser tests for ContextMenu: a right click opens the shared menu at the pointer (kept on screen near an edge) and
not the browser's own; Shift+F10 and the ContextMenu key open it at the focused target; the menu keys are the
DropdownMenu's; Escape and a press outside close it (with the listener counter on the root) and Escape returns focus
to the target; a long press opens it on a touch screen unless the finger moves; on a phone it is a sheet. In
Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_context_menu.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings). The
long press is driven with touch PointerEvents dispatched on the target, as Playwright has no press-and-hold gesture.
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

PAGE = "/elements/context-menu"
ROOT = "#file-context"
TARGET = ROOT + "-target"
MENU = ROOT + "-menu"
LONG_PRESS_MS = 500


def item(n, menu=MENU):
    return f"{menu}-item-{n}"


# Touch pointer events on the target, at client coordinates.
TOUCH_JS = """([type, x, y]) => document.querySelector('#file-context-target').dispatchEvent(new PointerEvent(type,
  { pointerType: 'touch', pointerId: 7, isPrimary: true, clientX: x, clientY: y, button: 0, buttons: type === 'pointerup' ? 0 : 1, bubbles: true, cancelable: true }))"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class ContextMenu(harness.BrowserCase):
    REDUCED = "reduce"

    def state(self, pg, want):
        expect(pg.locator(ROOT)).to_have_attribute("data-state", want)

    def focused(self, pg, sel):
        expect(pg.locator(sel)).to_be_focused()

    def menu_box(self, pg):
        pg.wait_for_selector(ROOT + "[data-placed]", state="attached")
        return pg.locator(MENU).bounding_box()

    def quiet(self, pg, root=ROOT):
        """The root's outside-press listener is gone (data-listening back to its baseline: absent)."""
        pg.wait_for_function("s => !document.querySelector(s).hasAttribute('data-listening')", arg=root)

    def away(self, pg):
        x, y = pg.evaluate("() => [document.documentElement.clientWidth - 4, document.documentElement.clientHeight - 4]")
        self.assertFalse(pg.evaluate("([x, y, sel]) => document.querySelector(sel).contains(document.elementFromPoint(x, y))", [x, y, ROOT]))
        return x, y

    @per_browser
    def test_a_right_click_opens_it_at_the_pointer_and_escape_returns_focus_to_the_target(self, name, br):
        pg = self.open(br, PAGE)
        t = pg.locator(TARGET).bounding_box()
        pg.locator(TARGET).click(button="right", position={"x": 40, "y": 30})
        self.state(pg, "open")
        box = self.menu_box(pg)
        self.assertAlmostEqual(box["x"], t["x"] + 40, delta=1.5, msg=f"{box} {t}")
        self.assertAlmostEqual(box["y"], t["y"] + 30, delta=1.5, msg=f"{box} {t}")
        self.focused(pg, item(0))
        pg.keyboard.press("ArrowDown")
        self.focused(pg, item(1))
        expect(pg.locator(ROOT)).to_have_attribute("data-listening", "1")
        pg.keyboard.press("Escape")
        self.state(pg, "closed")
        self.focused(pg, TARGET)
        self.quiet(pg)
        # The browser's own menu stays shut: the event was cancelled inside the target only.
        cancelled = pg.evaluate("() => { const e = new MouseEvent('contextmenu', { bubbles: true, cancelable: true }); return !document.querySelector('main h1').dispatchEvent(e) }")
        self.assertFalse(cancelled, "outside the target the browser keeps its menu")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_near_the_edge_of_the_screen_it_opens_the_other_way_and_stays_on_screen(self, name, br):
        pg = self.open(br, PAGE, 1280, 600)
        pg.evaluate("() => { const r = document.querySelector('#file-context-target').getBoundingClientRect(); scrollTo({ top: scrollY + r.bottom - innerHeight + 4, behavior: 'instant' }) }")
        t = pg.locator(TARGET).bounding_box()
        x, y = t["width"] - 6, t["height"] - 6
        pg.locator(TARGET).click(button="right", position={"x": x, "y": y})
        box = self.menu_box(pg)
        vw, vh = pg.evaluate("() => [document.documentElement.clientWidth, document.documentElement.clientHeight]")
        self.assertGreaterEqual(box["y"], 7.5, box)
        self.assertLessEqual(box["y"] + box["height"], vh - 7.5, f"{box} {vh}")
        self.assertLessEqual(box["x"] + box["width"], vw - 7.5, f"{box} {vw}")
        self.assertAlmostEqual(box["y"] + box["height"], t["y"] + y, delta=1.5, msg="it opens above the pointer")

    @per_browser
    def test_shift_f10_and_the_menu_key_open_it_at_the_focused_target(self, name, br):
        pg = self.open(br, PAGE)
        for key in ("Shift+F10", "ContextMenu"):
            with self.subTest(key=key):
                pg.focus(TARGET)
                pg.keyboard.press(key)
                self.state(pg, "open")
                box, t = self.menu_box(pg), pg.locator(TARGET).bounding_box()
                self.assertAlmostEqual(box["x"], t["x"], delta=1.5, msg=f"{box} {t}")
                self.assertAlmostEqual(box["y"], t["y"], delta=1.5, msg=f"{box} {t}")
                self.focused(pg, item(0))
                pg.keyboard.press("End")
                self.focused(pg, item(4))
                pg.keyboard.press("Escape")
                self.state(pg, "closed")
                self.focused(pg, TARGET)

    @per_browser
    def test_a_right_click_moves_a_menu_opened_from_the_keyboard_to_the_pointer(self, name, br):
        pg = self.open(br, PAGE)
        pg.focus(TARGET)
        pg.keyboard.press("Shift+F10")
        self.focused(pg, item(0))
        t = pg.locator(TARGET).bounding_box()
        self.assertAlmostEqual(self.menu_box(pg)["x"], t["x"], delta=1.5)
        pg.locator(TARGET).click(button="right", position={"x": 400, "y": 15})
        pg.wait_for_function("x => Math.abs(document.querySelector('#file-context-menu').getBoundingClientRect().left - x) < 1.5", arg=t["x"] + 400)
        self.state(pg, "open")
        self.focused(pg, item(0))

    @per_browser
    def test_escape_puts_focus_back_on_the_control_inside_the_target_that_had_it(self, name, br):
        pg = self.open(br, PAGE)
        download = "#file-context-download"
        pg.focus(download)
        pg.keyboard.press("Shift+F10")   # from a control inside the target
        self.state(pg, "open")
        self.focused(pg, item(0))
        pg.keyboard.press("Escape")
        self.state(pg, "closed")
        self.focused(pg, download)
        pg.focus(download)
        pg.keyboard.press("ContextMenu")
        self.focused(pg, item(0))
        pg.keyboard.press("ArrowDown")
        pg.keyboard.press("Enter")   # Rename: choosing also returns focus there
        expect(pg.locator("#file-context-did")).to_have_text("Last action: Rename")
        self.focused(pg, download)

    @per_browser
    def test_a_context_menu_and_a_dropdown_menu_on_one_page_close_each_other(self, name, br):
        pg = self.open(br, PAGE)
        sort = "#files-sort-menu"
        pg.locator(TARGET).click(button="right", position={"x": 40, "y": 30})
        self.state(pg, "open")
        expect(pg.locator(ROOT)).to_have_attribute("data-listening", "1")
        pg.click(sort + "-trigger")   # a press outside the context menu
        self.state(pg, "closed")
        self.quiet(pg)
        expect(pg.locator(sort)).to_have_attribute("data-state", "open")
        expect(pg.locator(sort)).to_have_attribute("data-listening", "1")
        self.focused(pg, item(0, sort + "-menu"))
        pg.keyboard.press("ArrowDown")
        self.focused(pg, item(1, sort + "-menu"))
        pg.keyboard.press("Escape")
        expect(pg.locator(sort)).to_have_attribute("data-state", "closed")
        self.quiet(pg, sort)
        pg.focus(TARGET)
        pg.keyboard.press("Shift+F10")
        self.focused(pg, item(0))
        pg.click(sort + "-trigger")
        self.state(pg, "closed")
        expect(pg.locator(sort)).to_have_attribute("data-state", "open")
        pg.locator(TARGET).click(button="right", position={"x": 40, "y": 30})   # and the other way round
        expect(pg.locator(sort)).to_have_attribute("data-state", "closed")
        self.state(pg, "open")
        self.focused(pg, item(0))
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_menu_keys_typeahead_and_submenu_are_the_dropdowns(self, name, br):
        pg = self.open(br, PAGE)
        pg.focus(TARGET)
        pg.keyboard.press("Shift+F10")
        self.focused(pg, item(0))
        pg.keyboard.press("s")
        self.focused(pg, item(3))   # Share
        pg.keyboard.press("ArrowRight")
        self.focused(pg, item(0, item(3) + "-menu"))
        pg.keyboard.press("ArrowDown")
        pg.keyboard.press("Enter")
        self.state(pg, "closed")
        expect(pg.locator("#file-context-did")).to_have_text("Last action: Copy link")
        self.focused(pg, TARGET)
        pg.keyboard.press("Shift+F10")
        self.focused(pg, item(0))
        expect(pg.locator(ROOT)).to_have_attribute("data-listening", "1")
        pg.keyboard.press("Tab")
        self.state(pg, "closed")
        self.quiet(pg)

    @per_browser
    def test_a_press_outside_or_on_the_target_closes_it_and_the_listener_goes(self, name, br):
        pg = self.open(br, PAGE)
        for round in range(2):
            with self.subTest(round=round):
                pg.locator(TARGET).click(button="right", position={"x": 40, "y": 30})
                self.state(pg, "open")
                expect(pg.locator(ROOT)).to_have_attribute("data-listening", "1")
                pg.mouse.click(*self.away(pg))
                self.state(pg, "closed")
                expect(pg.locator(ROOT)).not_to_have_attribute("data-listening", "1")
        pg.locator(TARGET).click(button="right", position={"x": 40, "y": 30})
        self.state(pg, "open")
        pg.locator(TARGET).click(position={"x": 20, "y": 10})
        self.state(pg, "closed")
        # A second right click elsewhere in the target moves the menu there.
        pg.locator(TARGET).click(button="right", position={"x": 40, "y": 30})
        first = self.menu_box(pg)
        t = pg.locator(TARGET).bounding_box()
        pg.locator(TARGET).click(button="right", position={"x": 400, "y": 15})   # clear of the open menu
        self.state(pg, "open")
        pg.wait_for_function("x => Math.abs(document.querySelector('#file-context-menu').getBoundingClientRect().left - x) < 1.5", arg=t["x"] + 400)
        self.assertAlmostEqual(pg.locator(MENU).bounding_box()["y"], t["y"] + 15, delta=1.5)
        self.assertNotEqual(first["x"], pg.locator(MENU).bounding_box()["x"])
        self.focused(pg, item(0))
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_long_press_opens_it_and_moving_the_finger_does_not(self, name, br):
        pg = self.open(br, PAGE, 1280, 900, touch=True)
        t = pg.locator(TARGET).bounding_box()
        x, y = t["x"] + 60, t["y"] + 30
        # Moving more than 10px first is a scroll: once the long-press time has passed, it is still shut.
        pg.evaluate(TOUCH_JS, ["pointerdown", x, y])
        pg.evaluate(TOUCH_JS, ["pointermove", x, y + 30])
        start = pg.evaluate("() => performance.now()")
        pg.wait_for_function("t => performance.now() > t", arg=start + LONG_PRESS_MS + 300)
        self.state(pg, "closed")
        pg.evaluate(TOUCH_JS, ["pointerup", x, y + 30])
        # Lifting early is a tap.
        pg.evaluate(TOUCH_JS, ["pointerdown", x, y])
        pg.evaluate(TOUCH_JS, ["pointerup", x, y])
        start = pg.evaluate("() => performance.now()")
        pg.wait_for_function("t => performance.now() > t", arg=start + LONG_PRESS_MS + 300)
        self.state(pg, "closed")
        # Held still (a few pixels of wobble allowed), it opens at the finger.
        pg.evaluate(TOUCH_JS, ["pointerdown", x, y])
        pg.evaluate(TOUCH_JS, ["pointermove", x + 3, y + 2])
        self.state(pg, "open")
        box = self.menu_box(pg)
        self.assertAlmostEqual(box["x"], x, delta=1.5, msg=box)
        self.assertAlmostEqual(box["y"], y, delta=1.5, msg=box)
        pg.evaluate(TOUCH_JS, ["pointerup", x + 3, y + 2])
        self.focused(pg, item(0))
        self.state(pg, "open")

    @per_browser
    def test_on_a_phone_a_long_press_opens_a_sheet(self, name, br):
        pg = self.open(br, PAGE, 390, 760, touch=True)
        t = pg.locator(TARGET).bounding_box()
        pg.evaluate(TOUCH_JS, ["pointerdown", t["x"] + 40, t["y"] + 20])
        self.state(pg, "open")
        self.focused(pg, item(0))
        r = pg.evaluate("() => { const p = document.querySelector('#file-context-menu'), r = p.getBoundingClientRect(); return [getComputedStyle(p).position, r.left, r.right, r.bottom, innerHeight, innerWidth] }")
        self.assertEqual(r[0], "fixed", r)
        self.assertAlmostEqual(r[1], 16, delta=1, msg=r)
        self.assertAlmostEqual(r[2], r[5] - 16, delta=1, msg=r)
        self.assertTrue(r[4] - 40 < r[3] <= r[4], f"at the bottom edge: {r}")
        pg.evaluate(TOUCH_JS, ["pointerup", t["x"] + 40, t["y"] + 20])
        pg.locator(item(1)).tap()
        self.state(pg, "closed")
        expect(pg.locator("#file-context-did")).to_have_text("Last action: Rename")

    @per_browser
    def test_the_page_fits_a_phone_with_44px_targets(self, name, br):
        for width in (1280, 390, 320):
            with self.subTest(width=width):
                pg = self.open(br, PAGE, width, 800, touch=width < 1280)
                self.assert_demo_fits(pg, f"{PAGE} at {width}")
                pg.focus(TARGET)
                pg.keyboard.press("Shift+F10")
                self.focused(pg, item(0))
                heights = pg.evaluate("() => [...document.querySelectorAll('#file-context-menu > [role^=menuitem], #file-context-menu .dropdown-menu-sub-trigger')].map(e => e.getBoundingClientRect().height)")
                self.assertTrue(heights and min(heights) >= 43.99, heights)
                scroll = pg.evaluate("() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]")
                self.assertLessEqual(scroll[0], scroll[1], f"open, it does not widen the page: {scroll}")
                pg.close()


if __name__ == "__main__":
    unittest.main()
