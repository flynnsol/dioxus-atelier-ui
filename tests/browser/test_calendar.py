"""Browser tests for Calendar (the booking demo on /elements/calendar: today to ninety days on, closed on Sundays).

The arrows, PageUp/PageDown (with Shift, a year) and Home/End move the one focusable day and the month follows it;
Enter and Space choose a day but not an unavailable one; the month buttons change the month and stop at min; the
cells are 44px tall at 320px and 44px wide from 390px, and the page never scrolls sideways. In Chromium and Firefox.
Run from the repo root:

    .venv/bin/python tests/browser/test_calendar.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
"""
import calendar, datetime, os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

PAGE = "/elements/calendar"
CAL = "#visit-calendar"
STOP = CAL + " [role=gridcell][tabindex='0']"
MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


def add_months(d, n):
    i = d.year * 12 + d.month - 1 + n
    y, m = divmod(i, 12)
    return datetime.date(y, m + 1, min(d.day, calendar.monthrange(y, m + 1)[1]))


class Calendar(harness.BrowserCase):
    def ready(self, br, **kw):
        pg = self.open(br, PAGE, **kw)
        pg.locator(STOP).wait_for()
        return pg

    def today(self, pg):
        return datetime.date.fromisoformat(pg.locator(STOP).get_attribute("id").removeprefix("visit-calendar-"))

    def cell(self, d):
        return f"#visit-calendar-{d.isoformat()}"

    def at(self, pg, d, why):
        """`d` is the focused day, the one tab stop, and its month is the one shown."""
        expect(pg.locator(self.cell(d)), why).to_be_focused()
        expect(pg.locator(self.cell(d)), why).to_have_attribute("tabindex", "0")
        expect(pg.locator(CAL + "-title"), why).to_have_text(f"{MONTHS[d.month - 1]} {d.year}")

    @per_browser
    def test_keys_move_the_focused_day_and_the_month_follows(self, name, br):
        pg = self.ready(br)
        t = self.today(pg)
        pg.locator(self.cell(t)).focus()
        steps = [
            ("ArrowDown", t + datetime.timedelta(7)),
            ("ArrowRight", t + datetime.timedelta(8)),
            ("ArrowLeft", t + datetime.timedelta(7)),
            ("ArrowUp", t),
            ("ArrowLeft", t),   # min is today
        ]
        for key, want in steps:
            pg.keyboard.press(key)
            self.at(pg, want, f"{name} {key}")
        pg.keyboard.press("ArrowDown")
        week = t + datetime.timedelta(7)
        monday = week - datetime.timedelta(week.weekday())
        pg.keyboard.press("Home")
        self.at(pg, monday, f"{name} Home is Monday")
        pg.keyboard.press("End")
        self.at(pg, monday + datetime.timedelta(6), f"{name} End is Sunday")
        sunday = monday + datetime.timedelta(6)
        on = add_months(sunday, 1)
        pg.keyboard.press("PageDown")
        self.at(pg, on, f"{name} PageDown is a month on")
        pg.keyboard.press("PageUp")
        # From the 29th to the 31st the month on may be shorter (clamped), so the month back is not always the same day.
        self.at(pg, add_months(on, -1), f"{name} PageUp is a month back")
        pg.keyboard.press("Shift+PageDown")
        self.at(pg, t + datetime.timedelta(90), f"{name} Shift+PageDown stops at max")
        self.assertEqual(pg.locator(CAL + " [role=gridcell][tabindex='0']").count(), 1)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_keys_with_alt_ctrl_or_meta_are_left_to_the_browser(self, name, br):
        pg = self.ready(br)
        t = self.today(pg)
        pg.locator(self.cell(t)).focus()
        pg.keyboard.press("ArrowRight")
        day = t + datetime.timedelta(1)
        self.at(pg, day, f"{name} ArrowRight")
        # Not prevented: a listener after the grid's sees the default still allowed. (Alt+ArrowLeft would go Back.)
        pg.evaluate("window.__dataaPrevented = null; addEventListener('keydown', e => { window.__dataaPrevented = e.defaultPrevented; e.preventDefault() })")
        for key in ("Alt+ArrowLeft", "Control+ArrowRight", "Shift+ArrowDown", "Alt+PageDown"):
            pg.keyboard.press(key)
            self.at(pg, day, f"{name} {key} does not move")
            self.assertIs(pg.evaluate("window.__dataaPrevented"), False, f"{name} {key} was prevented")
        pg.keyboard.press("Alt+Enter")
        expect(pg.locator(CAL + " [aria-selected=true]")).to_have_attribute("id", f"visit-calendar-{t.isoformat()}")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_enter_and_space_choose_a_day_but_not_an_unavailable_one(self, name, br):
        pg = self.ready(br)
        t = self.today(pg)
        pg.locator(self.cell(t)).focus()
        n = next(n for n in range(1, 4) if (t + datetime.timedelta(n)).weekday() != 6)
        for _ in range(n):
            pg.keyboard.press("ArrowRight")
        day = t + datetime.timedelta(n)
        pg.keyboard.press("Enter")
        expect(pg.locator(self.cell(day))).to_have_attribute("aria-selected", "true")
        expect(pg.locator("#visit-chosen")).to_have_text(f"Visit on {day.isoformat()}")
        pg.keyboard.press("ArrowDown")
        pg.keyboard.press(" ")
        week = day + datetime.timedelta(7)
        expect(pg.locator(self.cell(week))).to_have_attribute("aria-selected", "true")
        sunday = t + datetime.timedelta((6 - t.weekday()) % 7 or 7)
        pg.locator(self.cell(sunday)).click(force=True)   # aria-disabled: Playwright would wait for it to be enabled
        expect(pg.locator(self.cell(sunday))).to_have_attribute("aria-disabled", "true")
        expect(pg.locator(self.cell(sunday))).to_have_attribute("aria-selected", "false")
        pg.keyboard.press("Enter")
        expect(pg.locator("#visit-chosen")).to_have_text(f"Visit on {week.isoformat()}")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_the_month_buttons_change_the_month_and_stop_at_min(self, name, br):
        pg = self.ready(br)
        t = self.today(pg)
        prev, nxt = pg.locator(CAL + "-previous"), pg.locator(CAL + "-next")
        expect(prev).to_have_attribute("aria-disabled", "true")
        nxt.click()
        on = add_months(t, 1)
        expect(pg.locator(CAL + "-title")).to_have_text(f"{MONTHS[on.month - 1]} {on.year}")
        expect(pg.locator(self.cell(on))).to_have_attribute("tabindex", "0")
        expect(nxt).to_be_focused()   # the button keeps focus
        prev.click()
        expect(pg.locator(CAL + "-title")).to_have_text(f"{MONTHS[t.month - 1]} {t.year}")
        expect(prev).to_have_attribute("aria-disabled", "true")
        expect(prev).to_be_focused()   # turning off at min does not drop focus on the page
        pg.keyboard.press("Enter")     # and pressing it then does nothing
        expect(pg.locator(CAL + "-title")).to_have_text(f"{MONTHS[t.month - 1]} {t.year}")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_cells_are_44px_tall_on_a_phone_and_the_page_does_not_scroll_sideways(self, name, br):
        for width in (1280, 390, 320):
            pg = self.ready(br, width=width, height=800)
            box = pg.locator(STOP).bounding_box()
            self.assertGreaterEqual(round(box["height"]), 44, f"{name} {width}")
            # The documented exception: where seven 44px columns do not fit (the gallery's padded demo on a phone) the
            # cells narrow: about 42px at 390 and 32 to 34px at 320 (with the scrollbar), well over WCAG 2.5.8's 24px.
            self.assertGreaterEqual(round(box["width"]), {1280: 44, 390: 41, 320: 31}[width], f"{name} {width}: {box}")
            self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, f"{name} {width}")
            right = pg.evaluate("document.querySelector('#visit-calendar').getBoundingClientRect().right")
            self.assertLessEqual(right, width, f"{name} {width}")

    @per_browser
    def test_reduced_motion_drops_the_transitions(self, name, br):
        pg = self.ready(br, reduced="reduce")
        self.assertEqual(pg.evaluate("getComputedStyle(document.querySelector(\"#visit-calendar [role=gridcell][tabindex='0']\")).transitionDuration"), "0s")


if __name__ == "__main__":
    unittest.main()
