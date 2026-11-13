"""Browser tests for Tabs: an outgoing panel is out of reach at once (not only when its fade ends), and on a narrow
phone the labels stay whole words on one line while the tab list scrolls inside itself, keeps the selected tab in
view (in either text direction) and fades its edges. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_tabs.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
The keyboard, ARIA and indicator basics are in test_widgets.py (class Tabs).

No fixed sleeps: each step waits for a condition (the app has hydrated, the tabs' transitions have ended and the
list has stopped scrolling), and the mid-fade checks run while a transition is seen to be running.
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import TimeoutError as PlaywrightTimeout
except ImportError:  # pragma: no cover
    PlaywrightTimeout = Exception

# Clicks tab `i` (a DOM click, which Dioxus handles once hydrated) until it is selected: the hydration signal.
HYDRATED_JS = """i => { const t = document.querySelectorAll('.tab')[i];
    if (t.getAttribute('aria-selected') === 'true') return true; t.click(); return false }"""

# True once nothing time-based runs in the first .tabs (scroll-driven effects do not count) and the list's
# scrollLeft held still since the last poll.
SETTLED_JS = """() => { const tabs = document.querySelector('.tabs'), s = tabs.querySelector('.tab-scroll');
    const busy = tabs.getAnimations({ subtree: true }).some(a => a.timeline === document.timeline && a.playState === 'running');
    const still = window.__tabScroll === s.scrollLeft; window.__tabScroll = s.scrollLeft; return !busy && still }"""

# Selects tab `i` by a DOM click and samples the old panel `old` six frames (about 100ms) later, inside one evaluate.
CLICK_AND_SAMPLE_JS = """async ([i, old]) => {
    document.querySelectorAll('.tab')[i].click();
    for (let n = 0; n < 6; n++) await new Promise(r => requestAnimationFrame(r));
    const p = document.querySelectorAll('.tab-panel')[old];
    return { fading: p.getAnimations().some(a => a.transitionProperty === 'opacity' && a.playState === 'running'),
             opacity: parseFloat(getComputedStyle(p).opacity) } }"""

# For panel `i`: inert, aria-hidden, whether its opacity transition is running, and for its controls whether a click
# at their centre reaches them and whether focus() can land on them.
PANEL_JS = """i => { const p = document.querySelectorAll('.tab-panel')[i], back = document.activeElement;
    const cs = [...p.querySelectorAll('button, a[href], input, select, textarea')];
    const hit = cs.map(c => { const r = c.getBoundingClientRect(), e = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
        return !!e && c.contains(e) });
    const focusable = cs.map(c => { c.focus(); const ok = document.activeElement === c; return ok });
    if (back && back.focus) back.focus();
    return { inert: p.inert, hidden: p.getAttribute('aria-hidden') === 'true', controls: cs.length,
             clickable: hit.some(Boolean), focusable: focusable.some(Boolean),
             fading: p.getAnimations().some(a => a.transitionProperty === 'opacity' && a.playState === 'running') } }"""

# Where focus is, as [panel index or -1, tag].
FOCUS_JS = """() => { const a = document.activeElement, ps = [...document.querySelectorAll('.tab-panel')];
    return [ps.findIndex(p => p.contains(a)), a.tagName.toLowerCase()] }"""

# Each tab's label: how many lines it renders on, its rect, the scroller's rect, the indicator's rect, the edge fades.
LAYOUT_JS = """() => {
    const lines = t => { const r = document.createRange(); r.selectNodeContents(t);
        return new Set([...r.getClientRects()].filter(x => x.width > 0).map(x => Math.round(x.top))).size };
    const box = e => { const r = e.getBoundingClientRect(); return [r.left, r.right] };
    const tabs = [...document.querySelectorAll('.tab')], scroll = document.querySelector('.tab-scroll'), cs = getComputedStyle(scroll);
    return { lines: tabs.map(lines), tabs: tabs.map(box), selected: tabs.findIndex(t => t.getAttribute('aria-selected') === 'true'),
             focus: tabs.indexOf(document.activeElement), scroller: box(scroll), scrolls: scroll.scrollWidth > scroll.clientWidth,
             indicator: box(document.querySelector('.tab-indicator')), scrollY: scrollY,
             fade: [cs.getPropertyValue('--tab-fade-start').trim(), cs.getPropertyValue('--tab-fade-end').trim()],
             timelines: CSS.supports('animation-timeline: scroll()'),
             page: [document.documentElement.scrollWidth, document.documentElement.clientWidth] } }"""

# Index of a tab only partly inside the scroller, and a point on its visible part (so a mouse click needs no scrolling).
PARTLY_JS = """() => { const s = document.querySelector('.tab-scroll').getBoundingClientRect();
    const tabs = [...document.querySelectorAll('.tab')];
    for (const [i, t] of tabs.entries()) { const r = t.getBoundingClientRect();
        const l = Math.max(r.left, s.left), rt = Math.min(r.right, s.right);
        if (rt - l > 8 && (r.left < s.left - 1 || r.right > s.right + 1) && t.getAttribute('aria-selected') !== 'true')
            return [i, (l + rt) / 2, (r.top + r.bottom) / 2] }
    return null }"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Tabs(harness.BrowserCase):
    def page(self, br, path, width=1280, reduced=None, hydrate_on=None):
        """Opens `path` and waits until the app has hydrated: tab `hydrate_on` (a tab not selected at first, so the
        page ends on it) responds to a click. Without `hydrate_on`, waits for the starting tab to be revealed."""
        pg = self.open(br, path, width=width, reduced=reduced)
        if hydrate_on is not None:
            pg.wait_for_function(HYDRATED_JS, arg=hydrate_on, polling=100)
        self.settle(pg)
        return pg

    def settle(self, pg):
        pg.wait_for_function(SETTLED_JS, polling=100, timeout=10000)

    def wait_until(self, pg, js, arg=None):
        """Waits for `js` to hold, then lets the assertions that follow say what went wrong if it never did."""
        try:
            pg.wait_for_function(js, arg=arg, polling=100, timeout=5000)
        except PlaywrightTimeout:
            pass

    def check_old_panel_is_out_of_reach(self, pg, old, new, mid_fade):
        when = "mid-fade" if mid_fade else "after the fade"
        s = pg.evaluate(PANEL_JS, old)
        self.assertGreater(s["controls"], 0, f"{when}: panel {old} has a control to test")
        self.assertTrue(s["inert"] and s["hidden"], f"{when}: panel {old} is inert and aria-hidden: {s}")
        self.assertFalse(s["clickable"], f"{when}: a click on panel {old} does not reach its controls: {s}")
        self.assertFalse(s["focusable"], f"{when}: focus cannot land on panel {old}'s controls: {s}")
        pg.evaluate("document.querySelector('.tab[aria-selected=true]').focus()")   # where a click leaves focus
        seen = []
        for _ in range(4):
            pg.keyboard.press("Tab")
            seen.append(pg.evaluate(FOCUS_JS))
        self.assertNotIn(old, [p for p, _ in seen], f"{when}: Tab reached the old panel {old}: {seen}")
        self.assertEqual(seen[0], [new, "div"], f"{when}: Tab goes from the tab into the selected panel")
        if mid_fade:
            self.assertTrue(pg.evaluate(PANEL_JS, old)["fading"], "the checks above ran while the old panel was still fading")

    @per_browser
    def test_the_outgoing_panel_is_out_of_reach_at_once_and_mid_fade(self, name, br):
        pg = self.page(br, "/widgets/tab-panel", hydrate_on=1)
        # A long fade, so every check, Tab presses included, runs while it is still going.
        pg.evaluate("document.querySelector('.tabs').style.setProperty('--dur-base', '4s')")
        for old, new in [(1, 0), (0, 1)]:
            with self.subTest(old=old, new=new):
                s = pg.evaluate(CLICK_AND_SAMPLE_JS, [new, old])
                self.assertTrue(s["fading"], f"six frames after the click the old panel is fading: {s}")
                self.check_old_panel_is_out_of_reach(pg, old, new, mid_fade=True)
                self.settle(pg)
                self.check_old_panel_is_out_of_reach(pg, old, new, mid_fade=False)
                self.assertFalse(pg.evaluate(PANEL_JS, new)["inert"], "the selected panel is not inert")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_cross_fade_still_runs_and_reduced_motion_cuts_it(self, name, br):
        pg = self.page(br, "/widgets/tab-panel", hydrate_on=1)
        s = pg.evaluate(CLICK_AND_SAMPLE_JS, [0, 1])
        self.assertTrue(s["fading"] and 0.01 < s["opacity"] < 0.99, f"the old panel fades out, not cut: {s}")
        pg = self.page(br, "/widgets/tab-panel", reduced="reduce", hydrate_on=1)
        s = pg.evaluate(CLICK_AND_SAMPLE_JS, [0, 1])
        self.assertLess(s["opacity"], 0.01, f"reduced motion: the old panel goes at once: {s}")

    def check_in_view(self, s, when):
        tab, box = s["tabs"][s["selected"]], s["scroller"]
        self.assertTrue(tab[0] >= box[0] - 1 and tab[1] <= box[1] + 1, f"{when}: the selected tab is fully in view: {s}")

    def check_indicator(self, s, when):
        tab, ind = s["tabs"][s["selected"]], s["indicator"]
        self.assertAlmostEqual(ind[0], tab[0], delta=1, msg=f"{when}: the indicator starts under the selected tab {s}")
        self.assertAlmostEqual(ind[1], tab[1], delta=1, msg=f"{when}: the indicator ends under the selected tab {s}")

    SELECTED_IN_VIEW_JS = """() => { const s = document.querySelector('.tab-scroll').getBoundingClientRect(),
        t = document.querySelector('.tab[aria-selected=true]').getBoundingClientRect();
        return t.left >= s.left - 1 && t.right <= s.right + 1 }"""

    @per_browser
    def test_at_320px_labels_stay_whole_and_the_list_scrolls_inside_itself(self, name, br):
        pg = self.open(br, "/widgets/tabs", width=320)
        self.wait_until(pg, self.SELECTED_IN_VIEW_JS)   # the starting tab is revealed once the app hydrates
        self.settle(pg)
        s = pg.evaluate(LAYOUT_JS)
        self.assertEqual(s["lines"], [1] * len(s["lines"]), f"every label is on one line: {s}")
        self.assertTrue(s["scrolls"], f"the tab list is wider than a 320px phone and scrolls: {s}")
        self.assertLessEqual(s["page"][0], s["page"][1], f"the page does not scroll sideways: {s}")
        self.assertEqual(s["selected"], 1, "the demo starts on Specifications")
        self.check_in_view(s, "on load")
        self.check_indicator(s, "on load")
        self.assertEqual(s["scrollY"], 0, "revealing the starting tab scrolls only the tab list, not the page")
        if s["timelines"]:
            self.assertNotEqual(s["fade"], ["0px", "0px"], f"an overflowing list fades at an edge: {s}")
        pg.locator(".tab").nth(0).click()
        self.settle(pg)
        self.check_indicator(pg.evaluate(LAYOUT_JS), "after a click on the first tab")
        for want in (1, 2):
            pg.keyboard.press("ArrowRight")
            pg.wait_for_function("i => document.querySelectorAll('.tab')[i].getAttribute('aria-selected') === 'true'", arg=want)
            self.settle(pg)
        s = pg.evaluate(LAYOUT_JS)
        last = len(s["tabs"]) - 1
        self.assertEqual((s["selected"], s["focus"]), (last, last), f"ArrowRight reaches the last tab: {s}")
        self.check_in_view(s, "after ArrowRight to the last tab")
        self.check_indicator(s, "after ArrowRight to the last tab")
        self.assertLessEqual(s["page"][0], s["page"][1], f"the page still does not scroll sideways: {s}")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_click_on_a_partly_hidden_tab_scrolls_it_fully_into_view_in_either_direction(self, name, br):
        for direction in ("ltr", "rtl"):
            with self.subTest(direction=direction):
                pg = self.open(br, "/widgets/tabs", width=320)
                self.wait_until(pg, self.SELECTED_IN_VIEW_JS)
                self.settle(pg)
                # Start from the same place in both directions: the first tab selected, the list at its start.
                pg.wait_for_function(HYDRATED_JS, arg=0, polling=100)
                pg.evaluate("d => { document.querySelector('.tabs').dir = d; document.querySelector('.tab-scroll').scrollLeft = 0 }", direction)
                self.settle(pg)
                found = pg.evaluate(PARTLY_JS)
                self.assertIsNotNone(found, f"{direction}: some tab is only partly in view: {pg.evaluate(LAYOUT_JS)}")
                i, x, y = found
                pg.mouse.click(x, y)
                pg.wait_for_function("i => document.querySelectorAll('.tab')[i].getAttribute('aria-selected') === 'true'", arg=i)
                self.wait_until(pg, self.SELECTED_IN_VIEW_JS)
                self.settle(pg)
                s = pg.evaluate(LAYOUT_JS)
                self.check_in_view(s, f"{direction}: after a click on tab {i}")
                self.check_indicator(s, f"{direction}: after a click on tab {i}")
                self.assertEqual(s["scrollY"], 0, f"{direction}: only the tab list scrolled")
                self.assertLessEqual(s["page"][0], s["page"][1], f"{direction}: the page does not scroll sideways: {s}")
                self.assertEqual(pg.errs, [])

    @per_browser
    def test_on_a_desktop_the_tabs_share_the_row_and_do_not_scroll_or_fade(self, name, br):
        pg = self.open(br, "/widgets/tabs")
        self.settle(pg)
        s = pg.evaluate(LAYOUT_JS)
        self.assertFalse(s["scrolls"], f"{s}")
        widths = [round(r - l) for l, r in s["tabs"]]
        self.assertLessEqual(max(widths) - min(widths), 1, f"equal widths: {s}")
        self.assertAlmostEqual(s["tabs"][-1][1] - s["tabs"][0][0], s["scroller"][1] - s["scroller"][0], delta=1, msg=f"the tabs fill the row: {s}")
        self.assertEqual(s["fade"], ["0px", "0px"], f"nothing to scroll, so no edge fades: {s}")
        self.check_indicator(s, "on load")


if __name__ == "__main__":
    unittest.main()
