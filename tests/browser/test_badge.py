"""Browser tests for Badge's parts (DAU-35): a leading dot or icon that screen readers skip, and a remove button that
is named, pressed by click, Enter or Space, moves focus on to the next one, and has a 44px hit area round a small
cross; the demo fits a phone. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_badge.py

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

PAGE = "/elements/badge"
TAGS = "#badge-demo-tags"

# For each remove button: its own box, and whether every point of the 44px square round its centre hits it.
HIT_JS = """sel => [...document.querySelectorAll(sel)].map(b => {
  const r = b.getBoundingClientRect(), cx = r.left + r.width / 2, cy = r.top + r.height / 2, h = 21.5;
  const points = [[cx - h, cy - h], [cx + h, cy - h], [cx - h, cy + h], [cx + h, cy + h], [cx, cy - h], [cx, cy + h], [cx - h, cy], [cx + h, cy]];
  return { w: r.width, h: r.height, hit: points.every(([x, y]) => { const e = document.elementFromPoint(x, y); return !!e && b.contains(e) }) } })"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Badge(harness.BrowserCase):
    @per_browser
    def test_dots_and_icons_are_hidden_and_the_words_carry_the_status(self, name, br):
        pg = self.open(br, PAGE)
        parts = pg.locator("#badge-demo-parts")
        expect(parts.locator(".pill-dot[aria-hidden=true]")).to_have_count(2)
        expect(parts.locator(".pill-icon[aria-hidden=true] svg")).to_have_count(1)
        self.assertEqual(parts.locator(".pill").all_inner_texts(), ["ONLINE", "AWAY", "PINNED"])
        dot = pg.evaluate("(() => { const d = document.querySelector('#badge-demo-parts .pill-dot'); return [getComputedStyle(d).backgroundColor, getComputedStyle(d.parentElement).color] })()")
        self.assertEqual(dot[0], dot[1], "the dot is the badge's own colour")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_remove_buttons_are_named_and_work_by_click_enter_and_space_with_focus_moving_on(self, name, br):
        pg = self.open(br, PAGE)
        said = pg.locator("#badge-demo-said")
        for tag in ("Rust", "Dioxus", "WebAssembly"):
            expect(pg.get_by_role("button", name=f"Remove {tag}")).to_have_count(1)
        pg.get_by_role("button", name="Remove Rust").click()
        expect(pg.locator(TAGS + " .pill")).to_have_count(2)
        expect(said).to_have_text("Removed Rust.")
        expect(pg.get_by_role("button", name="Remove Dioxus")).to_be_focused()
        pg.keyboard.press("Enter")
        expect(said).to_have_text("Removed Dioxus.")
        expect(pg.get_by_role("button", name="Remove WebAssembly")).to_be_focused()
        pg.keyboard.press("Space")
        expect(pg.locator(TAGS + " .pill")).to_have_count(0)
        expect(said).to_have_text("Removed WebAssembly.")
        reset = pg.locator("#badge-demo-reset")
        expect(reset).to_be_focused()
        pg.keyboard.press("Enter")
        expect(pg.locator(TAGS + " .pill")).to_have_count(3)
        expect(reset).to_have_count(0)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_cross_is_small_but_its_hit_area_is_44px_and_the_demo_fits_a_phone(self, name, br):
        for width in (1280, 390, 320):
            pg = self.open(br, PAGE, width=width, height=800, touch=width < 1280)
            pg.evaluate(f"document.querySelector('{TAGS}').scrollIntoView({{ block: 'center' }})")   # elementFromPoint sees the screen only
            boxes = pg.evaluate(HIT_JS, TAGS + " .pill-remove")
            self.assertEqual(len(boxes), 3, boxes)
            for box in boxes:
                self.assertLess(box["h"], 44, f"{name} {width}px: the cross stays small: {box}")
                self.assertTrue(box["hit"], f"{name} {width}px: the 44px square round the cross is not all its own: {box}")
            fit = pg.evaluate(harness.FIT_JS)
            self.assertLessEqual(fit["right"], fit["width"] + 0.5, f"{name} {width}px: {fit}")
            self.assertLessEqual(fit["scroll"], fit["width"], f"{name} {width}px: {fit}")
            if width < 1280:
                pg.get_by_role("button", name="Remove Dioxus").tap()
                expect(pg.locator(TAGS + " .pill")).to_have_count(2)

    @per_browser
    def test_the_remove_button_shows_a_focus_ring_and_holds_still_for_reduced_motion(self, name, br):
        pg = self.open(br, PAGE, reduced="reduce")
        remove = pg.get_by_role("button", name="Remove Rust")
        remove.focus()
        pg.keyboard.press("Shift+Tab")
        pg.keyboard.press("Tab")   # by keyboard, so :focus-visible applies
        expect(remove).to_be_focused()
        ring = pg.evaluate("getComputedStyle(document.querySelector('#badge-demo-tags .pill-remove')).outlineStyle")
        self.assertEqual(ring, "solid")
        moves = pg.evaluate("getComputedStyle(document.querySelector('#badge-demo-tags .pill-remove')).transitionDuration")
        self.assertTrue(all(float(d.rstrip("s")) == 0 for d in moves.split(",")), moves)


if __name__ == "__main__":
    unittest.main()
