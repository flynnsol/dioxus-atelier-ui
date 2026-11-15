"""The interactive checks run_webkit.py runs in the system webkit2gtk. Each is ported from a browser suite (named in
its docstring) to plain WebDriver: a real pointer click, W3C key actions on the focused element, and scripts for
the state. Each takes a fresh Session and the gallery's URL, raises AssertionError on a failure, and may return a
note for the status table. Each also checks that the page logged no errors (window.__errs, from the runner's proxy).

Every wait polls: `until` for a state that should arrive (its failure message is worked out at the timeout, so it
shows the state then), `steady` for one that should hold (it must stay true for a short window).
"""
import json, os, tempfile, time

# Like harness.CLIPBOARD_STUB: a clipboard that keeps what is written in window.__copied. Installed before any copy, so
# the checks never touch the user's real clipboard.
CLIPBOARD_STUB = """Object.defineProperty(navigator, 'clipboard', { configurable: true, value: {
  writeText: text => { window.__copied = text; return Promise.resolve() }, readText: () => Promise.resolve(window.__copied || '') } })"""
# Like test_copy_button.REFUSE: both ways to copy refuse.
CLIPBOARD_REFUSE = """Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: () => Promise.reject(new Error('no')) } });
document.execCommand = () => false"""

def quiet(doc="document", win="window"):
    """A script true once the document `doc` (in window `win`) has gone 250ms without a DOM change; a MutationObserver
    installed on the first call keeps the time of the last one."""
    return f"""const doc = {doc}, win = {win};
  if (!win.__quiet) {{ win.__quiet = {{ last: performance.now() }};
    new MutationObserver(() => {{ win.__quiet.last = performance.now() }}).observe(doc, {{ subtree: true, childList: true, attributes: true, characterData: true }}) }}
  return performance.now() - win.__quiet.last > 250"""


def check(cond, message):
    if not cond:
        raise AssertionError(message)


def equal(got, want, message):
    if got != want:
        raise AssertionError(f"{message}: got {got!r}, want {want!r}")


def open_page(s, base, path, width=1280, height=900, ready=None):
    """Sizes the window, loads `path`, waits for the page heading (and `ready`, a script, if given), then for the
    app to go quiet (its listeners are attached by then)."""
    s.window(width, height)
    s.get(base + path)
    s.wait("return !!document.querySelector('main h1')", timeout=20, message=f"{path} did not render its heading")
    if ready:
        s.wait(ready, timeout=10, message=f"{path} not ready: {ready}")
    s.wait(quiet(), timeout=10, message=f"{path} kept changing for 10s")


def errors(s):
    """No page errors, rejected promises or console.error since the page loaded."""
    equal(s.execute("return window.__errs"), [], "page errors")


def focus(s, css):
    s.execute("document.querySelector(arguments[0]).focus()", css)


def active(s):
    """The focused element's id (or its aria-label, or its tag)."""
    return s.execute("const a = document.activeElement; return a.id || a.getAttribute('aria-label') || a.tagName")


def attr(s, css, name):
    return s.execute("const e = document.querySelector(arguments[0]); return e && e.getAttribute(arguments[1])", css, name)


def text(s, css):
    return s.execute("const e = document.querySelector(arguments[0]); return e && e.textContent.trim()", css)


def until(s, script, *args, message, timeout=3.0):
    """Polls `script` until it is truthy. `message` may be a function, called only on a timeout."""
    return s.wait(script, *args, timeout=timeout, message=message)


def steady(s, script, *args, message, ms=400):
    """`script` is truthy now and stays so for `ms` (for something that must not happen, such as closing)."""
    deadline = time.time() + ms / 1000
    while True:
        if not s.execute(script, *args):
            raise AssertionError(message() if callable(message) else message)
        if time.time() > deadline:
            return
        time.sleep(0.05)


def until_equal(s, script, want, why, *args):
    """Polls `script` until it returns `want`; on a timeout says what it returned last."""
    until(s, f"return JSON.stringify((() => {{ {script} }})()) === arguments[arguments.length - 1]", *args,
          json.dumps(want, separators=(",", ":")),
          message=lambda: f"{why}: got {s.execute(script, *args)!r}, want {want!r}")


