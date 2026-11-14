"""Shared setup for the browser tests: build and serve the gallery, launch the browsers, run each test in every one.

The engines are Chromium and Firefox by default. ATELIER_BROWSERS picks them (comma-separated): add WebKit, the
engine of the macOS and Linux desktop webviews, with ATELIER_BROWSERS=chromium,firefox,webkit, or run one alone with
ATELIER_BROWSERS=webkit. A few tests drive one named engine (BROWSERS["chromium"] or BROWSERS["firefox"]) and need
it in the list. See docs/desktop-engines.md.

By default it builds a release gallery (`dx build --release --web`) and serves it with a fallback to
index.html, so deep links like /elements/kbd work. To reuse a running `dx serve`, set
GALLERY_URL=http://localhost:8080. Other settings: ATELIER_UI_TARGET_DIR (build output, outside the repo),
ATELIER_CHROME (a Chromium binary), ATELIER_FIREFOX (a Firefox binary), ATELIER_WEBKIT (a Playwright WebKit binary), and ATELIER_DEBUG_BUILD=1, which builds
and serves a debug gallery (`dx build --web`) instead, so the debug-only checks in Dioxus (such as the one that a
list does not mix keyed and unkeyed nodes) run: `ATELIER_DEBUG_BUILD=1 .venv/bin/python tests/browser/test_terminal.py`.

Each test module calls `start()` from its setUpModule and `stop()` from its tearDownModule. The build, server
and browsers start once per process, however many modules use them, and close once, when the process exits, so
`python -m unittest discover -s tests/browser` builds once.
"""
import atexit, functools, glob, http.server, os, subprocess, tempfile, threading, unittest
from pathlib import Path

try:
    from playwright.sync_api import sync_playwright
except ImportError:  # pragma: no cover
    sync_playwright = None

ROOT = Path(__file__).resolve().parents[2]
BROWSERS = {}
_state = {}


def _find(patterns):
    for pattern in patterns:
        found = sorted(glob.glob(os.path.expanduser(pattern)))
        if found:
            return found[-1]
    return None


