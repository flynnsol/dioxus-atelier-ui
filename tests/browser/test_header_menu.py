"""Browser tests for the header's Components dropdown (DAU-158), in Chromium and Firefox, from the repo root:
.venv/bin/python tests/browser/test_header_menu.py (harness.py builds and serves the gallery)."""
import os, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness
from harness import per_browser
from playwright.sync_api import expect

MENU, TRIGGER, PANEL = "#gallery-menu", "#gallery-menu-item-0", "#gallery-menu-panel-0"
CARD = PANEL + " a.navigation-link-card[href='{}']"
ON_TOP_JS = """sel => { const p = document.querySelector(sel).getBoundingClientRect(), s = document.querySelector('.sidebar').getBoundingClientRect();
  const inside = p.left >= 0 && p.right <= document.documentElement.clientWidth && p.top >= 0 && p.bottom <= innerHeight, x = Math.max(p.left, s.left) + 8, y = Math.max(p.top, s.top) + 8;
  return [inside, x < Math.min(p.right, s.right) && document.querySelector(sel).contains(document.elementFromPoint(x, y))] }"""
# Runs after the app's own click handling (it listens lower down): whether the app cancelled the browser's navigation.
RECORD_JS = """stop => addEventListener('click', e => { if (e.target.closest('.navigation-link-card')) { window.__prevented = e.defaultPrevented; if (stop) e.preventDefault() } })"""
setUpModule, tearDownModule = harness.start, harness.stop


