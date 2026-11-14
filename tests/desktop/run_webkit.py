"""Runs the curated interactive checks (checks.py) in the system webkit2gtk, the engine of the Linux desktop webview,
through its own WebDriver (WebKitWebDriver) and MiniBrowser. Exits non-zero if any check fails, and with a message
and a non-zero status if the driver, MiniBrowser or a display is missing: it never passes silently.

    python3 tests/desktop/run_webkit.py                  # every check
    python3 tests/desktop/run_webkit.py modal tabs       # only the checks whose names contain these words

The gallery is built and served as tests/browser/harness.py serves it (a release web build; GALLERY_URL reuses a
running server, ATELIER_UI_TARGET_DIR places the build). A small proxy in front of it adds one script to every HTML
page that records page errors, rejected promises and console.error in window.__errs, because WebKitWebDriver has no
log endpoint and no way to run a script before a page's own. The proxy also serves /__frame, a page holding the
gallery in an iframe of a given size: MiniBrowser's window cannot be made narrower than its toolbar (about 450px),
so the 390px checks use a 390px iframe, which is a viewport of its own.

Settings: ATELIER_WEBKITWEBDRIVER (the driver binary, default WebKitWebDriver on PATH), ATELIER_MINIBROWSER (default
/usr/lib/webkit2gtk-4.1/MiniBrowser), ATELIER_WEBKIT_SHOTS (where failure screenshots go; default a temp dir).
See docs/desktop-engines.md.
"""
import http.server, os, shutil, sys, tempfile, threading, time, traceback, urllib.error, urllib.parse, urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "browser"))
import webdriver

# Records what Playwright's pageerror would, plus console.error, from before the app's own scripts run.
ERROR_HOOK = b"""<script>window.__errs = [];
addEventListener('error', e => __errs.push('error: ' + (e.message || e.type)));
addEventListener('unhandledrejection', e => __errs.push('unhandled rejection: ' + e.reason));
(() => { const ce = console.error; console.error = function (...a) { __errs.push('console.error: ' + a.map(String).join(' ')); return ce.apply(this, a) } })();
</script>"""


def inject(html):
    """`html` with ERROR_HOOK as the first thing in its head."""
    i = html.find(b"<head>")
    if i < 0:
        return ERROR_HOOK + html
    i += len(b"<head>")
    return html[:i] + ERROR_HOOK + html[i:]


def preflight(env, which=shutil.which, exists=os.path.exists):
    """What is missing to run the checks, as messages; empty when everything is there."""
    problems = []
    driver = env.get("ATELIER_WEBKITWEBDRIVER") or "WebKitWebDriver"
    if not which(driver):
        problems.append(f"WebKitWebDriver not found ({driver}): install webkit2gtk-4.1 (it ships /usr/bin/WebKitWebDriver)"
                        " or set ATELIER_WEBKITWEBDRIVER")
    else:
        browser = env.get("ATELIER_MINIBROWSER") or webdriver.MINIBROWSER
        if not exists(browser):
            problems.append(f"MiniBrowser not found at {browser}: set ATELIER_MINIBROWSER to a WebKitGTK MiniBrowser")
    if not (env.get("DISPLAY") or env.get("WAYLAND_DISPLAY")):
        problems.append("no display: neither DISPLAY nor WAYLAND_DISPLAY is set (MiniBrowser needs one; try xvfb-run)")
    return problems


FRAME = """<!DOCTYPE html><html><head><style>html, body {{ margin: 0 }} iframe {{ border: 0; display: block }}</style></head>
<body><iframe id="frame" src="{src}" width="{w}" height="{h}"></iframe></body></html>"""


def proxy(upstream):
    """Serves `upstream` with ERROR_HOOK added to its HTML, and /__frame?path=&w=&h=; returns (server, url)."""
    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            parts = urllib.parse.urlsplit(self.path)
            if parts.path == "/__frame":
                q = dict(urllib.parse.parse_qsl(parts.query))
                body = FRAME.format(src=q.get("path", "/"), w=int(q.get("w", 390)), h=int(q.get("h", 780))).encode()
                return self.reply(200, "text/html", body)
            req = urllib.request.Request(upstream + self.path, headers={"Accept-Encoding": "identity"})
            try:
                with urllib.request.urlopen(req, timeout=60) as r:
                    status, kind, body = r.status, r.headers.get("Content-Type", ""), r.read()
            except urllib.error.HTTPError as e:
                status, kind, body = e.code, e.headers.get("Content-Type", ""), e.read()
            if kind.startswith("text/html"):
                body = inject(body)
            self.reply(status, kind, body)

        def reply(self, status, kind, body):
            self.send_response(status)
            self.send_header("Content-Type", kind)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *a):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{server.server_address[1]}"


def gallery():
    """The gallery's URL: GALLERY_URL, or a release build served the way the browser harness serves it."""
    if os.environ.get("GALLERY_URL"):
        return os.environ["GALLERY_URL"].rstrip("/")
    import harness   # tests/browser/harness.py; its build-and-serve needs no Playwright
    return harness._serve()


def main(argv):
    problems = preflight(os.environ)
    if problems:
        print("run_webkit: cannot run the WebKit checks:\n  " + "\n  ".join(problems), file=sys.stderr)
        return 2
    import checks
    chosen = [c for c in checks.CHECKS if not argv or any(w.lower() in c[0].lower() for w in argv)]
    if not chosen:
        print(f"run_webkit: no check matches {argv}; checks: {[c[0] for c in checks.CHECKS]}", file=sys.stderr)
        return 2
    shots = Path(os.environ.get("ATELIER_WEBKIT_SHOTS") or tempfile.mkdtemp(prefix="atelier-webkit-"))
    shots.mkdir(parents=True, exist_ok=True)
    print("building and serving the gallery ...", flush=True)
    server, base = proxy(gallery())
    caps = webdriver.webkitgtk(os.environ.get("ATELIER_MINIBROWSER") or webdriver.MINIBROWSER)
    results, version = [], None
    driver = webdriver.Driver([os.environ.get("ATELIER_WEBKITWEBDRIVER") or "WebKitWebDriver"])
    try:
        driver.start()
        for name, what, check in chosen:
            started = time.time()
            session = None
            try:
                session = webdriver.Session(driver.url, caps)   # a fresh browser per check
                if version is None:
                    version = (session.capabilities.get("browserVersion"), session.execute("return navigator.userAgent"))
                note = check(session, base) or ""
                results.append((name, what, "pass", note))
            except Exception as e:   # one failing check does not stop the others
                shot = ""
                if session is not None:
                    try:
                        shot = f" (screenshot {session.screenshot(str(shots / f'{name}.png'))})"
                    except Exception:
                        pass
                detail = "".join(traceback.format_exception_only(type(e), e)).strip()
                results.append((name, what, "FAIL", detail + shot))
            finally:
                if session is not None:
                    session.close()
            print(f"  {results[-1][2]:4}  {name}  ({time.time() - started:.1f}s)  {results[-1][3]}", flush=True)
    finally:
        driver.stop()
        server.shutdown()
    if version:
        print(f"\nengine: webkit2gtk {version[0]} via WebKitWebDriver; user agent: {version[1]}")
    print("\n| Check | What | Result | Notes |\n| --- | --- | --- | --- |")
    for name, what, result, note in results:
        print(f"| {name} | {what} | {result} | {note.replace('|', '/')} |")
    failed = [r[0] for r in results if r[2] != "pass"]
    print(f"\n{len(results) - len(failed)} passed, {len(failed)} failed" + (f": {', '.join(failed)}" if failed else ""))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
