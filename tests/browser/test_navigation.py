"""Browser tests for the gallery's navigation: deep links, old URLs, the sidebar, previous and next, the Ctrl+K
palette and the header nav. Every test runs in Chromium and Firefox. Run from the repo root:

    python3 -m venv .venv && .venv/bin/pip install playwright
    .venv/bin/python -m playwright install chromium firefox     # once
    .venv/bin/python tests/browser/test_navigation.py

The build, the server with its fallback to index.html, the browsers and the settings (GALLERY_URL,
ATELIER_UI_TARGET_DIR, ATELIER_CHROME, ATELIER_FIREFOX) are shared with test_widgets.py in harness.py.
Why in a browser: redirects that rewrite the address bar, client-side navigation, focus, the keyboard shortcut and
the phone layout only exist there; the Rust tests render one URL on the host.
"""
import os, re, sys, unittest
from urllib.parse import urlparse
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

# Independent of the sidebar, so a registry-order bug that the sidebar and the pager share still fails.
# From gallery/src/registry.rs: update these when an entry is added at an end, at a category boundary or next to Kbd.
FIRST = ("/foundations/theme-provider", "ThemeProvider")
LAST = ("/elements/typography", "Typography")
CATEGORY_FIRST = {
    "foundations": ("/foundations/theme-provider", "ThemeProvider"),
    "motion": ("/motion/count-up", "CountUp"),
    "hover": ("/hover/arrow", "Arrow"),
    "widgets": ("/widgets/accordion-group", "AccordionGroup"),
    "elements": ("/elements/button", "Button"),
}
BOUNDARY = (("/foundations/fonts", "Fonts"), ("/motion/count-up", "CountUp"))   # the last Foundations entry, then Motion
KBD = "/elements/kbd"
KBD_NEIGHBOURS = ("/elements/aspect-ratio", "/elements/field")

# Selectors.
SIDEBAR = "#sidebar"
SIDEBAR_PANEL = "#sidebar-panel"
SIDEBAR_TOGGLE = "#sidebar-toggle"
SIDEBAR_GROUP = "#sidebar .sidebar-nav-section"
CURRENT_IN_SIDEBAR = "#sidebar [aria-current=page]"
HEADER_LINKS = ".nav-list a"
PALETTE = ".palette-host dialog"
PALETTE_HOST = ".palette-host"
PALETTE_INPUT = ".palette-host input[role=combobox]"
PALETTE_OPTIONS = "#gallery-search-list [role=option]"
PALETTE_STATUS = ".palette-host [role=status]"
SEARCH_BUTTON = "#search-open"
SEARCH_READY = "!!document.getElementById('gallery-search')?.dataset.listening"   # the Ctrl+K listener is live


def exactly(options, name):
    """The option whose whole text is `name`, not one whose longer name contains it."""
    return options.filter(has_text=re.compile(rf"^{re.escape(name)}$"))


def sidebar_link(pg, href):
    return pg.locator(f"#sidebar .sidebar-nav-item[href='{href}']")


def prev_link(pg):
    return pg.locator("a.page-turn-link[rel=prev]")


def next_link(pg):
    return pg.locator("a.page-turn-link[rel=next]")


def k_was_prevented(pg):
    """Whether the last K keydown reached the window already cancelled by the page; None if none has."""
    return pg.evaluate("window.__kPrevented")


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class NavCase(harness.BrowserCase):
    REDUCED = "reduce"

    def at(self, pg, path):
        """Waits for the address bar to show `path`."""
        expect(pg, f"the address bar shows {path}").to_have_url(harness.url() + path)

    def h1(self, pg, text):
        expect(pg.locator("main h1"), f"the page heading is {text}").to_have_text(text)
        self.assertEqual(pg.locator("h1").count(), 1, "the page has one h1")

    def order(self, pg):
        """The sidebar's entries in DOM order, which is registry order: [(href, name)]."""
        js = "[...document.querySelectorAll('#sidebar .sidebar-nav-item')].map(a => [a.getAttribute('href'), a.querySelector('.sidebar-nav-label').textContent.trim()])"
        return [tuple(entry) for entry in pg.evaluate(js)]

    def entries(self, br):
        return self.order(self.open(br, KBD))