def until_attr(s, css, name, want, why=""):
    until(s, "const e = document.querySelector(arguments[0]); return e && e.getAttribute(arguments[1]) === arguments[2]",
          css, name, want, message=lambda: f"{css} [{name}] never became {want!r} ({why}); it is {attr(s, css, name)!r}")


def until_text(s, css, want, why=""):
    until(s, "const e = document.querySelector(arguments[0]); return e && e.textContent.trim() === arguments[1]",
          css, want, message=lambda: f"{css} text never became {want!r} ({why}); it is {text(s, css)!r}")


def until_focus(s, element_id, why=""):
    until(s, "return document.activeElement && document.activeElement.id === arguments[0]", element_id,
          message=lambda: f"focus never reached #{element_id} ({why}); it is on {active(s)!r}")


def still(s, css, name, want, why):
    """`css`'s `name` attribute is `want` and stays so."""
    steady(s, "const e = document.querySelector(arguments[0]); return e && e.getAttribute(arguments[1]) === arguments[2]",
           css, name, want, message=lambda: f"{css} [{name}] is {attr(s, css, name)!r}, want {want!r} ({why})")


def animations_done(s, css):
    until(s, "const e = document.querySelector(arguments[0]); return e && e.getAnimations({ subtree: true }).every(a => a.playState !== 'running')",
          css, message=f"{css} kept animating")


def modal(s, base):
    """test_widgets.Modal: the button opens it with focus on Close, Tab and Shift+Tab stay inside, a click inside
    keeps it open, Escape closes it with focus back on the opener, and the backdrop, Close and Not now close it."""
    open_page(s, base, "/widgets/modal")
    opener = "[...document.querySelectorAll('button')].find(b => b.textContent.includes('Open modal'))"
    is_open = "return document.querySelector('dialog.modal').open"
    closed = "return !document.querySelector('dialog.modal').open"
    inside = "return document.querySelector('dialog.modal').contains(document.activeElement)"
    s.click(s.execute(f"return {opener}"))
    until(s, is_open, message="the button does not open it")
    until(s, inside, message=lambda: f"focus is not in the dialog (it is on {active(s)!r})")
    equal(s.execute("return document.activeElement.getAttribute('aria-label')"), "Close", "first focus")
    for i in range(9):
        s.press("Tab"); check(s.execute(inside), f"Tab {i + 1} left the dialog (focus on {active(s)})")
    for i in range(5):
        s.press("Shift", "Tab"); check(s.execute(inside), f"Shift+Tab {i + 1} left the dialog (focus on {active(s)})")
    s.click("main .modal-body h2")
    steady(s, is_open, message="a click inside closed it")
    s.press("Escape")
    until(s, closed, message="Escape does not close it")
    until(s, "return document.activeElement.textContent.trim().startsWith('Open modal')",
          message=lambda: f"focus did not return to the opener (it is on {active(s)!r})")
    for how in ("backdrop", "close button", "Not now"):
        s.click(s.execute(f"return {opener}"))
        until(s, is_open, message=f"it does not reopen before {how}")
        animations_done(s, "dialog.modal")
        if how == "backdrop":
            s.mouse_click(5, 5)
        elif how == "close button":
            s.click("main .modal-close")
        else:
            s.click(s.execute("return [...document.querySelectorAll('button')].find(b => b.textContent.includes('Not now'))"))
        until(s, closed, message=f"{how} does not close it")
        animations_done(s, "main")
    errors(s)


