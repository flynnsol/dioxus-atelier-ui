"""Browser tests for NavigationMenu (DAU-82): hover intent, click outside, Escape focus return, the keyboard, panels
that stay inside the viewport, and the phone fallback, in Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_navigation_menu.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
Why in a browser: hover timing, focus, outside presses, measured placement and the 48rem layout switch only exist
there. Every check polls (expect or wait_for_function) rather than sleeping, and each test starts once the menu has
set data-ready, that is once its event handlers are live.
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

PAGE = "/elements/navigation-menu"
MENU = "#site-menu"
TRIGGERS = (0, 1)   # item 2 is a plain link
CLOSE_MS = 300      # navigation_menu.rs: how long a hover-opened panel waits after the pointer leaves
ITEM = MENU + "-item-{}"
PANEL = MENU + "-panel-{}"
FOCUS_IN = "sel => !!document.querySelector(sel)?.contains(document.activeElement)"
EXTENT_JS = """() => {
  const clipped = e => { for (let p = e.parentElement; p && p !== document.body; p = p.parentElement) if (getComputedStyle(p).overflowX !== 'visible') return true; return false };
  let right = document.documentElement.scrollWidth;
  for (const e of document.querySelectorAll('body *')) { const r = e.getBoundingClientRect(); if (r.width > 0 && r.right > right && !clipped(e)) right = r.right }
  return Math.round(right) }"""
INSIDE_JS = """sel => { const r = document.querySelector(sel).getBoundingClientRect(), vw = document.documentElement.clientWidth;
  return r.width > 0 && r.left >= 0 && r.right <= vw && r.top >= 0 && r.bottom <= innerHeight }"""
RECT_JS = "sel => { const r = document.querySelector(sel).getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom, document.documentElement.clientWidth, innerHeight].map(Math.round) }"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class NavigationMenu(harness.BrowserCase):
    REDUCED = "reduce"

    def menu(self, br, width=1280, height=900, reduced=None):
        """The demo page, once the menu is live."""
        pg = self.open(br, PAGE, width=width, height=height, reduced=reduced)
        pg.wait_for_selector(MENU + "[data-ready]", state="attached")
        return pg

    def away(self, pg):
        """An empty spot near the bottom right of the page, from the root element's client box (so never on a
        scrollbar), checked to be outside the menu and its panels."""
        x, y = pg.evaluate("() => [document.documentElement.clientWidth - 4, document.documentElement.clientHeight - 4]")
        self.assertFalse(pg.evaluate("([x, y, sel]) => document.querySelector(sel).contains(document.elementFromPoint(x, y))", [x, y, MENU]))
        return x, y

    def assert_open(self, pg, which):
        """Panel `which` (or none) is open and every other trigger is closed, polling until it settles."""
        for i in TRIGGERS:
            expect(pg.locator(ITEM.format(i))).to_have_attribute("aria-expanded", "true" if i == which else "false")
            if i == which:
                expect(pg.locator(PANEL.format(i))).to_be_visible()
            else:
                expect(pg.locator(PANEL.format(i))).to_be_hidden()

    @per_browser
    def test_triggers_are_buttons_and_closed_panels_are_out_of_the_tab_order(self, name, br):
        pg = self.menu(br)
        trigger = pg.locator(ITEM.format(0))
        expect(trigger).to_have_js_property("tagName", "BUTTON")
        expect(trigger).to_have_attribute("aria-controls", "site-menu-panel-0")
        expect(pg.locator(PANEL.format(0))).to_have_css("display", "none")
        expect(pg.locator(PANEL.format(0))).to_have_css("visibility", "hidden")
        for i in (0, 1, 2):
            self.assertGreaterEqual(pg.locator(ITEM.format(i)).bounding_box()["height"], 44, i)
        trigger.focus()
        pg.keyboard.press("Tab")   # skips the closed panel's links
        expect(pg.locator(ITEM.format(1))).to_be_focused()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_hover_opens_after_a_rest_switches_between_triggers_and_closes_on_leaving(self, name, br):
        pg = self.menu(br)
        # Record every time trigger 0 opens, so a pass that does not rest can be shown to open nothing.
        pg.evaluate("""sel => { window.opened0 = 0; new MutationObserver(() => { if (document.querySelector(sel).getAttribute('aria-expanded') === 'true') window.opened0++ })
                          .observe(document.querySelector(sel), { attributes: true }) }""", ITEM.format(0))
        box0, box1 = (pg.locator(ITEM.format(i)).bounding_box() for i in TRIGGERS)
        pg.mouse.move(box0["x"] + 4, box0["y"] + box0["height"] / 2)
        pg.mouse.move(box1["x"] + box1["width"] / 2, box1["y"] + box1["height"] / 2)   # rest on trigger 1
        self.assert_open(pg, 1)
        self.assertEqual(pg.evaluate("() => window.opened0"), 0, "passing over trigger 0 opened it")
        pg.hover(ITEM.format(0))   # moving between triggers keeps a panel open, now trigger 0's
        self.assert_open(pg, 0)
        pg.mouse.move(*self.away(pg))
        self.assert_open(pg, None)

    @per_browser
    def test_a_click_opens_and_pins_and_a_press_outside_closes(self, name, br):
        pg = self.menu(br)
        pg.click(ITEM.format(0))
        self.assert_open(pg, 0)
        pg.mouse.move(*self.away(pg))   # pinned by the click: leaving does not close it
        # The one fixed wait. A pinned panel ignores the leave timer, and a timer that changes nothing leaves no trace to
        # wait for, so proving it stays open needs the close delay (CLOSE_MS, 300ms) to pass, with a margin.
        pg.wait_for_timeout(2 * CLOSE_MS)
        self.assert_open(pg, 0)
        expect(pg.locator(MENU)).to_have_attribute("data-listening", "1")   # the outside-press listener is in
        pg.mouse.click(*self.away(pg))
        self.assert_open(pg, None)
        pg.click(ITEM.format(0))
        pg.click(ITEM.format(1))   # only one panel is open
        self.assert_open(pg, 1)

    @per_browser
    def test_keys_open_into_the_panel_and_escape_returns_focus_to_the_trigger(self, name, br):
        pg = self.menu(br)
        for key in ("Enter", " ", "ArrowDown"):
            with self.subTest(key=key):
                pg.focus(ITEM.format(0))
                pg.keyboard.press(key)
                self.assert_open(pg, 0)
                expect(pg.locator(PANEL.format(0) + " a.navigation-link-card").first).to_be_focused()
                pg.keyboard.press("Escape")
                self.assert_open(pg, None)
                expect(pg.locator(ITEM.format(0))).to_be_focused()

    @per_browser
    def test_arrows_move_between_items_and_tabbing_out_closes(self, name, br):
        pg = self.menu(br)
        pg.focus(ITEM.format(0))
        for key, lands in (("ArrowRight", 1), ("ArrowRight", 2), ("ArrowRight", 0), ("ArrowLeft", 2), ("Home", 0), ("End", 2)):
            pg.keyboard.press(key)
            expect(pg.locator(ITEM.format(lands)), f"{key} lands on item {lands}").to_be_focused()
        pg.focus(ITEM.format(1))
        pg.keyboard.press("Enter")
        self.assert_open(pg, 1)
        expect(pg.locator(PANEL.format(1) + " a.navigation-link-card").first).to_be_focused()
        pg.keyboard.press("Tab")
        pg.keyboard.press("Tab")   # past the panel's last link, onto the next item
        expect(pg.locator(ITEM.format(2))).to_be_focused()
        self.assert_open(pg, None)

    @per_browser
    def test_every_panel_stays_inside_the_viewport(self, name, br):
        for width in (768, 960, 1280):
            pg = self.menu(br, width=width)
            for i in TRIGGERS:
                with self.subTest(width=width, panel=i):
                    pg.evaluate("sel => { const t = document.querySelector(sel); scrollBy(0, t.getBoundingClientRect().top - 120) }", ITEM.format(i))
                    pg.click(ITEM.format(i))
                    self.assert_open(pg, i)
                    try:
                        pg.wait_for_function(INSIDE_JS, arg=PANEL.format(i), timeout=3000)
                    except Exception:
                        self.fail(f"{name} {width}px panel {i} [left, top, right, bottom, viewport w, h]: {pg.evaluate(RECT_JS, PANEL.format(i))}")
                    pg.keyboard.press("Escape")
                    self.assert_open(pg, None)

    @per_browser
    def test_the_groups_and_featured_block_wrap_inside_the_panel(self, name, br):
        for width in (768, 1280):
            with self.subTest(width=width):
                pg = self.menu(br, width=width)
                pg.click(ITEM.format(0))
                self.assert_open(pg, 0)
                pg.wait_for_function("sel => { const p = document.querySelector(sel); return p.scrollWidth <= p.clientWidth }", arg=PANEL.format(0), timeout=3000)
                inside = pg.evaluate("""sel => { const p = document.querySelector(sel).getBoundingClientRect();
                    return [...document.querySelectorAll(sel + ' .navigation-menu-group, ' + sel + ' .navigation-menu-featured')]
                      .every(c => { const r = c.getBoundingClientRect(); return r.left >= p.left && r.right <= p.right }) }""", PANEL.format(0))
                self.assertTrue(inside, f"{width}px: a group or the featured block sticks out of the panel")

    @per_browser
    def test_on_a_phone_it_is_a_disclosure_list_with_the_same_links_and_keys(self, name, br):
        for width in (390, 320):
            with self.subTest(width=width):
                pg = self.menu(br, width=width, height=780)
                tops = [pg.locator(ITEM.format(i)).bounding_box()["y"] for i in (0, 1, 2)]
                self.assertTrue(tops[0] < tops[1] < tops[2], f"stacked: {tops}")
                pg.click(ITEM.format(0))
                self.assert_open(pg, 0)
                expect(pg.locator(PANEL.format(0))).to_have_css("position", "static")
                expect(pg.locator(PANEL.format(0) + " a.navigation-link-card")).to_have_count(4)
                self.assertLessEqual(pg.evaluate(EXTENT_JS), width, "no sideways scroll with the panel open")
                pg.click(ITEM.format(0))
                self.assert_open(pg, None)
                pg.focus(ITEM.format(1))
                pg.keyboard.press("ArrowDown")
                self.assert_open(pg, 1)
                expect(pg.locator(PANEL.format(1) + " a.navigation-link-card").first).to_be_focused()
                pg.keyboard.press("Escape")
                self.assert_open(pg, None)
                expect(pg.locator(ITEM.format(1))).to_be_focused()
                self.assertLessEqual(pg.evaluate(EXTENT_JS), width, "no sideways scroll when closed")

    @per_browser
    def test_reduced_motion_opens_with_no_transition_at_all(self, name, br):
        pg = self.menu(br, reduced="reduce")
        pg.click(ITEM.format(0))
        self.assert_open(pg, 0)
        panel = pg.locator(PANEL.format(0))
        expect(panel).to_have_css("transition-duration", "0s")
        expect(panel).to_have_css("opacity", "1")
        expect(panel).to_have_css("transform", "none")

    @per_browser
    def test_without_reduced_motion_the_panel_fades_in_and_ends_visible(self, name, br):
        pg = self.menu(br, reduced="no-preference")
        panel = pg.locator(PANEL.format(0))
        pg.click(ITEM.format(0))
        self.assert_open(pg, 0)
        self.assertGreater(pg.evaluate("sel => parseFloat(getComputedStyle(document.querySelector(sel)).transitionDuration)", PANEL.format(0)), 0)
        expect(panel).to_have_css("opacity", "1")
        expect(panel).to_have_css("transform", "none")


STYLED = ("#pill-menu", "#boxed-menu")   # the same items as #site-menu, in the pill and segmented styles (DAU-171)
NAV_PAGES = ("nav", "navigation-menu", "navigation-item", "navigation-trigger", "navigation-panel", "navigation-link-card")
CSS_JS = "([sel, prop]) => getComputedStyle(document.querySelector(sel)).getPropertyValue(prop)"
# Every panel the navigation demos open: (page, menu, trigger indexes). Columns, compact and mega panels.
PANEL_DEMOS = (
    ("navigation-menu", "#site-menu", (0, 1)), ("navigation-menu", "#pill-menu", (0, 1)), ("navigation-menu", "#boxed-menu", (0, 1)),
    ("navigation-trigger", "#trigger-menu", (0, 2, 3)), ("navigation-panel", "#panel-menu", (0, 1)),
)
# The open panel lies inside its demo card, right of a side-by-side sidebar, and its first group title (or first card)
# is what the pointer finds at its centre: not covered, not clipped.
CONTAINED_JS = """sel => { const p = document.querySelector(sel), r = p.getBoundingClientRect(), d = p.closest('.component-page-demo').getBoundingClientRect();
  if (!(r.width > 0 && r.left >= d.left - 0.5 && r.right <= d.right + 0.5 && r.top >= d.top - 0.5 && r.bottom <= d.bottom + 0.5)) return false;
  const s = document.querySelector('.sidebar');
  if (s && innerWidth >= 1024 && getComputedStyle(s).display !== 'none' && s.getBoundingClientRect().right > r.left + 0.5) return false;
  const t = p.querySelector('.navigation-menu-group-title, a.navigation-link-card'), b = t.getBoundingClientRect();
  const hit = document.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2); return !!hit && t.contains(hit) }"""
CONTAINED_DETAIL_JS = """sel => { const p = document.querySelector(sel), r = p.getBoundingClientRect(), d = p.closest('.component-page-demo').getBoundingClientRect();
  const s = document.querySelector('.sidebar')?.getBoundingClientRect(), t = p.querySelector('.navigation-menu-group-title, a.navigation-link-card').getBoundingClientRect();
  const hit = document.elementFromPoint(t.left + t.width / 2, t.top + t.height / 2);
  return { panel: [r.left, r.top, r.right, r.bottom].map(Math.round), demo: [d.left, d.top, d.right, d.bottom].map(Math.round), sidebarRight: s && Math.round(s.right), hit: hit && hit.outerHTML.slice(0, 80) } }"""
# The panels' region as place_script measures it: the data-navigation-bounds ancestor inside the viewport's 16px gutters.
ROOM_JS = """sel => { const m = document.querySelector(sel), page = document.documentElement.getBoundingClientRect(), vw = document.documentElement.clientWidth;
  let lo = page.left + 16, hi = page.left + vw - 16; const b = m.closest('[data-navigation-bounds]') || m.closest('main');
  if (b) { const br = b.getBoundingClientRect(); lo = Math.max(lo, br.left); hi = Math.min(hi, br.right) } return hi - lo }"""
CENTRED_JS = """sel => { const h = document.querySelector(sel), q = s => h.querySelector(s).getBoundingClientRect();
  const start = [...h.querySelectorAll('.nav-list:not(.nav-list--end) a')].map(a => a.getBoundingClientRect());
  const end = [...h.querySelectorAll('.nav-list--end a')].map(a => a.getBoundingClientRect());
  const inner = q('.nav-inner'), brand = q('.nav-brand'), text = q('.nav-brand .brand'), actions = q('.nav-actions'), button = q('.nav-actions .btn');
  const ys = [...start, ...end, text, button].map(r => (r.top + r.bottom) / 2);
  return { rows: ys.every(y => Math.abs(y - ys[0]) < 6) ? 1 : 2, brandMid: (brand.left + brand.right) / 2, innerLeft: inner.left, innerRight: inner.right,
    actionsLeft: actions.left, actionsRight: actions.right,
    brandToLink: Math.min(text.left - start[start.length - 1].right, end[0].left - text.right),
    linkToLink: start[1].left - start[0].right, endToActions: button.left - end[end.length - 1].right } }"""
TOKEN_JS = """name => { const p = document.createElement('i'); p.style.color = `var(${name})`; document.body.append(p);
  const c = getComputedStyle(p).color; p.remove(); return c }"""


class MenuStyles(harness.BrowserCase):
    """The pill and segmented menus on the NavigationMenu page work like the underline one, and each looks its own."""
    REDUCED = "reduce"

    def page(self, br, path, width=1280, height=900, ready="#site-menu"):
        pg = self.open(br, path, width=width, height=height)
        pg.wait_for_selector(ready + "[data-ready]", state="attached")
        return pg

    def css(self, pg, sel, prop):
        return pg.evaluate(CSS_JS, [sel, prop])

    @per_browser
    def test_the_three_styles_mark_the_current_link_each_their_own_way(self, name, br):
        pg = self.page(br, PAGE)
        accent = pg.evaluate(TOKEN_JS, "--color-accent")
        current = "{}-item-2"
        self.assertEqual(self.css(pg, current.format("#site-menu"), "border-bottom-color"), accent, "underline: an accent bar under it")
        self.assertGreaterEqual(float(self.css(pg, current.format("#site-menu"), "border-bottom-width")[:-2]), 2)
        self.assertEqual(self.css(pg, current.format("#pill-menu"), "background-color"), accent, "pill: filled with the accent")
        self.assertEqual(self.css(pg, "#pill-menu .navigation-menu-list", "border-top-left-radius"), "999px")
        self.assertNotEqual(self.css(pg, current.format("#boxed-menu"), "box-shadow"), "none", "segmented: a raised tile")
        self.assertEqual(self.css(pg, current.format("#boxed-menu"), "font-weight"), "700")
        self.assertNotEqual(self.css(pg, "#boxed-menu .navigation-menu-list", "border-top-style"), "none", "segmented: a boxed track")
        pg.click("#pill-menu-item-0")
        expect(pg.locator("#pill-menu-item-0")).to_have_css("background-color", accent)

    @per_browser
    def test_keys_hover_and_escape_work_in_every_style(self, name, br):
        for menu in STYLED:
            with self.subTest(menu=menu):
                pg = self.page(br, PAGE)
                item, panel = menu + "-item-{}", menu + "-panel-{}"
                pg.focus(item.format(0))
                pg.keyboard.press("ArrowDown")
                expect(pg.locator(panel.format(0))).to_be_visible()
                expect(pg.locator(panel.format(0) + " a.navigation-link-card").first).to_be_focused()
                pg.keyboard.press("Escape")
                expect(pg.locator(panel.format(0))).to_be_hidden()
                expect(pg.locator(item.format(0))).to_be_focused()
                for key, lands in (("ArrowRight", 1), ("End", 2), ("Home", 0)):
                    pg.keyboard.press(key)
                    expect(pg.locator(item.format(lands))).to_be_focused()
                pg.evaluate("sel => { const t = document.querySelector(sel); scrollBy(0, t.getBoundingClientRect().top - 120) }", item.format(1))
                pg.hover(item.format(1))
                expect(pg.locator(item.format(1))).to_have_attribute("aria-expanded", "true")
                pg.wait_for_function(INSIDE_JS, arg=panel.format(1), timeout=3000)
                x, y = pg.evaluate("() => [document.documentElement.clientWidth - 4, document.documentElement.clientHeight - 4]")
                pg.mouse.move(x, y)
                expect(pg.locator(panel.format(1))).to_be_hidden()

    @per_browser
    def test_on_a_phone_every_style_is_a_stacked_disclosure_list(self, name, br):
        for width in (390, 320):
            pg = self.page(br, PAGE, width=width, height=780)
            for menu in STYLED:
                with self.subTest(width=width, menu=menu):
                    item, panel = menu + "-item-{}", menu + "-panel-{}"
                    tops = [pg.locator(item.format(i)).bounding_box()["y"] for i in (0, 1, 2)]
                    self.assertTrue(tops[0] < tops[1] < tops[2], f"stacked: {tops}")
                    for i in (0, 1, 2):
                        self.assertGreaterEqual(pg.locator(item.format(i)).bounding_box()["height"], 44)
                    pg.click(item.format(0))
                    expect(pg.locator(panel.format(0))).to_have_css("position", "static")
                    self.assertLessEqual(pg.evaluate(EXTENT_JS), width, "no sideways scroll with the panel open")
                    pg.click(item.format(0))
                    expect(pg.locator(panel.format(0))).to_be_hidden()


class NavigationPages(harness.BrowserCase):
    """Each navigation page shows its own block in its own look (DAU-171)."""
    REDUCED = "reduce"

    @per_browser
    def test_no_navigation_page_scrolls_sideways(self, name, br):
        for width in (320, 390, 768):
            for slug in NAV_PAGES:
                with self.subTest(width=width, page=slug):
                    pg = self.open(br, "/elements/" + slug, width=width, height=780)
                    pg.wait_for_timeout(300)
                    self.assertLessEqual(pg.evaluate(EXTENT_JS), width, slug)
                    self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, slug)
                    pg.close()

    @per_browser
    def test_every_demo_panel_stays_inside_its_demo_beside_the_sidebar_and_uncovered(self, name, br):
        # The mega panel was placed to fit the viewport and ran under the sidebar, its first column cut off (DAU-171).
        for width in (768, 960, 1280):
            for slug, menu, triggers in PANEL_DEMOS:
                pg = self.open(br, "/elements/" + slug, width=width)
                pg.wait_for_selector(menu + "[data-ready]", state="attached")
                for i in triggers:
                    with self.subTest(width=width, menu=menu, panel=i):
                        item, panel = f"{menu}-item-{i}", f"{menu}-panel-{i}"
                        pg.evaluate("sel => { const t = document.querySelector(sel); scrollBy(0, t.getBoundingClientRect().top - 120) }", item)
                        if pg.get_attribute(item, "aria-expanded") != "true":   # the mega panel starts open
                            pg.click(item)
                        expect(pg.locator(panel)).to_be_visible()
                        try:
                            pg.wait_for_function(CONTAINED_JS, arg=panel, timeout=3000)
                        except Exception:
                            self.fail(f"{name} {width}px {panel}: {pg.evaluate(CONTAINED_DETAIL_JS, panel)}")
                        pg.focus(item)
                        pg.keyboard.press("Escape")
                        expect(pg.locator(panel)).to_be_hidden()
                pg.close()

    @per_browser
    def test_the_mega_and_compact_panels_take_their_widths_inside_the_demo(self, name, br):
        for width in (768, 960, 1280):
            with self.subTest(width=width):
                pg = self.open(br, "/elements/navigation-panel", width=width)
                pg.wait_for_selector("#panel-menu[data-ready]", state="attached")
                # The mega panel opens, pinned, once the menu is mounted.
                expect(pg.locator("#panel-menu-item-0")).to_have_attribute("aria-expanded", "true")
                room = pg.evaluate(ROOM_JS, "#panel-menu")
                pg.wait_for_function(CONTAINED_JS, arg="#panel-menu-panel-0", timeout=3000)
                mega = pg.locator("#panel-menu-panel-0").bounding_box()["width"]
                pg.click("#panel-menu-item-1")
                expect(pg.locator("#panel-menu-panel-0")).to_be_hidden()
                pg.wait_for_function(CONTAINED_JS, arg="#panel-menu-panel-1", timeout=3000)
                compact = pg.locator("#panel-menu-panel-1").bounding_box()["width"]
                self.assertAlmostEqual(mega, min(64 * 16, room), delta=1, msg=f"mega: min(64rem, the {room}px region)")
                self.assertAlmostEqual(compact, min(20 * 16, room), delta=1, msg="compact: 20rem")
                self.assertEqual(self.css_px(pg, "#panel-menu-panel-0", "border-top-width"), 4, "the mega panel's accent edge")
                pg.keyboard.press("Escape")   # focus is on the Company trigger, which the click focused
                expect(pg.locator("#panel-menu-panel-1")).to_be_hidden()
                expect(pg.locator("#panel-menu-item-1")).to_be_focused()

    def css_px(self, pg, sel, prop):
        return round(float(pg.evaluate(CSS_JS, [sel, prop])[:-2]))

    @per_browser
    def test_the_trigger_page_has_a_text_an_icon_only_and_a_counted_trigger(self, name, br):
        for width in (1280, 390):
            with self.subTest(width=width):
                pg = self.open(br, "/elements/navigation-trigger", width=width)
                pg.wait_for_selector("#trigger-menu[data-ready]", state="attached")
                expect(pg.locator("#trigger-menu-item-2")).to_have_accessible_name("More docs")
                expect(pg.locator("#trigger-menu-item-3")).to_have_accessible_name("Updates 3")
                expect(pg.locator("#trigger-menu-item-3 .navigation-menu-count")).to_be_visible()
                if width == 1280:
                    box = pg.locator("#trigger-menu-item-2").bounding_box()
                    self.assertEqual([round(box["width"]), round(box["height"])], [44, 44])
                for i in (0, 2, 3):
                    pg.focus(f"#trigger-menu-item-{i}")
                    pg.keyboard.press("Enter")
                    expect(pg.locator(f"#trigger-menu-panel-{i} a.navigation-link-card").first).to_be_focused()
                    if width == 1280:
                        pg.wait_for_function(INSIDE_JS, arg=f"#trigger-menu-panel-{i}", timeout=3000)
                    pg.keyboard.press("Escape")
                    expect(pg.locator(f"#trigger-menu-item-{i}")).to_be_focused()
                    expect(pg.locator(f"#trigger-menu-panel-{i}")).to_be_hidden()

    @per_browser
    def test_the_item_page_shows_current_icon_badge_and_hover(self, name, br):
        pg = self.open(br, "/elements/navigation-item")
        pg.wait_for_selector("#item-menu[data-ready]", state="attached")
        accent = pg.evaluate(TOKEN_JS, "--color-accent")
        expect(pg.locator("#item-menu-item-0")).to_have_attribute("aria-current", "page")
        expect(pg.locator("#item-menu-item-0")).to_have_css("background-color", accent)
        expect(pg.locator("#item-menu-item-1")).to_have_accessible_name("Inbox 12")
        expect(pg.locator("#item-menu-item-1 .navigation-menu-badge")).to_have_css("background-color", accent)
        expect(pg.locator("#item-menu-item-2 .navigation-menu-link-icon")).to_have_attribute("aria-hidden", "true")
        before = pg.evaluate(CSS_JS, ["#item-menu-item-2", "background-color"])
        pg.hover("#item-menu-item-2")
        pg.wait_for_function("([sel, b]) => getComputedStyle(document.querySelector(sel)).backgroundColor !== b", arg=["#item-menu-item-2", before], timeout=3000)
        pg.focus("#item-menu-item-0")
        pg.keyboard.press("ArrowRight")
        expect(pg.locator("#item-menu-item-1")).to_be_focused()

    @per_browser
    def test_the_centred_bar_spaces_its_brand_and_never_overlaps_its_actions(self, name, br):
        centred = "header.nav--centered"
        for width in (768, 960, 1280):
            with self.subTest(width=width):
                pg = self.open(br, "/elements/nav", width=width)
                m = pg.evaluate(CENTRED_JS, centred)
                self.assertEqual(m["rows"], 1, f"one row: {m}")
                self.assertLess(abs(m["brandMid"] - (m["innerLeft"] + m["actionsLeft"]) / 2), 2, f"the brand is centred before the actions: {m}")
                self.assertGreater(m["brandToLink"], m["linkToLink"], f"the brand has more room than a link gap: {m}")
                self.assertGreaterEqual(m["brandToLink"], 32, m)
                self.assertGreaterEqual(m["endToActions"], 4, f"the end links stop short of the actions: {m}")
                self.assertLessEqual(m["actionsRight"], m["innerRight"] + 0.5, f"the actions stay in the bar: {m}")
                pg.close()

    @per_browser
    def test_the_nav_page_has_a_centred_a_floating_and_a_minimal_bar(self, name, br):
        pg = self.open(br, "/elements/nav")
        centred = "header.nav--centered"
        brand = pg.locator(centred + " .nav-brand").bounding_box()
        start = pg.locator(centred + " .nav-list:not(.nav-list--end)").bounding_box()
        end = pg.locator(centred + " .nav-list--end").bounding_box()
        self.assertLessEqual(start["x"] + start["width"], brand["x"] + 1, "links before the brand")
        self.assertGreaterEqual(end["x"], brand["x"] + brand["width"] - 1, "links after it")
        self.assertEqual(round(start["y"]), round(end["y"]), "one row")
        self.assertEqual(pg.evaluate(CSS_JS, ["header.nav--floating", "border-top-left-radius"]), "999px")
        self.assertNotEqual(pg.evaluate(CSS_JS, ["header.nav--floating", "box-shadow"]), "none")
        self.assertNotEqual(pg.evaluate(CSS_JS, ["header.nav--minimal .nav-list a[aria-current=page]", "box-shadow"]), "none")
        # On a phone each is a menu button; the centred one opens both of its lists, every link a 44px target.
        pg = self.open(br, "/elements/nav", width=390, height=780)
        toggle = pg.locator(centred + " .nav-toggle")
        toggle.click()
        expect(toggle).to_have_attribute("aria-expanded", "true")
        links = pg.locator(centred + " .nav-list a")
        expect(links).to_have_count(4)
        # On a phone the current minimal link's bar is a border on its start side, which follows the writing direction.
        self.assertEqual(pg.evaluate(CSS_JS, ["header.nav--minimal .nav-list a[aria-current=page]", "border-inline-start-width"]), "4px")
        for i in range(4):
            expect(links.nth(i)).to_be_visible()
            self.assertGreaterEqual(links.nth(i).bounding_box()["height"], 44)
        pg.keyboard.press("Escape")
        expect(toggle).to_have_attribute("aria-expanded", "false")
        expect(toggle).to_be_focused()


if __name__ == "__main__":
    unittest.main()
