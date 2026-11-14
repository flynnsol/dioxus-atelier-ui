"""Browser tests for dismissing a Tooltip or an InlineCitation card with Escape while focus is elsewhere
(WCAG 1.4.13; tooltip.rs: escape_script, use_escape_dismiss). In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_tooltip_escape.py

An init script wraps addEventListener and removeEventListener before the app loads and counts the live capture
'keydown' listeners on the document, so a leak shows as a count that stays above the page's baseline. The
components also mark their root with data-listening while the listener is live; the tests wait for it.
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
  const counted = (target, type, options) => target === document && type === 'keydown' && (options === true || !!(options && options.capture));
  EventTarget.prototype.addEventListener = function (type, f, options) { if (counted(this, type, options)) live.add(f); return add.call(this, type, f, options) };
  EventTarget.prototype.removeEventListener = function (type, f, options) { if (counted(this, type, options)) live.delete(f); return remove.call(this, type, f, options) };
  window.liveEscapeListeners = () => live.size;
})()"""

# (page, root, trigger, bubble) for each component, from the gallery demos.
TOOLTIP = ("/elements/tooltip", "#copy-tip-demo", "#copy-tip-demo button", "#copy-tip-demo-tip")
CITATION = ("/elements/inline-citation", "#cite-1", "#cite-1 .citation-trigger", "#cite-1-card")
START = "/elements/button"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class TooltipEscape(harness.BrowserCase):
    def counted(self, br, path, width=1280, height=900):
        """A page at `path` whose capture 'keydown' listeners on the document are counted."""
        ctx = br.new_context(viewport={"width": width, "height": height}, reduced_motion="reduce")
        self.addCleanup(ctx.close)
        ctx.add_init_script(COUNT_LISTENERS)
        pg = ctx.new_page()
        pg.errs = []
        pg.on("pageerror", lambda e: pg.errs.append(str(e)))
        pg.goto(harness.url() + path)
        pg.wait_for_selector("main h1")
        return pg

    def live(self, pg):
        return pg.evaluate("() => liveEscapeListeners()")

    def settles_at(self, pg, count, why):
        try:
            pg.wait_for_function("n => liveEscapeListeners() === n", arg=count, timeout=3000)
        except Exception:
            self.fail(f"{why}: {self.live(pg)} live capture keydown listeners, expected {count}")

    def hover_open(self, pg, root, trigger, bubble, baseline):
        pg.hover(trigger)
        expect(pg.locator(root)).to_have_attribute("data-state", "open")
        expect(pg.locator(bubble)).to_be_visible()
        expect(pg.locator(root)).to_have_attribute("data-listening", "1")
        self.settles_at(pg, baseline + 1, "open")

    def escape_closes_with_focus_elsewhere(self, br, component):
        path, root, trigger, bubble = component
        pg = self.counted(br, path)
        baseline = self.live(pg)
        for n in (1, 2):
            with self.subTest(round=n):
                self.hover_open(pg, root, trigger, bubble, baseline)
                pg.locator("nav.sidebar a").first.focus()   # focus well away from the trigger; the pointer stays put
                self.assertFalse(pg.evaluate("sel => document.querySelector(sel).contains(document.activeElement)", root))
                pg.keyboard.press("Escape")
                expect(pg.locator(root)).to_have_attribute("data-state", "closed")
                expect(pg.locator(bubble)).to_be_hidden()
                expect(pg.locator(root)).not_to_have_attribute("data-listening", "1")
                self.settles_at(pg, baseline, "after Escape")
                pg.mouse.move(2, 2)   # leave, so the next hover opens it again
        self.assertEqual(pg.errs, [])

    def leaving_removes_the_listener(self, br, component):
        path, root, trigger, bubble = component
        pg = self.counted(br, path)
        baseline = self.live(pg)
        self.hover_open(pg, root, trigger, bubble, baseline)
        pg.mouse.move(2, 2)
        expect(pg.locator(root)).to_have_attribute("data-state", "closed")
        expect(pg.locator(root)).not_to_have_attribute("data-listening", "1")
        self.settles_at(pg, baseline, "after the pointer left")
        self.assertEqual(pg.errs, [])

    def unmounting_removes_the_listener(self, br, component):
        path, root, trigger, bubble = component
        pg = self.counted(br, START)
        baseline = self.live(pg)
        pg.click(f'nav.sidebar a[href="{path}"]')   # client-side, so the app (and the listener count) carries on
        expect(pg.locator(root)).to_be_attached()
        self.hover_open(pg, root, trigger, bubble, self.live(pg))
        pg.go_back()   # unmounts the open component with the pointer still over where it was
        expect(pg.locator("main h1")).to_have_text("Button")
        self.settles_at(pg, baseline, "after leaving the page with it open")

    @per_browser
    def test_escape_closes_a_hovered_tooltip_while_focus_is_elsewhere(self, name, br):
        self.escape_closes_with_focus_elsewhere(br, TOOLTIP)

    @per_browser
    def test_escape_closes_a_hovered_citation_card_while_focus_is_elsewhere(self, name, br):
        self.escape_closes_with_focus_elsewhere(br, CITATION)

    @per_browser
    def test_the_tooltip_removes_its_listener_when_it_closes(self, name, br):
        self.leaving_removes_the_listener(br, TOOLTIP)

    @per_browser
    def test_the_citation_removes_its_listener_when_it_closes(self, name, br):
        self.leaving_removes_the_listener(br, CITATION)

    @per_browser
    def test_leaving_the_page_with_the_tooltip_open_removes_its_listener(self, name, br):
        self.unmounting_removes_the_listener(br, TOOLTIP)

    @per_browser
    def test_leaving_the_page_with_the_citation_open_removes_its_listener(self, name, br):
        self.unmounting_removes_the_listener(br, CITATION)

    @per_browser
    def test_escape_closes_the_phone_citation_sheet(self, name, br):
        path, root, trigger, bubble = CITATION
        pg = self.counted(br, path, width=390, height=844)
        baseline = self.live(pg)
        pg.focus(trigger)
        expect(pg.locator(root)).to_have_attribute("data-state", "open")
        expect(pg.locator(bubble)).to_be_visible()
        self.assertEqual(pg.evaluate("sel => getComputedStyle(document.querySelector(sel)).position", bubble), "fixed")
        self.settles_at(pg, baseline + 1, "open")
        pg.keyboard.press("Escape")
        expect(pg.locator(root)).to_have_attribute("data-state", "closed")
        expect(pg.locator(bubble)).to_be_hidden()
        self.settles_at(pg, baseline, "after Escape")
        self.assertEqual(pg.errs, [])


if __name__ == "__main__":
    unittest.main()