def _serve():
    """Builds the gallery and serves it on a free port; returns its URL."""
    target = Path(os.environ.get("ATELIER_UI_TARGET_DIR", Path(tempfile.gettempdir()) / "atelier-ui-target"))
    debug = os.environ.get("ATELIER_DEBUG_BUILD") == "1"
    profile = "debug" if debug else "release"
    subprocess.run(["dx", "build", "--web"] + ([] if debug else ["--release"]), cwd=ROOT / "gallery", check=True,
                   env={**os.environ, "CARGO_TARGET_DIR": str(target)},
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    public = next(target.glob(f"dx/gallery/{profile}/web/public"))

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
    return f"http://127.0.0.1:{server.server_address[1]}"


def start():
    """Starts everything on the first call and returns the gallery URL; later calls reuse it."""
    if sync_playwright is None:
        raise unittest.SkipTest("playwright is not installed (pip install playwright)")
    if "url" in _state:
        return _state["url"]
    url = os.environ["GALLERY_URL"].rstrip("/") if os.environ.get("GALLERY_URL") else _serve()
    atexit.register(_close)
    pw = sync_playwright().start()
    _state["pw"] = pw
    for name in engines(os.environ.get("ATELIER_BROWSERS")):
        BROWSERS[name] = _launch(pw, name)
    _state["url"] = url
    return url


ENGINES = ("chromium", "firefox", "webkit")
DEFAULT_ENGINES = ["chromium", "firefox"]


def engines(value):
    """The engines to run, from ATELIER_BROWSERS (comma-separated, in order). Unset or empty: Chromium and Firefox.
    WebKit is opt-in because Playwright's WebKit build needs system libraries many Linux hosts lack."""
    names = [n.strip().lower() for n in (value or "").split(",") if n.strip()]
    unknown = [n for n in names if n not in ENGINES]
    if unknown:
        raise ValueError(f"ATELIER_BROWSERS: unknown engine(s) {unknown}; choose from {list(ENGINES)}")
    return list(dict.fromkeys(names)) or list(DEFAULT_ENGINES)


def _launch(pw, name):
    """Launches one engine. An engine asked for that cannot start fails the run rather than being skipped."""
    if name == "chromium":
        chrome = os.environ.get("ATELIER_CHROME") or _find(["~/.cache/ms-playwright/chromium-*/chrome-linux*/chrome"])
        # Real scrollbars: Playwright's default hides them, which hides the layout shift a modal can cause.
        kw = {"args": ["--no-sandbox"], "ignore_default_args": ["--hide-scrollbars"]}
        return pw.chromium.launch(executable_path=chrome, **kw) if chrome else pw.chromium.launch(**kw)
    binary = os.environ.get("ATELIER_FIREFOX" if name == "firefox" else "ATELIER_WEBKIT")
    kind = getattr(pw, name)
    return kind.launch(executable_path=binary) if binary else kind.launch()


def stop():
    """A module is done. Nothing closes yet, so the next module reuses the build; `_close` runs at exit."""


def _close():
    """Closes the browsers, Playwright and the server, once."""
    if _state.get("closed"):
        return
    _state["closed"] = True
    for b in BROWSERS.values():
        b.close()
    BROWSERS.clear()
    if "pw" in _state:
        _state.pop("pw").stop()
    if "server" in _state:
        _state.pop("server").shutdown()


def url():
    return _state["url"]


def per_browser(test):
    """Run a test method in every browser, reporting each as its own subtest: test(self, name, browser)."""
    @functools.wraps(test)
    def run(self):
        for name, browser in BROWSERS.items():
            with self.subTest(browser=name):
                test(self, name, browser)
    return run


# How the demo fits the screen: the furthest right edge of anything in it, the page's widths, and the shortest
# button a reader can reach (shown: not visibility hidden, display none or zero-sized).
FIT_JS = """() => { const fill = document.querySelector('.component-page-demo-fill');
  const right = Math.max(...[...fill.querySelectorAll('*')].map(e => e.getBoundingClientRect().right));
  const shown = b => { const r = b.getBoundingClientRect(); return getComputedStyle(b).visibility === 'visible' && r.width > 0 && r.height > 0 };
  const heights = [...fill.querySelectorAll('button')].filter(shown).map(b => b.getBoundingClientRect().height);
  return { right, width: document.documentElement.clientWidth, scroll: document.documentElement.scrollWidth, shortest: Math.min(...heights) } }"""


# A clipboard that keeps what is written to it in window.__copied (Firefox's driver cannot read the real one,
# Chromium's needs permissions granted before the page opens, and WebKit has no clipboard-read permission to grant).
CLIPBOARD_STUB = """Object.defineProperty(navigator, 'clipboard', { configurable: true, value: {
  writeText: text => { window.__copied = text; return Promise.resolve() }, readText: () => Promise.resolve(window.__copied || '') } })"""


class BrowserCase(unittest.TestCase):
    REDUCED = "no-preference"

    def assert_demo_fits(self, pg, where):
        """The page's demo is no wider than the screen and every button in it is a 44px target (a hair of
        sub-pixel rounding allowed)."""
        fit = pg.evaluate(FIT_JS)
        where = f"{where}: {fit}"
        self.assertLessEqual(fit["right"], fit["width"] + 0.5, where)
        self.assertLessEqual(fit["scroll"], fit["width"], where)
        self.assertGreaterEqual(fit["shortest"], 43.99, where)

    def open(self, browser, path, width=1280, height=900, reduced=None, touch=False, clipboard=False):
        """A new page at `path` in its own context (closed after the test), with page errors in `pg.errs`. `touch`
        makes it a phone: a touch screen, and a mobile viewport in Chromium only (Firefox's driver has no is_mobile,
        and WebKit's emulates iOS Safari's viewport, which no desktop webview uses, so both get a touch screen at
        the given size). `clipboard` installs CLIPBOARD_STUB before the page loads, so a test reads what was
        copied in any engine."""
        kw = {"has_touch": True, **({"is_mobile": True} if browser.browser_type.name == "chromium" else {})} if touch else {}
        ctx = browser.new_context(viewport={"width": width, "height": height}, reduced_motion=reduced or self.REDUCED, **kw)
        self.addCleanup(ctx.close)
        if clipboard:
            ctx.add_init_script(CLIPBOARD_STUB)
        pg = ctx.new_page()
        pg.errs = []
        pg.on("pageerror", lambda e: pg.errs.append(str(e)))
        pg.goto(url() + path)
        pg.wait_for_selector("main h1")
        return pg
