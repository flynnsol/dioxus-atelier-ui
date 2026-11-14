"""Browser test: where the hero's media sits, and its image options (DAU-170).

Uses tests/browser/harness.py (builds a release gallery, or set GALLERY_URL). Run from the repo root:

    .venv/bin/python tests/browser/test_hero_media.py

Each placement is picked in the /elements/hero demo at 320, 768 and 1280px. From 768px (48rem) the media is to the
left of, to the right of, above or below the text, or behind it under the scrim; on a phone it stacks in reading
order. None leaves no media box. No placement makes the page scroll sideways, the image keeps its ratio and its
alt text, and the pickers are 44px targets. The order and frame pickers are driven for real. Over a pure white and
a pure black image, the scrim keeps the title and the lede at 4.5:1 or better in light and dark. Every read retries
until it settles.
"""
import base64, os, re, sys, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))   # finds harness however the tests are started
import harness
from harness import BrowserCase, per_browser

try:
    from playwright.sync_api import expect
except ImportError:  # pragma: no cover
    expect = None

WIDTHS = (320, 768, 1280)
PLACEMENTS = ("None", "Left", "Right", "Above", "Below", "Background")
# Every placement with one picture; the other pictures only where their shape shows (beside and above).
PICTURES = {"Image 16:9": 16 / 9, "Block": None, "Image": 4 / 3, "Image square": 1.0}
EXTRA_PLACES = ("Right", "Above")
HERO = ".component-page-demo .hero"
SETTLE_JS = "() => document.fonts.ready.then(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))))"
IMAGES_JS = "() => [...document.querySelectorAll('.component-page-demo .hero img')].every(i => i.complete && i.naturalWidth > 0)"
OVERFLOW_JS = "() => ({ scroll: document.documentElement.scrollWidth, client: document.documentElement.clientWidth })"
GEOMETRY_JS = """(sel) => {
  const hero = document.querySelector(sel), media = hero.querySelector(':scope > .hero-media');
  const copy = hero.querySelector(':scope > .hero-copy');
  const box = e => { const r = e.getBoundingClientRect(); return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width, height: r.height }; };
  const img = media && media.querySelector('img'), cs = media && getComputedStyle(media);
  return { hero: box(hero), copy: box(copy), media: media && box(media),
           position: cs && cs.position, z: cs && cs.zIndex, border: cs && cs.borderTopWidth, shadow: cs && cs.boxShadow,
           domFirst: !!media && !!(media.compareDocumentPosition(copy) & Node.DOCUMENT_POSITION_FOLLOWING),
           scrim: getComputedStyle(hero, '::before').backgroundImage,
           img: img && { alt: img.getAttribute('alt'), fit: getComputedStyle(img).objectFit, box: box(img) } };
}"""
# A solid image, for the worst case under the scrim.
SOLID = "data:image/svg+xml," + "<svg xmlns='http://www.w3.org/2000/svg' width='40' height='30'><rect width='40' height='30' fill='%23{}'/></svg>"
# The lowest contrast between a text colour and every sampled pixel of the background behind its box. The text is
# hidden for the screenshot, so the pixels are the composite of the image, the scrim and the page.
CONTRAST_JS = """async ({ png, rects }) => {
  const img = new Image();
  img.src = 'data:image/png;base64,' + png;
  await img.decode();
  const c = document.createElement('canvas');
  c.width = img.width; c.height = img.height;
  const ctx = c.getContext('2d', { willReadFrequently: true });
  const rgbOf = colour => { ctx.clearRect(0, 0, 1, 1); ctx.fillStyle = colour; ctx.fillRect(0, 0, 1, 1); return [...ctx.getImageData(0, 0, 1, 1).data]; };
  const lum = ([r, g, b]) => [r, g, b].map(v => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; })
    .reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0);
  const out = {};
  for (const [name, r] of Object.entries(rects)) {
    const text = lum(rgbOf(r.color));
    ctx.drawImage(img, 0, 0);
    let worst = 99;
    for (let y = Math.max(0, Math.floor(r.top)); y < Math.min(c.height, r.bottom); y += 3) {
      for (let x = Math.max(0, Math.floor(r.left)); x < Math.min(c.width, r.right); x += 3) {
        const bg = lum(ctx.getImageData(x, y, 1, 1).data);
        const ratio = (Math.max(text, bg) + 0.05) / (Math.min(text, bg) + 0.05);
        worst = Math.min(worst, ratio);
      }
    }
    out[name] = worst;
  }
  return out;
}"""
TEXT_JS = """(sel) => {
  const hero = document.querySelector(sel), h = hero.getBoundingClientRect();
  const rect = e => { const r = e.getBoundingClientRect(); return { left: r.left - h.left, right: r.right - h.left, top: r.top - h.top, bottom: r.bottom - h.top, color: getComputedStyle(e).color }; };
  return { title: rect(hero.querySelector('.hero-title')), lede: rect(hero.querySelector('.hero-lede')) };
}"""


