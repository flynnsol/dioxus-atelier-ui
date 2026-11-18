"""Browser test: the components sidebar keeps clear of the footer on short pages (DAU-154).

Same setup as test_widgets.py (see its docstring): builds a release gallery, or set GALLERY_URL. Run:

    .venv/bin/python tests/browser/test_layout_sidebar.py

The sidebar is a sticky column that scrolls inside itself. Its links below the fold are clipped, not gone, so a
footer under the sidebar column lined up with them and the layout guard in test_widgets.py saw them touch.
The footer now sits in the page column, under main, and the sidebar spans both rows.

The harness below (setUpModule, tearDownModule, per_browser) is a temporary copy of test_widgets.py's. Fold it
into tests/browser/harness.py once that lands (DAU-135).

Every context uses reduced_motion="reduce", which makes scroll-behavior auto, so scrollTo jumps at once and the
waits below only need the scroll position and a frame, not a fixed sleep.
"""
import functools, glob, http.server, os, subprocess, tempfile, threading, unittest
from pathlib import Path

try:
    from playwright.sync_api import sync_playwright
except ImportError:  # pragma: no cover
    sync_playwright = None

ROOT = Path(__file__).resolve().parents[2]
BROWSERS = {}
URL = None
_state = {}
GAP = 16  # px between the sidebar and the footer; the layout guard's minimum is 4
VIEWPORT_W, VIEWPORT_H = 1280, 900
TALL_H = 1600  # taller than the shortest component page plus the footer, so the sidebar column is the longer one


def _find(patterns):
    for pattern in patterns:
        found = sorted(glob.glob(os.path.expanduser(pattern)))
        if found:
            return found[-1]
    return None


def setUpModule():
    global URL
    if sync_playwright is None:
        raise unittest.SkipTest("playwright is not installed (pip install playwright)")
    if os.environ.get("GALLERY_URL"):
        URL = os.environ["GALLERY_URL"].rstrip("/")
    else:
        target = Path(os.environ.get("ATELIER_UI_TARGET_DIR", Path(tempfile.gettempdir()) / "atelier-ui-target"))
        subprocess.run(["dx", "build", "--release", "--web"], cwd=ROOT / "gallery", check=True,
                       env={**os.environ, "CARGO_TARGET_DIR": str(target)},
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        public = next(target.glob("dx/gallery/release/web/public"))

        class SpaHandler(http.server.SimpleHTTPRequestHandler):
            def __init__(self, *a, **k):
                super().__init__(*a, directory=str(public), **k)

            def send_head(self):  # unknown paths without an extension are client-side routes
                path = self.translate_path(self.path)
                if not os.path.exists(path) and "." not in os.path.basename(self.path):
                    self.path = "/index.html"
                return super().send_head()

            def log_message(self, *a):
                pass

        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), SpaHandler)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        _state["server"] = server
        URL = f"http://127.0.0.1:{server.server_address[1]}"
    pw = sync_playwright().start()
    _state["pw"] = pw
    chrome = os.environ.get("ATELIER_CHROME") or _find(["~/.cache/ms-playwright/chromium-*/chrome-linux*/chrome"])
    kw = {"args": ["--no-sandbox"], "ignore_default_args": ["--hide-scrollbars"]}
    BROWSERS["chromium"] = pw.chromium.launch(executable_path=chrome, **kw) if chrome else pw.chromium.launch(**kw)
    firefox = os.environ.get("ATELIER_FIREFOX")
    BROWSERS["firefox"] = pw.firefox.launch(executable_path=firefox) if firefox else pw.firefox.launch()


def tearDownModule():
    for b in BROWSERS.values():
        b.close()
    if "pw" in _state:
        _state["pw"].stop()
    if "server" in _state:
        _state["server"].shutdown()


def per_browser(test):
    @functools.wraps(test)
    def run(self):
        for name, browser in BROWSERS.items():
            with self.subTest(browser=name):
                test(self, name, browser)
    return run


# Short component pages, and the two where the layout guard failed (/foundations in Chromium, /elements in Firefox).
PAGES = ["/elements/kbd", "/elements/separator", "/widgets/modal", "/foundations/theme-provider", "/foundations", "/elements"]
# The shortest component page (measured), and pages without a sidebar: Home and not-found.
SHORTEST = "/hover/arrow"
PLAIN_PAGES = ["/", "/nope"]

# Resolves after fonts and two frames, so layout has settled.
SETTLE_JS = "() => document.fonts.ready.then(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))))"

