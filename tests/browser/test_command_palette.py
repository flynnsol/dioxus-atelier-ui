"""Browser tests for CommandPalette (DAU-85), on the demo at /elements/command-palette: opening from the button and the
Ctrl+/ shortcut (and closing with it again), focus going to the search box and back, filtering and the debounced
count, the highlight with Down, Up and aria-activedescendant, Enter and a press running a command, the Recent group,
the document listener going on unmount, the gallery's own Ctrl+K palette still working beside it, and the phone
layout. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_command_palette.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings). Every
check polls (expect or wait_for_function) rather than sleeping.
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

PAGE = "/elements/command-palette"
HOST = "#demo-commands"
OPEN = "#demo-commands-open"
DIALOG = HOST + " dialog"
INPUT = HOST + " input[role=combobox]"
LIST = "#demo-commands-list"
OPTIONS = LIST + " [role=option]"
STATUS = HOST + " [role=status]"
LAST = "#demo-commands-last"

# Counts the document's bubbling 'keydown' listeners, as test_outside_press.py counts its capture 'pointerdown' ones.
COUNT_KEYDOWN = """(() => {
  const live = new Set(), add = EventTarget.prototype.addEventListener, remove = EventTarget.prototype.removeEventListener;
  const counted = (target, type) => target === document && type === 'keydown';
  EventTarget.prototype.addEventListener = function (type, f, options) { if (counted(this, type)) live.add(f); return add.call(this, type, f, options) };
  EventTarget.prototype.removeEventListener = function (type, f, options) { if (counted(this, type)) live.delete(f); return remove.call(this, type, f, options) };
  window.liveKeydownListeners = () => live.size;
})()"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class CommandPalette(harness.BrowserCase):
    REDUCED = "reduce"

    def palette(self, br, width=1280, height=900, counted=False, reduced=None):
        ctx = br.new_context(viewport={"width": width, "height": height}, reduced_motion=reduced or self.REDUCED)
        self.addCleanup(ctx.close)
        if counted:
            ctx.add_init_script(COUNT_KEYDOWN)
        pg = ctx.new_page()
        pg.errs = []
        pg.on("pageerror", lambda e: pg.errs.append(str(e)))
        pg.goto(harness.url() + PAGE)
        pg.wait_for_selector("main h1")
        expect(pg.locator(HOST)).to_have_attribute("data-listening", "1")   # the shortcut is live
        return pg

    def open_with_button(self, pg):
        pg.click(OPEN)
        expect(pg.locator(DIALOG)).to_have_attribute("open", "")
        expect(pg.locator(INPUT)).to_be_focused()

    def assert_closed(self, pg):
        expect(pg.locator(DIALOG)).not_to_have_attribute("open", "")

    @per_browser
    def test_the_button_opens_it_with_focus_in_the_search_box_and_escape_closes_it_with_focus_back(self, name, br):
        pg = self.palette(br)
        self.open_with_button(pg)
        expect(pg.get_by_role("dialog", name="Commands")).to_be_visible()
        expect(pg.locator(INPUT)).to_have_attribute("aria-controls", "demo-commands-list")
        expect(pg.locator(INPUT)).to_have_attribute("aria-activedescendant", "demo-commands-option-0")
        expect(pg.locator(OPTIONS)).to_have_count(9)
        for heading in ("Files", "Go to", "Theme"):
            expect(pg.get_by_role("group", name=heading)).to_have_count(1)
        expect(pg.get_by_role("combobox", name="Search commands")).to_be_focused()
        expect(pg.get_by_role("listbox", name="Results")).to_have_count(1)
        expect(pg.locator(STATUS)).to_have_text("")   # nothing announced on opening, only once you type
        pg.keyboard.press("Escape")
        self.assert_closed(pg)
        expect(pg.locator(OPEN)).to_be_focused()
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_typing_filters_and_ranks_and_the_count_is_announced_once_typing_pauses(self, name, br):
        pg = self.palette(br)
        self.open_with_button(pg)
        pg.keyboard.type("move")
        expect(pg.locator(OPTIONS)).to_have_count(1)
        expect(pg.locator(OPTIONS)).to_have_text("Rename file")   # by its keyword
        expect(pg.locator(STATUS)).to_have_text("1 command")
        pg.fill(INPUT, "s")
        expect(pg.locator(OPTIONS).first).to_have_text("Save allCtrl S")   # its start beats a later word
        pg.fill(INPUT, "zzz")
        expect(pg.locator(OPTIONS)).to_have_count(0)
        expect(pg.locator(HOST + " .command-palette-empty")).to_have_text("No commands match")
        expect(pg.locator(INPUT)).to_have_attribute("aria-expanded", "false")
        expect(pg.locator(STATUS)).to_have_text("No commands match")
        self.assertIsNone(pg.locator(INPUT).get_attribute("aria-activedescendant"), name)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_down_and_up_move_the_highlight_and_enter_runs_it_then_it_shows_under_recent(self, name, br):
        pg = self.palette(br)
        self.open_with_button(pg)
        active = lambda: pg.locator(INPUT).get_attribute("aria-activedescendant")
        pg.keyboard.press("ArrowDown")
        expect(pg.locator(INPUT)).to_have_attribute("aria-activedescendant", "demo-commands-option-1")
        expect(pg.locator("#demo-commands-option-1")).to_have_attribute("aria-selected", "true")
        pg.keyboard.press("ArrowUp")
        expect(pg.locator(INPUT)).to_have_attribute("aria-activedescendant", "demo-commands-option-0")
        pg.keyboard.press("ArrowUp")
        expect(pg.locator(INPUT)).to_have_attribute("aria-activedescendant", "demo-commands-option-8")   # wrapped
        self.assertEqual(pg.locator(f"{OPTIONS}[aria-selected=true]").count(), 1, active())
        pg.keyboard.press("Enter")
        self.assert_closed(pg)
        expect(pg.locator(LAST)).to_have_text("Last run: light")
        expect(pg.locator(OPEN)).to_be_focused()
        self.open_with_button(pg)
        expect(pg.locator(INPUT)).to_have_value("")
        recent = pg.get_by_role("group", name="Recent")
        expect(recent.get_by_role("option")).to_have_text(["Switch to light theme"])
        # A press runs a command too, and the newest is first.
        pg.locator(OPTIONS, has_text="Billing").click()
        self.assert_closed(pg)
        expect(pg.locator(LAST)).to_have_text("Last run: go-billing")
        self.open_with_button(pg)
        expect(pg.get_by_role("group", name="Recent").get_by_role("option")).to_have_text(["BillingPage", "Switch to light theme"])
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_ctrl_slash_opens_and_closes_it_from_anywhere_and_the_gallery_palette_keeps_ctrl_k(self, name, br):
        pg = self.palette(br)
        pg.locator("main h1").click()
        pg.keyboard.press("Control+/")
        expect(pg.locator(DIALOG)).to_have_attribute("open", "")
        expect(pg.locator(INPUT)).to_be_focused()
        pg.keyboard.press("Control+/")
        self.assert_closed(pg)
        pg.keyboard.press("Meta+/")
        expect(pg.locator(DIALOG)).to_have_attribute("open", "")
        pg.keyboard.press("Escape")
        self.assert_closed(pg)
        # Not Ctrl+Shift+/, Alt+/ or Ctrl+Alt+/, not a held-down repeat, and not while typing in a field elsewhere:
        # after all of them one real Ctrl+/ opens it, so none of them toggled it.
        for keys in ("Control+Shift+/", "Alt+/", "Control+Alt+/"):
            pg.keyboard.press(keys)
        pg.evaluate("document.dispatchEvent(new KeyboardEvent('keydown', { key: '/', ctrlKey: true, repeat: true, bubbles: true }))")
        pg.evaluate("() => { const i = document.createElement('input'); i.id = 'elsewhere'; document.querySelector('main').append(i); i.focus() }")
        pg.keyboard.press("Control+/")
        expect(pg.locator("#elsewhere")).to_be_focused()
        pg.locator("main h1").click()
        pg.keyboard.press("Control+/")
        expect(pg.locator(DIALOG)).to_have_attribute("open", "")
        pg.keyboard.press("Escape")
        self.assert_closed(pg)
        pg.keyboard.press("Control+k")
        expect(pg.locator("#search-open")).to_have_attribute("aria-expanded", "true")
        self.assert_closed(pg)
        pg.keyboard.press("Escape")
        expect(pg.locator("#search-open")).to_have_attribute("aria-expanded", "false")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_a_press_in_the_list_keeps_focus_in_the_search_box_and_only_a_moving_pointer_moves_the_highlight(self, name, br):
        pg = self.palette(br, reduced="reduce")
        self.open_with_button(pg)
        box = pg.locator("#demo-commands-option-2").bounding_box()
        x, y = box["x"] + box["width"] / 2, box["y"] + box["height"] / 2
        pg.mouse.move(x, y - 4)
        pg.mouse.move(x, y)
        expect(pg.locator(INPUT)).to_have_attribute("aria-activedescendant", "demo-commands-option-2")
        pg.keyboard.press("ArrowDown")
        expect(pg.locator(INPUT)).to_have_attribute("aria-activedescendant", "demo-commands-option-3")
        # A move at the same spot, as a list scrolling under a resting mouse sends, leaves the highlight alone.
        pg.locator("#demo-commands-option-2").dispatch_event("pointermove", {"pointerType": "mouse", "clientX": x, "clientY": y, "bubbles": True})
        expect(pg.locator(INPUT)).to_have_attribute("aria-activedescendant", "demo-commands-option-3")
        # Pressing (before releasing) leaves focus in the search box; releasing runs the command.
        pg.mouse.down()
        expect(pg.locator(INPUT)).to_be_focused()
        pg.mouse.up()
        self.assert_closed(pg)
        expect(pg.locator(LAST)).to_have_text("Last run: save")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_leaving_the_page_removes_the_shortcut_listener(self, name, br):
        pg = self.palette(br, counted=True)
        with_palette = pg.evaluate("() => liveKeydownListeners()")
        pg.click('nav.sidebar a[href="/elements/button"]')
        expect(pg.locator("main h1")).to_have_text("Button")
        try:
            pg.wait_for_function("n => liveKeydownListeners() <= n", arg=with_palette - 1, timeout=3000)
        except Exception:
            self.fail(f"{name}: {pg.evaluate('() => liveKeydownListeners()')} keydown listeners, expected {with_palette - 1}")
        pg.keyboard.press("Control+/")
        self.assertEqual(pg.locator(HOST).count(), 0, name)   # the demo's palette is gone
        # The gallery's own search listens on: the demo's unmount removed only its own listener.
        pg.keyboard.press("Control+K")
        expect(pg.locator("#gallery-search dialog")).to_have_attribute("open", "")
        pg.keyboard.press("Escape")
        expect(pg.locator("#gallery-search dialog")).not_to_have_attribute("open", "")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_on_a_phone_it_fits_the_screen_with_44px_options_and_the_page_never_scrolls_sideways(self, name, br):
        for width in (390, 320):
            pg = self.palette(br, width=width, height=780)
            self.assert_demo_fits(pg, f"{name} {width}")
            self.open_with_button(pg)
            box = pg.locator(DIALOG).bounding_box()
            self.assertGreaterEqual(box["x"], 0, f"{name} {width}")
            self.assertLessEqual(box["x"] + box["width"], width, f"{name} {width}")
            for option in pg.locator(OPTIONS).all()[:4]:
                self.assertGreaterEqual(option.bounding_box()["height"], 43.99, f"{name} {width}")
            self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, f"{name} {width}")
            list_box = pg.locator(LIST).evaluate("e => [e.scrollWidth, e.clientWidth]")
            self.assertLessEqual(list_box[0], list_box[1], f"{name} {width}: the list scrolls sideways")
            self.assert_only_the_list_scrolls(pg, f"{name} {width}")
            pg.keyboard.press("Escape")
            self.assert_closed(pg)

    @per_browser
    def test_the_highlight_holds_still_for_reduced_motion_and_is_marked_by_more_than_colour(self, name, br):
        pg = self.palette(br, reduced="reduce")
        self.open_with_button(pg)
        option = pg.locator("#demo-commands-option-0")
        self.assertEqual(option.evaluate("e => getComputedStyle(e).transitionDuration"), "0s", name)
        self.assertIn("inset", option.evaluate("e => getComputedStyle(e).boxShadow"), name)
        self.assert_only_the_list_scrolls(pg, name)

    def assert_only_the_list_scrolls(self, pg, where):
        """The list scrolls inside the dialog; the dialog itself does not, so the search box stays in sight."""
        dialog = pg.locator(DIALOG).evaluate("e => [e.scrollHeight, e.clientHeight]")
        self.assertLessEqual(dialog[0], dialog[1] + 1, f"{where}: the dialog scrolls {dialog}")


if __name__ == "__main__":
    unittest.main()
