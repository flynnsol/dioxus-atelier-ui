"""Browser test: the hero layouts (stats, logo strip, email capture) and their own pages (DAU-38).

Uses tests/browser/harness.py (builds a release gallery, or set GALLERY_URL). Run from the repo root:

    .venv/bin/python tests/browser/test_hero_layouts.py

Each layout is picked in the /elements/hero demo at a phone (320px) and a desktop (1280px) width. None may make
the page scroll sideways, the email button is a 44px target, and the email field stacks on a phone and holds the
button inside it on a wide screen. The email capture announces each problem (again on a repeat), sends a valid
address once, and the reduced-motion rules win over the transitions. Every read retries until it settles.
"""
import os, re, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import BrowserCase, per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

WIDTHS = (320, 1280)
LAYOUTS = {"Buttons": None, "Stats": ".hero-stats", "Logo strip": ".logo-strip", "Email capture": ".email-capture"}
DEMO = ".component-page-demo"
SETTLE_JS = "() => document.fonts.ready.then(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))))"
OVERFLOW_JS = "() => ({ scroll: document.documentElement.scrollWidth, client: document.documentElement.clientWidth })"
EMAIL_JS = """() => {
  const r = s => document.querySelector('.component-page-demo ' + s).getBoundingClientRect();
  const input = r('.email-capture input'), button = r('.email-capture button');
  return { button: button.height, input: input.height, stacked: button.top >= input.bottom - 0.5,
           inside: button.right <= r('.email-capture-row').right + 0.5 };
}"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class HeroLayouts(BrowserCase):
    def ready(self, browser, path, width=1280, reduced=None):
        """Opens `path` and waits until the app has hydrated (the palette shortcut is installed after the first render)."""
        pg = self.open(browser, path, width, 800, reduced)
        pg.wait_for_function("!!document.getElementById('gallery-search')?.dataset.listening")
        return pg

    def pick(self, pg, layout):
        button = pg.get_by_role("group", name="Hero layout").get_by_role("button", name=layout, exact=True)
        button.click()
        expect(button, f"{layout} is the picked layout").to_have_class(re.compile(r"\bbtn--primary\b"))
        pg.evaluate(SETTLE_JS)

    @per_browser
    def test_every_layout_fits_without_sideways_scroll_and_the_email_button_is_44px(self, name, br):
        for width in WIDTHS:
            pg = self.ready(br, "/elements/hero", width)
            for layout, selector in LAYOUTS.items():
                self.pick(pg, layout)
                where = f"{name} {layout} at {width}px"
                footer = pg.locator(f"{DEMO} .hero-footer")
                if selector:
                    expect(pg.locator(f"{DEMO} .hero {selector}"), where).to_have_count(1)
                if layout == "Buttons":
                    # Empty, so :empty hides it and it adds no grid gap.
                    expect(footer, where).to_have_css("display", "none")
                got = pg.evaluate(OVERFLOW_JS)
                self.assertLessEqual(got["scroll"], got["client"], f"{where}: scrolls sideways {got}")
                if layout == "Email capture":
                    email = pg.evaluate(EMAIL_JS)
                    self.assertGreaterEqual(email["button"], 44, f"{where}: {email}")
                    self.assertGreaterEqual(email["input"], 44, f"{where}: {email}")
                    self.assertEqual(email["stacked"], width < 480, f"{where}: stacked on a phone only {email}")
                    self.assertTrue(email["inside"], f"{where}: {email}")
            self.assertEqual(pg.errs, [], f"{name} at {width}px")

    @per_browser
    def test_the_email_capture_announces_each_problem_and_sends_a_valid_address_once(self, name, br):
        pg = self.ready(br, "/elements/email-capture")
        field = pg.get_by_label("Email address")
        join = pg.get_by_role("button", name="Join", exact=True)
        message = pg.locator("#newsletter-message")
        expect(message).to_have_attribute("aria-live", "polite")
        join.click()
        expect(message, name).to_have_text("Enter your email address.")
        expect(field, name).to_have_attribute("aria-invalid", "true")
        expect(field, name).to_have_attribute("aria-describedby", "newsletter-message")
        # The same problem again is a new node in the live region, so it is announced again.
        message.locator("span").evaluate("s => { s.dataset.first = 'yes' }")
        join.click()
        expect(message.locator("span"), name).to_have_text("Enter your email address.")
        expect(message.locator("span[data-first]"), f"{name}: a repeat must replace the node").to_have_count(0)
        field.fill("not-an-address")
        field.press("Enter")
        expect(message, name).to_have_text(re.compile("name@example.com"))
        expect(pg.locator("#newsletter-sent"), name).to_have_text("onsubmit has not been called yet.")
        field.fill("  ada@host.dev ")
        join.click()
        expect(message, name).to_have_text("Thanks, you are on the list.")
        expect(field, name).not_to_have_attribute("aria-invalid", "true")
        expect(field, name).to_have_value("")
        expect(pg.locator("#newsletter-sent"), name).to_have_text("onsubmit received ada@host.dev (1 in all).")
        self.assertEqual(pg.errs, [], name)

    @per_browser
    def test_reduced_motion_drops_the_logo_and_email_transitions(self, name, br):
        # The property, not the duration: the tokens' global reduced-motion rule already forces every duration to
        # 0.01ms, so only `transition: none` winning the cascade makes the property `none`.
        for slug, selector in (("logo-strip", ".logo-strip-item"), ("email-capture", ".email-capture-row")):
            pg = self.ready(br, f"/elements/{slug}", 1280, reduced="reduce")
            expect(pg.locator(f"{DEMO} {selector}").first, f"{name} {selector}").to_have_css("transition-property", "none")
            moving = self.ready(br, f"/elements/{slug}", 1280)
            expect(moving.locator(f"{DEMO} {selector}").first, f"{name} {selector}").not_to_have_css("transition-property", "none")

    @per_browser
    def test_the_sidebar_leads_from_the_hero_to_the_logo_strip_page_with_its_own_demo(self, name, br):
        pg = self.ready(br, "/elements/hero")
        self.pick(pg, "Stats")
        pg.locator("#sidebar .sidebar-nav-item[href='/elements/logo-strip']").click()
        expect(pg).to_have_url(harness.url() + "/elements/logo-strip")
        expect(pg.locator("main h1"), name).to_have_text("LogoStrip")
        expect(pg.locator(f"{DEMO} .logo-strip"), name).to_have_count(1)
        expect(pg.locator(f"{DEMO} .hero"), f"{name}: no hero left over").to_have_count(0)
        expect(pg.locator(f"{DEMO} .hero-stats"), f"{name}: no stats left over").to_have_count(0)
        pg.locator("#sidebar .sidebar-nav-item[href='/elements/hero']").click()
        expect(pg.locator("main h1"), name).to_have_text("Hero")
        expect(pg.get_by_role("group", name="Hero layout").get_by_role("button", name="Buttons", exact=True), name).to_have_class(re.compile(r"\bbtn--primary\b"))
        expect(pg.locator(f"{DEMO} .hero-stats"), f"{name}: the hero opens on its buttons again").to_have_count(0)
        self.assertEqual(pg.errs, [], name)


if __name__ == "__main__":
    unittest.main(verbosity=2)
