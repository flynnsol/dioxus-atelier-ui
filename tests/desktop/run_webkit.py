"""Runs the curated interactive checks (checks.py) in the system webkit2gtk, the engine of the Linux desktop webview,
through its own WebDriver (WebKitWebDriver) and MiniBrowser. Exits 0 when every check passes, 1 when any check fails
(or a browser process outlives the run), and 2 with a message when a prerequisite is missing: the driver, MiniBrowser,
a display, the gallery build, a driver that starts, or a first browser session. It never passes silently.

    python3 tests/desktop/run_webkit.py                  # every check
    python3 tests/desktop/run_webkit.py modal tabs       # only the checks whose names contain these words

The gallery is built and served as tests/browser/harness.py serves it (a release web build; GALLERY_URL reuses a
running server, ATELIER_UI_TARGET_DIR places the build). A small proxy in front of it adds one script to every HTML
page that records page errors, rejected promises and console.error in window.__errs, because WebKitWebDriver has no
log endpoint and no way to run a script before a page's own. The proxy also serves /__frame, a page holding the
gallery in an iframe of a given size: MiniBrowser's window cannot be made narrower than its toolbar (about 450px),
so the 390px checks use a 390px iframe, which is a viewport of its own.

Settings: ATELIER_WEBKITWEBDRIVER (the driver binary, default WebKitWebDriver on PATH), ATELIER_MINIBROWSER (default
/usr/lib/webkit2gtk-4.1/MiniBrowser), ATELIER_WEBKIT_SHOTS (where failure screenshots go; default a temp dir, made
on the first failure). See docs/desktop-engines.md.
"""
import html, http.server, os, shutil, subprocess, sys, tempfile, threading, time, traceback, urllib.error, urllib.parse
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "browser"))
import webdriver


class Prerequisite(Exception):
    """Something the checks need is missing or broken: the run stops with status 2, never as a check failure."""


# Records what Playwright's pageerror would, plus console.error, from before the app's own scripts run.
ERROR_HOOK = b"""<script>window.__errs = [];
addEventListener('error', e => __errs.push('error: ' + (e.message || e.type)));
addEventListener('unhandledrejection', e => __errs.push('unhandled rejection: ' + e.reason));
(() => { const ce = console.error; console.error = function (...a) { __errs.push('console.error: ' + a.map(String).join(' ')); return ce.apply(this, a) } })();
</script>"""


def inject(page):
    """`page` (HTML bytes) with ERROR_HOOK as the first thing in its head."""
    i = page.find(b"<head>")
    if i < 0:
        return ERROR_HOOK + page
    i += len(b"<head>")
    return page[:i] + ERROR_HOOK + page[i:]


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


def local(path):
    """Whether `path` is a path on this server (not a scheme, a host or a protocol-relative URL)."""
    return path.startswith("/") and not path.startswith("//")


def frame(query):
    """The /__frame page for a query (path, w, h), or None if the path is not local or a size is not a number."""
    q = dict(urllib.parse.parse_qsl(query))
    path, w, h = q.get("path", "/"), q.get("w", "390"), q.get("h", "780")
    if not local(path) or not (w.isdigit() and h.isdigit()):
        return None
    return FRAME.format(src=html.escape(path), w=int(w), h=int(h)).encode()


def proxy(upstream):
    """Serves `upstream` with ERROR_HOOK added to its HTML, and /__frame?path=&w=&h=; returns (server, url). A request
    target that is not a local path, or a bad frame query, gets 400."""
    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            if not local(self.path):
                return self.reply(400, "text/plain", b"only paths on this server")
            parts = urllib.parse.urlsplit(self.path)
            if parts.path == "/__frame":
                body = frame(parts.query)
                return self.reply(200, "text/html", body) if body else self.reply(400, "text/plain", b"bad frame query")
            req = urllib.request.Request(upstream + self.path, headers={"Accept-Encoding": "identity"})
            try:
                with webdriver.OPENER.open(req, timeout=60) as r:
                    status, kind, body = r.status, r.headers.get("Content-Type", ""), r.read()
            except urllib.error.HTTPError as e:
                status, kind, body = e.code, e.headers.get("Content-Type", ""), e.read()
            except OSError as e:
                status, kind, body = 502, "text/plain", f"upstream: {e}".encode()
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
    """The gallery's URL: GALLERY_URL, or a release build served the way the browser harness serves it. A build that
    cannot run or fails is a Prerequisite."""
    if os.environ.get("GALLERY_URL"):
        return os.environ["GALLERY_URL"].rstrip("/")
    import harness   # tests/browser/harness.py; its build-and-serve needs no Playwright
    try:
        return harness._serve()
    except FileNotFoundError as e:
        raise Prerequisite(f"cannot build the gallery: {e.filename or e} not found (install the Dioxus CLI, dx)") from None
    except subprocess.CalledProcessError as e:
        raise Prerequisite(f"the gallery build failed: {' '.join(map(str, e.cmd))} exited with {e.returncode}") from None
    except StopIteration:
        raise Prerequisite("the gallery build left no web/public directory under ATELIER_UI_TARGET_DIR") from None


