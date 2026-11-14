"""The interactive checks run_webkit.py runs in the system webkit2gtk. Each is ported from a browser suite (named in
its docstring) to plain WebDriver: a real pointer click, W3C key actions on the focused element, and scripts for
the state. Each takes a fresh Session and the gallery's URL, raises AssertionError on a failure, and may return a
note for the status table. Each also checks that the page logged no errors (window.__errs, from the runner's proxy).
"""
import os, tempfile, time

# Like harness.CLIPBOARD_STUB: a clipboard that keeps what is written in window.__copied.
CLIPBOARD_STUB = """Object.defineProperty(navigator, 'clipboard', { configurable: true, value: {
  writeText: text => { window.__copied = text; return Promise.resolve() }, readText: () => Promise.resolve(window.__copied || '') } })"""


def check(cond, message):
    if not cond:
        raise AssertionError(message)


def equal(got, want, message):
    if got != want:
        raise AssertionError(f"{message}: got {got!r}, want {want!r}")


def open_page(s, base, path, width=1280, height=900, ready=None):
    """Sizes the window, loads `path` and waits for the page heading (and `ready`, a script, if given)."""
    s.window(width, height)
    s.get(base + path)
    s.wait("return !!document.querySelector('main h1')", timeout=20, message=f"{path} did not render its heading")
    if ready:
        s.wait(ready, timeout=10, message=f"{path} not ready: {ready}")
    time.sleep(0.9)   # as the browser suites wait for the app to settle


def errors(s):
    """No page errors, rejected promises or console.error since the page loaded."""
    equal(s.execute("return window.__errs"), [], "page errors")


def settle(ms=300):
    time.sleep(ms / 1000)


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
    return s.wait(script, *args, timeout=timeout, message=message)


def until_attr(s, css, name, want, why=""):
    until(s, "const e = document.querySelector(arguments[0]); return e && e.getAttribute(arguments[1]) === arguments[2]",
          css, name, want, message=f"{css} [{name}] never became {want!r} ({why}); it is {attr(s, css, name)!r}")


def until_text(s, css, want, why=""):
    until(s, "const e = document.querySelector(arguments[0]); return e && e.textContent.trim() === arguments[1]",
          css, want, message=f"{css} text never became {want!r} ({why}); it is {text(s, css)!r}")


def until_focus(s, element_id, why=""):
    until(s, "return document.activeElement && document.activeElement.id === arguments[0]", element_id,
          message=f"focus never reached #{element_id} ({why}); it is on {active(s)!r}")


