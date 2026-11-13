"""Browser tests for the Attachment icon: its text (an extension cut to four letters, or FILE, IMG, DOC, AUD, VID or
ZIP when the name has none) fits inside its 2.25rem box, on /elements/attachment and /elements/attachments, at the
desktop width and on a phone. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_attachment_icon.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

PAGES = ["/elements/attachment", "/elements/attachments"]
# Every kind's abbreviation, and the widest four-letter extensions the demos or a user are likely to show.
TEXTS = ["FILE", "IMG", "DOC", "AUD", "VID", "ZIP", "XLSX", "DOCX", "WEBM", "JPEG"]

# For each icon: its text and whether the text's own box (a Range around it) lies inside the icon's box.
MEASURE = """(texts) => {
  const fits = (icon) => {
    const box = icon.getBoundingClientRect();
    const range = document.createRange();
    range.selectNodeContents(icon);
    const t = range.getBoundingClientRect();
    return { text: icon.textContent, fits: t.width > 0 && t.left >= box.left - 0.5 && t.right <= box.right + 0.5
      && t.top >= box.top - 0.5 && t.bottom <= box.bottom + 0.5 && icon.scrollWidth <= icon.clientWidth,
      text_w: t.width, box_w: box.width };
  };
  const icons = [...document.querySelectorAll('.attachment-icon')];
  const out = icons.map(fits);
  // The same box with each kind's text in it, so a kind the page does not show is measured too.
  const probe = icons[0].cloneNode(true);
  icons[0].parentElement.insertBefore(probe, icons[0]);
  for (const text of texts) { probe.textContent = text; out.push(fits(probe)); }
  probe.remove();
  return out;
}"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class AttachmentIcon(harness.BrowserCase):
    @per_browser
    def test_the_icon_text_fits_inside_its_box_for_every_kind_and_a_name_without_an_extension(self, name, browser):
        for width in (1280, 320):
            for path in PAGES:
                pg = self.open(browser, path, width=width)
                pg.wait_for_selector(".attachment-icon")
                found = pg.evaluate(MEASURE, TEXTS)
                spills = [f for f in found if not f["fits"]]
                self.assertEqual(spills, [], f"{name} {path} at {width}px")
                self.assertTrue(all(len(f["text"]) <= 4 for f in found), f"{name} {path}: {found}")
                self.assertEqual(pg.errs, [], f"{name} {path}")

    @per_browser
    def test_the_chip_with_its_kind_set_and_no_extension_shows_doc_and_names_the_kind_in_words(self, name, browser):
        pg = self.open(browser, "/elements/attachment")
        chip = pg.locator("#attachment-removable .attachment").first
        self.assertEqual(chip.locator(".attachment-name").inner_text(), "readme")
        icon = chip.locator(".attachment-icon")
        self.assertEqual(icon.inner_text(), "DOC")
        self.assertEqual(icon.get_attribute("aria-hidden"), "true")
        self.assertEqual(chip.locator(".attachment-meta").inner_text(), "Document")


if __name__ == "__main__":
    unittest.main()