def dropdown_menu(s, base):
    """test_dropdown_menu: Enter opens at the first item, the arrows rove past the disabled one and wrap, Enter
    chooses, Escape closes with focus back on the trigger."""
    open_page(s, base, "/elements/dropdown-menu")
    root, trigger, item = "#actions-menu", "#actions-menu-trigger", lambda n: f"actions-menu-menu-item-{n}"
    focus(s, trigger); s.press("Enter")
    until_attr(s, root, "data-state", "open", "Enter on the trigger")
    equal(attr(s, trigger, "aria-expanded"), "true", "the trigger says it is open")
    until_focus(s, item(0), "opened by Enter")
    for key, want in (("ArrowDown", 1), ("ArrowDown", 3), ("End", 4), ("ArrowDown", 0), ("ArrowUp", 4), ("Home", 0)):
        s.press(key); until_focus(s, item(want), key)
    equal(s.execute("return document.querySelectorAll('#actions-menu-menu [tabindex=\"0\"]').length"), 1, "items in the tab order")
    s.press("Escape")
    until_attr(s, root, "data-state", "closed", "Escape")
    until_focus(s, "actions-menu-trigger", "after Escape")
    s.press("ArrowUp")
    until_focus(s, item(4), "ArrowUp on the trigger opens at the last item")
    s.press("Home"); s.press("ArrowDown"); until_focus(s, item(1), "Home then ArrowDown")
    s.press("Enter")
    until_attr(s, root, "data-state", "closed", "Enter on an item")
    until_text(s, "#actions-menu-chose", "Chose: Duplicate", "Enter chooses the item")
    until_focus(s, "actions-menu-trigger", "after choosing")
    errors(s)


def select(s, base):
    """test_widgets.Elements (the dropdown by keyboard): ArrowDown opens on the first option, the arrows, Home and End
    move the active option without wrapping, Enter chooses, reopening starts on the choice and Escape keeps it."""
    open_page(s, base, "/elements/select")
    act = "const a = document.querySelector('#topic').getAttribute('aria-activedescendant'); return a ? document.getElementById(a).textContent.trim() : null"
    label = "return document.querySelector('#topic .dropdown-label').textContent.trim()"
    focus(s, "#topic"); s.press("ArrowDown")
    until_attr(s, "#topic", "aria-expanded", "true", "ArrowDown opens it")
    for key, want in ((None, "A question"), ("ArrowDown", "A bug"), ("End", "An idea"), ("ArrowDown", "An idea"), ("Home", "A question")):
        if key:
            s.press(key)
        until_equal(s, act, want, f"the active option after {key}")
    steady(s, f"return (() => {{ {act} }})() === 'A question'", message="the active option moved by itself")
    s.press("ArrowDown"); s.press("Enter")
    until_attr(s, "#topic", "aria-expanded", "false", "Enter closes it")
    until_equal(s, label, "A bug", "Enter chooses")
    s.press("Enter")
    until_attr(s, "#topic", "aria-expanded", "true", "Enter reopens it")
    until_equal(s, act, "A bug", "reopening starts on the choice")
    s.press("ArrowDown"); s.press("Escape")
    until_attr(s, "#topic", "aria-expanded", "false", "Escape closes it")
    steady(s, f"return (() => {{ {label} }})() === 'A bug' && document.activeElement.id === 'topic'",
           message=lambda: f"after Escape the choice is {s.execute(label)!r} and focus on {active(s)!r}, want 'A bug' on #topic")
    errors(s)


def combobox(s, base):
    """test_combobox: typing filters, Enter takes the highlighted match, the arrows move with focus kept in the input,
    Escape on an open list closes it and on a closed one empties the input."""
    open_page(s, base, "/elements/combobox", ready="return !!document.querySelector('#combo-tag[data-dioxus-id]')")
    city = "#combo-city"
    act = "const i = document.querySelector('#combo-city'), id = i.getAttribute('aria-activedescendant'); return id ? document.getElementById(id).textContent : null"
    visible = "return [...document.querySelectorAll('#combo-city-list [role=option]')].filter(o => o.offsetParent && getComputedStyle(o.parentElement).visibility === 'visible').map(o => o.textContent)"
    value = "return document.querySelector('#combo-city').value"
    s.click(city); s.type("lo")
    until_attr(s, city, "aria-expanded", "true", "typing opens it")
    until_equal(s, visible, ["London", "Oslo"], "'lo' leaves London and Oslo")
    until_equal(s, act, "London", "the first match is highlighted")
    s.press("ArrowDown")
    until_equal(s, act, "Oslo", "ArrowDown")
    s.press("Enter")
    until_attr(s, city, "aria-expanded", "false", "Enter closes it")
    until_equal(s, value, "Oslo", "Enter takes the match")
    equal(active(s), "combo-city", "focus stays in the input")
    s.press("ArrowUp")
    until_equal(s, act, "Seoul", "ArrowUp opens on the last city")
    s.press("Escape"); until_attr(s, city, "aria-expanded", "false", "Escape closes the list")
    steady(s, f"return (() => {{ {value} }})() === 'Oslo'", message="Escape on an open list should only close it")
    s.press("Escape")
    until_equal(s, value, "", "Escape on a closed list empties it")
    errors(s)