def modal(s, base):
    """test_widgets.Modal: the button opens it with focus on Close, Tab and Shift+Tab stay inside, a click inside
    keeps it open, Escape closes it with focus back on the opener, and the backdrop, Close and Not now close it."""
    open_page(s, base, "/widgets/modal")
    opener = "[...document.querySelectorAll('button')].find(b => b.textContent.includes('Open modal'))"
    is_open = "return document.querySelector('dialog.modal').open"
    inside = "return document.querySelector('dialog.modal').contains(document.activeElement)"
    s.click(s.execute(f"return {opener}"))
    until(s, is_open, message="the button does not open it")
    until(s, inside, message="focus is not in the dialog")
    equal(s.execute("return document.activeElement.getAttribute('aria-label')"), "Close", "first focus")
    for i in range(9):
        s.press("Tab"); check(s.execute(inside), f"Tab {i + 1} left the dialog (focus on {active(s)})")
    for i in range(5):
        s.press("Shift", "Tab"); check(s.execute(inside), f"Shift+Tab {i + 1} left the dialog (focus on {active(s)})")
    s.click("main .modal-body h2"); settle()
    check(s.execute(is_open), "a click inside closed it")
    s.press("Escape")
    until(s, "return !document.querySelector('dialog.modal').open", message="Escape does not close it")
    settle(300)
    check(s.execute("return document.activeElement.textContent.trim().startsWith('Open modal')"),
          f"focus did not return to the opener (it is on {active(s)})")
    for how in ("backdrop", "close button", "Not now"):
        s.click(s.execute(f"return {opener}"))
        until(s, is_open, message=f"it does not reopen before {how}")
        settle(400)
        if how == "backdrop":
            s.mouse_click(5, 5)
        elif how == "close button":
            s.click("main .modal-close")
        else:
            s.click(s.execute("return [...document.querySelectorAll('button')].find(b => b.textContent.includes('Not now'))"))
        until(s, "return !document.querySelector('dialog.modal').open", message=f"{how} does not close it")
        settle(400)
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
    opened = lambda: attr(s, "#topic", "aria-expanded") == "true"
    focus(s, "#topic"); s.press("ArrowDown"); settle(200)
    check(opened(), "ArrowDown does not open it")
    for key, want in ((None, "A question"), ("ArrowDown", "A bug"), ("End", "An idea"), ("ArrowDown", "An idea"), ("Home", "A question")):
        if key:
            s.press(key)
        equal(s.execute(act), want, f"the active option after {key}")
    s.press("ArrowDown"); s.press("Enter"); settle(300)
    equal(text(s, "#topic .dropdown-label"), "A bug", "Enter chooses"); check(not opened(), "Enter closes it")
    s.press("Enter"); settle(200)
    check(opened(), "Enter reopens it"); equal(s.execute(act), "A bug", "reopening starts on the choice")
    s.press("ArrowDown"); s.press("Escape"); settle(300)
    check(not opened(), "Escape closes it"); equal(text(s, "#topic .dropdown-label"), "A bug", "Escape keeps the choice")
    equal(active(s), "topic", "focus stays on the button")
    errors(s)


def combobox(s, base):
    """test_combobox: typing filters, Enter takes the highlighted match, the arrows move with focus kept in the input,
    Escape on an open list closes it and on a closed one empties the input."""
    open_page(s, base, "/elements/combobox", ready="return !!document.querySelector('#combo-tag[data-dioxus-id]')")
    city = "#combo-city"
    act = "const i = document.querySelector('#combo-city'), id = i.getAttribute('aria-activedescendant'); return id ? document.getElementById(id).textContent : null"
    visible = "[...document.querySelectorAll('#combo-city-list [role=option]')].filter(o => o.offsetParent && getComputedStyle(o.parentElement).visibility === 'visible').map(o => o.textContent).join()"
    s.click(city); s.type("lo")
    until_attr(s, city, "aria-expanded", "true", "typing opens it")
    until(s, f"return {visible} === 'London,Oslo'", message=f"'lo' should leave London and Oslo, got {s.execute('return ' + visible)!r}")
    until(s, f"return (() => {{ {act} }})() === 'London'", message="London is not highlighted")
    s.press("ArrowDown")
    until(s, f"return (() => {{ {act} }})() === 'Oslo'", message="ArrowDown does not reach Oslo")
    s.press("Enter")
    until_attr(s, city, "aria-expanded", "false", "Enter closes it")
    equal(s.execute("return document.querySelector('#combo-city').value"), "Oslo", "Enter takes the match")
    equal(active(s), "combo-city", "focus stays in the input")
    s.press("ArrowUp")
    until(s, f"return (() => {{ {act} }})() === 'Seoul'", message="ArrowUp does not open on the last city")
    s.press("Escape"); until_attr(s, city, "aria-expanded", "false", "Escape closes the list")
    equal(s.execute("return document.querySelector('#combo-city').value"), "Oslo", "Escape on an open list only closes it")
    s.press("Escape")
    until(s, "return document.querySelector('#combo-city').value === ''", message="Escape on a closed list does not empty it")
    errors(s)