class DeepLink(NavCase):
    @per_browser
    def test_a_deep_link_loads_its_page_and_marks_it_in_the_sidebar(self, name, br):
        pg = self.open(br, KBD)
        self.h1(pg, "Kbd")
        self.assertEqual(urlparse(pg.url).path, KBD, "the deep link is not redirected")
        expect(pg.locator(".component-page-demo"), "the demo is on the page").to_be_visible()
        expect(sidebar_link(pg, KBD), "the sidebar marks the entry").to_have_attribute("aria-current", "page")
        expect(pg.locator(CURRENT_IN_SIDEBAR), "only that entry is marked").to_have_count(1)
        self.assertEqual(pg.errs, [], "no page errors")


class OldUrls(NavCase):
    @per_browser
    def test_old_category_urls_land_on_the_first_entry_and_show_its_url(self, name, br):
        order = self.entries(br)
        self.assertEqual(order[0], FIRST, "the sidebar starts with the first registry entry")
        first_in_sidebar = {}
        for href, entry in order:
            first_in_sidebar.setdefault(href.split("/")[1], (href, entry))
        self.assertEqual(first_in_sidebar, CATEGORY_FIRST, "each sidebar group starts with its category's first entry")
        cases = [(f"/{category}", first) for category, first in CATEGORY_FIRST.items()]
        cases.append(("/components", FIRST))
        for old, (href, entry) in cases:
            with self.subTest(url=old):
                pg = self.open(br, old)
                self.at(pg, href)
                self.h1(pg, entry)
                self.assertEqual(pg.errs, [], f"no page errors at {old}")
                pg.context.close()


class Sidebar(NavCase):
    @per_browser
    def test_the_sidebar_is_on_component_pages_only(self, name, br):
        pg = self.open(br, KBD)
        expect(pg.locator(SIDEBAR), "a component page has the sidebar").to_be_visible()
        expect(pg.locator(SIDEBAR_PANEL), "its list shows at desktop width").to_be_visible()
        expect(pg.locator(SIDEBAR_TOGGLE), "no menu button at desktop width").to_be_hidden()
        home = self.open(br, "/")
        self.assertEqual(home.locator(SIDEBAR).count(), 0, "Home has no sidebar")

    @per_browser
    def test_a_sidebar_link_navigates_and_becomes_current(self, name, br):
        pg = self.open(br, KBD)
        link = sidebar_link(pg, "/widgets/tabs")
        link.click()
        self.at(pg, "/widgets/tabs")
        self.h1(pg, "Tabs")
        expect(link, "the chosen link is current").to_have_attribute("aria-current", "page")
        expect(pg.locator(CURRENT_IN_SIDEBAR), "only one sidebar link is current").to_have_count(1)
        expect(sidebar_link(pg, KBD), "the previous page is no longer current").not_to_have_attribute("aria-current", "page")

    def menu_is(self, toggle, panel, expanded):
        want = "true" if expanded else "false"
        expect(toggle, f"aria-expanded is {want}").to_have_attribute("aria-expanded", want)
        if expanded:
            expect(panel, "the open list shows").to_be_visible()
        else:
            expect(panel, "the closed list is hidden").to_be_hidden()

    @per_browser
    def test_on_a_phone_the_list_hides_behind_the_components_button(self, name, br):
        pg = self.open(br, KBD, width=390, height=800)
        toggle = pg.locator(SIDEBAR_TOGGLE)
        panel = pg.locator(SIDEBAR_PANEL)
        badge = sidebar_link(pg, "/elements/badge")
        expect(toggle, "the menu button shows on a phone").to_be_visible()
        expect(toggle).to_have_text("Components")
        self.menu_is(toggle, panel, False)
        toggle.click()
        self.menu_is(toggle, panel, True)
        toggle.click()
        self.menu_is(toggle, panel, False)
        # Escape from inside the list closes it and gives focus back to the button.
        toggle.click()
        badge.focus()
        pg.keyboard.press("Escape")
        self.menu_is(toggle, panel, False)
        expect(toggle, "Escape returns focus to the button").to_be_focused()
        # Choosing a link closes it and goes there.
        toggle.click()
        badge.click()
        self.at(pg, "/elements/badge")
        self.h1(pg, "Badge")
        self.menu_is(toggle, panel, False)
        self.assertEqual(pg.errs, [], "no page errors")