def tabs(s, base):
    """test_widgets.Tabs: a click and the arrows, Home and End move selection, focus and the visible panel together,
    with one tab in the tab order."""
    open_page(s, base, "/widgets/tabs")
    snap = """const tabs = [...document.querySelectorAll('.tab')], panels = [...document.querySelectorAll('.tab-panel')];
      const vis = panels.map(p => { const st = getComputedStyle(p); return st.visibility === 'visible' && parseFloat(st.opacity) > 0.99 });
      return [tabs.findIndex(t => t.getAttribute('aria-selected') === 'true'), tabs.findIndex(t => t === document.activeElement), vis.indexOf(true),
              tabs.map(t => t.getAttribute('tabindex'))]"""
    order = lambda want: ["0" if i == want else "-1" for i in range(3)]
    until_equal(s, f"const [sel, , vis, order] = (() => {{ {snap} }})(); return [sel, vis, order]", [1, 1, order(1)],
                "the demo starts on its second tab")
    s.click(s.find_all(".tab")[0])
    until_equal(s, snap, [0, 0, 0, order(0)], "a click on the first tab")
    s.click(s.find_all(".tab")[1])
    until_equal(s, snap, [1, 1, 1, order(1)], "a click on the second tab")
    for key, want in (("ArrowRight", 2), ("ArrowRight", 0), ("ArrowLeft", 2), ("Home", 0), ("End", 2)):
        s.press(key)
        until_equal(s, snap, [want, want, want, order(want)], f"selected, focused, shown and tab order after {key}")
    errors(s)


def rating(s, base):
    """test_rating: the arrows, Home and End step the value with focus following; half stars step by a half."""
    open_page(s, base, "/elements/rating", ready="return !!document.querySelector('#rating-half-7[data-dioxus-id]')")
    def checked(n, why):
        until_attr(s, "#rating-demo [role=radio][aria-checked=true]", "id", f"rating-demo-{n}", why)
        until_text(s, "#rating-demo-value", f"You gave it {n} of 5 stars.", why)
    s.click("#rating-demo-label"); s.press("Tab")
    until_focus(s, "rating-demo-3", "Tab into the group lands on the checked star")
    for key, want in (("ArrowRight", 4), ("End", 5), ("ArrowRight", 5), ("Home", 1), ("ArrowLeft", 1), ("ArrowUp", 2)):
        s.press(key); checked(want, key)
    until_focus(s, "rating-demo-2", "focus follows the value")
    focus(s, "#rating-demo-4"); s.press("Space"); checked(4, "Space picks")
    focus(s, "#rating-half-7")
    s.press("ArrowRight")
    until_text(s, "#rating-half-value", "You gave it 4 of 5 stars.", "ArrowRight on 3.5")
    until_focus(s, "rating-half-8", "focus follows the half step")
    s.press("ArrowLeft"); s.press("ArrowLeft")
    until_text(s, "#rating-half-value", "You gave it 3 of 5 stars.", "two ArrowLeft from 4")
    s.press("ArrowRight")
    until_text(s, "#rating-half-value", "You gave it 3.5 of 5 stars.", "a half step up")
    until_equal(s, "return document.querySelectorAll('#rating-half .rating-star[data-fill=\"half\"]').length", 1, "one half-filled star")
    errors(s)


