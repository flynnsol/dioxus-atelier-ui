"""Unit tests for the standard-library WebDriver client and the runner's plumbing. They need no browser: a fake
driver stands in for WebKitWebDriver. Run from the repo root:

    python3 tests/desktop/test_webdriver.py
"""
import http.server, json, os, subprocess, sys, tempfile, threading, time, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import webdriver
from pathlib import Path
import run_webkit

# A stand-in driver: answers /status (and refuses new sessions), starts a grandchild that sleeps in a session of its
# own (as a browser that calls setsid would, out of reach of the driver's process group), and writes both pids to a file.
FAKE_DRIVER = r"""#!/usr/bin/env python3
import http.server, json, os, subprocess, sys
port = int(sys.argv[1].split('=')[1])
child = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)'], start_new_session=True)
if len(sys.argv) > 2:
    open(sys.argv[2], 'w').write(f"{os.getpid()} {child.pid}")
class H(http.server.BaseHTTPRequestHandler):
    def reply(self, status, value):
        body = json.dumps({'value': value}).encode()
        self.send_response(status); self.send_header('Content-Length', str(len(body))); self.end_headers(); self.wfile.write(body)
    def do_GET(self):
        self.reply(200, {'ready': True})
    def do_POST(self):
        self.reply(500, {'error': 'session not created', 'message': 'no browser here'})
    def log_message(self, *a): pass
http.server.HTTPServer(('127.0.0.1', port), H).serve_forever()
"""


def alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    try:   # a zombie still answers kill(0); it has exited
        return Path(f"/proc/{pid}/stat").read_text().split(")")[-1].split()[0] != "Z"
    except FileNotFoundError:
        return False


class FakeSession(http.server.BaseHTTPRequestHandler):
    """Answers like a WebDriver session: execute echoes its arguments, an unknown element is an error."""
    seen = []

    def reply(self, status, value):
        body = json.dumps({"value": value}).encode()
        self.send_response(status)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])) or b"null")
        FakeSession.seen.append((self.path, body))
        if self.path == "/session":
            self.reply(200, {"sessionId": "s1", "capabilities": {"browserVersion": "9.9"}})
        elif self.path == "/session/s1/execute/sync":
            self.reply(200, body["args"])
        elif self.path == "/session/s1/element":
            self.reply(404, {"error": "no such element", "message": "nothing matches #nope"})
        else:
            self.reply(200, None)

    def log_message(self, *a):
        pass


class Keys(unittest.TestCase):
    def test_a_chord_presses_in_order_and_releases_in_reverse(self):
        acts = webdriver.key_actions("Control", "k")["actions"][0]
        self.assertEqual(acts["type"], "key")
        self.assertEqual([(a["type"], a["value"]) for a in acts["actions"]],
                         [("keyDown", "\ue009"), ("keyDown", "k"), ("keyUp", "k"), ("keyUp", "\ue009")])

    def test_named_keys_map_to_webdriver_code_points_and_an_unknown_name_is_an_error(self):
        self.assertEqual(webdriver.key("Escape"), "\ue00c")
        self.assertEqual(webdriver.key("ArrowDown"), "\ue015")
        self.assertEqual(webdriver.key("Space"), " ")
        with self.assertRaises(KeyError):
            webdriver.key("Hyper")


