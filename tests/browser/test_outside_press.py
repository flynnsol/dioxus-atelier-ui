"""Browser tests for the outside-press listener that NavigationMenu and Popover share (popover.rs:
outside_press_script, stop_listening): every close, and leaving the page while a panel is open, must remove the
document's capture 'pointerdown' listener. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_outside_press.py

An init script wraps addEventListener and removeEventListener before the app loads and counts the live capture
'pointerdown' listeners on the document, so a leak shows as a count that stays above the page's baseline. The
components also mark their root with data-listening while a listener is live; the tests wait for it before pressing.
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

COUNT_LISTENERS = """(() => {
  const live = new Set(), add = EventTarget.prototype.addEventListener, remove = EventTarget.prototype.removeEventListener;
  const counted = (target, type, options) => target === document && type === 'pointerdown' && (options === true || !!(options && options.capture));
  EventTarget.prototype.addEventListener = function (type, f, options) { if (counted(this, type, options)) live.add(f); return add.call(this, type, f, options) };
  EventTarget.prototype.removeEventListener = function (type, f, options) { if (counted(this, type, options)) live.delete(f); return remove.call(this, type, f, options) };
  window.liveOutsideListeners = () => live.size;
})()"""

# (page, root, trigger) for each component, from the gallery demos.
MENU = ("/elements/navigation-menu", "#site-menu", "#site-menu-item-0")
POPOVER = ("/elements/popover", "#share-popover", "#share-popover-trigger")
START = "/elements/button"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class OutsidePress(harness.BrowserCase):
    def counted(self, br, path):
        """A page at `path` whose capture 'pointerdown' listeners on the document are counted."""
        ctx = br.new_context(viewport={"width": 1280, "height": 900}, reduced_motion="reduce")
        self.addCleanup(ctx.close)
        ctx.add_init_script(COUNT_LISTENERS)
        pg = ctx.new_page()
        pg.errs = []
        pg.on("pageerror", lambda e: pg.errs.append(str(e)))
        pg.goto(harness.url() + path)
        pg.wait_for_selector("main h1")
        return pg

    def live(self, pg):
        return pg.evaluate("() => liveOutsideListeners()")

    def settles_at(self, pg, count, why):
        try:
            pg.wait_for_function("n => liveOutsideListeners() === n", arg=count, timeout=3000)
        except Exception:
            self.fail(f"{why}: {self.live(pg)} live capture pointerdown listeners, expected {count}")

    def away(self, pg, root):
        """An empty spot near the bottom right of the page, checked to be outside `root`."""
        x, y = pg.evaluate("() => [document.documentElement.clientWidth - 4, document.documentElement.clientHeight - 4]")
        self.assertFalse(pg.evaluate("([x, y, sel]) => document.querySelector(sel).contains(document.elementFromPoint(x, y))", [x, y, root]))
        return x, y

    def open_listening(self, pg, root, trigger, baseline):
        pg.click(trigger)
        expect(pg.locator(root)).to_have_attribute("data-listening", "1")
        self.settles_at(pg, baseline + 1, "open")

    def closes_cleanly(self, br, component):
        path, root, trigger = component
        pg = self.counted(br, path)
        if root == MENU[1]:
            pg.wait_for_selector(root + "[data-ready]", state="attached")
        baseline = self.live(pg)
        for how in ("Escape", "outside", "trigger", "Escape"):
            with self.subTest(close=how):
                self.open_listening(pg, root, trigger, baseline)
                if how == "Escape":
                    pg.keyboard.press("Escape")
                elif how == "outside":
                    pg.mouse.click(*self.away(pg, root))
                else:
                    pg.click(trigger)
                expect(pg.locator(root)).to_have_attribute("data-state", "closed")
                expect(pg.locator(root)).not_to_have_attribute("data-listening", "1")
                self.settles_at(pg, baseline, f"after closing with {how}")
        self.assertEqual(pg.errs, [])

    def leaves_cleanly(self, br, component):
        path, root, trigger = component
        pg = self.counted(br, START)
        baseline = self.live(pg)
        pg.click(f'nav.sidebar a[href="{path}"]')   # client-side, so the app (and the listener count) carries on
        expect(pg.locator(root)).to_be_attached()
        if root == MENU[1]:
            pg.wait_for_selector(root + "[data-ready]", state="attached")
        self.open_listening(pg, root, trigger, self.live(pg))
        pg.go_back()   # unmounts the open component without a press
        expect(pg.locator("main h1")).to_have_text("Button")
        self.settles_at(pg, baseline, "after leaving the page with the panel open")

    @per_browser
    def test_the_menu_removes_its_listener_on_every_close(self, name, br):
        self.closes_cleanly(br, MENU)

    @per_browser
    def test_the_popover_removes_its_listener_on_every_close(self, name, br):
        self.closes_cleanly(br, POPOVER)

    @per_browser
    def test_switching_panels_keeps_one_listener(self, name, br):
        path, root, _ = MENU
        pg = self.counted(br, path)
        pg.wait_for_selector(root + "[data-ready]", state="attached")
        baseline = self.live(pg)
        self.open_listening(pg, root, "#site-menu-item-0", baseline)
        pg.click("#site-menu-item-1")
        expect(pg.locator("#site-menu-item-1")).to_have_attribute("aria-expanded", "true")
        expect(pg.locator(root)).to_have_attribute("data-listening", "1")
        self.settles_at(pg, baseline + 1, "after switching panels")
        pg.keyboard.press("Escape")
        self.settles_at(pg, baseline, "after closing")

    @per_browser
    def test_leaving_the_page_with_the_menu_open_removes_its_listener(self, name, br):
        self.leaves_cleanly(br, MENU)

    @per_browser
    def test_leaving_the_page_with_the_popover_open_removes_its_listener(self, name, br):
        self.leaves_cleanly(br, POPOVER)


if __name__ == "__main__":
    unittest.main()