def accordion(s, base):
    """test_widgets.Accordion: a group opens one at a time, the open one closes, Enter and Space toggle."""
    open_page(s, base, "/widgets/accordion-group")
    state = "return [...document.querySelectorAll('.accordion-head')].slice(0, 3).map(h => h.getAttribute('aria-expanded'))"
    heads = lambda: s.find_all(".accordion-head")
    until_equal(s, state, ["true", "false", "false"], "first open")
    s.click(heads()[1])
    until_equal(s, state, ["false", "true", "false"], "opening one closes the others")
    s.click(heads()[1])
    until_equal(s, state, ["false", "false", "false"], "the open one closes")
    s.execute("document.querySelectorAll('.accordion-head')[2].focus()")
    s.press("Enter")
    until_equal(s, state, ["false", "false", "true"], "Enter toggles")
    s.press("Space")
    until_equal(s, state, ["false", "false", "false"], "Space toggles")
    steady(s, f"return JSON.stringify((() => {{ {state} }})()) === '[\"false\",\"false\",\"false\"]'",
           message=lambda: f"Space's key-up toggled it again: {s.execute(state)}")
    errors(s)


def command_palette(s, base):
    """test_navigation (the gallery search): Ctrl+K opens it with focus in the search box, typing filters, ArrowDown
    reaches an entry and Enter goes there and closes it."""
    open_page(s, base, "/elements/button", ready="return !!document.getElementById('gallery-search')?.dataset.listening")
    s.press("Control", "k")
    until(s, "const d = document.querySelector('.palette-host dialog'); return d && d.open && d.contains(document.activeElement)",
          message=lambda: f"Ctrl+K does not open the gallery search with focus in its box (focus on {active(s)!r})")
    s.type("toggle")
    target = "[...document.querySelectorAll('#gallery-search-list [role=option]')].find(o => o.textContent.trim() === 'ToggleGroup')"
    until(s, f"return !!{target}", message="'toggle' does not list ToggleGroup")
    for _ in range(s.execute("return document.querySelectorAll('#gallery-search-list [role=option]').length")):
        if s.execute(f"return {target}.getAttribute('aria-selected') === 'true'"):
            break
        s.press("ArrowDown")
    until(s, f"return {target}.getAttribute('aria-selected') === 'true'", message="ArrowDown never reaches ToggleGroup")
    s.press("Enter")
    until(s, "return location.pathname === '/elements/toggle-group'",
          message=lambda: f"Enter does not go to the entry (at {s.execute('return location.pathname')!r})")
    until(s, "return document.querySelector('main h1')?.textContent.trim() === 'ToggleGroup'", message="the page heading")
    until_attr(s, ".palette-host", "data-palette", "closed", "it closes after choosing")
    errors(s)


def copy_button(s, base):
    """test_copy_button: a click copies the link (into the stub clipboard, installed before the first click so the
    real one is never touched), the button reads its copied words and goes back to idle; a refused copy (a clipboard
    that rejects and an execCommand that fails) says to select the text and counts nothing."""
    page, button, link = "/elements/copy-button", "#copy-button-demo", "https://atelier.example/invite/7f3k"
    open_page(s, base, page)
    s.execute(CLIPBOARD_STUB)
    until_text(s, button, "Copy link", "the label before")
    s.click(button)
    until_attr(s, button, "data-state", "copied", "a click copies")
    until_text(s, button, "Link copied", "the copied words")
    equal(s.execute("return window.__copied"), link, "what was copied (into the stub)")
    until_text(s, "#copy-button-count", "Links copied: 1", "the count")
    until_attr(s, button, "data-state", "idle", "it goes back to idle")
    until_text(s, button, "Copy link", "the label after")
    errors(s)
    open_page(s, base, page)
    s.execute(CLIPBOARD_REFUSE)
    s.click(button)
    until_attr(s, button, "data-state", "failed", "a refused copy")
    until_text(s, button, "Copy failed", "the refusal words")
    status = """let n = document.querySelector('#copy-button-demo').nextElementSibling;
      while (n && n.getAttribute('role') !== 'status') n = n.nextElementSibling; return n && n.textContent.trim()"""
    until_equal(s, status, "Copy failed: select the text", "the polite status")
    until_text(s, "#copy-button-count", "Links copied: 0", "a refused copy counts nothing")
    errors(s)


