"""Browser test: the space at the top of a component page and around the Hero demo (DAU-155).

Uses tests/browser/harness.py (builds a release gallery, or set GALLERY_URL). Run from the repo root:

    .venv/bin/python tests/browser/test_page_spacing.py

A component page is a .section, so it had 96px of section padding plus the title's margin under the header:
more than the gap between the summary and the demo card. And the Hero demo is a whole padded hero inside the
padded demo card, so it floated in a frame of blank space.
"""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import BrowserCase, per_browser

VIEWPORTS = ((1280, 900), (390, 844))
SLACK = 16  # px the page top may exceed the summary-to-demo gap by
PAGES = ["/elements/kbd", "/elements/button"]
SIZES = ("Small", "Medium", "Large")
GAP = 24  # px at least between the blocks of a demo (--space-6)

SETTLE_JS = "() => document.fonts.ready.then(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))))"

# From the bottom of what sits right above main (the header; on a phone, the sidebar's menu row) to the title.
TOP_JS = """() => {
  const r = s => document.querySelector(s)?.getBoundingClientRect();
  const main = r('main'), title = r('main h1'), above = [r('header.nav'), r('.sidebar')]
    .filter(b => b && b.bottom <= main.top + 1).map(b => b.bottom);
  return { top: title.top - Math.max(...above), gap: r('.component-page-demo').top - r('.component-page-summary').bottom };
}"""

# The hero's top padding against the demo card's, and how far below the card's top edge its first content starts.
HERO_JS = """() => {
  const card = document.querySelector('.component-page-demo'), hero = card.querySelector('.hero');
  const first = card.querySelector('.component-page-demo-fill').firstElementChild.firstElementChild;
  const pad = e => parseFloat(getComputedStyle(e).paddingTop);
  return { hero: pad(hero), card: pad(card), border: parseFloat(getComputedStyle(card).borderTopWidth),
           centered: hero.classList.contains('hero--centered'),
           above: hero.getBoundingClientRect().top - hero.previousElementSibling.getBoundingClientRect().bottom,
           content: first.getBoundingClientRect().top - card.getBoundingClientRect().top,
           margin: parseFloat(getComputedStyle(first).marginTop) };
}"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class PageSpacing(BrowserCase):
    REDUCED = "reduce"

    def settled(self, browser, path, width, height):
        pg = self.open(browser, path, width, height)
        pg.evaluate(SETTLE_JS)
        return pg

    @per_browser
    def test_the_page_top_is_no_bigger_than_the_gap_above_the_demo(self, name, br):
        for width, height in VIEWPORTS:
            for path in PAGES:
                got = self.settled(br, path, width, height).evaluate(TOP_JS)
                self.assertGreater(got["gap"], 0, f"{name} {path} at {width}px: {got}")
                self.assertLessEqual(got["top"], got["gap"] + SLACK, f"{name} {path} at {width}px: {got}")

    @per_browser
    def test_the_hero_demo_adds_no_padding_of_its_own_inside_the_card(self, name, br):
        for width, height in VIEWPORTS:
            pg = self.settled(br, "/elements/hero", width, height)
            for variant in ("split", "centered"):
                for size in SIZES:
                    pg.get_by_role("group", name="Hero size").get_by_role("button", name=size, exact=True).click()
                    pg.evaluate(SETTLE_JS)
                    if variant == "centered":
                        # The demo shows the split hero; the centred one is the same block. A click re-renders the
                        # class attribute, so swap after it, just before measuring.
                        pg.evaluate("() => document.querySelector('.component-page-demo .hero').classList.replace('hero--split', 'hero--centered')")
                        pg.evaluate(SETTLE_JS)
                    got = pg.evaluate(HERO_JS)
                    where = f"{name} {variant} {size} at {width}px: {got}"
                    self.assertEqual(got["centered"], variant == "centered", where)
                    self.assertLessEqual(got["hero"], got["card"], where)
                    # The hero clears the pickers above it, rather than sitting right against them.
                    self.assertGreaterEqual(got["above"], GAP - 0.5, where)
                    # The controls above the hero start at the card's padding plus their heading's own margin.
                    self.assertLessEqual(got["content"], got["border"] + got["card"] + got["margin"] + 1, where)

    @per_browser
    def test_the_sticky_sidebar_top_matches_the_header_height(self, name, br):
        pg = self.settled(br, "/elements/kbd", 1280, 900)
        got = pg.evaluate("() => [document.querySelector('header.nav').getBoundingClientRect().height,"
                          " parseFloat(getComputedStyle(document.querySelector('.shell-body')).getPropertyValue('--sidebar-top'))]")
        self.assertAlmostEqual(got[0], got[1], delta=0.5, msg=f"{name}: header height, --sidebar-top {got}")


if __name__ == "__main__":
    unittest.main(verbosity=2)