class PreviousNext(NavCase):
    @per_browser
    def test_a_middle_page_links_its_true_neighbours_and_next_moves_on(self, name, br):
        pg = self.open(br, KBD)
        order = self.order(pg)
        i = [href for href, _ in order].index(KBD)
        self.assertEqual((order[i - 1][0], order[i + 1][0]), KBD_NEIGHBOURS, "the sidebar agrees with the registry")
        expect(prev_link(pg), "Previous is the entry before").to_have_attribute("href", KBD_NEIGHBOURS[0])
        expect(next_link(pg), "Next is the entry after").to_have_attribute("href", KBD_NEIGHBOURS[1])
        next_link(pg).click()
        self.at(pg, order[i + 1][0])
        self.h1(pg, order[i + 1][1])
        prev_link(pg).click()
        self.at(pg, KBD)
        self.h1(pg, "Kbd")
        self.assertEqual(pg.errs, [], "no page errors")

    @per_browser
    def test_next_runs_on_across_a_category_boundary(self, name, br):
        (last_href, last_name), (first_href, first_name) = BOUNDARY
        pg = self.open(br, last_href)
        expect(next_link(pg), "Next leads into the next category").to_have_attribute("href", first_href)
        next_link(pg).click()
        self.at(pg, first_href)
        self.h1(pg, first_name)
        expect(prev_link(pg), "Previous leads back across the boundary").to_have_attribute("href", last_href)
        prev_link(pg).click()
        self.at(pg, last_href)
        self.h1(pg, last_name)

    @per_browser
    def test_the_first_page_has_no_previous_and_the_last_has_no_next(self, name, br):
        order = self.entries(br)
        self.assertEqual((order[0], order[-1]), (FIRST, LAST), "the sidebar starts and ends with the registry's ends")
        first = self.open(br, FIRST[0])
        expect(next_link(first), "the first page leads to the second").to_have_attribute("href", order[1][0])
        self.assertEqual(prev_link(first).count(), 0, "the first page has no Previous link")
        last = self.open(br, LAST[0])
        expect(prev_link(last), "the last page leads back to the one before").to_have_attribute("href", order[-2][0])
        self.assertEqual(next_link(last).count(), 0, "the last page has no Next link")


