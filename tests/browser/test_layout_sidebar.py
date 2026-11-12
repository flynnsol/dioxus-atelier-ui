"""Browser test: the components sidebar keeps clear of the footer on short pages (DAU-154).

Same setup as test_widgets.py (see its docstring): builds a release gallery, or set GALLERY_URL. Run:

    .venv/bin/python tests/browser/test_layout_sidebar.py

The sidebar is a sticky column that scrolls inside itself. Its links below the fold are clipped, not gone, so a
footer under the sidebar column lined up with them and the layout guard in test_widgets.py saw them touch.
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

# Every sidebar link (clipped or not) and the sidebar box against every footer box: where they share columns,
# how far apart they are. The layout guard measures clipped links too, so this does as well.
CLEARANCE_JS = """() => {
  const side = document.querySelector('.sidebar'), foot = document.querySelector('footer.footer');
  const ov = (a, b) => Math.min(a.right, b.right) - Math.max(a.left, b.left);
  const boxes = [side, ...side.querySelectorAll('.sidebar-link')];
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


class SidebarAndFooter(unittest.TestCase):
    def open(self, browser, path, width=1280, height=900):
        ctx = browser.new_context(viewport={"width": width, "height": height}, reduced_motion="reduce")
        self.addCleanup(ctx.close)
        pg = ctx.new_page()
        pg.goto(URL + path)
        pg.wait_for_selector("main h1")
        pg.wait_for_timeout(900)
        return pg

    @per_browser
    def test_the_sidebar_never_comes_within_16px_of_the_footer(self, name, br):
        for path in PAGES:
            pg = self.open(br, path)
            for where, js in (("top", "scrollTo(0, 0)"), ("page end", "scrollTo(0, 1e6)"),
                              ("page and sidebar end", "scrollTo(0, 1e6); document.querySelector('.sidebar').scrollTop = 1e6")):
                pg.evaluate(js); pg.wait_for_timeout(150)
                self.assertEqual(pg.evaluate(CLEARANCE_JS), [], f"{name} {path} at {where}")

    @per_browser
    def test_the_sidebar_sticks_below_the_header_and_scrolls_inside_itself(self, name, br):
        for path in PAGES:
            pg = self.open(br, path)
            for js in ("scrollTo(0, 200)", "scrollTo(0, 1e6)"):
                pg.evaluate(js); pg.wait_for_timeout(150)
                got = pg.evaluate("""() => { const s = document.querySelector('.sidebar'), h = document.querySelector('header.nav');
                  return { pos: getComputedStyle(s).position, top: s.getBoundingClientRect().top, header: h.getBoundingClientRect().bottom,
                           over: getComputedStyle(s).overflowY, scrolls: s.scrollHeight > s.clientHeight, bottom: s.getBoundingClientRect().bottom } }""")
                self.assertEqual(got["pos"], "sticky", f"{name} {path}")
                # --sidebar-top is 64px and the header's bottom edge is at 65px (its 1px border), plus sub-pixel
                # rounding of the page end: within 2px. It used to be pushed 165px up under the header at the end.
                self.assertAlmostEqual(got["top"], got["header"], delta=2, msg=f"{name} {path} {js}: {got}")
                self.assertTrue(got["over"] == "auto" and got["scrolls"], f"{name} {path}: {got}")
                self.assertLessEqual(got["bottom"], 900 + 1, f"{name} {path}: the sidebar runs past the viewport {got}")

    @per_browser
    def test_sidebar_links_clear_the_layout_guards_4px_with_room_for_rounding(self, name, br):
        # A 4px list gap measured 3.99px in Firefox, which the layout guard counts as touching.
        pg = self.open(br, "/elements/kbd")
        gaps = pg.evaluate("""() => { const l = [...document.querySelectorAll('.sidebar-list')].flatMap(u => [...u.querySelectorAll('.sidebar-link')].map((a, i, all) =>
            i ? a.getBoundingClientRect().top - all[i - 1].getBoundingClientRect().bottom : null).filter(g => g !== null)); return Math.min(...l) }""")
        self.assertGreaterEqual(gaps, 6, name)

    @per_browser
    def test_on_a_phone_the_menu_and_footer_order_are_unchanged(self, name, br):
        pg = self.open(br, "/elements/kbd", width=390, height=780)
        got = pg.evaluate("""() => { const s = document.querySelector('.sidebar'), m = document.querySelector('main'), f = document.querySelector('footer.footer');
          return { pos: getComputedStyle(s).position, toggle: getComputedStyle(document.getElementById('sidebar-toggle')).display,
                   panel: getComputedStyle(document.getElementById('sidebar-panel')).display,
                   order: s.getBoundingClientRect().bottom <= m.getBoundingClientRect().top + 1 && m.getBoundingClientRect().bottom <= f.getBoundingClientRect().top + 1,
                   width: f.getBoundingClientRect().width, vw: document.documentElement.clientWidth } }""")
        self.assertEqual((got["pos"], got["toggle"], got["panel"]), ("static", "inline-flex", "none"), f"{name}: {got}")
        self.assertTrue(got["order"], f"{name}: sidebar, then page, then footer: {got}")
        self.assertAlmostEqual(got["width"], got["vw"], delta=1, msg=f"{name}: the footer spans the phone width {got}")


if __name__ == "__main__":
    unittest.main(verbosity=2)
