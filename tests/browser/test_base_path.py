"""Browser test: under a base path every link stays inside the site (DAU-224). Built for the GitHub Pages build, served
under /dioxus-atelier-ui/ by a Pages-like server, and pointed at with the prefix in GALLERY_URL:

    tools/build_pages.sh <dir>     # then serve <dir> under /dioxus-atelier-ui/
    GALLERY_URL=http://127.0.0.1:8000/dioxus-atelier-ui .venv/bin/python tests/browser/test_base_path.py

With no GALLERY_URL it builds and serves the gallery at /, where the same checks hold with an empty prefix.
On every route (home, a not-found path and each sidebar entry) every a[href] is a fragment, another origin or under
the prefix; a click on a sidebar link and on a demo link lands inside it.
"""
import os, sys, unittest
from urllib.parse import urlparse
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

# The hrefs on the page that would leave the site: not a fragment, not another origin, not under the prefix.
OUTSIDE_JS = """prefix => [...document.querySelectorAll('a[href]')].map(a => a.getAttribute('href')).filter(h =>
  !(h.startsWith('#') || /^(https?:|mailto:|tel:)/.test(h) || h === prefix || (h.startsWith(prefix + '/') && !h.startsWith('//'))))"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class BasePathLinks(harness.BrowserCase):
    def setUp(self):
        self.prefix = urlparse(harness.url()).path.rstrip("/")

    def outside(self, pg):
        """The page's hrefs that leave the site, once the prefixing has had its chance."""
        try:
            pg.wait_for_function(f"p => ({OUTSIDE_JS})(p).length === 0", arg=self.prefix, timeout=3000)
        except Exception:
            pass
        return pg.evaluate(OUTSIDE_JS, self.prefix)

    @per_browser
    def test_every_link_on_every_route_stays_inside_the_site(self, name, browser):
        pg = self.open(browser, "/components")
        routes = pg.eval_on_selector_all("#sidebar a[href]", "as => as.map(a => a.getAttribute('href'))")
        self.assertGreater(len(routes), 100, routes)
        paths = ["/", "/nope"] + [r[len(self.prefix):] for r in routes]
        for path in paths:
            pg.goto(harness.url() + path)
            pg.wait_for_selector("main h1")
            self.assertEqual(self.outside(pg), [], f"{name} {path}")
        self.assertEqual(pg.errs, [])

    @per_browser
    def test_a_sidebar_click_and_a_demo_click_stay_inside_the_site(self, name, browser):
        pg = self.open(browser, "/elements/item")
        pg.click("#sidebar a[href$='/elements/avatar']")
        pg.wait_for_url(harness.url() + "/elements/avatar")
        self.assertEqual(pg.text_content("main h1"), "Avatar", name)
        pg.goto(harness.url() + "/elements/item")
        pg.click(".component-page-demo-fill a:has-text('Release notes')")
        pg.wait_for_url(harness.url() + "/elements/item-group")
        pg.wait_for_selector("main h1:text-is('ItemGroup')")
        self.assertEqual(pg.errs, [])


if __name__ == "__main__":
    unittest.main()
