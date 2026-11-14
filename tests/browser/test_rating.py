"""Browser tests for Rating (DAU-125): the input is a radio group with one tab stop whose stars are picked by click,
Enter and Space and stepped by the arrows, Home and End with focus following; the display is one image named
"Rated 4.5 out of 5" with a half-filled star; each star is a 44px target and the demo fits a phone. DAU-187: right to
left the Left and Right arrows swap, half stars are two named radios a star stepping by 0.5, and Clear sets no
rating. In Chromium and Firefox. Run from the repo root:

    .venv/bin/python tests/browser/test_rating.py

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

PAGE = "/elements/rating"
GROUP = "#rating-demo"


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class Rating(harness.BrowserCase):
    def checked(self, pg, n):
        expect(pg.locator(GROUP + " [role=radio][aria-checked=true]")).to_have_attribute("id", f"rating-demo-{n}")
        expect(pg.locator("#rating-demo-value")).to_have_text(f"You gave it {n} of 5 stars.")

    @per_browser
    def test_arrows_home_and_end_step_the_value_and_focus_follows(self, name, br):
        pg = self.open(br, PAGE)
        expect(pg.get_by_role("radiogroup", name="Rate this page")).to_have_count(1)
        expect(pg.locator(GROUP + " [role=radio]")).to_have_count(5)
        expect(pg.locator(GROUP + ' [tabindex="0"]')).to_have_count(1)
        pg.locator("#rating-demo-label").click()
        pg.keyboard.press("Tab")
        expect(pg.locator("#rating-demo-3")).to_be_focused()
        pg.keyboard.press("ArrowRight")
        self.checked(pg, 4)
        expect(pg.locator("#rating-demo-4")).to_be_focused()
        pg.keyboard.press("End")
        self.checked(pg, 5)
        pg.keyboard.press("ArrowRight")
        self.checked(pg, 5)
        pg.keyboard.press("Home")
        self.checked(pg, 1)
        expect(pg.locator("#rating-demo-1")).to_be_focused()
        pg.keyboard.press("ArrowLeft")
        self.checked(pg, 1)
        pg.keyboard.press("ArrowUp")
        self.checked(pg, 2)
        expect(pg.locator(GROUP + ' [tabindex="0"]')).to_have_attribute("id", "rating-demo-2")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_click_or_enter_or_space_picks_a_star_drawn_filled_or_outlined(self, name, br):
        pg = self.open(br, PAGE)
        pg.locator("#rating-demo-5").click()
        self.checked(pg, 5)
        expect(pg.locator(GROUP + ' .rating-star[data-fill="full"]')).to_have_count(5)
        pg.locator("#rating-demo-2").focus()
        pg.keyboard.press("Enter")
        self.checked(pg, 2)
        pg.locator("#rating-demo-4").focus()
        pg.keyboard.press("Space")
        self.checked(pg, 4)
        pg.mouse.move(0, 0)
        expect(pg.locator(GROUP + ' .rating-star[data-fill="empty"]')).to_have_count(1)
        hidden = pg.evaluate(f"getComputedStyle(document.querySelector('{GROUP}-5 .rating-star-fill')).display")
        self.assertEqual(hidden, "none", "an empty star is an outline only")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_hovering_previews_and_a_key_or_click_shows_the_picked_value_instead(self, name, br):
        pg = self.open(br, PAGE)
        full = pg.locator(GROUP + ' .rating-star[data-fill="full"]')
        pg.locator("#rating-demo-5").hover()
        expect(full).to_have_count(5)
        pg.locator("#rating-demo-3").focus()
        pg.keyboard.press("ArrowLeft")
        self.checked(pg, 2)
        expect(full).to_have_count(2)   # the mouse still rests on the fifth star
        pg.locator("#rating-demo-4").click()
        self.checked(pg, 4)
        pg.locator("#rating-demo-4").dispatch_event("pointerenter", {"pointerType": "touch"})
        pg.mouse.move(0, 0)
        expect(full).to_have_count(4)

    @per_browser
    def test_the_display_is_one_named_image_with_a_half_star(self, name, br):
        pg = self.open(br, PAGE)
        display = pg.locator("#rating-demo-display")
        expect(display).to_have_attribute("role", "img")
        expect(display).to_have_accessible_name("Rated 4.5 out of 5")
        expect(display.locator('.rating-star[data-fill="half"]')).to_have_count(1)
        clip = pg.evaluate("getComputedStyle(document.querySelector('#rating-demo-display [data-fill=half] .rating-star-fill')).clipPath")
        self.assertIn("50%", clip)

    @per_browser
    def test_right_to_left_arrow_left_adds_a_star(self, name, br):
        pg = self.open(br, PAGE)
        pg.wait_for_selector("#rating-demo-3[data-dioxus-id]")
        pg.evaluate("document.querySelector('#rating-demo').parentElement.dir = 'rtl'")
        pg.locator("#rating-demo-3").focus()
        pg.keyboard.press("ArrowLeft")
        self.checked(pg, 4)
        expect(pg.locator("#rating-demo-4")).to_be_focused()
        pg.keyboard.press("ArrowRight")
        pg.keyboard.press("ArrowRight")
        self.checked(pg, 2)
        pg.keyboard.press("ArrowUp")                            # up and down do not mirror
        self.checked(pg, 3)
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_half_stars_step_by_a_half_and_each_half_is_a_named_radio(self, name, br):
        pg = self.open(br, PAGE)
        half, said = pg.locator("#rating-half"), pg.locator("#rating-half-value")
        pg.wait_for_selector("#rating-half-7[data-dioxus-id]")
        expect(half.locator("[role=radio]")).to_have_count(10)
        expect(pg.locator("#rating-half-7")).to_have_attribute("aria-checked", "true")
        expect(pg.locator("#rating-half-7")).to_have_accessible_name("3.5 stars")
        pg.locator("#rating-half-7").focus()
        pg.keyboard.press("ArrowRight")
        expect(said).to_have_text("You gave it 4 of 5 stars.")
        expect(pg.locator("#rating-half-8")).to_be_focused()
        expect(half.locator('.rating-star[data-fill="full"]')).to_have_count(4)
        pg.keyboard.press("ArrowLeft")
        pg.keyboard.press("ArrowLeft")
        expect(said).to_have_text("You gave it 3 of 5 stars.")
        # A press on the start side of the second star, through its drawing, picks one and a half.
        box = half.locator(".rating-cell").nth(1).bounding_box()
        pg.mouse.click(box["x"] + box["width"] * 0.3, box["y"] + box["height"] / 2)
        expect(said).to_have_text("You gave it 1.5 of 5 stars.")
        expect(half.locator('.rating-star[data-fill="half"]')).to_have_count(1)
        for r in half.locator("[role=radio]").all():
            b = r.bounding_box()
            self.assertGreaterEqual(b["width"], 23.99)
            self.assertGreaterEqual(b["height"], 43.99)
        pg.evaluate("document.querySelector('#rating-half').parentElement.dir = 'rtl'")
        start, end = pg.locator("#rating-half-1").bounding_box(), pg.locator("#rating-half-2").bounding_box()
        self.assertGreater(start["x"], end["x"], "right to left, the start half is on the right")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_clear_sets_no_rating_and_hands_focus_to_the_first_star(self, name, br):
        pg = self.open(br, PAGE)
        clear = pg.get_by_role("button", name="Clear rating")
        pg.wait_for_selector("#rating-half-7[data-dioxus-id]")
        expect(clear).to_be_enabled()
        self.assertGreaterEqual(min(clear.bounding_box()["width"], clear.bounding_box()["height"]), 43.99)
        clear.focus()
        pg.keyboard.press("Enter")
        expect(pg.locator("#rating-half-value")).to_have_text("Not rated yet.")
        expect(pg.locator("#rating-half [aria-checked=true]")).to_have_count(0)
        expect(clear).to_be_disabled()
        expect(pg.locator("#rating-half-1")).to_be_focused()
        expect(pg.locator('#rating-half [tabindex="0"]')).to_have_attribute("id", "rating-half-1")
        pg.keyboard.press("End")
        expect(pg.locator("#rating-half-value")).to_have_text("You gave it 5 of 5 stars.")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_each_star_is_a_44px_target_and_the_demo_fits_a_phone(self, name, br):
        for width in (390, 320):
            pg = self.open(br, PAGE, width=width, height=800, touch=True)
            self.assert_demo_fits(pg, f"{name} {width}px")
            sizes = pg.evaluate(f"[...document.querySelectorAll('{GROUP} [role=radio]')].map(e => {{ const r = e.getBoundingClientRect(); return Math.min(r.width, r.height) }})")
            self.assertTrue(all(s >= 43.99 for s in sizes), sizes)
            pg.locator("#rating-demo-1").tap()
            self.checked(pg, 1)


if __name__ == "__main__":
    unittest.main()
