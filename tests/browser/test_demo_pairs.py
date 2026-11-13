"""Browser test: the demos that used to be doubled up, and the AspectRatio labels (DAU-166).

Uses tests/browser/harness.py (builds a release gallery, or set GALLERY_URL). Run from the repo root:

    .venv/bin/python tests/browser/test_demo_pairs.py

Spinner and Kbd, and Toggle and ToggleGroup, shared one demo, so each pair's pages looked the same. And each
AspectRatio label sat in the top-left corner of its block rather than in the middle.
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import BrowserCase, per_browser

VIEWPORTS = ((1280, 900), (390, 844))
SLACK = 3  # px the label's centre may sit from its block's centre
RATIOS = ("16 : 9", "4 : 3", "1 : 1")
PAIRS = (("/elements/spinner", "/elements/kbd"), ("/elements/toggle", "/elements/toggle-group"),
         # DAU-167
         ("/elements/attachments", "/elements/attachment"), ("/elements/inline-citation", "/elements/sources"),
         ("/elements/drawer", "/elements/sheet"), ("/elements/message", "/elements/bubble"),
         # DAU-172
         ("/elements/avatar", "/elements/avatar-group"), ("/elements/suggestions", "/elements/suggestion"),
         ("/foundations/theme-provider", "/foundations/styles"), ("/foundations/styles", "/foundations/fonts"))

ACTIVE_JS = "() => { const e = document.activeElement; return e.id || e.getAttribute('aria-label') || e.tagName }"

SETTLE_JS = "() => document.fonts.ready.then(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))))"

# The centre of each label's text (a Range around the words, not the box that fills the block) and of its block.
CENTRES_JS = """() => [...document.querySelectorAll('.component-page-demo .aspect-ratio')].map(box => {
  const text = [...box.querySelectorAll('*'), box].flatMap(e => [...e.childNodes]).find(n => n.nodeType === 3 && n.textContent.trim());
  const range = document.createRange(); range.selectNodeContents(text);
  const t = range.getBoundingClientRect(), b = box.getBoundingClientRect();
  const fill = box.closest('.component-page-demo-fill').getBoundingClientRect();
  return { label: text.textContent.trim(), dx: (t.left + t.right) / 2 - (b.left + b.right) / 2,
           dy: (t.top + t.bottom) / 2 - (b.top + b.bottom) / 2, height: b.height, overhang: b.right - fill.right };
})"""

DEMO_JS = "() => document.querySelector('.component-page-demo-fill').innerHTML"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class DemoPairs(BrowserCase):
    REDUCED = "reduce"

    def settled(self, browser, path, width=1280, height=900):
        pg = self.open(browser, path, width, height)
        pg.evaluate(SETTLE_JS)
        return pg

    @per_browser
    def test_each_aspect_ratio_label_is_centred_in_its_block(self, name, br):
        for width, height in VIEWPORTS:
            got = self.settled(br, "/elements/aspect-ratio", width, height).evaluate(CENTRES_JS)
            self.assertEqual([g["label"] for g in got], list(RATIOS), f"{name} at {width}px: {got}")
            for g in got:
                where = f"{name} {g['label']} at {width}px: {g}"
                self.assertGreater(g["height"], 0, where)
                self.assertLessEqual(abs(g["dx"]), SLACK, where)
                self.assertLessEqual(abs(g["dy"]), SLACK, where)

    @per_browser
    def test_each_aspect_ratio_block_fits_its_demo_on_a_small_phone(self, name, br):
        # The grid's 260px column minimum was wider than the demo at 320, so the card clipped the blocks' right side
        # and their centred labels looked off-centre.
        for g in self.settled(br, "/elements/aspect-ratio", 320, 780).evaluate(CENTRES_JS):
            self.assertLessEqual(g["overhang"], 0.5, f"{name} {g['label']} at 320px: {g}")

    @per_browser
    def test_each_page_of_a_pair_shows_its_own_demo(self, name, br):
        for a, b in PAIRS:
            da, db = (self.settled(br, p).evaluate(DEMO_JS) for p in (a, b))
            self.assertNotEqual(da, db, f"{name}: {a} and {b} show the same demo")
        self.assertEqual(self.settled(br, "/elements/kbd").locator(".component-page-demo .spinner").count(), 0, name)
        self.assertEqual(self.settled(br, "/elements/spinner").locator(".component-page-demo .kbd").count(), 0, name)
        self.assertEqual(self.settled(br, "/elements/toggle").locator(".component-page-demo .toggle-group").count(), 0, name)
        self.assertEqual(self.settled(br, "/elements/attachment").locator(".component-page-demo .attachments").count(), 0, name)
        self.assertEqual(self.settled(br, "/elements/sources").locator(".component-page-demo .citation").count(), 0, name)
        self.assertEqual(self.settled(br, "/elements/drawer").locator(".component-page-demo .drawer--sheet").count(), 0, name)
        self.assertEqual(self.settled(br, "/elements/bubble").locator(".component-page-demo article.message").count(), 0, name)
        self.assertEqual(self.settled(br, "/elements/avatar").locator(".component-page-demo .avatar-group").count(), 0, name)
        self.assertEqual(self.settled(br, "/elements/suggestion").locator(".component-page-demo .suggestions").count(), 0, name)

    def press(self, pg, selector, expected, what):
        """Focus `selector`, press Enter, and wait for focus to land on `expected` (an id or an aria-label)."""
        pg.focus(selector); pg.keyboard.press("Enter")
        pg.wait_for_function("e => { const a = document.activeElement; return a.id === e || a.getAttribute('aria-label') === e }", arg=expected, timeout=3000)
        self.assertEqual(pg.evaluate(ACTIVE_JS), expected, what)

    @per_browser
    def test_removing_a_chip_or_putting_it_back_keeps_keyboard_focus_nearby(self, name, br):
        # DAU-167: the pressed remove button left the page, so focus fell back to the top of the document.
        pg = self.settled(br, "/elements/attachments")
        self.press(pg, '[aria-label="Remove report.pdf"]', "Remove photo.svg", f"{name}: after a removal focus goes to the next chip")
        self.press(pg, "#attachments-restore", "Remove report.pdf", f"{name}: after a restore focus goes to the first chip")
        pg = self.settled(br, "/elements/attachment")
        self.press(pg, '[aria-label="Remove brief.pdf"]', "attachment-restore", f"{name}: after a removal focus goes to the button that brings it back")
        self.press(pg, "#attachment-restore", "Remove brief.pdf", f"{name}: after bringing it back focus returns to its remove button")


if __name__ == "__main__":
    unittest.main(verbosity=2)
