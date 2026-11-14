"""Browser tests for Testimonial (the quotes on /elements/testimonial).

Each testimonial is a figure whose caption names the person, with the quote in a blockquote; the quote mark and the
avatar are hidden from assistive technology; long quotes wrap inside their card; and the page fits every width from a
320px phone to a desktop, the compact quotes side by side only when there is room. In Chromium and Firefox. Run from
the repo root:

    .venv/bin/python tests/browser/test_testimonial.py

The build, server and browsers come from harness.py (see its docstring for GALLERY_URL and the other settings).
"""
import os, re, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

DEMO = "#testimonials"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Testimonial(harness.BrowserCase):
    @per_browser
    def test_each_quote_is_a_figure_named_by_its_caption_with_decoration_hidden(self, name, br):
        pg = self.open(br, "/elements/testimonial")
        figures = pg.locator(DEMO).get_by_role("figure")
        expect(figures).to_have_count(3)
        expect(pg.get_by_role("figure", name=re.compile(r"^Ada Lovelace ?Head of Design, Engines Ltd$"))).to_have_count(1)
        ada = pg.locator(f"{DEMO} .testimonial--large")
        expect(ada.locator("blockquote p")).to_have_count(2)
        expect(ada.locator("figcaption .testimonial-person")).to_have_text("Ada LovelaceHead of Design, Engines Ltd")
        # Nothing but the name and role is read from the caption: the avatar (and its role=img) is hidden.
        expect(ada.locator("figcaption").get_by_role("img")).to_have_count(0)
        self.assertEqual(pg.locator(f"{DEMO} .testimonial-mark[aria-hidden=true]").count(), 3, name)
        self.assertEqual(pg.locator(f"{DEMO} .testimonial-avatar[aria-hidden=true]").count(), 3, name)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_it_fits_every_width_and_the_long_quote_wraps_inside_its_card(self, name, br):
        for width, columns in ((320, 1), (390, 1), (768, None), (1280, 2)):
            pg = self.open(br, "/elements/testimonial", width=width, height=900, reduced="reduce")
            pg.locator(f"{DEMO} .testimonial").first.wait_for()
            self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, f"{name} {width}")
            boxes = pg.evaluate(f"""() => [...document.querySelectorAll('{DEMO} .testimonial')].map(f => {{
              const r = f.getBoundingClientRect(), q = f.querySelector('blockquote').getBoundingClientRect();
              return {{ left: Math.round(r.left), right: r.right, quote: q.right }} }})""")
            for b in boxes:
                self.assertLessEqual(b["right"], width, f"{name} {width}: {boxes}")
                self.assertLessEqual(b["quote"], b["right"], f"{name} {width}: the quote spills out of its card")
            if columns:
                self.assertEqual(len({b["left"] for b in boxes[1:]}), columns, f"{name} {width}: {boxes}")
            self.assert_demo_fits(pg, f"{name} {width}")
            # Nothing moves: at most the near-zero duration the tokens give everything under reduced motion.
            self.assertLessEqual(pg.evaluate(f"parseFloat(getComputedStyle(document.querySelector('{DEMO} .testimonial')).transitionDuration)"), 0.001, name)


if __name__ == "__main__":
    unittest.main()
