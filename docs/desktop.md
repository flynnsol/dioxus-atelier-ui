# Desktop

How to use Atelier UI in a Dioxus desktop app, and what the desktop smoke app checks. Back to the [README](../README.md).

Two pages go deeper: [desktop-fallbacks.md](desktop-fallbacks.md) lists every wasm-only path in the library and what it does on desktop, and [desktop-engines.md](desktop-engines.md) covers running the browser tests on WebKit, the engine of the macOS and Linux webviews.

## Setup

For a Dioxus desktop (webview) app, enable `desktop` on both crates:

```toml
dioxus = { version = "0.7.10", features = ["desktop"] }
atelier-ui = { git = "https://github.com/flynnsol/dioxus-atelier-ui", tag = "v0.1.0", features = ["desktop"] }
```

Then call `atelier_ui::desktop_links::use_desktop_links()` once in your root component. Without it, dioxus-desktop sends every link click, `#fragment` ones included, to the system opener. With it, in-page links scroll in the window and off-origin `http`, `https`, `mailto` and `tel` links open in the system browser. `use_desktop_links_with(|url| ...)` hands those off-origin URLs to your own function instead.

## The smoke app

`crates/desktop-smoke` is a desktop app that renders one section for each of these components, across the categories: Button, Badge, Rating, Select, Combobox, CodeBlock, CopyButton, Dropzone, Tabs, Accordion, Modal, Popover, DropdownMenu, CommandPalette, ToastRegion, DataTable, Calendar, DatePicker, TreeView, CountUp, StatTile, Marquee, PointerVars, Carousel, Sidebar, Resizable and Drawer. The list of sections, each with the markup it must hold, is `SECTIONS` in `crates/desktop-smoke/src/lib.rs`. It does not reuse the gallery's demos, because the gallery is a web-only binary whose pages depend on its router and test helpers. It inlines `PALETTES_SRC`, `TOKENS_SRC` and `COMPONENTS_SRC` in `<style>` tags, because a plain `cargo run` has no `dx` bundle to serve `asset!` files from.

```sh
cargo run -p desktop-smoke                                  # open the window
ATELIER_SMOKE_EXIT_AFTER_MS=20000 cargo run -p desktop-smoke # or --smoke (10s): check the page, report, close
cargo test -p desktop-smoke                                  # the checks below
```

Three more sections check desktop fallbacks: a `Reveal` at the top, and a Modal and a Drawer that are open from the start. The Calendar has no value, so it opens on today. A modal `<dialog>` makes the rest of the page inert (nothing outside it can take focus), so the parts the DAU-198 to DAU-200 end states drive live inside the open-on-load Modal: a DropdownMenu, a HoverCard, and a `dir="rtl"` Rating, TreeView, Menubar and Resizable. `dropdown-menu-keys`, which needs focus, starts only once the command palette check is done and no other dialog (the palette's, or the open-on-load Drawer's) is open. On launch the page sets the window to 1024 by 800 logical pixels. Logical pixels are CSS pixels whatever the display's scale (here the default window was only 568 CSS pixels wide), so the page is at least 48rem wide and a HoverCard opens beside its trigger; `hover-card-opens` also requires `matchMedia('(min-width: 48rem)')` to match, so a screen too small for that window fails rather than passing unchecked.