class HeaderMenu(harness.BrowserCase):
    REDUCED = "reduce"

    def menu(self, br, path, width=1280, height=900):
        pg = self.open(br, path, width=width, height=height)
        pg.wait_for_selector(MENU + "[data-ready]", state="attached")
        return pg

    def is_open(self, pg, yes):
        expect(pg.locator(TRIGGER)).to_have_attribute("aria-expanded", "true" if yes else "false")
        expect(pg.locator(PANEL)).to_be_visible() if yes else expect(pg.locator(PANEL)).to_be_hidden()

    def box(self, pg, sel):
        return pg.locator(sel).bounding_box()

    @per_browser
    def test_hover_opens_it_inside_the_viewport_over_the_sidebar_with_the_current_entry_marked(self, name, br):
        pg = self.menu(br, "/elements/badge", 1024, 768)
        expect(pg.locator(TRIGGER)).to_have_accessible_name("Browse components")
        pg.locator(TRIGGER).hover()
        self.is_open(pg, True)
        expect(pg.locator(PANEL + " .navigation-menu-group-title")).to_have_text(["Foundations", "Motion", "Hover", "Widgets", "Elements"])
        expect(pg.locator(PANEL + " .navigation-menu-group-title.is-current")).to_have_text("Elements")
        expect(pg.locator(PANEL + " [aria-current]"), "only the entry's card").to_have_count(1)
        expect(pg.locator(CARD.format("/elements/badge"))).to_have_attribute("aria-current", "page")
        pg.wait_for_function("sel => getComputedStyle(document.querySelector(sel)).opacity === '1'", arg=PANEL)
        self.assertEqual(pg.evaluate(ON_TOP_JS, PANEL), [True, True], "inside the viewport, and on top where it overlaps the sidebar")

    @per_browser
    def test_the_pointer_crosses_the_gap_to_the_panel_and_leaving_closes_it(self, name, br):
        pg = self.menu(br, "/")
        t = self.box(pg, TRIGGER)
        pg.mouse.move(t["x"] + t["width"] / 2, t["y"] + t["height"] / 2)
        self.is_open(pg, True)
        p = self.box(pg, PANEL)
        gap = (t["y"] + t["height"] + p["y"]) / 2
        self.assertGreater(p["y"] - (t["y"] + t["height"]), 4, "there is a gap to cross")
        pg.mouse.move(t["x"] + t["width"] / 2, gap, steps=3)
        pg.wait_for_timeout(100)
        pg.mouse.move(t["x"] + t["width"] / 2, p["y"] + 24, steps=3)
        pg.wait_for_timeout(450)
        self.is_open(pg, True)
        # Resting in the gap is resting on the bridge, so even longer than the close delay keeps it open.
        pg.mouse.move(t["x"] + t["width"] / 2, gap, steps=2)
        pg.wait_for_timeout(450)
        self.is_open(pg, True)
        pg.mouse.move(p["x"] + p["width"] / 2, p["y"] + p["height"] + 120, steps=3)
        pg.wait_for_timeout(450)
        self.is_open(pg, False)

    @per_browser
    def test_a_click_opens_it_and_escape_closes_it_and_returns_focus(self, name, br):
        pg = self.menu(br, "/elements/kbd")
        pg.locator(TRIGGER).click()
        self.is_open(pg, True)
        pg.locator(PANEL + " a.navigation-link-card").first.focus()
        pg.keyboard.press("Escape")
        self.is_open(pg, False)
        expect(pg.locator(TRIGGER)).to_be_focused()

    @per_browser
    def test_a_plain_click_routes_in_the_app_and_a_ctrl_click_is_left_to_the_browser(self, name, br):
        pg = self.menu(br, "/")
        pg.evaluate("window.__stayed = true")
        pg.evaluate(RECORD_JS, False)
        pg.locator(TRIGGER).click()
        pg.locator(CARD.format("/widgets/tabs")).click()
        expect(pg).to_have_url(harness.url() + "/widgets/tabs")
        expect(pg.locator("main h1")).to_have_text("Tabs")
        self.is_open(pg, False)
        self.assertEqual(pg.evaluate("[window.__stayed, window.__prevented]"), [True, True], "routed in the app, not reloaded")
        pg = self.menu(br, "/")
        pg.evaluate(RECORD_JS, True)   # this listener stops the new tab once it has recorded the click
        pg.locator(TRIGGER).click()
        pg.locator(CARD.format("/widgets/tabs")).click(modifiers=["Control"])
        self.assertIs(pg.evaluate("window.__prevented"), False, "the app leaves a ctrl-click to the browser")
        expect(pg.locator("main h1")).not_to_have_text("Tabs")

    @per_browser
    def test_in_forced_colours_the_chevron_shows_and_the_hidden_name_stays_hidden(self, name, br):
        ctx = br.new_context(viewport={"width": 1280, "height": 900}, forced_colors="active")
        self.addCleanup(ctx.close)
        pg = ctx.new_page()
        pg.goto(harness.url() + "/")
        pg.wait_for_selector(MENU + "[data-ready]", state="attached")
        self.assertTrue(pg.evaluate("matchMedia('(forced-colors: active)').matches"), f"{name} emulates forced colours")
        expect(pg.locator(TRIGGER)).to_have_accessible_name("Browse components")
        chevron, label = self.box(pg, TRIGGER + " svg"), self.box(pg, TRIGGER + " .navigation-menu-trigger-label")
        self.assertGreaterEqual(chevron["width"], 12, "the chevron is drawn")
        self.assertLessEqual(label["width"] * label["height"], 1, "the name is clipped, not merely recoloured")
        stroke = pg.evaluate("sel => getComputedStyle(document.querySelector(sel)).stroke", TRIGGER + " svg path")
        self.assertNotIn(stroke, ("none", "transparent", "rgba(0, 0, 0, 0)"), stroke)

    @per_browser
    def test_on_a_phone_the_menu_keeps_its_plain_links_and_one_menu_button(self, name, br):
        pg = self.open(br, "/elements/kbd", width=390, height=800)
        expect(pg.locator(MENU)).to_be_hidden()
        expect(pg.locator("header.nav .nav-toggle, header.nav .navigation-menu-trigger:visible")).to_have_count(1)


if __name__ == "__main__":
    unittest.main(verbosity=2)