def dropzone(s, base):
    """test_dropzone: files chosen through the input are checked against the type and size limits, listed or turned
    away with the reason, and counted in the status line."""
    open_page(s, base, "/elements/dropzone")
    with tempfile.TemporaryDirectory() as d:
        paths = []
        for name, size in (("report.pdf", 2048), ("huge.pdf", 6 * 1024 * 1024), ("notes.txt", 2)):
            path = os.path.join(d, name)
            with open(path, "wb") as f:
                f.write(b"%" * size)
            paths.append(path)
        s.send_keys("#dropzone-demo-input", "\n".join(paths))
        until_text(s, "#dropzone-demo .dropzone-status", "1 file added, 2 rejected", "three files chosen")
    until_equal(s, "return [...document.querySelectorAll('#dropzone-demo .attachment .attachment-name')].map(e => e.textContent.trim())",
                ["report.pdf"], "the accepted file is listed")
    until_equal(s, "return [...document.querySelectorAll('#dropzone-demo .dropzone-rejected li')].map(e => e.textContent.trim())",
                ["huge.pdf: file too large (over 5 MB)", "notes.txt: not an accepted type"], "the rejected files and why")
    errors(s)


def tree_view(s, base):
    """test_tree_view: Up/Down, Home/End over the visible rows, Right opens then enters, Left closes then climbs, Enter
    activates, with one row in the tab order."""
    open_page(s, base, "/elements/tree-view")
    item = lambda n: f"tree-demo-item-{n}"
    focus(s, "#" + item("src")); until_focus(s, item("src"), "focus on src")
    for key, node in (("ArrowDown", "main"), ("ArrowDown", "lib"), ("ArrowDown", "ui"), ("ArrowDown", "docs"),
                      ("ArrowUp", "ui"), ("End", "readme"), ("ArrowDown", "readme"), ("Home", "src")):
        s.press(key); until_focus(s, item(node), key)
    equal(s.execute("return document.querySelectorAll('#tree-demo [tabindex=\"0\"]').length"), 1, "rows in the tab order")
    for _ in range(3):
        s.press("ArrowDown")
    until_focus(s, item("ui"), "three down")
    s.press("ArrowRight"); until_attr(s, "#" + item("ui"), "aria-expanded", "true", "ArrowRight opens")
    s.press("ArrowRight"); until_focus(s, item("button"), "ArrowRight enters")
    s.press("ArrowLeft"); until_focus(s, item("ui"), "ArrowLeft climbs")
    s.press("ArrowLeft"); until_attr(s, "#" + item("ui"), "aria-expanded", "false", "ArrowLeft closes")
    s.press("End"); until_focus(s, item("readme"), "End")
    s.press("Enter"); until_text(s, "#tree-demo-opened", "Activated: readme", "Enter activates")
    until_attr(s, "#" + item("readme"), "aria-selected", "true", "Enter selects")
    errors(s)


def pointer(s, *steps):
    """Real mouse actions, each ("move", x, y), ("down",) or ("up",) at viewport coordinates. The input state is kept
    between calls, so a press can be held while the page is checked."""
    acts = [{"type": "pointerMove", "x": int(st[1]), "y": int(st[2]), "origin": "viewport", "duration": 0} if st[0] == "move"
            else {"type": "pointerDown" if st[0] == "down" else "pointerUp", "button": 0} for st in steps]
    s.call("POST", "/actions", {"actions": [{"type": "pointer", "id": "mouse", "parameters": {"pointerType": "mouse"}, "actions": acts}]})


