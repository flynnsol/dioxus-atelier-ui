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

## Status

**WebKit has not run on the development machine yet** (Arch Linux, November 2026). Playwright 1.64.1 installs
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

So no suite has a WebKit result yet. The suites to run first are the interactive ones: test_menubar,
test_dropdown_menu, test_context_menu, test_navigation_menu, test_header_menu, test_command_palette,
test_combobox, test_select_tab, test_tabs, test_accordion, test_rating, test_field, test_dropzone,
test_tree_view, test_resizable, test_sidebar, test_navigation, test_popover, test_hover_card, test_alert_dialog,
test_drawer, test_calendar, test_date_picker, test_data_table, test_marquee, test_checkbox, test_badge,
test_chat, and test_widgets (Layout, Modal, Carousel, PalettePicker, Phone, Elements; run Phone on its own).
Record each one here as it passes, with any difference that needs a WebKit-specific expectation.

## Known differences to watch for

These are general WebKit differences. None has been confirmed against this library yet.

- `<dialog>` and the `popover` attribute: support came late in WebKit and light-dismiss timing differs.
- `:has()`: supported in WebKit, but the invalidation of styles that depend on it has differed.
- Scroll snap: snap points and `scrollend` timing differ, which matters to the carousel and marquee checks.
- Clipboard: `navigator.clipboard` requires a user gesture, and the tests stub it.