class Preflight(unittest.TestCase):
    def test_a_missing_driver_or_display_is_named(self):
        none = lambda _name: None
        problems = run_webkit.preflight({"DISPLAY": ":0"}, which=none)
        self.assertTrue(any("WebKitWebDriver" in p for p in problems), problems)
        problems = run_webkit.preflight({}, which=lambda _n: "/usr/bin/WebKitWebDriver", exists=lambda _p: True)
        self.assertTrue(any("DISPLAY" in p for p in problems), problems)

    def test_a_missing_minibrowser_is_named(self):
        problems = run_webkit.preflight({"WAYLAND_DISPLAY": "w"}, which=lambda _n: "/usr/bin/WebKitWebDriver", exists=lambda _p: False)
        self.assertTrue(any("MiniBrowser" in p for p in problems), problems)

    def test_the_runner_stops_with_a_message_and_a_failing_status_when_the_driver_is_missing(self):
        env = {**os.environ, "ATELIER_WEBKITWEBDRIVER": "/nonexistent/WebKitWebDriver"}
        run = subprocess.run([sys.executable, run_webkit.__file__], env=env, capture_output=True, text=True, timeout=60)
        self.assertEqual(run.returncode, 2, run.stderr)
        self.assertIn("WebKitWebDriver not found", run.stderr)

    def test_a_failed_build_is_a_missing_prerequisite(self):
        import harness
        def broken():
            raise subprocess.CalledProcessError(1, ["dx", "build"])
        old, harness._serve = harness._serve, broken
        self.addCleanup(setattr, harness, "_serve", old)
        os.environ.pop("GALLERY_URL", None)
        with self.assertRaises(run_webkit.Prerequisite) as caught:
            run_webkit.gallery()
        self.assertIn("dx build", str(caught.exception))
        def no_dx():
            raise FileNotFoundError(2, "No such file", "dx")
        harness._serve = no_dx
        with self.assertRaises(run_webkit.Prerequisite):
            run_webkit.gallery()

    def runner(self, driver):
        """main() with everything present but `driver` as the driver and a stand-in gallery; returns its status."""
        old = run_webkit.preflight, run_webkit.gallery, os.environ.get("ATELIER_WEBKITWEBDRIVER")
        run_webkit.preflight, run_webkit.gallery = (lambda env: []), (lambda: "http://127.0.0.1:9")
        os.environ["ATELIER_WEBKITWEBDRIVER"] = driver
        try:
            return run_webkit.main([])
        finally:
            run_webkit.preflight, run_webkit.gallery = old[0], old[1]
            if old[2] is None:
                os.environ.pop("ATELIER_WEBKITWEBDRIVER")
            else:
                os.environ["ATELIER_WEBKITWEBDRIVER"] = old[2]

    def test_a_driver_that_will_not_start_or_open_a_session_is_a_missing_prerequisite(self):
        self.assertEqual(self.runner("false"), 2, "a driver that exits at once")
        with tempfile.TemporaryDirectory() as d:
            fake = Path(d, "fake-driver")
            fake.write_text(FAKE_DRIVER)
            fake.chmod(0o755)
            self.assertEqual(self.runner(str(fake)), 2, "a driver that cannot open a session")

    def test_everything_present_is_no_problem(self):
        self.assertEqual(run_webkit.preflight({"DISPLAY": ":0"}, which=lambda _n: "/x", exists=lambda _p: True), [])


class Upstream(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = b"<html><head></head><body>app</body></html>"
        self.send_response(200); self.send_header("Content-Type", "text/html"); self.send_header("Content-Length", str(len(body)))
        self.end_headers(); self.wfile.write(body)

    def log_message(self, *a):
        pass


class Proxy(unittest.TestCase):
    def setUp(self):
        self.up = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Upstream)
        threading.Thread(target=self.up.serve_forever, daemon=True).start()
        self.addCleanup(self.up.server_close); self.addCleanup(self.up.shutdown)
        self.server, self.url = run_webkit.proxy(f"http://127.0.0.1:{self.up.server_address[1]}")
        self.addCleanup(self.server.server_close); self.addCleanup(self.server.shutdown)

    def get(self, target):
        import http.client
        c = http.client.HTTPConnection("127.0.0.1", self.server.server_address[1], timeout=10)
        self.addCleanup(c.close)
        c.request("GET", target)
        r = c.getresponse()
        return r.status, r.read()

    def test_pages_come_through_with_the_hook(self):
        status, body = self.get("/elements/kbd")
        self.assertEqual(status, 200)
        self.assertIn(b"__errs", body)

    def test_the_frame_escapes_its_path_and_refuses_bad_input(self):
        status, body = self.get('/__frame?path=/x%22%3E%3Cscript%3E&w=390&h=780')
        self.assertEqual(status, 200)
        self.assertNotIn(b'"><script>', body)
        self.assertIn(b"&quot;&gt;&lt;script&gt;", body)
        self.assertEqual(self.get("/__frame?path=//evil.example/&w=390")[0], 400, "a path must be on this server")
        self.assertEqual(self.get("/__frame?path=javascript:alert(1)")[0], 400)
        self.assertEqual(self.get("/__frame?path=/&w=wide")[0], 400, "a non-numeric width")
        self.assertEqual(self.get("http://elsewhere.example/")[0], 400, "an absolute target is not proxied")