def resizable(s, base):
    """test_resizable (a pointer drag): pressing the handle and moving well off it and the group still resizes, as the
    pointer is captured; the panel stops at its limit, and after the release a move changes nothing."""
    split, handle, panel = "#editor-split", "#editor-split-handle-1", "#editor-split-panel-0"
    open_page(s, base, "/elements/resizable", ready=f"return !!document.querySelector('{split}[data-ready]')")
    s.execute("document.querySelector(arguments[0]).scrollIntoView({ block: 'center' })", split)
    s.wait(quiet(), timeout=10, message="the page kept changing after the scroll")
    width = f"return document.querySelector('{panel}').getBoundingClientRect().width"
    before = s.execute(width)
    x, y = s.execute("const r = document.querySelector(arguments[0]).getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]", handle)
    try:
        pointer(s, ("move", x, y), ("down",))
        until_attr(s, split, "data-dragging", "true", "pressing the handle starts a drag")
        pointer(s, *[("move", x + 20 * k, y + 40 * k) for k in range(1, 6)])
        until(s, f"{width} > arguments[0] + 97", before, message=lambda: f"panel 0 is {s.execute(width)}px, was {before}px (want +100)")
        check(s.execute(width) < before + 103, f"panel 0 grew past the pointer: {s.execute(width)}px from {before}px")
        pointer(s, ("move", max(1, x - 400), y))
        until_attr(s, handle, "aria-valuenow", "10", "dragged past the left, Files stops at its 10% minimum")
        pointer(s, ("up",))
        until(s, f"return !document.querySelector('{split}').hasAttribute('data-dragging')", message="the release does not end the drag")
        pointer(s, ("move", x + 300, y))
        still(s, handle, "aria-valuenow", "10", "a move after the release changed the size")
    finally:
        s.call("DELETE", "/actions")
    errors(s)


# Pages for the console and sideways checks: Home, the pages above, and a few wide or dense demos.
PAGES = ("/", "/widgets/modal", "/elements/dropdown-menu", "/elements/select", "/elements/combobox", "/widgets/tabs",
         "/elements/rating", "/widgets/accordion-group", "/elements/command-palette", "/elements/copy-button",
         "/elements/dropzone", "/elements/tree-view", "/elements/data-table", "/elements/menubar", "/elements/chart")


def hover_card(s, base):
    """test_hover_card: from 48rem a real mouse resting on the trigger opens the card after the intent delay and
    moving it away closes it; narrower than 48rem hovering does nothing."""
    def move(x, y):
        pointer = {"type": "pointer", "id": "mouse", "parameters": {"pointerType": "mouse"},
                   "actions": [{"type": "pointerMove", "x": int(x), "y": int(y), "origin": "viewport", "duration": 100}]}
        s.call("POST", "/actions", {"actions": [pointer]})
        s.call("DELETE", "/actions")
    centre = """const t = document.querySelector('#hc-ada-trigger'); t.scrollIntoView({ block: 'center' });
      const r = t.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]"""
    open_page(s, base, "/elements/hover-card")
    move(*s.execute(centre))
    until_attr(s, "#hc-ada", "data-state", "open", "a mouse resting on the trigger")
    move(2, 2)
    until_attr(s, "#hc-ada", "data-state", "closed", "the mouse moved away")
    open_page(s, base, "/elements/hover-card", width=700)
    move(*s.execute(centre))
    steady(s, "return document.querySelector('#hc-ada').dataset.state === 'closed'", ms=1000,
           message="narrower than 48rem a hover opened it")
    errors(s)


def page_errors(s, where, frame=False):
    """window.__errs of the page (or of the iframe's page); a page the proxy did not hook is a failure, not a pass."""
    errs = s.execute("return (arguments[0] ? document.querySelector('iframe').contentWindow : window).__errs", frame)
    if errs is None:
        raise AssertionError(f"{where}: the error hook is missing (the page did not come through the proxy)")
    return errs


def console(s, base):
    """Each page loads with no page error, rejected promise or console.error (WebKitWebDriver has no log endpoint, so
    the runner's proxy records them in window.__errs)."""
    found = {}
    for path in PAGES:
        open_page(s, base, path)
        errs = page_errors(s, path)
        if errs:
            found[path] = errs
    equal(found, {}, "pages with errors")


