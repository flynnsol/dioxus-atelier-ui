"""Browser tests for PricingCard (the three plans on /elements/pricing-card).

Each plan is an article named by its heading, its features say Included or Not included in words, the highlighted
plan stands out by more than colour (a ring, a shadow and a badge in words), the buttons fill their cards and line
up at the foot of equal-height cards on a wide screen, and the plans stack in one column on a phone without
scrolling sideways. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_pricing_card.py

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

GRID = "#pricing-plans"

BOXES_JS = f"""() => [...document.querySelectorAll('{GRID} .pricing-card')].map(c => {{
  const r = c.getBoundingClientRect(), b = c.querySelector('.pricing-card-cta > *').getBoundingClientRect(), s = getComputedStyle(c);
  return {{ left: Math.round(r.left), top: r.top, height: r.height, inner: r.width - parseFloat(s.paddingLeft) - parseFloat(s.paddingRight) - parseFloat(s.borderLeftWidth) - parseFloat(s.borderRightWidth),
           button: {{ top: b.top, width: b.width, height: b.height }}, shadow: s.boxShadow, border: s.borderTopColor }} }})"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class PricingCard(harness.BrowserCase):
    @per_browser
    def test_each_plan_is_an_article_named_by_its_heading_with_features_in_words(self, name, br):
        pg = self.open(br, "/elements/pricing-card")
        expect(pg.get_by_role("list", name="Plans").locator(":scope > li")).to_have_count(3)
        for plan in ("Starter", "Pro", "Enterprise"):
            expect(pg.get_by_role("article", name=plan)).to_have_count(1)
            expect(pg.get_by_role("article", name=plan).get_by_role("heading", level=3, name=plan)).to_have_count(1)
        pro = pg.get_by_role("article", name="Pro")
        expect(pro.locator(".pill")).to_have_text("Most popular")
        expect(pro.get_by_role("listitem").first).to_have_text("Included: Unlimited projects")
        expect(pro.get_by_role("listitem").last).to_have_text("Not included: Single sign-on")
        self.assertEqual(pg.locator(f"{GRID} .pricing-card-icon[aria-hidden=true]").count(), 10, name)
        expect(pro.get_by_role("button", name="Choose Pro")).to_have_count(1)
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_the_highlighted_plan_has_a_ring_and_a_shadow_the_others_do_not(self, name, br):
        pg = self.open(br, "/elements/pricing-card")
        starter, pro, _ = pg.evaluate(BOXES_JS)
        self.assertNotEqual(pro["shadow"], "none", name)
        self.assertEqual(starter["shadow"], "none", name)
        self.assertNotEqual(pro["border"], starter["border"], name)

    @per_browser
    def test_on_a_wide_screen_the_cards_are_equal_heights_with_full_width_buttons_lined_up(self, name, br):
        for width in (1280, 768):
            pg = self.open(br, "/elements/pricing-card", width=width)
            cards = pg.evaluate(BOXES_JS)
            rows = {}
            for c in cards:
                rows.setdefault(round(c["top"]), []).append(c)
            for row in rows.values():
                self.assertLessEqual(max(c["height"] for c in row) - min(c["height"] for c in row), 1, f"{name} {width}: {cards}")
                self.assertLessEqual(max(c["button"]["top"] for c in row) - min(c["button"]["top"] for c in row), 1, f"{name} {width}: the buttons do not line up")
            for c in cards:
                self.assertAlmostEqual(c["button"]["width"], c["inner"], delta=1, msg=f"{name} {width}: the button does not fill its card")
                self.assertGreaterEqual(round(c["button"]["height"]), 44, f"{name} {width}")
            if width == 1280:
                self.assertEqual(len({c["left"] for c in cards}), 3, f"{name}: three side by side at 1280")
            self.assertLessEqual(pg.evaluate("document.documentElement.scrollWidth"), width, f"{name} {width}")

    @per_browser
    def test_on_a_phone_the_plans_stack_without_scrolling_sideways_and_hold_still(self, name, br):
        for width in (390, 320):
            pg = self.open(br, "/elements/pricing-card", width=width, height=800, reduced="reduce")
            pg.locator(f"{GRID} .pricing-card").first.wait_for()
            cards = pg.evaluate(BOXES_JS)
            self.assertEqual(len({c["left"] for c in cards}), 1, f"{name} {width}: {cards}")
            tops = [c["top"] for c in cards]
            self.assertEqual(tops, sorted(tops), f"{name} {width}")
            self.assert_demo_fits(pg, f"{name} {width}")
            # Nothing in the card moves: at most the near-zero duration the tokens give everything under reduced motion.
            self.assertLessEqual(pg.evaluate(f"parseFloat(getComputedStyle(document.querySelector('{GRID} .pricing-card')).transitionDuration)"), 0.001, name)


if __name__ == "__main__":
    unittest.main()
