# Desktop engines

A Dioxus desktop app renders in the platform webview (wry), so the browser engine depends on the OS:

| OS | Webview | Engine |
| --- | --- | --- |
| macOS | WKWebView | WebKit |
| Linux | webkit2gtk | WebKit |
| Windows | WebView2 | Chromium (Edge) |

Chromium and Firefox already run every browser test. WebKit covers macOS and Linux desktop. Playwright's WebKit
build is the closest thing we can automate. It is not Safari, and it is not the exact webkit2gtk a user has
installed.

## How to run

The browser tests pick their engines from `ATELIER_BROWSERS`, a comma-separated list. Unset, it is
`chromium,firefox`, so existing runs are unchanged.

    .venv/bin/python -m playwright install webkit                  # once
    ATELIER_BROWSERS=chromium,firefox,webkit .venv/bin/python tests/browser/test_tabs.py
    ATELIER_BROWSERS=webkit .venv/bin/python tests/browser/test_tabs.py   # WebKit alone

`ATELIER_WEBKIT` points at a different WebKit binary. If you ask for an engine and it cannot start, the run fails.
It is not skipped. A few tests drive one named engine (`BROWSERS["chromium"]` in the test_sidebar forced-colours check and
the test_widgets contrast check, `BROWSERS["firefox"]` in the test_widgets narrow-container check), so leave that engine in the list when
you run them. `test_layout_sidebar.py` launches its own Chromium and Firefox and ignores the setting.

## Harness behaviour on WebKit

- Clipboard: tests that read what was copied use `CLIPBOARD_STUB` (`open(..., clipboard=True)`). WebKit has no
  clipboard-read permission to grant, so the stub is the only option there, as it is in Firefox.
- Touch: `open(..., touch=True)` gives WebKit a touch screen at the given viewport but no `is_mobile`. WebKit's
  `is_mobile` emulates iOS Safari's viewport, which no desktop webview uses. Only Chromium gets `is_mobile`.
- Tab focus: on macOS, Safari only moves Tab focus to buttons and links when a system setting is on. Playwright's
  WebKit always includes them, so the keyboard tests behave as they do in the other engines.

## Status: Playwright WebKit

**Playwright's WebKit has not run on the development machine yet** (Arch Linux, November 2026). Playwright 1.64.1 installs
WebKit 27.2 (build 2370) into `~/.cache/ms-playwright/webkit-2370`. That build targets Ubuntu 24.04, and
`webkit.launch()` stops with "Host system is missing dependencies to run browsers". It is missing these system
libraries:

- `libicu74` (`libicuuc.so.74`, `libicui18n.so.74`, `libicudata.so.74`; Arch ships ICU 78, and ICU symbols carry
  their version, so a symlink does not work)
- `libxml2.so.2` (Arch ships `libxml2.so.16`)
- `libflite1` (`libflite*.so.1`)

Playwright's suggested fix is `sudo playwright install-deps` or apt, and neither applies on Arch. One way to run
WebKit there is to put Ubuntu 24.04's copies of those three libraries in a user directory and add it to
`LD_LIBRARY_PATH`. Running on Ubuntu 24.04, in a container, or on macOS also works.

So no Playwright suite has a WebKit result yet; the system webkit2gtk runs a curated set instead (below). The suites to run first are the interactive ones: test_menubar,
test_dropdown_menu, test_context_menu, test_navigation_menu, test_header_menu, test_command_palette,
test_combobox, test_select_tab, test_tabs, test_accordion, test_rating, test_field, test_dropzone,
test_tree_view, test_resizable, test_sidebar, test_navigation, test_popover, test_hover_card, test_alert_dialog,
test_drawer, test_calendar, test_date_picker, test_data_table, test_marquee, test_checkbox, test_badge,
test_chat, and test_widgets (Layout, Modal, Carousel, PalettePicker, Phone, Elements; run Phone on its own).
Record each one here as it passes, with any difference that needs a WebKit-specific expectation.

## The system webkit2gtk (WebKitWebDriver)

A Linux desktop app renders in the webkit2gtk the user has installed, and that engine ships its own W3C WebDriver,
`/usr/bin/WebKitWebDriver`, which drives `MiniBrowser`, a small WebKitGTK browser. No Ubuntu libraries are needed,
so this runs on Arch. `tests/desktop/run_webkit.py` runs a curated set of interactive checks (`tests/desktop/checks.py`,
each ported from a browser suite) through it:

    python3 tests/desktop/run_webkit.py                 # every check; exits 1 if any fails
    python3 tests/desktop/run_webkit.py modal tabs      # only the checks whose names contain these words
    python3 tests/desktop/test_webdriver.py             # the client's own tests (no browser needed)

