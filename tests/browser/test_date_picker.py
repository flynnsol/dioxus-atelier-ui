"""Browser tests for DatePicker (the Departure field on /elements/date-picker: today to a year on).

A typed YYYY-MM-DD date is taken at once; leaving the field with something that is not an available date marks it
invalid and announces why; the calendar button (or Alt+ArrowDown) opens the calendar with today focused; choosing a
day fills the text, closes it and returns focus to the button, as Escape does; on a phone it is a sheet wholly on the
screen. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_date_picker.py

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

PAGE = "/elements/date-picker"
INPUT = "#trip-departure"
WRAP = "#trip-departure-popover"
TRIGGER = WRAP + "-trigger"
PANEL = WRAP + "-panel"
STOP = "#trip-departure-calendar [role=gridcell][tabindex='0']"
CHOSEN = "#trip-departure-chosen"
ERROR = "#trip-departure-format"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class DatePicker(harness.BrowserCase):
    def ready(self, br, **kw):
        pg = self.open(br, PAGE, **kw)
        pg.locator(INPUT).wait_for()
        expect(pg.locator(WRAP)).to_have_attribute("data-state", "closed")
        return pg

    def today(self, pg):
        """Today's date as the calendar has it: its tab stop before anything is chosen."""
        return datetime.date.fromisoformat(pg.locator(STOP).get_attribute("id").removeprefix("trip-departure-calendar-"))

    def opened(self, pg):
        expect(pg.locator(WRAP)).to_have_attribute("data-state", "open")
        expect(pg.locator(STOP)).to_be_focused()   # the day, not the month button the popover focuses first

    def closed_on_the_button(self, pg):
        expect(pg.locator(WRAP)).to_have_attribute("data-state", "closed")
        expect(pg.locator(TRIGGER)).to_be_focused()

    @per_browser
    def test_the_calendar_icon_is_centred_in_its_button_and_the_button_is_as_tall_as_the_field(self, name, br):
        pg = self.ready(br)
        box = pg.evaluate("""() => {
            const r = document.querySelector('#trip-departure').getBoundingClientRect();
            const t = document.querySelector('#trip-departure-popover-trigger').getBoundingClientRect();
            const i = document.querySelector('#trip-departure-popover-trigger svg').getBoundingClientRect();
            return {dx: (i.x + i.width / 2) - (t.x + t.width / 2), dy: (i.y + i.height / 2) - (t.y + t.height / 2),
                    field: r.height, button: t.height};
        }""")
        self.assertLess(abs(box["dx"]), 1, f"{name}: the icon is off centre sideways: {box}")
        self.assertLess(abs(box["dy"]), 1, f"{name}: the icon is off centre vertically: {box}")
        self.assertLess(abs(box["field"] - box["button"]), 1, f"{name}: {box}")

    @per_browser
    def test_a_typed_date_is_taken_and_a_bad_one_is_announced_when_the_field_is_left(self, name, br):
        pg = self.ready(br)
        t = self.today(pg)
        field = pg.locator(INPUT)
        day = t + datetime.timedelta(3)
        field.fill(day.isoformat())
        expect(pg.locator(CHOSEN)).to_have_text(f"Leaving {day.isoformat()}")
        expect(field).not_to_have_attribute("aria-invalid", "true")
        field.fill("2026-13-01")
        field.press("Tab")
        expect(field).to_have_attribute("aria-invalid", "true")
        expect(pg.locator(ERROR)).to_contain_text("Enter a date as YYYY-MM-DD.")
        expect(field).to_have_attribute("aria-describedby", "trip-departure-hint trip-departure-format")
        field.fill((t - datetime.timedelta(1)).isoformat())
        field.press("Enter")
        expect(pg.locator(ERROR)).to_contain_text("That date is not available.")
        expect(pg.locator(CHOSEN)).to_have_text(f"Leaving {day.isoformat()}")   # unchanged
        field.fill("")
        expect(pg.locator(CHOSEN)).to_have_text("Leaving on a day to be chosen")
        expect(field).not_to_have_attribute("aria-invalid", "true")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_choosing_a_day_fills_the_field_closes_and_returns_focus(self, name, br):
        pg = self.ready(br)
        t = self.today(pg)
        pg.click(TRIGGER)
        self.opened(pg)
        pg.keyboard.press("ArrowDown")
        pg.keyboard.press("PageDown")
        day = t + datetime.timedelta(7)
        y, m = divmod(day.year * 12 + day.month, 12)   # the month after, 0-based
        nxt = datetime.date(y, m + 1, min(day.day, calendar.monthrange(y, m + 1)[1]))
        expect(pg.locator(f"#trip-departure-calendar-{nxt.isoformat()}")).to_be_focused()
        pg.keyboard.press("Enter")
        self.closed_on_the_button(pg)
        expect(pg.locator(INPUT)).to_have_value(nxt.isoformat())
        expect(pg.locator(CHOSEN)).to_have_text(f"Leaving {nxt.isoformat()}")
        pg.click(TRIGGER)
        expect(pg.locator(WRAP)).to_have_attribute("data-state", "open")
        expect(pg.locator(f"#trip-departure-calendar-{nxt.isoformat()}")).to_be_focused()   # the chosen day
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_enter_on_text_that_is_not_a_date_does_not_submit(self, name, br):
        pg = self.ready(br)
        pg.evaluate("window.__dataaPrevented = null; addEventListener('keydown', e => { if (e.key === 'Enter') window.__dataaPrevented = e.defaultPrevented })")
        field = pg.locator(INPUT)
        field.fill("not a date")
        field.press("Enter")
        expect(pg.locator(ERROR)).to_contain_text("Enter a date as YYYY-MM-DD.")
        self.assertIs(pg.evaluate("window.__dataaPrevented"), True, name)
        field.fill(self.today(pg).isoformat())
        field.press("Enter")
        self.assertIs(pg.evaluate("window.__dataaPrevented"), False, f"{name}: a good date submits as usual")

    @per_browser
    def test_each_opening_starts_on_the_chosen_day_or_today(self, name, br):
        pg = self.ready(br)
        t = self.today(pg)
        pg.click(TRIGGER)
        self.opened(pg)
        pg.keyboard.press("PageDown")
        expect(pg.locator(f"#trip-departure-calendar-{t.isoformat()}")).to_have_count(0)   # a month on
        pg.keyboard.press("Escape")
        self.closed_on_the_button(pg)
        pg.keyboard.press("Enter")
        self.opened(pg)
        expect(pg.locator(STOP)).to_have_attribute("id", f"trip-departure-calendar-{t.isoformat()}")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_escape_still_closes_after_stepping_to_the_limit(self, name, br):
        pg = self.ready(br)
        pg.click(TRIGGER)
        self.opened(pg)
        nxt, prev = pg.locator("#trip-departure-calendar-next"), pg.locator("#trip-departure-calendar-previous")
        nxt.click()
        prev.click()   # back at min: the button turns off under the pointer
        expect(prev).to_have_attribute("aria-disabled", "true")
        expect(prev).to_be_focused()
        pg.keyboard.press("Escape")
        self.closed_on_the_button(pg)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_escape_closes_without_choosing_and_alt_arrow_down_opens(self, name, br):
        pg = self.ready(br)
        pg.locator(INPUT).focus()
        pg.keyboard.press("Alt+ArrowDown")
        self.opened(pg)
        pg.keyboard.press("ArrowRight")
        pg.keyboard.press("Escape")
        self.closed_on_the_button(pg)
        expect(pg.locator(INPUT)).to_have_value("")
        pg.keyboard.press("Enter")   # the button reopens it
        self.opened(pg)
        pg.keyboard.press("Escape")
        self.closed_on_the_button(pg)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_on_a_phone_it_is_a_sheet_on_the_screen_and_a_tap_chooses(self, name, br):
        for width, height in ((390, 780), (320, 568)):
            pg = self.ready(br, width=width, height=height)
            t = self.today(pg)
            pg.click(TRIGGER)
            self.opened(pg)
            self.assertEqual(pg.evaluate(f"getComputedStyle(document.querySelector('{PANEL}')).position"), "fixed", f"{name} {width}")
            box = pg.locator(PANEL).bounding_box()
            self.assertTrue(box["x"] >= 0 and box["x"] + box["width"] <= width and box["y"] >= 0 and box["y"] + box["height"] <= height, f"{name} {width}: {box}")
            cell = pg.locator(STOP).bounding_box()
            self.assertGreaterEqual(round(cell["height"]), 44, f"{name} {width}")
            self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, f"{name} {width}")
            pg.locator(f"#trip-departure-calendar-{t.isoformat()}").click()
            self.closed_on_the_button(pg)
            expect(pg.locator(INPUT)).to_have_value(t.isoformat())
            self.assertEqual(pg.errs, [], f"{name} {width}")


if __name__ == "__main__":
    unittest.main()