# Every sidebar link (clipped or not) and the sidebar box against every footer box: where they share columns,
# how far apart they are. The layout guard measures clipped links too, so this does as well.
CLEARANCE_JS = """() => {
  const side = document.querySelector('#sidebar'), foot = document.querySelector('footer.footer');
  const ov = (a, b) => Math.min(a.right, b.right) - Math.max(a.left, b.left);
  const boxes = [side, ...side.querySelectorAll('#sidebar .sidebar-nav-item')];
  const feet = [foot, ...foot.querySelectorAll('p, a')];
  const out = [];
  for (const e of boxes) for (const f of feet) {
    const A = e.getBoundingClientRect(), B = f.getBoundingClientRect();
    if (ov(A, B) <= 0) continue;
    const gap = Math.max(B.top - A.bottom, A.top - B.bottom);
    if (gap < %d) out.push(gap.toFixed(1) + 'px: ' + (e.textContent.trim().slice(0, 14) || e.className) + ' / ' + f.tagName.toLowerCase() + '.' + f.className);
  }
  return [...new Set(out)];
}""" % GAP

STICKY_JS = """() => {
  const s = document.querySelector('#sidebar'), h = document.querySelector('header.nav'), S = s.getBoundingClientRect();
  return { pos: getComputedStyle(s).position, top: S.top, bottom: S.bottom, header: h.getBoundingClientRect().bottom,
           over: getComputedStyle(s).overflowY, scrolls: s.scrollHeight > s.clientHeight, vh: innerHeight };
}"""

LINK_GAP_JS = """() => {
  const gaps = [...document.querySelectorAll('#sidebar .sidebar-nav-list')].flatMap(u => {
    const links = [...u.querySelectorAll('#sidebar .sidebar-nav-item')].map(a => a.getBoundingClientRect());
    return links.slice(1).map((r, i) => r.top - links[i].bottom);
  });
  return Math.min(...gaps);
}"""

# Links (and their text) that reach past the sidebar's content box, and whether the sidebar scrolls sideways.
WIDTH_JS = """() => {
  const s = document.querySelector('#sidebar'), S = s.getBoundingClientRect(), cs = getComputedStyle(s), r = document.createRange();
  const right = S.right - parseFloat(cs.borderRightWidth) - parseFloat(cs.paddingRight) + 0.5;
  const out = [...s.querySelectorAll('#sidebar .sidebar-nav-item')].filter(a => { r.selectNodeContents(a);
    return a.getBoundingClientRect().right > right || r.getBoundingClientRect().right > right; }).map(a => a.textContent.trim());
  return { out, sw: s.scrollWidth, cw: s.clientWidth };
}"""

# Page-coordinate boxes of the shell parts. The sidebar is null on pages without one.
SHELL_JS = """() => {
  const box = sel => { const e = document.querySelector(sel); if (!e) return null;
    const r = e.getBoundingClientRect(); return { top: r.top + scrollY, bottom: r.bottom + scrollY, left: r.left, right: r.right, width: r.width }; };
  return { body: box('.shell-body'), main: box('.shell-body > main'), footer: box('footer.footer'), sidebar: box('#sidebar'),
           doc: document.documentElement.scrollHeight, vw: document.documentElement.clientWidth };
}"""

PHONE_JS = """() => {
  const s = document.querySelector('#sidebar'), m = document.querySelector('main'), f = document.querySelector('footer.footer');
  return { pos: getComputedStyle(s).position, toggle: getComputedStyle(document.getElementById('sidebar-toggle')).display,
           panel: getComputedStyle(document.getElementById('sidebar-panel')).display,
           order: s.getBoundingClientRect().bottom <= m.getBoundingClientRect().top + 1 && m.getBoundingClientRect().bottom <= f.getBoundingClientRect().top + 1,
           width: f.getBoundingClientRect().width, vw: document.documentElement.clientWidth };
}"""


