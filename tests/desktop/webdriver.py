"""A minimal W3C WebDriver client on the standard library, enough to drive the system WebKitWebDriver.

Selenium is not a dependency of this project, and the WebKitGTK driver speaks plain W3C WebDriver over HTTP, so a
few dozen lines of urllib cover what the desktop checks need: start the driver on a free port, open a session,
navigate, find and click elements, press keys (W3C actions), run scripts, resize the window, take screenshots,
and close. `Driver.stop` kills the driver's whole process group, so the browser it launched goes with it.

    with Driver() as drv:
        s = Session(drv.url, WEBKITGTK)
        try:
            s.get("http://127.0.0.1:8080/")
            s.click(s.find("button"))
            s.press("Escape")
        finally:
            s.close()
"""
import base64, json, os, signal, socket, subprocess, time, urllib.error, urllib.request

MINIBROWSER = "/usr/lib/webkit2gtk-4.1/MiniBrowser"
ELEMENT = "element-6066-11e4-a52e-4f735466cecf"   # the W3C key of an element reference
# Every request is to 127.0.0.1: no http_proxy from the environment may get in the way.
OPENER = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def webkitgtk(binary=MINIBROWSER, args=("--automation",)):
    """Capabilities for a WebKitGTK browser (MiniBrowser by default) started by WebKitWebDriver."""
    return {"browserName": os.path.basename(binary),
            "webkitgtk:browserOptions": {"binary": binary, "args": list(args)}}


# WebDriver's code points for the keys the checks press (W3C WebDriver, "Keyboard actions").
KEYS = {"Backspace": "\ue003", "Tab": "\ue004", "Enter": "\ue007", "Shift": "\ue008", "Control": "\ue009",
        "Alt": "\ue00a", "Escape": "\ue00c", "Space": " ", "PageUp": "\ue00e", "PageDown": "\ue00f",
        "End": "\ue010", "Home": "\ue011", "ArrowLeft": "\ue012", "ArrowUp": "\ue013", "ArrowRight": "\ue014",
        "ArrowDown": "\ue015", "Delete": "\ue017", "Meta": "\ue03d"}


def key(name):
    """The WebDriver value of a key: a named key, or a single character as itself."""
    if len(name) == 1:
        return name
    return KEYS[name]


def key_actions(*names):
    """One key chord as an actions payload: each key down in order, then up in reverse (Control, k is Ctrl+K)."""
    values = [key(n) for n in names]
    seq = [{"type": "keyDown", "value": v} for v in values] + [{"type": "keyUp", "value": v} for v in reversed(values)]
    return {"actions": [{"type": "key", "id": "keyboard", "actions": seq}]}


class WebDriverError(Exception):
    def __init__(self, error, message):
        super().__init__(f"{error}: {message}")
        self.error, self.message = error, message


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def request(url, method="GET", body=None, timeout=120):
    """One WebDriver call; returns its `value`, or raises WebDriverError with the driver's error code."""
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(url, data=data, method=method, headers={"Content-Type": "application/json"})
    try:
        with OPENER.open(req, timeout=timeout) as resp:
            return json.load(resp).get("value")
    except urllib.error.HTTPError as e:
        with e:
            value = (json.load(e) or {}).get("value") or {}
        raise WebDriverError(value.get("error", f"HTTP {e.code}"), value.get("message", "")) from None


def _stat(pid):
    """(parent pid, state) of a live process, or None."""
    try:
        with open(f"/proc/{pid}/stat") as f:
            fields = f.read().rsplit(")", 1)[1].split()
    except (FileNotFoundError, ProcessLookupError, IndexError):
        return None
    return int(fields[1]), fields[0]


def descendants(root):
    """Every live process below `root`, from /proc."""
    children = {}
    for entry in os.listdir("/proc"):
        if entry.isdigit():
            st = _stat(entry)
            if st:
                children.setdefault(st[0], []).append(int(entry))
    found, todo = [], [root]
    while todo:
        for child in children.get(todo.pop(), []):
            found.append(child)
            todo.append(child)
    return found


def alive(pid):
    st = _stat(pid)
    return st is not None and st[1] != "Z"