class CommandPalette(NavCase):
    def ready(self, pg):
        """Waits for the shortcut listener, which the palette installs once the app has started."""
        pg.wait_for_function(SEARCH_READY)
        pg.evaluate("window.__kPrevented = null")
        pg.evaluate("addEventListener('keydown', e => { if (e.key.toLowerCase() === 'k') window.__kPrevented = e.defaultPrevented })")
        return pg

    def is_open(self, pg):
        expect(pg.locator(PALETTE), "the palette is open").to_be_visible()
        expect(pg.locator(PALETTE_INPUT), "focus is in the search box").to_be_focused()

    def is_closed(self, pg):
        expect(pg.locator(PALETTE_HOST), "the palette is closed").to_have_attribute("data-palette", "closed")
        expect(pg.locator(PALETTE), "no dialog shows").to_be_hidden()

    @per_browser
    def test_ctrl_k_and_meta_k_open_it_with_focus_in_the_search_box_and_the_browser_default_prevented(self, name, br):
        for keys in ("Control+K", "Meta+K"):
            with self.subTest(keys=keys):
                pg = self.ready(self.open(br, KBD))
                pg.keyboard.press(keys)
                self.is_open(pg)
                self.assertIs(k_was_prevented(pg), True, f"{keys}: the browser's own handling is prevented")
                self.assertEqual(pg.errs, [], "no page errors")
                pg.context.close()

    @per_browser
    def test_ctrl_shift_k_does_not_open_it(self, name, br):
        pg = self.ready(self.open(br, KBD))
        pg.keyboard.press("Control+Shift+K")
        self.assertIs(k_was_prevented(pg), False, "the page leaves Ctrl+Shift+K to the browser")
        self.is_closed(pg)
        # The listener is still alive: Ctrl+K afterwards opens it.
        pg.keyboard.press("Control+K")
        self.is_open(pg)
        self.assertIs(k_was_prevented(pg), True, "Ctrl+K is still handled")

    @per_browser
    def test_typing_filters_and_arrow_down_enter_goes_to_that_entry(self, name, br):
        pg = self.ready(self.open(br, "/elements/button"))
        options = pg.locator(PALETTE_OPTIONS)
        pg.keyboard.press("Control+K")
        self.is_open(pg)
        for query, wanted in (("kbd", "Kbd"), ("toggle", "ToggleGroup")):
            pg.locator(PALETTE_INPUT).fill("")
            pg.keyboard.type(query)
            expect(exactly(options, wanted), f"'{query}' finds {wanted}").to_be_visible()
            expect(pg.locator(PALETTE_STATUS), "the count is in components").to_have_text(re.compile(r"^(1 component|\d+ components)$"))
            texts = options.all_inner_texts()
            self.assertGreaterEqual(len(texts), 1, f"'{query}' matches something")
            # Holds for these two queries only: no category label contains them and no other name has their letters in
            # order (the library also matches by keyword and, from three letters, by letters in order).
            self.assertEqual([t for t in texts if query not in t.lower()], [], f"every option for '{query}' contains it")
        # Arrow down to ToggleGroup, however many options come before it, then choose it.
        target = exactly(options, "ToggleGroup")
        for _ in range(options.count()):
            if target.get_attribute("aria-selected") == "true":
                break
            pg.keyboard.press("ArrowDown")
        expect(target, "ArrowDown reaches ToggleGroup").to_have_attribute("aria-selected", "true")
        pg.keyboard.press("Enter")
        self.at(pg, "/elements/toggle-group")
        self.h1(pg, "ToggleGroup")
        self.is_closed(pg)
        self.assertEqual(pg.errs, [], "no page errors")

    @per_browser
    def test_escape_closes_it_and_returns_focus_to_what_was_focused(self, name, br):
        pg = self.ready(self.open(br, KBD))
        link = sidebar_link(pg, "/elements/badge")
        link.focus()
        pg.keyboard.press("Control+K")
        self.is_open(pg)
        pg.keyboard.press("Escape")
        self.is_closed(pg)
        expect(link, "focus returns to the element focused before").to_be_focused()
        self.at(pg, KBD)

    @per_browser
    def test_the_search_button_opens_it_and_escape_returns_focus_to_the_button(self, name, br):
        pg = self.ready(self.open(br, KBD))
        button = pg.locator(SEARCH_BUTTON)
        button.click()
        self.is_open(pg)
        expect(button, "the button says the dialog is open").to_have_attribute("aria-expanded", "true")
        pg.keyboard.press("Escape")
        self.is_closed(pg)
        expect(button, "focus returns to the Search button").to_be_focused()
        expect(button, "the button says the dialog is closed").to_have_attribute("aria-expanded", "false")


class HeaderNav(NavCase):
    @per_browser
    def test_the_header_shows_home_and_components_and_marks_the_current_one(self, name, br):
        for path, current in ((KBD, 1), ("/", 0)):
            with self.subTest(url=path):
                pg = self.open(br, path)
                links = pg.locator("header.nav").first.locator(HEADER_LINKS)
                expect(links, "the header links only Home and Components").to_have_text(["Home", "Components"])
                expect(links.nth(current), "the section's link is current").to_have_attribute("aria-current", "page")
                self.assertIsNone(links.nth(1 - current).get_attribute("aria-current"), "the other link is not current")
                pg.context.close()


class Home(NavCase):
    @per_browser
    def test_home_is_the_overview_and_its_link_opens_the_components(self, name, br):
        categories = self.open(br, KBD).locator(SIDEBAR_GROUP).count()
        pg = self.open(br, "/")
        expect(pg.locator(".section--surface .card"), "one card per category").to_have_count(categories)
        pg.locator("main a", has_text="Browse components").click()
        self.at(pg, FIRST[0])
        self.h1(pg, FIRST[1])
        expect(pg.locator(SIDEBAR), "the components section has the sidebar").to_be_visible()
        self.assertEqual(pg.errs, [], "no page errors")


if __name__ == "__main__":
    unittest.main(verbosity=2)