def tabs(s, base):
    """test_widgets.Tabs: a click and the arrows, Home and End move selection, focus and the visible panel together,
    with one tab in the tab order."""
    open_page(s, base, "/widgets/tabs")
    snap = """const tabs = [...document.querySelectorAll('.tab')], panels = [...document.querySelectorAll('.tab-panel')];
      const vis = panels.map(p => { const st = getComputedStyle(p); return st.visibility === 'visible' && parseFloat(st.opacity) > 0.99 });
      return [tabs.findIndex(t => t.getAttribute('aria-selected') === 'true'), tabs.findIndex(t => t === document.activeElement), vis.indexOf(true),
              tabs.map(t => t.getAttribute('tabindex'))]"""
    equal(s.execute(snap)[0], 1, "the demo starts on its second tab")
    s.click(s.find_all(".tab")[0]); settle(700)
    equal(s.execute(snap)[:3], [0, 0, 0], "a click on the first tab")
    s.click(s.find_all(".tab")[1]); settle(700)
    for key, want in (("ArrowRight", 2), ("ArrowRight", 0), ("ArrowLeft", 2), ("Home", 0), ("End", 2)):
        s.press(key); settle(700)
        sel, foc, vis, order = s.execute(snap)
        equal([sel, foc, vis], [want] * 3, f"selected, focused and shown after {key}")
        equal(order, ["0" if i == want else "-1" for i in range(3)], f"tab order after {key}")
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
    equal(s.execute("return document.querySelectorAll('#rating-half .rating-star[data-fill=\"half\"]').length"), 1, "one half-filled star")
    errors(s)


def accordion(s, base):
    """test_widgets.Accordion: a group opens one at a time, the open one closes, Enter and Space toggle."""
    open_page(s, base, "/widgets/accordion-group")
    state = "return [...document.querySelectorAll('.accordion-head')].slice(0, 3).map(h => h.getAttribute('aria-expanded'))"
    heads = lambda: s.find_all(".accordion-head")
    equal(s.execute(state), ["true", "false", "false"], "first open")
    s.click(heads()[1]); settle(700)
    equal(s.execute(state), ["false", "true", "false"], "opening one closes the others")
    s.click(heads()[1]); settle(700)
    equal(s.execute(state), ["false", "false", "false"], "the open one closes")
    s.execute("document.querySelectorAll('.accordion-head')[2].focus()")
    s.press("Enter"); settle(700)
    equal(s.execute(state), ["false", "false", "true"], "Enter toggles")
    s.press("Space"); settle(700)
    equal(s.execute(state), ["false", "false", "false"], "Space toggles")
    errors(s)


def command_palette(s, base):
    """test_navigation (the gallery search): Ctrl+K opens it with focus in the search box, typing filters, ArrowDown
    reaches an entry and Enter goes there and closes it."""
    open_page(s, base, "/elements/button", ready="return !!document.getElementById('gallery-search')?.dataset.listening")
    s.press("Control", "k")
    until(s, "const d = document.querySelector('.palette-host dialog'); return d && d.open && d.contains(document.activeElement)",
          message="Ctrl+K does not open the gallery search with focus in its box")
    s.type("toggle")
    target = "[...document.querySelectorAll('#gallery-search-list [role=option]')].find(o => o.textContent.trim() === 'ToggleGroup')"
    until(s, f"return !!{target}", message="'toggle' does not list ToggleGroup")
    for _ in range(s.execute("return document.querySelectorAll('#gallery-search-list [role=option]').length")):
        if s.execute(f"return {target}.getAttribute('aria-selected') === 'true'"):
            break
        s.press("ArrowDown")
    check(s.execute(f"return {target}.getAttribute('aria-selected') === 'true'"), "ArrowDown never reaches ToggleGroup")
    s.press("Enter")
    until(s, "return location.pathname === '/elements/toggle-group'", message="Enter does not go to the entry")
    until(s, "return document.querySelector('main h1')?.textContent.trim() === 'ToggleGroup'", message="the page heading")
    until_attr(s, ".palette-host", "data-palette", "closed", "it closes after choosing")
    errors(s)