With `ATELIER_SMOKE_EXIT_AFTER_MS` the app checks the page in the webview every 100ms. It stops when every section holds its component, the tokens apply and every end state in `END_STATES` holds, or when the given time has passed. Some end states script their own clicks, keys or pointer events in the page. Then it prints `atelier-smoke: ok sections=N/N styled=true ends=E/E missing=- utc-differs=true`, where N is the number of entries in `SECTIONS` and E the number in `END_STATES` (`utc-differs`: whether the webview's local date was not the UTC date) and closes itself with exit code 0, or prints `atelier-smoke: FAILED ...` (with `missing=` naming the end states that do not hold; one that knows why says so, as `dropdown-menu-keys(waits-for:drawer-dialog-open)`) and exits 1. After a complete report, it raises the window's minimum so the page (not the window) keeps 360×480, asks the window to shrink below it, and prints `atelier-smoke: min-size=ok WxH page=360x480 ...` (the window is 412x579 on GNOME Wayland, where the shadow and header bar count as inner), `min-size=unverified` when the window manager left the size unchanged (the launch test then warns), or `min-size=FAILED` (the page went below 360×480) and exits 1. If the check itself has not answered 10 seconds after that deadline, a watchdog prints `FAILED` and exits 2, so the app cannot hang.

## What is verified

What is verified (by `cargo test -p desktop-smoke`, which `cargo test --workspace` includes):

- The library compiles natively with the `desktop` feature, and the smoke app compiles and links against webkit2gtk and GTK 3 on Linux.
- Each section in `SECTIONS` renders with `dioxus-ssr` on the native target without panicking, and contains its component's own markup.
- `tests/launch.rs` opens the real window with that check. Each section must hold its component's markup, and `--space-4` must resolve on `<html>`. Every end state in `END_STATES` must also be reached with no user input; the ones that need clicks, keys or a pointer script them in the page themselves:
  - `count-up-final`: CountUp shows 12,500 (no tween on desktop);
  - `reveal-shown`: the Reveal gained `.in` and is at opacity 1 (desktop delivers `onvisible`);
  - `marquee-visible`: the Marquee content is laid out and visible;
  - `carousel-active`: the active Carousel slide is shown;
  - `modal-opens`: the open-on-load Modal's `<dialog>` is open;
  - `theme-applied`: ThemeProvider's scripts set `<html data-theme>`;
  - `palette-ime-enter`: an Enter with IME key code 229 (as WebKit sends after `compositionend`) runs no command, and a plain Enter does;
  - `copy-button-stub`: with `navigator.clipboard` and `execCommand` stubbed (the real clipboard is never touched), a copy reads Copied and reports `true`, and a refused one reads Copy failed and reports `false`;
  - `links-stay-in-window`: off-origin links go to the system opener (only recorded in smoke mode) and `#fragment` links stay in the window;
  - `resizable-drag`: a press on the Resizable handle and an 80px move grow the panel before it by exactly 80px in percent of the pair (the webview measures the panels), and the release ends the drag;
  - `carousel-swipe`: a press on a slide asks the webview to capture that pointer on the track, and a release 80px to the left shows the second slide;
  - `pointer-vars-follow`: a pointer a quarter across and three quarters down the PointerVars element sets `--mx`, `--my`, `--px` and `--py` to match;
  - `drawer-drag`: a slow drag on the open-on-load Drawer's handle past a third of the panel closes it (the webview measures the panel);
  - `calendar-local-today`: the webview's local date is drawn in the Calendar and is the day marked today, not the native UTC date. The test runs the window in UTC+14 or UTC-12, picked when it launches to be at least an hour clear of that zone's date change, and requires `utc-differs=true`. Near midnight UTC a run can still straddle the change; the test then relaunches once.
  - `dropdown-menu-keys`: opening the DropdownMenu focuses its first item, End, Home, ArrowDown and type-ahead each focus the right item, and a mouse hover moves focus only after the mouse has really moved;
  - `rtl-arrows`: once each right-to-left part is marked `data-direction` (its direction is cached in Rust), one ArrowLeft moves the Rating, TreeView, Menubar and Resizable forward;
  - `rtl-resizable-drag`: then a script-made drag 80px to the left on that Resizable's handle grows the first panel (the one on the right);
  - `hover-card-opens`: a mouse that enters and leaves the HoverCard at once leaves it closed, and one that stays opens it.
- The test fails in any of these cases:
  - the binary exits with a non-zero code;
  - stderr contains panic text;
  - the report is anything other than `ok sections=N/N styled=true ends=E/E missing=- utc-differs=true`, with N and E as above (after the one relaunch), or `min-size` is `FAILED`;
  - anything was handed to the system opener (the test points `$BROWSER` at a script that only records it);
  - the window has not closed itself within 60s (`ATELIER_SMOKE_LAUNCH_TIMEOUT_SECS`). The binary then runs in its own process group, and the test kills the whole group with SIGKILL, WebKit helper processes included.

The launch test needs a reachable display (`DISPLAY` or `WAYLAND_DISPLAY`):

- With no display variable set, the test fails and says a display is required.
- With a variable set but the display unreachable, GTK cannot start, so the binary exits non-zero and the test fails with the same message.
- On a headless machine, either set `ATELIER_SMOKE_SKIP_LAUNCH=1` or leave the crate out. With the variable set, the test passes without launching anything, and `warning: desktop launch NOT verified (ATELIER_SMOKE_SKIP_LAUNCH=1)` appears in the normal `cargo test` output. That warning is the only sign that the window was not checked.

## Fixed for desktop

[desktop-fallbacks.md](desktop-fallbacks.md) lists every wasm-only path in the library, what it does on desktop and how that was checked. Gaps fixed for desktop so far:

- Modal, Drawer and AlertDialog open and close through scripts in the webview. Before this, they never opened on desktop.
- Type-ahead in Select, DropdownMenu and TreeView, and the Drawer's flick speed, use a running native clock. Before this, the clock was always 0.
- A Calendar without `today` uses the webview's local date.
- The command palette ignores the Enter that confirms an IME composition (key code 229).
- With `use_desktop_links` (which the smoke app calls), in-page links stay in the window and off-origin ones open in the system browser. Left alone, dioxus-desktop sends every link, `#fragment` ones included, to the system opener. The window has a minimum size.
- Resizable handles resize by pointer drag: the webview measures the panels and captures the pointer.
- A Carousel swipe captures its pointer on the track, so a swipe that ends off the track still counts.
- A slow drag on the Drawer handle past a third of the panel closes it: the webview measures the panel.
- PointerVars effects (Spotlight, Tilt, Magnet) follow the pointer: a listener in the webview sets the variables.
- Inside a DropdownMenu (and a ContextMenu), the arrow keys, Home, End, type-ahead and mouse hover work: the items and the pointer mark are read from the webview.
- In right-to-left pages the arrow keys are mirrored in the Menubar, TreeView, Rating and Resizable, and so is a Resizable drag: each reads its direction from the webview once, on mount.
- A mouse hover opens a HoverCard from 48rem: each card watches the media query ahead of the pointer.
- The fallback focus script tries at once before waiting for frames, so fast keys are less likely to reach the previous item.

## What is not verified

- Interaction on desktop beyond the end states above: real clicks and keys, focus traps, a real OS drag and drop and the native file dialog (neither can be made in a test; `DroppedFile::path` is checked through the change event a pick becomes, see [desktop-fallbacks.md](desktop-fallbacks.md)), the real clipboard (only a stub is checked), closing dialogs, and opening the popover. The known desktop gaps are listed in [desktop-fallbacks.md](desktop-fallbacks.md) for DAU-196:
  - a `dir` changed after a component mounts is not seen on desktop.
- Motion beyond the end states above: whether the CSS animations look right in the webview, and whether WebKitGTK passes the system's reduced-motion setting to CSS.
- Visual appearance beyond "a token resolves". Nobody compares the window with the web gallery.
- Loading the stylesheets and fonts through `asset!` (the `Styles` and `Fonts` components, or `with_static_head`) in a `dx`-bundled desktop app. The fonts are not loaded in the smoke app.
- Every component not on the smoke page, and macOS and Windows (only Linux with WebKitGTK has been run).
- Most browser test suites on a desktop webview engine: `tests/desktop/run_webkit.py` runs 15 interactive checks in the system webkit2gtk (see [desktop-engines.md](desktop-engines.md)).

## Building the workspace natively

Building any part of the workspace natively (`cargo test --workspace` and `cargo clippy --workspace`) now needs the desktop system libraries: on Linux, webkit2gtk-4.1, GTK 3 and libxdo. To avoid them, run `cargo test -p atelier-ui -p gallery` (and `cargo clippy -p atelier-ui -p gallery --all-targets`), which leave the smoke crate out. `cargo check --workspace --target wasm32-unknown-unknown` still passes. On wasm32 the crate leaves out the desktop renderer, and its `main` does nothing.