class Inject(unittest.TestCase):
    def test_the_error_hook_goes_first_in_the_head(self):
        out = run_webkit.inject(b"<!DOCTYPE html><html><head><title>x</title></head></html>")
        self.assertTrue(out.startswith(b"<!DOCTYPE html><html><head><script>"), out[:60])
        self.assertIn(b"__errs", out)
        self.assertIn(b"<title>x</title>", out)


class Session(unittest.TestCase):
    def setUp(self):
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), FakeSession)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)
        self.url = f"http://127.0.0.1:{self.server.server_address[1]}"
        FakeSession.seen.clear()

    def test_a_session_sends_its_capabilities_and_runs_scripts(self):
        s = webdriver.Session(self.url, {"browserName": "MiniBrowser"})
        self.assertEqual(s.capabilities["browserVersion"], "9.9")
        self.assertEqual(FakeSession.seen[0][1], {"capabilities": {"alwaysMatch": {"browserName": "MiniBrowser"}}})
        self.assertEqual(s.execute("return arguments", 1, "a"), [1, "a"])

    def test_a_wait_describes_the_state_when_it_times_out_not_when_it_starts(self):
        s = webdriver.Session(self.url, {})
        calls = []
        with self.assertRaises(AssertionError) as caught:
            s.wait("return false", timeout=0.2, message=lambda: calls.append(1) or f"state after {len(calls)} look")
        self.assertEqual(calls, [1], "the message is worked out once, at the timeout")
        self.assertEqual(str(caught.exception), "state after 1 look")

    def test_an_http_proxy_in_the_environment_is_not_used(self):
        old = {k: os.environ.get(k) for k in ("http_proxy", "HTTP_PROXY", "no_proxy", "NO_PROXY")}
        os.environ.update(http_proxy="http://127.0.0.1:9", HTTP_PROXY="http://127.0.0.1:9")
        os.environ.pop("no_proxy", None); os.environ.pop("NO_PROXY", None)
        import urllib.request
        urllib.request._opener = None   # urlopen's default opener reads the proxies once and caches them
        try:
            self.assertEqual(webdriver.Session(self.url, {}).capabilities["browserVersion"], "9.9")
        finally:
            urllib.request._opener = None
            for k, v in old.items():
                os.environ.pop(k, None)
                if v is not None:
                    os.environ[k] = v

    def test_an_error_reply_raises_with_its_code(self):
        s = webdriver.Session(self.url, {})
        with self.assertRaises(webdriver.WebDriverError) as caught:
            s.find("#nope")
        self.assertEqual(caught.exception.error, "no such element")
        self.assertIn("#nope", str(caught.exception))


class Driver(unittest.TestCase):
    def test_stop_kills_the_driver_and_everything_it_started(self):
        with tempfile.TemporaryDirectory() as d:
            script, pids = os.path.join(d, "fake.py"), os.path.join(d, "pids")
            Path(script).write_text(FAKE_DRIVER)
            drv = webdriver.Driver([sys.executable, script], extra=[pids])
            drv.start()
            parent, child = map(int, Path(pids).read_text().split())
            self.assertTrue(alive(parent) and alive(child))
            drv.stop()
            deadline = time.time() + 5
            while (alive(parent) or alive(child)) and time.time() < deadline:
                time.sleep(0.05)
            self.assertFalse(alive(parent), "the driver is gone")
            self.assertFalse(alive(child), "what it started is gone")


if __name__ == "__main__":
    unittest.main()