class SidebarAndFooter(unittest.TestCase):
    def open(self, browser, path, width=VIEWPORT_W, height=VIEWPORT_H):
        ctx = browser.new_context(viewport={"width": width, "height": height}, reduced_motion="reduce")
        self.addCleanup(ctx.close)
        pg = ctx.new_page()
        pg.goto(URL + path)
        pg.wait_for_selector("main h1")
        pg.wait_for_selector("footer.footer")
        pg.evaluate(SETTLE_JS)
        return pg

    def scroll(self, pg, y, sidebar_end=False):
        """Scroll the page to y (clamped), optionally the sidebar to its end, then wait for that and a frame."""
        pg.evaluate("([y, side]) => { scrollTo(0, y); if (side) document.querySelector('#sidebar').scrollTop = 1e6; }", [y, sidebar_end])
        pg.wait_for_function("y => Math.abs(scrollY - Math.min(y, document.documentElement.scrollHeight - innerHeight)) < 1", arg=y)
        pg.evaluate(SETTLE_JS)

    @per_browser
    def test_the_sidebar_never_comes_within_16px_of_the_footer(self, name, br):
        for path in PAGES:
            pg = self.open(br, path)
            for where, y, side in (("top", 0, False), ("page end", 10 ** 6, False), ("page and sidebar end", 10 ** 6, True)):
                self.scroll(pg, y, side)
                self.assertEqual(pg.evaluate(CLEARANCE_JS), [], f"{name} {path} at {where}")
                got = pg.evaluate(SHELL_JS)
                self.assertGreaterEqual(got["footer"]["left"], got["sidebar"]["right"] - 0.5, f"{name} {path}: the footer is beside the sidebar column, not under it {got}")

    @per_browser
    def test_the_sidebar_sticks_below_the_header_and_scrolls_inside_itself(self, name, br):
        for path in PAGES:
            pg = self.open(br, path)
            for y in (200, 10 ** 6):
                self.scroll(pg, y)
                got = pg.evaluate(STICKY_JS)
                self.assertEqual(got["pos"], "sticky", f"{name} {path}")
                # --sidebar-top is the header's 65px, border included; 2px allows sub-pixel rounding of the page
                # end. At the page end it used to be pushed up to -100px.
                self.assertAlmostEqual(got["top"], got["header"], delta=2, msg=f"{name} {path} at {y}: {got}")
                self.assertTrue(got["over"] == "auto" and got["scrolls"], f"{name} {path}: {got}")
                self.assertLessEqual(got["bottom"], got["vh"] + 1, f"{name} {path}: the sidebar runs past the viewport {got}")

    @per_browser
    def test_the_footer_ends_the_page_column_even_when_the_sidebar_is_longer(self, name, br):
        # With the sidebar spanning both rows, its extra height must not be shared with the footer row: the footer
        # would float with blank space under it.
        for path, height in ((SHORTEST, VIEWPORT_H), (SHORTEST, TALL_H), ("/elements/kbd", TALL_H)):
            got = self.open(br, path, height=height).evaluate(SHELL_JS)
            where = f"{name} {path} at {VIEWPORT_W}x{height}: {got}"
            self.assertAlmostEqual(got["footer"]["bottom"], got["body"]["bottom"], delta=1, msg=where)
            self.assertAlmostEqual(got["footer"]["bottom"], got["doc"], delta=1, msg=where)
            self.assertLessEqual(got["sidebar"]["bottom"], got["footer"]["bottom"] + 1, where)
            self.assertGreaterEqual(got["footer"]["top"], got["main"]["bottom"] - 1, where)

    @per_browser
    def test_every_sidebar_link_stays_inside_the_sidebar_column(self, name, br):
        # DAU-188: an unbreakable name (DropdownMenuCheckboxItem) widened its list's grid track past the 16rem
        # column, so every link in that list ran under the page column and lined up with the footer.
        got = self.open(br, "/elements/kbd").evaluate(WIDTH_JS)
        self.assertEqual(got["out"], [], f"{name}: {got}")
        self.assertLessEqual(got["sw"], got["cw"], f"{name}: the sidebar scrolls sideways {got}")

    @per_browser
    def test_sidebar_links_clear_the_layout_guards_4px_with_room_for_rounding(self, name, br):
        # A 4px list gap measured 3.99997px in Firefox, which the layout guard counts as touching.
        self.assertGreaterEqual(self.open(br, "/elements/kbd").evaluate(LINK_GAP_JS), 6, name)

    @per_browser
    def test_without_a_sidebar_the_footer_spans_the_shell_below_the_page(self, name, br):
        for width, height in ((VIEWPORT_W, VIEWPORT_H), (390, 780)):
            for path in PLAIN_PAGES:
                got = self.open(br, path, width, height).evaluate(SHELL_JS)
                where = f"{name} {path} at {width}px: {got}"
                self.assertIsNone(got["sidebar"], where)
                self.assertAlmostEqual(got["footer"]["width"], got["body"]["width"], delta=1, msg=where)
                self.assertAlmostEqual(got["footer"]["width"], got["vw"], delta=1, msg=where)
                self.assertGreaterEqual(got["footer"]["top"], got["main"]["bottom"] - 1, where)

    @per_browser
    def test_on_a_phone_the_menu_and_footer_order_are_unchanged(self, name, br):
        got = self.open(br, "/elements/kbd", width=390, height=780).evaluate(PHONE_JS)
        # The library's toggle is inline-flex, blockified to flex as an item of the .sidebar-nav grid.
        self.assertEqual((got["pos"], got["toggle"], got["panel"]), ("static", "flex", "none"), f"{name}: {got}")
        self.assertTrue(got["order"], f"{name}: sidebar, then page, then footer: {got}")
        self.assertAlmostEqual(got["width"], got["vw"], delta=1, msg=f"{name}: the footer spans the phone width {got}")


if __name__ == "__main__":
    unittest.main(verbosity=2)
