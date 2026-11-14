"""Browser tests for Dropzone (DAU-124): files chosen through the picker (set_input_files) and dropped (a synthetic
drop with a DataTransfer) are checked against the type and size limits, listed with sizes and 44px remove buttons or
turned away with the reason, and counted in one polite status line; dragging over it turns the dashed border solid
and changes the text; the hidden input takes focus and shows its ring on the label; a disabled one takes nothing; on
a phone it fits. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_dropzone.py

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

PAGE = "/elements/dropzone"
Z = "#dropzone-demo"
INPUT = Z + "-input"
AREA = Z + " .dropzone-area"
STATUS = Z + " .dropzone-status"
CHIPS = Z + " .attachment"
MB = 1024 * 1024

# Dispatches dragenter, dragover and then drop or dragleave on the label, with these files in a DataTransfer.
DRAG_JS = """([sel, files, finish]) => { const dt = new DataTransfer();
  for (const [name, size, type] of files) dt.items.add(new File([new Uint8Array(size)], name, { type }));
  const el = document.querySelector(sel), fire = t => el.dispatchEvent(new DragEvent(t, { bubbles: true, cancelable: true, dataTransfer: dt }));
  fire('dragenter'); fire('dragover'); if (finish) fire(finish); }"""


def pdf(name, size=1024):
    return {"name": name, "mimeType": "application/pdf", "buffer": b"%" * size}


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Dropzone(harness.BrowserCase):
    @per_browser
    def test_chosen_files_are_checked_listed_and_counted(self, name, br):
        pg = self.open(br, PAGE)
        expect(pg.locator(STATUS)).to_have_attribute("aria-live", "polite")
        pg.set_input_files(INPUT, [pdf("report.pdf", 2048), pdf("huge.pdf", 6 * MB),
                                   {"name": "notes.txt", "mimeType": "text/plain", "buffer": b"hi"}])
        expect(pg.locator(STATUS)).to_have_text("1 file added, 2 rejected")
        expect(pg.locator(CHIPS)).to_have_count(1)
        expect(pg.locator(CHIPS + " .attachment-name")).to_have_text("report.pdf")
        expect(pg.locator(CHIPS + " .attachment-meta")).to_contain_text("2 KB")
        rejected = pg.locator(Z + " .dropzone-rejected li")
        expect(rejected).to_have_text(["huge.pdf: file too large (over 5 MB)", "notes.txt: not an accepted type"])
        expect(pg.locator("#dropzone-demo-total")).to_contain_text("1 file(s), 2 KB")
        pg.set_input_files(INPUT, [{"name": "cat.png", "mimeType": "image/png", "buffer": b"\x89PNG" * 10}])
        expect(pg.locator(STATUS)).to_have_text("1 file added")
        expect(pg.locator(CHIPS)).to_have_count(2)
        expect(pg.locator(Z + " .dropzone-rejected")).to_have_count(0)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_same_file_chosen_again_is_reported_as_a_duplicate_and_the_list_stays(self, name, br):
        pg = self.open(br, PAGE)
        pg.set_input_files(INPUT, [pdf("report.pdf", 2048)])
        expect(pg.locator(STATUS)).to_have_text("1 file added")
        # The input is emptied after each pick, so choosing the same file again is a change of its own.
        pg.wait_for_function("sel => document.querySelector(sel).value === ''", arg=INPUT)
        pg.set_input_files(INPUT, [pdf("report.pdf", 2048)])
        expect(pg.locator(STATUS)).to_have_text("No files added, 1 rejected")
        expect(pg.locator(Z + " .dropzone-rejected li")).to_have_text("report.pdf: already added")
        expect(pg.locator(CHIPS)).to_have_count(1)
        expect(pg.locator("#dropzone-demo-total")).to_contain_text("1 file(s), 2 KB")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_remove_button_takes_a_file_off_the_list_and_focus_goes_back_to_the_picker(self, name, br):
        pg = self.open(br, PAGE)
        pg.set_input_files(INPUT, [pdf("a.pdf"), pdf("b.pdf"), {"name": "x.txt", "mimeType": "text/plain", "buffer": b"x"}])
        expect(pg.locator(CHIPS)).to_have_count(2)
        expect(pg.locator(Z + " .dropzone-rejected li")).to_have_count(1)
        remove = pg.locator(Z + ' button[aria-label="Remove a.pdf"]')
        box = remove.bounding_box()
        self.assertGreaterEqual(min(box["width"], box["height"]), 43.99, box)
        remove.focus()
        pg.keyboard.press("Enter")
        expect(pg.locator(CHIPS)).to_have_count(1)
        expect(pg.locator(STATUS)).to_have_text("Removed a.pdf")
        expect(pg.locator(Z + " .dropzone-rejected")).to_have_count(0)   # the last pick's rejections go too
        expect(pg.locator(INPUT)).to_be_focused()
        expect(pg.locator("#dropzone-demo-total")).to_contain_text("1 file(s)")

    @per_browser
    def test_dragging_over_shows_more_than_colour_and_a_drop_adds_the_files(self, name, br):
        pg = self.open(br, PAGE)
        area = pg.locator(AREA)
        self.assertEqual(area.evaluate("e => getComputedStyle(e).borderTopStyle"), "dashed")
        pg.evaluate(DRAG_JS, [AREA, [["drop.pdf", 10, "application/pdf"]], None])
        expect(pg.locator(Z)).to_have_attribute("data-dragging", "true")
        expect(pg.locator(Z + " .dropzone-label")).to_have_text("Drop to add files")
        self.assertEqual(area.evaluate("e => getComputedStyle(e).borderTopStyle"), "solid")
        pg.evaluate("sel => document.querySelector(sel).dispatchEvent(new DragEvent('dragleave', { bubbles: true }))", AREA)
        expect(pg.locator(Z)).to_have_attribute("data-dragging", "false")
        expect(pg.locator(Z + " .dropzone-label")).to_have_text("Drop PDFs or images here, or choose them")
        pg.evaluate(DRAG_JS, [AREA, [["drop.pdf", 10, "application/pdf"], ["big.png", 6 * MB, "image/png"]], "drop"])
        expect(pg.locator(STATUS)).to_have_text("1 file added, 1 rejected")
        expect(pg.locator(CHIPS + " .attachment-name")).to_have_text("drop.pdf")
        expect(pg.locator(Z + " .dropzone-rejected li")).to_have_text("big.png: file too large (over 5 MB)")
        expect(pg.locator(Z)).to_have_attribute("data-dragging", "false")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_the_picker_is_reached_by_tab_and_rings_its_label(self, name, br):
        pg = self.open(br, PAGE)
        pg.locator(INPUT).focus()
        pg.keyboard.press("Shift+Tab")
        pg.keyboard.press("Tab")
        expect(pg.locator(INPUT)).to_be_focused()
        ring = pg.locator(AREA).evaluate("e => getComputedStyle(e).outlineStyle")
        self.assertEqual(ring, "solid")
        self.assertEqual(pg.locator(INPUT).get_attribute("aria-describedby"), "dropzone-demo-hint")
        # A click on the label opens the system picker: a file chooser event, in either browser.
        with pg.expect_file_chooser() as chooser:
            pg.locator(AREA).click()
        self.assertTrue(chooser.value.is_multiple())

    @per_browser
    def test_a_disabled_dropzone_takes_nothing(self, name, br):
        pg = self.open(br, PAGE)
        expect(pg.locator("#dropzone-off-input")).to_be_disabled()
        pg.evaluate(DRAG_JS, ["#dropzone-off .dropzone-area", [["x.pdf", 10, "application/pdf"]], "drop"])
        expect(pg.locator("#dropzone-off")).to_have_attribute("data-dragging", "false")
        self.assertEqual(pg.locator("#dropzone-off .dropzone-status").inner_text(), "")
        self.assertEqual(pg.locator("#dropzone-off .attachment").count(), 0)

    @per_browser
    def test_on_a_phone_it_fits_the_screen(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=780, touch=True)
            pg.set_input_files(INPUT, [pdf("a-rather-long-file-name-for-a-small-phone-screen.pdf")])
            expect(pg.locator(CHIPS)).to_have_count(1)
            self.assert_demo_fits(pg, f"{name} {width}px")


if __name__ == "__main__":
    unittest.main()