def stray_browsers():
    """MiniBrowser processes in automation mode that are still running (this run's, or another's)."""
    found = []
    for entry in os.listdir("/proc"):
        if not entry.isdigit():
            continue
        try:
            with open(f"/proc/{entry}/cmdline", "rb") as f:
                argv = f.read().split(b"\0")
        except OSError:
            continue
        if argv[0].endswith(b"MiniBrowser") and b"--automation" in argv and webdriver.alive(int(entry)):
            found.append(int(entry))
    return found


def fail(message):
    print(f"run_webkit: cannot run the WebKit checks:\n  {message}", file=sys.stderr)
    return 2


def run(driver, chosen, base, shots):
    """Runs each check in a fresh session; returns (results, version). Raises Prerequisite if no session opens."""
    caps = webdriver.webkitgtk(os.environ.get("ATELIER_MINIBROWSER") or webdriver.MINIBROWSER)
    results, version = [], None
    for name, what, check in chosen:
        started, session = time.time(), None
        try:
            try:
                session = webdriver.Session(driver.url, caps)   # a fresh browser per check
            except (OSError, webdriver.WebDriverError) as e:
                if version is None:   # no browser has opened yet: the engine cannot run here
                    raise Prerequisite(f"WebKitWebDriver could not open a MiniBrowser session: {e}") from None
                raise
            driver.note_children()
            if version is None:
                version = (session.capabilities.get("browserVersion"), session.execute("return navigator.userAgent"))
            results.append((name, what, "pass", check(session, base) or ""))
        except Prerequisite:
            raise
        except Exception as e:   # one failing check does not stop the others
            shot = ""
            if session is not None:
                try:
                    shots.mkdir(parents=True, exist_ok=True)
                    shot = f" (screenshot {session.screenshot(str(shots / f'{name}.png'))})"
                except Exception:
                    pass
            results.append((name, what, "FAIL", "".join(traceback.format_exception_only(type(e), e)).strip() + shot))
        finally:
            if session is not None:
                driver.note_children()
                session.close()
        print(f"  {results[-1][2]:4}  {name}  ({time.time() - started:.1f}s)  {results[-1][3]}", flush=True)
    return results, version


def main(argv):
    problems = preflight(os.environ)
    if problems:
        return fail("\n  ".join(problems))
    import checks
    chosen = [c for c in checks.CHECKS if not argv or any(w.lower() in c[0].lower() for w in argv)]
    if not chosen:
        return fail(f"no check matches {argv}; checks: {[c[0] for c in checks.CHECKS]}")
    shots = Path(os.environ.get("ATELIER_WEBKIT_SHOTS") or Path(tempfile.gettempdir()) / f"atelier-webkit-{os.getpid()}")
    print("building and serving the gallery ...", flush=True)
    try:
        server, base = proxy(gallery())
    except Prerequisite as e:
        return fail(str(e))
    driver = webdriver.Driver([os.environ.get("ATELIER_WEBKITWEBDRIVER") or "WebKitWebDriver"])
    try:
        driver.start()
        results, version = run(driver, chosen, base, shots)
    except (OSError, RuntimeError) as e:
        return fail(f"WebKitWebDriver did not start: {e}")
    except Prerequisite as e:
        return fail(str(e))
    finally:
        driver.stop()
        server.shutdown()
        server.server_close()
    left = sorted(set(driver.leftovers()) | set(stray_browsers()))
    if left:
        results.append(("teardown", "no browser process outlives the run", "FAIL", f"still running: {left}"))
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
