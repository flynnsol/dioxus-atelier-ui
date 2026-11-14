"""Browser tests for opening an InlineCitation's source (DAU-184): a click, a tap, Enter or Space on the number opens it
and calls onopen; an external link opens a new tab without handing it the page; the hit area is 44px. In Chromium and
Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_inline_citation.py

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

PAGE = "/elements/inline-citation"

# Whether every point of the 44px square round the number's centre hits the number's trigger.
HIT_JS = """sel => { const b = document.querySelector(sel), r = b.getBoundingClientRect(), cx = r.left + r.width / 2, cy = r.top + r.height / 2, h = 21.5;
  return [[cx - h, cy - h], [cx + h, cy - h], [cx - h, cy + h], [cx + h, cy + h]].every(([x, y]) => { const e = document.elementFromPoint(x, y); return !!e && b.contains(e) }) }"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class InlineCitationOpen(harness.BrowserCase):
    @per_browser
    def test_enter_space_and_a_click_open_a_source_without_a_link(self, name, br):
        pg = self.open(br, PAGE)
        said = pg.locator("#cite-opened")
        expect(said).to_have_text("Nothing opened yet.")
        book = pg.get_by_role("button", name="Source 3: A printed style guide")
        book.focus()
        pg.keyboard.press("Enter")
        expect(said).to_have_text("Opened source 3.")
        pg.reload(); pg.wait_for_selector("main h1")
        book.focus()
        pg.keyboard.press("Space")
        expect(said).to_have_text("Opened source 3.")
        pg.reload(); pg.wait_for_selector("main h1")
        book.click()
        expect(said).to_have_text("Opened source 3.")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_an_external_link_opens_a_new_tab_and_calls_onopen(self, name, br):
        pg = self.open(br, PAGE)
        pg.context.route("https://dioxuslabs.com/**", lambda r: r.fulfill(body="ok", content_type="text/plain"))
        link = pg.get_by_role("link", name="Source 1: Dioxus guide")
        expect(link).to_have_attribute("target", "_blank")
        expect(link).to_have_attribute("rel", "noopener noreferrer")
        with pg.context.expect_page() as tab:
            link.click()
        self.assertIn("dioxuslabs.com/learn", tab.value.url)
        expect(pg.locator("#cite-opened")).to_have_text("Opened source 1.")
        self.assertEqual(pg.url.split("/", 3)[-1], PAGE.lstrip("/"), f"{name}: the gallery stays in its tab")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_on_a_phone_a_tap_opens_it_and_the_hit_area_is_44px(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800, touch=True)
            pg.evaluate("document.getElementById('cite-3').scrollIntoView({ block: 'center' })")
            self.assertTrue(pg.evaluate(HIT_JS, "#cite-3 .citation-trigger"), f"{name} {width}px")
            pg.get_by_role("button", name="Source 3: A printed style guide").tap()
            expect(pg.locator("#cite-opened")).to_have_text("Opened source 3.")
            self.assertEqual(pg.errs, [])


if __name__ == "__main__":
    unittest.main()