def setUpModule():
    harness.start()


def tearDownModule():
    harness.stop()


class HeroMedia(BrowserCase):
    REDUCED = "reduce"

    def ready(self, browser, width):
        pg = self.open(browser, "/elements/hero", width, 900)
        pg.wait_for_function("!!document.getElementById('gallery-search')?.dataset.listening")
        return pg

    def pick(self, pg, group, label):
        button = pg.get_by_role("group", name=group).get_by_role("button", name=label, exact=True)
        button.click()
        expect(button, f"{label} is picked").to_have_class(re.compile(r"\bbtn--primary\b"))
        pg.wait_for_function(IMAGES_JS)
        pg.evaluate(SETTLE_JS)

    def check_place(self, place, g, wide, where):
        m, c = g["media"], g["copy"]
        if place == "Background":
            self.assertEqual(g["position"], "absolute", where)
            self.assertEqual(g["z"], "-2", where)
            for side in ("left", "top"):
                self.assertLessEqual(abs(m[side] - g["hero"][side]), 1, f"{where}: covers the hero")
            self.assertAlmostEqual(m["width"], g["hero"]["width"], delta=1, msg=where)
            return
        self.assertEqual(g["position"], "static", where)
        if wide and place == "Left":
            self.assertLessEqual(m["right"], c["left"] + 0.5, where)
        elif wide and place == "Right":
            self.assertGreaterEqual(m["left"], c["right"] - 0.5, where)
        elif place in ("Left", "Above"):   # above it, wide or stacked on a phone
            self.assertLessEqual(m["bottom"], c["top"] + 0.5, where)
        else:
            self.assertGreaterEqual(m["top"], c["bottom"] - 0.5, where)
        if wide and place in ("Left", "Right"):
            self.assertLess(abs((m["top"] + m["bottom"]) - (c["top"] + c["bottom"])) / 2, max(m["height"], c["height"]) / 2, f"{where}: side by side")
        if not wide:   # stacked, the media is as wide as the text column
            self.assertAlmostEqual(m["width"], c["width"], delta=1, msg=where)

    @per_browser
    def test_each_placement_puts_the_media_where_it_says_and_stacks_on_a_phone(self, name, br):
        for width in WIDTHS:
            pg = self.ready(br, width)
            wide = width >= 768
            for picture, ratio in PICTURES.items():
                self.pick(pg, "Hero image", picture)
                scrims = {}
                for place in PLACEMENTS if picture == "Image 16:9" else EXTRA_PLACES:
                    self.pick(pg, "Hero media placement", place)
                    where = f"{name} {place} {picture} at {width}px"
                    got = pg.evaluate(OVERFLOW_JS)
                    self.assertLessEqual(got["scroll"], got["client"], f"{where}: scrolls sideways {got}")
                    if place == "None":
                        expect(pg.locator(f"{HERO} .hero-media"), where).to_have_count(0)
                        continue
                    g = pg.evaluate(GEOMETRY_JS, HERO)
                    scrims[place] = g["scrim"]
                    self.check_place(place, g, wide, f"{where}: {g}")
                    self.assertLessEqual(g["media"]["right"], g["hero"]["right"] + 0.5, f"{where}: {g}")
                    if ratio is None:
                        self.assertIsNone(g["img"], where)
                        continue
                    self.assertEqual(g["img"]["fit"], "cover", where)
                    self.assertEqual(g["img"]["alt"] == "", place == "Background", f"{where}: alt {g['img']}")
                    capped = picture == "Image" and place in ("Above", "Below") and wide   # kept to a screenful
                    if place != "Background" and not capped:
                        self.assertAlmostEqual(g["media"]["width"] / g["media"]["height"], ratio, delta=0.03, msg=f"{where}: {g}")
                        self.assertAlmostEqual(g["img"]["box"]["height"], g["media"]["height"], delta=2.5, msg=f"{where}: fills its box")
                if "Background" in scrims:
                    # Only the linear scrim behind the text: not the radial glow (or mesh) every other hero has.
                    bg = scrims["Background"]
                    self.assertIn("linear-gradient", bg, f"{name} at {width}px")
                    self.assertNotIn("radial-gradient", bg, f"{name} at {width}px")
                    self.assertNotEqual(bg, scrims["Right"], f"{name} at {width}px")
            self.assertEqual(pg.errs, [], f"{name} at {width}px")

    @per_browser
    def test_the_order_picker_sets_the_reading_order_and_the_phone_stack(self, name, br):
        for width in (390, 1280):
            pg = self.ready(br, width)
            self.pick(pg, "Hero media placement", "Right")
            for order, first in (("Media first", True), ("Text first", False), ("By placement", False)):
                self.pick(pg, "Hero media order", order)
                g = pg.evaluate(GEOMETRY_JS, HERO)
                where = f"{name} {order} at {width}px: {g}"
                self.assertEqual(g["domFirst"], first, where)
                if width >= 768:   # the placement keeps the media on the right
                    self.assertGreaterEqual(g["media"]["left"], g["copy"]["right"] - 0.5, where)
                elif first:
                    self.assertLessEqual(g["media"]["bottom"], g["copy"]["top"] + 0.5, where)
                else:
                    self.assertGreaterEqual(g["media"]["top"], g["copy"]["bottom"] - 0.5, where)
            self.pick(pg, "Hero media placement", "Left")
            self.pick(pg, "Hero media order", "By placement")
            self.assertTrue(pg.evaluate(GEOMETRY_JS, HERO)["domFirst"], f"{name}: Left reads media first")

    @per_browser
    def test_only_the_frame_picker_draws_a_border_and_a_shadow(self, name, br):
        pg = self.ready(br, 1280)
        for place in ("Right", "Above"):
            self.pick(pg, "Hero media placement", place)
            self.pick(pg, "Hero media frame", "Plain")
            g = pg.evaluate(GEOMETRY_JS, HERO)
            self.assertEqual((g["border"], g["shadow"]), ("0px", "none"), f"{name} {place} plain")
            self.pick(pg, "Hero media frame", "Framed")
            g = pg.evaluate(GEOMETRY_JS, HERO)
            self.assertEqual(g["border"], "1px", f"{name} {place} framed")
            self.assertNotEqual(g["shadow"], "none", f"{name} {place} framed")

    @per_browser
    def test_the_scrim_keeps_the_text_readable_over_a_white_or_a_black_image(self, name, br):
        for theme in ("light", "dark"):
            pg = self.ready(br, 1280)
            toggle = pg.locator("button.theme-toggle")
            if theme == "dark":
                expect(toggle).to_have_attribute("aria-label", "Switch to dark theme")
                toggle.click()
                expect(toggle).to_have_attribute("aria-label", "Switch to light theme")
            self.pick(pg, "Hero image", "Image")
            self.pick(pg, "Hero media placement", "Background")
            for fill in ("ffffff", "000000"):
                pg.locator(f"{HERO} .hero-media img").evaluate("(i, src) => { i.src = src; }", SOLID.format(fill))
                pg.wait_for_function(IMAGES_JS)
                pg.evaluate(SETTLE_JS)
                rects = pg.evaluate(TEXT_JS, HERO)
                pg.locator(f"{HERO} .hero-copy").evaluate("e => { e.style.visibility = 'hidden'; }")
                png = base64.b64encode(pg.locator(HERO).screenshot(animations="disabled")).decode()
                pg.locator(f"{HERO} .hero-copy").evaluate("e => { e.style.visibility = ''; }")
                worst = pg.evaluate(CONTRAST_JS, {"png": png, "rects": rects})
                for part, ratio in worst.items():
                    self.assertGreaterEqual(ratio, 4.5, f"{name} {theme} over #{fill}: {part} {worst}")

    @per_browser
    def test_the_new_pickers_are_44px_targets(self, name, br):
        pg = self.ready(br, 320)
        counts = {"Hero media placement": 6, "Hero image": 5, "Hero media order": 3, "Hero media frame": 2}
        for group, count in counts.items():
            sizes = pg.get_by_role("group", name=group).get_by_role("button").evaluate_all(
                "bs => bs.map(b => { const r = b.getBoundingClientRect(); return [r.width, r.height]; })")
            self.assertEqual(len(sizes), count, group)
            for w, h in sizes:
                self.assertGreaterEqual(min(w, h), 44, f"{name} {group}: {sizes}")


if __name__ == "__main__":
    unittest.main(verbosity=2)
