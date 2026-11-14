"""Browser tests for Resizable (DAU-87): the separator's ARIA and 44px target, the keyboard, pointer drags with the
pointer captured, limits, sizes kept by the page, and the phone stack, in Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_resizable.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
Every check polls (expect or wait_for_function) rather than sleeping, and each test starts once the group has set
data-ready, that is once its event handlers are live.
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

PAGE = "/elements/resizable"
SPLIT = "#editor-split"          # Files 20 (min 10), Editor 50 (min 20), Preview 30 (min 10)
STACK = "#console-split"         # Source 65 (min 20), Terminal 35 (min 20), vertical
HANDLE = SPLIT + "-handle-1"
PANEL = SPLIT + "-panel-{}"
SIZE_JS = "([sel, axis]) => document.querySelector(sel).getBoundingClientRect()[axis]"
EXTENT_JS = """() => {
  const clipped = e => { for (let p = e.parentElement; p && p !== document.body; p = p.parentElement) if (getComputedStyle(p).overflowX !== 'visible') return true; return false };
  let right = document.documentElement.scrollWidth;
  for (const e of document.querySelectorAll('body *')) { const r = e.getBoundingClientRect(); if (r.width > 0 && r.right > right && !clipped(e)) right = r.right }
  return Math.round(right) }"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Resizable(harness.BrowserCase):
    REDUCED = "reduce"

    def group(self, br, width=1280, height=900, path=PAGE, sel=SPLIT, reduced=None):
        """The demo page, once the group is live."""
        pg = self.open(br, path, width=width, height=height, reduced=reduced)
        pg.wait_for_selector(sel + "[data-ready]", state="attached")
        pg.locator(sel).scroll_into_view_if_needed()
        return pg

    def size(self, pg, sel, axis="width"):
        return pg.evaluate(SIZE_JS, [sel, axis])

    def centre(self, pg, sel):
        b = pg.locator(sel).bounding_box()
        return b["x"] + b["width"] / 2, b["y"] + b["height"] / 2

    def share(self, pg, i, n=3):
        """Panel i's share of the panels' width, in percent."""
        sizes = [self.size(pg, PANEL.format(j)) for j in range(n)]
        return 100 * sizes[i] / sum(sizes)

    @per_browser
    def test_each_handle_is_a_named_separator_with_its_panels_size_and_a_24px_target_of_its_own(self, name, br):
        pg = self.group(br)
        handle = pg.locator(HANDLE)
        for attr, value in (("role", "separator"), ("tabindex", "0"), ("aria-orientation", "vertical"), ("aria-controls", "editor-split-panel-0"),
                            ("aria-label", "Resize Files"), ("aria-valuenow", "20"), ("aria-valuemin", "10"), ("aria-valuemax", "50")):
            expect(handle).to_have_attribute(attr, value)
        self.assertAlmostEqual(self.share(pg, 0), 20, delta=1, msg=name)
        box = handle.bounding_box()
        self.assertAlmostEqual(box["width"], 24, delta=0.5, msg=name)
        x, y = self.centre(pg, HANDLE)
        at = "([x, y]) => { const e = document.elementFromPoint(x, y); return e && (e.closest('.resizable-handle, .resizable-panel')?.id || '') }"
        for dx in (-10, 10):
            self.assertEqual(pg.evaluate(at, [x + dx, y]), HANDLE[1:], f"{name}: {dx}px from the rule is the handle")
        # Just past its box are the panels, not the handle.
        self.assertEqual(pg.evaluate(at, [box["x"] - 2, y]), PANEL.format(0)[1:], name)
        self.assertEqual(pg.evaluate(at, [box["x"] + box["width"] + 2, y]), PANEL.format(1)[1:], name)
        expect(pg.locator(STACK + "-handle-1")).to_have_attribute("aria-orientation", "horizontal")

    @per_browser
    def test_a_button_and_the_scrollbar_beside_the_split_stay_reachable(self, name, br):
        pg = self.group(br)
        # A button 10px from the split and enough content to give the panel a scrollbar on that side.
        pg.evaluate("""sel => { const p = document.querySelector(sel); p.style.position = 'relative';
          const b = document.createElement('button'); b.id = 'edge-button'; b.textContent = 'Edge';
          b.style.cssText = 'position: absolute; right: 10px; top: 4px;'; b.onclick = () => { b.dataset.clicked = 'yes' };
          const tall = document.createElement('div'); tall.style.height = '2000px'; p.append(b, tall);
          p.parentElement.style.height = '12rem'; }""", PANEL.format(0))
        pg.locator(SPLIT).scroll_into_view_if_needed()
        pg.click("#edge-button")   # Playwright refuses if anything else would take the click
        expect(pg.locator("#edge-button")).to_have_attribute("data-clicked", "yes")
        panel = pg.locator(PANEL.format(0)).bounding_box()
        overflow = pg.evaluate("sel => { const p = document.querySelector(sel); return [p.scrollHeight > p.clientHeight, p.offsetWidth - p.clientWidth] }", PANEL.format(0))
        self.assertTrue(overflow[0], f"{name}: the panel scrolls")
        # Its scrollbar (or, with overlay scrollbars, its last pixel column) is the panel's, not the handle's.
        inset = overflow[1] / 2 if overflow[1] > 0 else 1
        hit = pg.evaluate("([x, y, sel]) => document.querySelector(sel).contains(document.elementFromPoint(x, y))",
                          [panel["x"] + panel["width"] - inset, panel["y"] + panel["height"] / 2, PANEL.format(0)])
        self.assertTrue(hit, f"{name}: the panel's edge is reachable, not under the handle")
        pg.mouse.wheel(0, 0)
        before = pg.evaluate("sel => document.querySelector(sel).scrollTop", PANEL.format(0))
        pg.mouse.move(panel["x"] + panel["width"] - inset, panel["y"] + panel["height"] / 2)
        pg.mouse.wheel(0, 200)
        pg.wait_for_function("([sel, t]) => document.querySelector(sel).scrollTop > t", arg=[PANEL.format(0), before])

    @per_browser
    def test_the_arrows_along_the_split_shift_home_and_end_move_the_handle_within_the_limits(self, name, br):
        pg = self.group(br)
        handle = pg.locator(HANDLE)
        pg.evaluate("() => { window.__keys = []; addEventListener('keydown', (e) => __keys.push([e.key, e.defaultPrevented])) }")
        handle.focus()
        # Each key that should do nothing is followed by one that does, so a late or wrong reaction shows in the value.
        for key, now in (("ArrowRight", "22"), ("Shift+ArrowRight", "32"), ("ArrowLeft", "30"),
                         ("ArrowUp", None), ("ArrowRight", "32"),
                         ("Control+ArrowRight", None), ("ArrowLeft", "30"),
                         ("Alt+End", None), ("ArrowLeft", "28"),
                         ("End", "50"), ("ArrowRight", "50"), ("ArrowLeft", "48"), ("Home", "10"), ("Shift+ArrowLeft", "10")):
            pg.keyboard.press(key)
            if now:
                expect(handle).to_have_attribute("aria-valuenow", now)
            expect(handle).to_be_focused()
        self.assertAlmostEqual(self.share(pg, 0), 10, delta=1, msg=name)
        expect(pg.locator(SPLIT + "-handle-2")).to_have_attribute("aria-valuenow", "60")
        self.assertEqual(pg.evaluate("() => scrollX"), 0, f"{name}: the arrows do not scroll the page")
        presses = {k: p for k, p in pg.evaluate("() => __keys.filter(([k]) => !['Shift', 'Control', 'Alt'].includes(k))")}
        prevented = pg.evaluate("() => __keys.filter(([k]) => !['Shift', 'Control', 'Alt'].includes(k)).map(([k, p]) => p)")
        self.assertEqual(prevented, [True, True, True, False, True, False, True, False, True, True, True, True, True, True], f"{name}: {presses}")

    @per_browser
    def test_right_to_left_the_arrows_and_a_drag_follow_the_direction(self, name, br):
        pg = self.group(br)
        pg.evaluate("sel => { document.querySelector(sel).dir = 'rtl' }", SPLIT)   # set after mount: read at event time
        handle = pg.locator(HANDLE)
        handle.focus()
        pg.keyboard.press("ArrowLeft")
        expect(handle).to_have_attribute("aria-valuenow", "22")
        pg.keyboard.press("ArrowRight")
        expect(handle).to_have_attribute("aria-valuenow", "20")
        # Files is on the right now: dragging the handle left grows it.
        before = self.size(pg, PANEL.format(0))
        x, y = self.centre(pg, HANDLE)
        pg.mouse.move(x, y); pg.mouse.down(); pg.mouse.move(x - 25, y); pg.mouse.move(x - 50, y); pg.mouse.up()
        pg.wait_for_function("([sel, w]) => document.querySelector(sel).getBoundingClientRect().width > w + 40", arg=[PANEL.format(0), before])
        self.assertAlmostEqual(self.size(pg, PANEL.format(0)), before + 50, delta=3, msg=name)

    @per_browser
    def test_a_pointer_drag_follows_the_pointer_beyond_the_handle_and_stops_at_the_limit(self, name, br):
        pg = self.group(br)
        before = self.size(pg, PANEL.format(0))
        x, y = self.centre(pg, HANDLE)
        pg.mouse.move(x, y)
        pg.mouse.down()
        expect(pg.locator(SPLIT)).to_have_attribute("data-dragging", "true")
        # Well off the handle and the group, which the captured pointer still follows.
        for step in range(1, 6):
            pg.mouse.move(x + 20 * step, y + 60 * step)
        pg.wait_for_function("([sel, w]) => document.querySelector(sel).getBoundingClientRect().width > w + 90", arg=[PANEL.format(0), before])
        self.assertAlmostEqual(self.size(pg, PANEL.format(0)), before + 100, delta=3, msg=name)
        pg.mouse.move(x - 400, y)
        expect(pg.locator(HANDLE)).to_have_attribute("aria-valuenow", "10")
        pg.mouse.up()
        expect(pg.locator(SPLIT)).not_to_have_attribute("data-dragging", "true")
        pg.mouse.move(x + 300, y)
        expect(pg.locator(HANDLE)).to_have_attribute("aria-valuenow", "10")

    @per_browser
    def test_a_vertical_group_takes_up_and_down_and_a_drag_along_its_height(self, name, br):
        pg = self.group(br, sel=STACK)
        handle, top = pg.locator(STACK + "-handle-1"), STACK + "-panel-0"
        handle.focus()
        pg.keyboard.press("ArrowDown")
        expect(handle).to_have_attribute("aria-valuenow", "67")
        pg.keyboard.press("ArrowRight")
        expect(handle).to_have_attribute("aria-valuenow", "67")
        before = self.size(pg, top, "height")
        x, y = self.centre(pg, STACK + "-handle-1")
        pg.mouse.move(x, y); pg.mouse.down(); pg.mouse.move(x, y - 25); pg.mouse.move(x, y - 50); pg.mouse.up()
        pg.wait_for_function("([sel, h]) => document.querySelector(sel).getBoundingClientRect().height < h - 40", arg=[top, before])
        self.assertAlmostEqual(self.size(pg, top, "height"), before - 50, delta=3, msg=name)

    @per_browser
    def test_sizes_kept_by_the_page_follow_the_handle_and_a_reset_moves_it_back(self, name, br):
        pg = self.group(br, path="/elements/resizable-panel", sel="#mail-split")
        handle = pg.locator("#mail-split-handle-1")
        expect(handle).to_have_attribute("aria-valuemax", "45")
        handle.focus()
        pg.keyboard.press("End")
        expect(handle).to_have_attribute("aria-valuenow", "45")
        expect(pg.locator("#mail-split-sizes")).to_have_text("Folders and Messages: 45% and 55%")
        pg.get_by_role("button", name="Reset").click()
        expect(handle).to_have_attribute("aria-valuenow", "30")
        expect(pg.locator("#mail-split-sizes")).to_have_text("Folders and Messages: 30% and 70%")
        self.assertAlmostEqual(100 * self.size(pg, "#mail-split-panel-0") / (self.size(pg, "#mail-split-panel-0") + self.size(pg, "#mail-split-panel-1")), 30, delta=1, msg=name)

    @per_browser
    def test_on_a_phone_the_panels_stack_with_no_handles_and_nothing_scrolls_sideways(self, name, br):
        for width in (390, 320):
            pg = self.group(br, width=width, height=780)
            expect(pg.locator(HANDLE)).to_be_hidden()
            boxes = [pg.locator(PANEL.format(i)).bounding_box() for i in range(3)]
            for a, b in zip(boxes, boxes[1:]):
                self.assertLessEqual(a["y"] + a["height"], b["y"] + 0.5, f"{name} at {width}px: stacked {boxes}")
            self.assertLessEqual(pg.evaluate(EXTENT_JS), width, f"{name} at {width}px")
            pg.keyboard.press("Tab")
            self.assertNotEqual(pg.evaluate("() => document.activeElement.getAttribute('role')"), "separator", name)

    @per_browser
    def test_reduced_motion_drops_the_handle_tint(self, name, br):
        pg = self.group(br, reduced="reduce")
        expect(pg.locator(HANDLE)).to_have_css("transition-duration", "0s")
        pg = self.group(br, reduced="no-preference")
        self.assertNotEqual(pg.locator(HANDLE).evaluate("e => getComputedStyle(e).transitionDuration"), "0s", name)


if __name__ == "__main__":
    unittest.main(verbosity=2)