# test_widgets.Phone.EXTENT_JS, on a given document: the right edge of the furthest element no overflow box clips.
EXTENT_JS = """const doc = arguments[0] ? document.querySelector('iframe').contentDocument : document, win = doc.defaultView;
  const clipped = e => { for (let p = e.parentElement; p && p !== doc.body; p = p.parentElement) if (win.getComputedStyle(p).overflowX !== 'visible') return true; return false };
  let right = doc.documentElement.scrollWidth;
  for (const e of doc.querySelectorAll('body *')) { const r = e.getBoundingClientRect(); if (r.width > 0 && r.right > right && !clipped(e)) right = r.right }
  return [Math.round(right), doc.documentElement.clientWidth]"""


def sideways(s, base):
    """test_widgets.Phone (no sideways scrolling) at 390 and 1280 wide. 1280 is the window's own viewport. MiniBrowser
    cannot be narrower than its toolbar, so 390 is a 390px iframe (its own viewport, so its media queries apply)."""
    found = {}
    s.window(1300, 900)
    for path in PAGES:
        s.get(f"{base}/__frame?path={path}&w=390&h=780")
        s.wait("const d = document.querySelector('iframe').contentDocument; return d && !!d.querySelector('main h1')", timeout=20,
               message=f"{path} did not render in the 390px frame")
        s.wait(quiet("document.querySelector('iframe').contentDocument", "document.querySelector('iframe').contentWindow"),
               timeout=10, message=f"{path} kept changing in the frame")
        right, width = s.execute(EXTENT_JS, True)
        equal(width <= 390, True, f"{path}: the frame's viewport is {width}px")
        if right > 390:
            found[f"{path} at 390px"] = [right, 390]
        errs = page_errors(s, f"{path} at 390px", frame=True)
        if errs:
            found[f"{path} at 390px errors"] = errs
    rect = s.window(1280, 900)
    width = None
    for path in PAGES:
        open_page(s, base, path, 1280, 900)
        right, width = s.execute(EXTENT_JS, False)
        if right > width:
            found[f"{path} at {width}px"] = [right, width]
        errs = page_errors(s, f"{path} at 1280")
        if errs:
            found[f"{path} at 1280 errors"] = errs
    equal(found, {}, "pages wider than the screen [content width, screen width], or with errors")
    return f"390 in an iframe; 1280 window gave a {width}px viewport (window {rect['width']}x{rect['height']})"


CHECKS = [
    ("modal", "Modal: open, Tab trap, Escape, focus return, backdrop/Close/Not now", modal),
    ("dropdown_menu", "DropdownMenu: Enter opens, arrows rove and wrap, Enter chooses, Escape", dropdown_menu),
    ("select", "Select: keyboard open, arrows/Home/End, Enter chooses, Escape keeps", select),
    ("combobox", "Combobox: type to filter, arrows, Enter takes, Escape closes then clears", combobox),
    ("tabs", "Tabs: click and arrow/Home/End keys, roving tabindex", tabs),
    ("rating", "Rating: arrows/Home/End, Space, half-star steps", rating),
    ("accordion", "Accordion group: one open at a time, Enter and Space", accordion),
    ("command_palette", "Gallery search: Ctrl+K, type, ArrowDown, Enter navigates", command_palette),
    ("copy_button", "CopyButton: copies into a stub clipboard, back to idle; a refused copy says so", copy_button),
    ("dropzone", "Dropzone: choose files through the input, limits and reasons", dropzone),
    ("tree_view", "TreeView: arrows, Home/End, Right/Left, Enter", tree_view),
    ("resizable", "Resizable: a real pointer drag, captured off the handle, stops at the limit, ends on release", resizable),
    ("hover_card", "HoverCard: a real mouse hover opens it from 48rem, not narrower", hover_card),
    ("console", f"{len(PAGES)} pages load without errors", console),
    ("sideways", f"No sideways scroll at 390 and 1280 ({len(PAGES)} pages)", sideways),
]