class Driver:
    """The driver process (WebKitWebDriver by default) on a free port, in its own process group. Stopping it kills
    the group and every process found below the driver, even one that left the group (a browser calling setsid)."""

    def __init__(self, argv=("WebKitWebDriver",), extra=()):
        self.argv, self.extra, self.proc = list(argv), list(extra), None
        self.spawned = set()   # every process seen below the driver, for `leftovers`
        self.port = free_port()
        self.url = f"http://127.0.0.1:{self.port}"

    def start(self, timeout=15):
        self.proc = subprocess.Popen(self.argv + [f"--port={self.port}"] + self.extra, start_new_session=True,
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        deadline = time.time() + timeout
        while time.time() < deadline:
            if self.proc.poll() is not None:
                raise RuntimeError(f"{self.argv[0]} exited with {self.proc.returncode} before it was ready")
            try:
                request(self.url + "/status", timeout=2)
                return self
            except (OSError, WebDriverError):
                time.sleep(0.1)
        self.stop()
        raise RuntimeError(f"{self.argv[0]} did not answer on port {self.port} within {timeout}s")

    def stop(self):
        """Kills the whole process group (the driver and any browser it started) and every process below the
        driver, then reaps the driver."""
        if self.proc is None:
            return
        self.spawned.update(descendants(self.proc.pid))
        for sig in (signal.SIGTERM, signal.SIGKILL):
            try:
                os.killpg(self.proc.pid, sig)
            except ProcessLookupError:
                break
            try:
                self.proc.wait(timeout=3)
            except subprocess.TimeoutExpired:
                continue
            try:   # the leader is gone; anything left in the group gets the same signal again
                os.killpg(self.proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            break
        for sig in (signal.SIGTERM, signal.SIGKILL):
            left = self.leftovers()
            for pid in left:
                try:
                    os.kill(pid, sig)
                except ProcessLookupError:
                    pass
            deadline = time.time() + 3
            while left and time.time() < deadline:
                left = [p for p in left if alive(p)]
                time.sleep(0.05)
        self.proc = None

    def note_children(self):
        """Records the processes below the driver now (call while a browser is open)."""
        if self.proc is not None:
            self.spawned.update(descendants(self.proc.pid))

    def leftovers(self):
        """The processes ever seen below the driver that are still alive."""
        return sorted(p for p in self.spawned if alive(p))

    def __enter__(self):
        return self.start()

    def __exit__(self, *exc):
        self.stop()


class Session:
    """One browser session. Elements are passed around as their W3C reference dicts."""

    def __init__(self, driver_url, capabilities):
        created = request(driver_url + "/session", "POST", {"capabilities": {"alwaysMatch": capabilities}})
        self.base = f"{driver_url}/session/{created['sessionId']}"
        self.capabilities = created.get("capabilities", {})

    def call(self, method, path, body=None, timeout=120):
        return request(self.base + path, method, body if body is not None or method != "POST" else {}, timeout)

    def get(self, url):
        self.call("POST", "/url", {"url": url})

    def execute(self, script, *args):
        """Runs `script` as a function body (use `return`); `arguments` holds args. Elements go in and out as refs."""
        return self.call("POST", "/execute/sync", {"script": script, "args": list(args)})

    def find(self, css):
        return self.call("POST", "/element", {"using": "css selector", "value": css})

    def find_all(self, css):
        return self.call("POST", "/elements", {"using": "css selector", "value": css})

    def click(self, element):
        """A real pointer click at the element's centre, after scrolling it into view."""
        if isinstance(element, str):
            element = self.find(element)
        self.call("POST", f"/element/{element[ELEMENT]}/click")

    def send_keys(self, element, text):
        if isinstance(element, str):
            element = self.find(element)
        self.call("POST", f"/element/{element[ELEMENT]}/value", {"text": text})

    def press(self, *names):
        """Presses one key chord on whatever has focus: press("Escape"), press("Control", "k")."""
        self.call("POST", "/actions", key_actions(*names))
        self.call("DELETE", "/actions")

    def type(self, text):
        """Types `text` one character at a time into whatever has focus."""
        for ch in text:
            self.press(ch)

    def mouse_click(self, x, y):
        """A pointer click at viewport coordinates."""
        pointer = {"type": "pointer", "id": "mouse", "parameters": {"pointerType": "mouse"}, "actions": [
            {"type": "pointerMove", "x": int(x), "y": int(y), "origin": "viewport", "duration": 0},
            {"type": "pointerDown", "button": 0}, {"type": "pointerUp", "button": 0}]}
        self.call("POST", "/actions", {"actions": [pointer]})
        self.call("DELETE", "/actions")

    def wait(self, script, *args, timeout=5.0, message=None):
        """Polls `script` (a function body returning truthy when done) until it holds; returns its value. `message`
        may be a function, called only on a timeout, so it describes the state then."""
        deadline, value = time.time() + timeout, None
        while True:
            value = self.execute(script, *args)
            if value:
                return value
            if time.time() > deadline:
                raise AssertionError((message() if callable(message) else message)
                                     or f"timed out after {timeout}s waiting for: {script}")
            time.sleep(0.05)

    def window(self, width, height):
        """Asks for an outer window size; returns the rect the window manager gave."""
        return self.call("POST", "/window/rect", {"width": width, "height": height})

    def screenshot(self, path):
        with open(path, "wb") as f:
            f.write(base64.b64decode(self.call("GET", "/screenshot")))
        return path

    def close(self):
        try:
            self.call("DELETE", "", timeout=5)
        except (OSError, WebDriverError):
            pass