It needs no Python packages: `tests/desktop/webdriver.py` is a small WebDriver client on the standard library. The
gallery is built and served as the browser harness serves it (a release web build; `GALLERY_URL` and
`ATELIER_UI_TARGET_DIR` work the same). Exit status: 0 when every check passes, 1 when a check fails, 2 when a
prerequisite is missing. Prerequisites are WebKitWebDriver, MiniBrowser, a display (`DISPLAY` or `WAYLAND_DISPLAY`),
a gallery build that works (`dx` present and the build passing), a driver that starts, and a first browser session.
It says which one is missing, never counts it as a check failure, and never passes silently. MiniBrowser opens real
windows on the display, one per check. `ATELIER_WEBKITWEBDRIVER` and `ATELIER_MINIBROWSER` pick other binaries, and
a failing check saves a screenshot to `ATELIER_WEBKIT_SHOTS` (default: a temp directory made on the first failure,
printed with it). When the run ends, the driver's process group is killed, and so is every process ever seen below
the driver (MiniBrowser, its WebKit processes and their bwrap sandboxes), even one that left the group. If any of
those, or any MiniBrowser in automation mode, is still running afterwards, the run reports a `teardown` failure.

How it differs from the Playwright harness:

- Page errors: WebKitWebDriver has no log endpoint and cannot run a script before the page's own. The runner serves
  the gallery through a small proxy that puts a script first in every HTML page; it records page errors, rejected
  promises and `console.error` in `window.__errs`, and every check asserts it is empty. That is stricter than
  Playwright's `pageerror`, which misses `console.error`.
- Phone widths: MiniBrowser's window cannot be narrower than its toolbar (447px here), so the 390px check loads the
  page in a 390px iframe (`/__frame` on the proxy), which is a viewport of its own with its own media queries. It is
  not a touch screen and has no mobile viewport. At 1280 the window's viewport is 1280px wide.
- Keys and clicks are real: W3C key actions reach the page as trusted events with the right modifiers, and element
  clicks are pointer clicks at the element's centre.
- Clipboard: the gallery is served from 127.0.0.1, a secure context, so `navigator.clipboard.writeText` exists and
  would write to the desktop's real clipboard. The copy check therefore installs the clipboard stub before its first
  click, so it never touches the user's clipboard, and asserts the stub got the link. It tests a refused copy
  separately, with a clipboard that rejects and an `execCommand` that fails.
- Waiting: every wait polls. A page is ready once its heading is there and the DOM has gone 250ms without a change.
  A state that must not change (a click inside the modal, Escape keeping a choice) must hold for 400ms. A failure
  message describes the state at the timeout.
- Requests to the driver and the gallery ignore `http_proxy` and its kin.

### Status: system webkit2gtk

Engine: webkit2gtk-4.1 2.52.5 (Arch package 2.52.5-2) through WebKitWebDriver, MiniBrowser `--automation`; user
agent `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/60.5 Safari/605.1.15`.
`WebKitWebDriver --version` prints only its usage, so the version is the session's `browserVersion`. Run on Arch
Linux, November 2026: several full runs in a row, all passing.

| Check | Ported from | Result | Notes |
| --- | --- | --- | --- |
| modal | test_widgets.Modal | pass | `<dialog>` opens, Tab and Shift+Tab stay inside, Escape, backdrop, Close and Not now close it, focus returns to the opener |
| dropdown_menu | test_dropdown_menu | pass | Enter and ArrowUp open, arrows rove past the disabled item and wrap, Enter chooses, Escape returns focus |
| select | test_widgets.Elements (dropdown by keyboard) | pass | |
| combobox | test_combobox | pass | typing filters, Enter takes, Escape closes then clears |
| tabs | test_widgets.Tabs | pass | |
| rating | test_rating | pass | includes the half-star steps |
| accordion | test_widgets.Accordion | pass | |
| command_palette | test_navigation (gallery search) | pass | Ctrl+K opens it, typing filters, Enter goes to the entry |
| copy_button | test_copy_button | pass | a stub clipboard (the real one is never touched); a refused copy says to select the text |
| dropzone | test_dropzone | pass | files chosen through the input (WebDriver send keys on the file input) |
| tree_view | test_tree_view | pass | |
| resizable | test_resizable | pass | a real WebDriver pointer drag on the handle, captured off it, stops at the limit and ends on release |
| hover_card | test_hover_card | pass | a real WebDriver mouse resting on the trigger opens it at 1280 and moving away closes it; at 700 hovering does nothing (the web path; the desktop path is the smoke window's `hover-card-opens`) |
| console | (every suite's `pg.errs == []`) | pass | 15 pages, no page error, rejection or console.error |
| sideways | test_widgets.Phone | pass | the same 15 pages at 390 (iframe) and 1280 |

No check failed, so no library or gallery bug was found here. The rest of the suites (the other hover checks, touch,
drag, scroll snap, the phone sheets) are not ported; Playwright's WebKit or a macOS run is still the way to cover them.

## Known differences to watch for

These are general WebKit differences. The system webkit2gtk run above found none of them in the checks it covers
(modal `<dialog>`, keyboard menus and lists, HoverCard hover, the clipboard); the rest are unconfirmed.

- `<dialog>` and the `popover` attribute: support came late in WebKit and light-dismiss timing differs.
- `:has()`: supported in WebKit, but the invalidation of styles that depend on it has differed.
- Scroll snap: snap points and `scrollend` timing differ, which matters to the carousel and marquee checks.
- Clipboard: `navigator.clipboard` requires a user gesture, and the Playwright tests stub it.
