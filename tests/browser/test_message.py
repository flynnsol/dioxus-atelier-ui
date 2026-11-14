"""Browser tests for Message (DAU-183): the avatar sits level with the first line of its bubble (not the bottom of
the turn, or beside the name or the actions), and a system turn is a centred, muted note with no bubble box; the demo
fits a phone. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_message.py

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

PAGE = "/elements/message"

# The avatar's box and the first line of text in the same turn's bubble.
FIRST_LINE_JS = """() => { const m = document.querySelector('.message:has(.message-avatar)');
  const a = m.querySelector('.message-avatar').getBoundingClientRect(), bubble = m.querySelector('.bubble');
  const range = document.createRange(); range.selectNodeContents(bubble); const line = range.getClientRects()[0];
  const b = bubble.getBoundingClientRect(), meta = m.querySelector('.message-meta').getBoundingClientRect();
  return { avatar: (a.top + a.bottom) / 2, line: (line.top + line.bottom) / 2, avatarTop: a.top, bubbleTop: b.top, metaBottom: meta.bottom } }"""

# The system note's centre against its column's, its bubble's background, and its colour against body text.
NOTE_JS = """() => { const n = document.querySelector('.message--system'), r = n.getBoundingClientRect(), p = n.parentElement.getBoundingClientRect();
  const b = getComputedStyle(n.querySelector('.bubble'));
  return { centre: (r.left + r.right) / 2, column: (p.left + p.right) / 2, bg: b.backgroundColor, border: b.borderTopWidth,
           colour: b.color, text: getComputedStyle(document.body).color } }"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Message(harness.BrowserCase):
    @per_browser
    def test_the_avatar_is_level_with_the_first_line_of_its_bubble(self, name, br):
        for width in (1280, 390, 320):
            pg = self.open(br, PAGE, width=width, height=800, touch=width < 1280)
            at = pg.evaluate(FIRST_LINE_JS)
            self.assertAlmostEqual(at["avatar"], at["line"], delta=1.5, msg=f"{name} {width}px: {at}")
            self.assertGreaterEqual(at["avatarTop"], at["metaBottom"], f"{name} {width}px: it sits below the name: {at}")
            self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_system_turn_is_a_centred_muted_note_without_a_bubble(self, name, br):
        for width in (1280, 320):
            pg = self.open(br, PAGE, width=width, height=800, touch=width < 1280)
            expect(pg.get_by_role("note", name="System")).to_have_text("Model switched to Atelier Large.09:42")
            expect(pg.get_by_role("article", name="System")).to_have_count(0)
            note = pg.evaluate(NOTE_JS)
            self.assertAlmostEqual(note["centre"], note["column"], delta=1, msg=f"{name} {width}px: {note}")
            self.assertIn(note["bg"], ("rgba(0, 0, 0, 0)", "transparent"), note)
            self.assertEqual(note["border"], "0px", note)
            self.assertNotEqual(note["colour"], note["text"], f"{name}: the note is muted: {note}")
            self.assert_demo_fits(pg, f"{name} {width}px")
            self.assertEqual(pg.errs, [])


if __name__ == "__main__":
    unittest.main()