def copy_button(s, base):
    """test_copy_button: a click copies, the button reads its copied words and goes back to idle. The real clipboard
    is tried first; if the engine refuses it, the button must say so, and the stub then stands in for it."""
    open_page(s, base, "/elements/copy-button")
    button = "#copy-button-demo"
    equal(text(s, button), "Copy link", "the label before")
    has = s.execute("return [typeof navigator.clipboard, !!(navigator.clipboard && navigator.clipboard.writeText), window.isSecureContext]")
    s.click(button)
    until(s, "return ['copied', 'failed'].includes(document.querySelector('#copy-button-demo').dataset.state)",
          message=f"the click neither copied nor failed (state {attr(s, button, 'data-state')!r})")
    state = attr(s, button, "data-state")
    if state == "copied":
        note = f"real clipboard (navigator.clipboard: {has[0]}, secure context: {has[2]})"
    else:
        until_text(s, button, "Copy failed", "a refused copy says so")
        note = f"real clipboard refused, button said 'Copy failed' (navigator.clipboard: {has[0]}, secure context: {has[2]}); stub used"
        until_attr(s, button, "data-state", "idle", "it resets after the failure")
        s.execute(CLIPBOARD_STUB)
        s.click(button)
        until_attr(s, button, "data-state", "copied", "a click with the stub clipboard")
        equal(s.execute("return window.__copied"), "https://atelier.example/invite/7f3k", "what was copied")
    until_text(s, button, "Link copied", "the copied words")
    until_attr(s, button, "data-state", "idle", "it goes back to idle")
    until_text(s, button, "Copy link", "the label after")
    if state != "copied":
        errs = s.execute("return window.__errs")
        check(all("clipboard" in e.lower() or "copy" in e.lower() or "notallowed" in e.lower() for e in errs), f"page errors: {errs}")
    else:
        errors(s)
    return note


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
    equal(s.execute("return [...document.querySelectorAll('#dropzone-demo .attachment .attachment-name')].map(e => e.textContent.trim())"),
          ["report.pdf"], "the accepted file is listed")
    equal(s.execute("return [...document.querySelectorAll('#dropzone-demo .dropzone-rejected li')].map(e => e.textContent.trim())"),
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
    equal(attr(s, "#" + item("readme"), "aria-selected"), "true", "Enter selects")
    errors(s)


# Pages for the console and sideways checks: Home, the pages above, and a few wide or dense demos.
PAGES = ("/", "/widgets/modal", "/elements/dropdown-menu", "/elements/select", "/elements/combobox", "/widgets/tabs",
         "/elements/rating", "/widgets/accordion-group", "/elements/command-palette", "/elements/copy-button",
         "/elements/dropzone", "/elements/tree-view", "/elements/data-table", "/elements/menubar", "/elements/chart")


def console(s, base):
    """Each page loads with no page error, rejected promise or console.error (WebKitWebDriver has no log endpoint, so
    the runner's proxy records them in window.__errs)."""
    found = {}
    for path in PAGES:
        open_page(s, base, path)
        errs = s.execute("return window.__errs")
        if errs is None:
            raise AssertionError(f"{path}: the error hook is missing (the page did not come through the proxy)")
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
        time.sleep(0.7)
        right, width = s.execute(EXTENT_JS, True)
        equal(width <= 390, True, f"{path}: the frame's viewport is {width}px")
        if right > 390:
            found[f"{path} at 390px"] = [right, 390]
        errs = s.execute("return document.querySelector('iframe').contentWindow.__errs")
        if errs:
            found[f"{path} at 390px errors"] = errs
    rect = s.window(1280, 900)
    width = s.execute("return document.documentElement.clientWidth")
    for path in PAGES:
        open_page(s, base, path, 1280, 900)
        right, width = s.execute(EXTENT_JS, False)
        if right > width:
            found[f"{path} at {width}px"] = [right, width]
    equal(found, {}, "pages wider than the screen [content width, screen width]")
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
    ("copy_button", "CopyButton: click copies, copied words, back to idle", copy_button),
    ("dropzone", "Dropzone: choose files through the input, limits and reasons", dropzone),
    ("tree_view", "TreeView: arrows, Home/End, Right/Left, Enter", tree_view),
    ("console", f"{len(PAGES)} pages load without errors", console),
    ("sideways", f"No sideways scroll at 390 and 1280 ({len(PAGES)} pages)", sideways),
]
