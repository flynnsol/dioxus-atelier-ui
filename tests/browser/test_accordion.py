"""Browser tests for AccordionGroup and Accordion (DAU-173): ArrowDown/ArrowUp/Home/End move focus between a
group's headers (stopping at the ends, as the WAI-ARIA APG example does), only its own headers when groups nest,
never from a field inside a panel, and never with a modifier held; a `multiple` group keeps several items open;
a controlled Accordion follows an external button; a rich header is one button named by what it shows.
In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_accordion.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
The older accordion checks (exclusive opening, ARIA wiring, reduced motion) are the Accordion class in test_widgets.py.
No fixed sleeps: each page waits for every accordion's data-ready (set once its handlers are live), and each
check polls with expect.
"""
import os, re, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

GROUP = "/widgets/accordion-group"
ITEM = "/widgets/accordion"
FAQ = ".widget-demo:not(#accordion-nesting) > .accordion-group > .accordion > .accordion-head"
NEST = "#accordion-nesting"
OUTER = NEST + " > .accordion-group > .accordion > .accordion-head"
INNER = NEST + " .accordion .accordion-group .accordion-head"
DEMO_HEAD = ".component-page-demo .accordion-head"

# Records each keydown's key and whether a handler prevented its default, from a document listener (which runs
# after the app's own handlers, as Dioxus listens below the document).
RECORD_KEYS = """() => { window.__keys = []; document.addEventListener('keydown', e => window.__keys.push([
    (e.ctrlKey ? 'Control+' : '') + (e.shiftKey ? 'Shift+' : '') + (e.altKey ? 'Alt+' : '') + e.key, e.defaultPrevented])) }"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class AccordionKeys(harness.BrowserCase):
    def open(self, browser, path, **kw):
        pg = super().open(browser, path, **kw)
        pg.wait_for_function("""() => { const a = [...document.querySelectorAll('.component-page-demo .accordion')];
            return a.length > 0 && a.every(x => x.dataset.ready === 'true') }""")
        pg.evaluate(RECORD_KEYS)
        return pg

    def keys(self, pg):
        return [tuple(k) for k in pg.evaluate("window.__keys.splice(0)")]

    def expanded(self, heads, want):
        for i, w in enumerate(want):
            expect(heads.nth(i)).to_have_attribute("aria-expanded", w)

    @per_browser
    def test_up_down_home_end_move_focus_between_headers_without_wrapping(self, name, br):
        pg = self.open(br, GROUP)
        heads = pg.locator(FAQ)
        expect(heads).to_have_count(3)
        heads.nth(0).focus()
        for key, want in [("ArrowDown", 1), ("ArrowDown", 2), ("ArrowDown", 2), ("ArrowUp", 1), ("Home", 0),
                          ("ArrowUp", 0), ("End", 2)]:
            pg.keyboard.press(key)
            expect(heads.nth(want)).to_be_focused()
        self.assertEqual({p for _, p in self.keys(pg)}, {True}, "every movement key is taken")
        self.expanded(heads, ["true", "false", "false"])   # moving focus opens and closes nothing
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_home_and_end_do_not_scroll_the_page(self, name, br):
        pg = self.open(br, GROUP, reduced="reduce")
        heads = pg.locator(FAQ)
        # Scroll a little, keeping all three headers in view so that focusing them scrolls nothing by itself.
        pg.evaluate("window.scrollTo(0, 40)")
        pg.wait_for_function("scrollY === 40")
        in_view = pg.evaluate("""s => [...document.querySelectorAll(s)].every(h => {
            const r = h.getBoundingClientRect(); return r.top >= 0 && r.bottom <= innerHeight })""", FAQ)
        self.assertTrue(in_view, "the headers must be in view for this check")
        heads.nth(1).focus()
        pg.keyboard.press("End"); expect(heads.nth(2)).to_be_focused()
        pg.keyboard.press("Home"); expect(heads.nth(0)).to_be_focused()
        self.assertEqual(self.keys(pg), [("End", True), ("Home", True)])
        self.assertEqual(pg.evaluate("scrollY"), 40, "Home did not jump to the top, nor End to the bottom")

    @per_browser
    def test_keys_with_a_modifier_are_left_to_the_browser(self, name, br):
        pg = self.open(br, GROUP)
        heads = pg.locator(FAQ)
        heads.nth(1).focus()
        for key in ["Control+End", "Shift+ArrowDown", "Alt+ArrowUp", "Shift+Home"]:
            pg.keyboard.press(key)
            expect(heads.nth(1)).to_be_focused()
        combos = [(k, p) for k, p in self.keys(pg) if not k.endswith(("Control", "Shift", "Alt"))]
        self.assertEqual(combos, [("Control+End", False), ("Shift+ArrowDown", False), ("Alt+ArrowUp", False), ("Shift+Home", False)])

    @per_browser
    def test_keys_in_a_field_inside_an_open_panel_stay_in_the_field(self, name, br):
        pg = self.open(br, GROUP)
        field = pg.locator("#accordion-display-name")
        expect(field).to_be_visible()
        field.focus()
        pg.evaluate("document.getElementById('accordion-display-name').setSelectionRange(1, 1)")
        for key, caret in [("End", 3), ("Home", 0), ("ArrowDown", None), ("ArrowUp", None)]:
            pg.keyboard.press(key)
            expect(field).to_be_focused()
            if caret is not None:
                self.assertEqual(pg.evaluate("document.getElementById('accordion-display-name').selectionStart"), caret, key)
        self.assertEqual([p for _, p in self.keys(pg)][:2], [False, False], "Home and End move the caret, not focus")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_nested_group_moves_only_among_its_own_headers(self, name, br):
        pg = self.open(br, GROUP)
        outer, inner = pg.locator(OUTER), pg.locator(INNER)
        expect(outer).to_have_count(3)
        expect(inner).to_have_count(2)
        # Inside an open item, the nested closed items stay closed: no height, content hidden, icon unturned.
        for i in range(2):
            expect(inner.nth(i)).to_have_attribute("aria-expanded", "false")
        for i in range(2):
            expect(pg.locator(NEST + " .accordion .accordion-group .accordion-inner").nth(i)).to_be_hidden()
        heights = pg.evaluate("s => [...document.querySelectorAll(s)].map(b => Math.round(b.getBoundingClientRect().height))",
                              NEST + " .accordion .accordion-group .accordion-body")
        self.assertEqual(heights, [0, 0])
        outer.nth(1).focus()   # Notifications, whose open panel holds the inner group
        pg.keyboard.press("ArrowDown"); expect(outer.nth(2)).to_be_focused()   # Privacy, not Email
        pg.keyboard.press("Home"); expect(outer.nth(0)).to_be_focused()
        pg.keyboard.press("End"); expect(outer.nth(2)).to_be_focused()
        inner.nth(0).focus()
        pg.keyboard.press("ArrowUp"); expect(inner.nth(0)).to_be_focused()     # stays: no Notifications, no wrap
        pg.keyboard.press("ArrowDown"); expect(inner.nth(1)).to_be_focused()
        pg.keyboard.press("ArrowDown"); expect(inner.nth(1)).to_be_focused()   # stays: no Privacy
        pg.keyboard.press("Home"); expect(inner.nth(0)).to_be_focused()
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_multiple_mode_keeps_several_open_and_exclusive_closes_the_rest(self, name, br):
        pg = self.open(br, GROUP)
        heads = pg.locator(FAQ)
        switch = pg.locator(".component-page-demo [role=switch]")
        self.expanded(heads, ["true", "false", "false"])
        switch.click()
        expect(pg.locator(".widget-demo:not(#accordion-nesting) > .accordion-group")).to_have_attribute("data-multiple", "true")
        heads.nth(1).click(); expect(heads.nth(1)).to_have_attribute("aria-expanded", "true")
        heads.nth(2).click()
        self.expanded(heads, ["true", "true", "true"])     # several stay open
        heads.nth(0).click()
        self.expanded(heads, ["false", "true", "true"])    # closing one leaves the others
        switch.click(); expect(switch).to_have_attribute("aria-checked", "false")
        heads.nth(0).click()
        self.expanded(heads, ["true", "false", "false"])   # back to exclusive: opening one closes the rest
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_controlled_item_follows_the_external_button_and_its_own_header(self, name, br):
        pg = self.open(br, ITEM)
        head = pg.locator(DEMO_HEAD)
        external = pg.locator(".component-page-demo button.btn")
        expect(head).to_have_attribute("aria-expanded", "true")
        external.click()
        expect(head).to_have_attribute("aria-expanded", "false")   # the external button closes it
        expect(external).to_have_text("Show the order")
        external.click()
        expect(head).to_have_attribute("aria-expanded", "true")    # and opens it again
        head.click()
        expect(head).to_have_attribute("aria-expanded", "false")   # its own header asks through onchange
        expect(external).to_have_text("Show the order")            # and the page's state follows
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_rich_header_is_one_button_named_by_all_it_shows(self, name, br):
        pg = self.open(br, ITEM)
        head = pg.locator(DEMO_HEAD)
        expect(head).to_have_count(1)
        expect(pg.locator(DEMO_HEAD + " .pill")).to_have_count(1)   # the badge is in the header
        # Labelled by the title and then the rest, so voice control can use the visible words (label in name).
        expect(head).to_have_accessible_name(re.compile(r"^Order #1042\s+Shipped\s*3 items$"))
        self.assertIsNone(head.get_attribute("aria-describedby"))
        self.assertGreaterEqual(head.bounding_box()["height"], 44)


if __name__ == "__main__":
    unittest.main(verbosity=2)
