# Atelier UI

Animated, themeable Dioxus component library built from the Atelier recipes.

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/rust-1.98-orange.svg)
![Dioxus](https://img.shields.io/badge/dioxus-0.7-blueviolet.svg)

## Description

Atelier UI turns the Atelier design recipes into reusable [Dioxus](https://dioxuslabs.com) 0.7 components, so new sites start polished instead of rebuilding the same hero, tabs and modal each time. It is plain CSS plus Rust components: CSS does the motion, Rust decides when. It includes light and dark themes, seven palettes, bundled fonts and a gallery app.

It is designed to be used with Claude Code: the components follow the Atelier skills, so Claude can build pages from them. Use it as a git dependency; it is not published to crates.io (`publish = false`).

## Features

- Elements, widgets and motion primitives, listed under [Components](#components)
- Light and dark themes and seven palettes, with the choice remembered
- Keyboard support, ARIA state and reduced-motion handling throughout
- A gallery app that shows every component with its code

## Repository layout

- `crates/atelier-ui`: the library
- `gallery`: a web app showing every component with its code (`cd gallery && dx serve`)
- `crates/desktop-smoke`: a Dioxus desktop app that renders a curated set of components (see [Desktop](#desktop))
- `tests/browser`: browser tests for the widgets and the gallery's navigation

## Getting started

### Requirements

- Rust (2021 edition) with the `wasm32-unknown-unknown` target
- The Dioxus CLI (`dx`) to run the gallery

### Install

Add it by git, with the feature for your target:

```toml
[dependencies]
dioxus = { version = "0.7.10", features = ["web", "router"] }
atelier-ui = { git = "https://github.com/flynnsol/dioxus-atelier-ui", tag = "v0.1.0", features = ["web"] }
```

For a fullstack app, enable `web` on the client build and `server` on the server build, the same way you do for `dioxus` itself:

```toml
[features]
web = ["dioxus/web", "atelier-ui/web"]
server = ["dioxus/server", "atelier-ui/server"]
```

## Usage

Wrap the app in `ThemeProvider`, then use components from the prelude:

```rust
use atelier_ui::prelude::*;
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        ThemeProvider {
            Hero {
                tag: "New",
                title: "Hello, Atelier",
                lede: "Animated and themeable.",
                actions: rsx! { Button { variant: ButtonVariant::Primary, "Get started" } },
            }
        }
    }
}
```

### Styles and fonts

The stylesheets (`atelier-fonts.css`, `atelier-palettes.css`, `atelier-tokens.css`, `atelier-ui.css`) are declared with `asset!` and `with_static_head(true)`, so `dx` links them in the page `<head>` at build time and the first paint already has styles. The files are written in source-path order, so your own stylesheet may come before or after them. Either way it wins: the library's CSS is in cascade layers (`@layer atelier.fonts, atelier.tokens, atelier.palettes, atelier.components`, declared at the top of every sheet), and any unlayered CSS beats layered CSS whatever the order, so `:root { --text-display: 7rem; }` in your stylesheet overrides the token. If your app uses layers of its own, declare them after `atelier` (for example `@layer atelier, app;` at the top of your stylesheet) so they win too. One exception runs the other way: in layers, `!important` reverses, so a layered `!important` beats an unlayered one. The library's only `!important` declarations are in its `prefers-reduced-motion: reduce` rules (transitions and animations cut to near zero or off) and a scroll-timeline `animation-duration` in Tabs. An `!important` in your stylesheet does not override those.

The first paint is smoother with a small `index.html`. The gallery's (`gallery/index.html`) shows how to:

- apply the stored theme and palette before the first paint, for a client-rendered app (with server rendering, `ThemeProvider` already puts this script in the `<head>`);
- preload the two above-the-fold fonts (`space-grotesk-700.woff2`, `inter-400.woff2`);
- hold the app invisible until the fonts are ready.

For apps that do not use static head links, `Styles` loads the palettes, tokens and component styles from Rust in the same order, and `Fonts` loads the fonts.

Bundled fonts are Space Grotesk (headings) and Inter (body), Latin subset, SIL OFL 1.1. See `crates/atelier-ui/assets/fonts/README.md`.

### Theming

`ThemeProvider` sets `data-theme` (`light` or `dark`) and `data-palette` on `<html>`. The choice follows the system until the user picks one, and is remembered in `localStorage` under `atelier-theme` and `atelier-palette`.

Read and change it from any component below the provider:

```rust
let theme = use_theme();
theme.toggle();
theme.set(Theme::Dark);
theme.set_palette(Palette::PlumDusk);
```

The seven palettes: Olive Mist, Ember Night, Meadow Cream, Emerald Lab (the default), Ink and Coral, Ocean Glass, Plum Dusk. They are generated by `tools/gen_palettes.py`.

Components use only CSS variables from `atelier-tokens.css`. To restyle, override them after the library's CSS:

```css
:root {
    --color-accent: #e4572e;
    --radius-card: 12px;
}
```

Main tokens: `--color-bg`, `--color-surface`, `--color-surface-alt`, `--color-text`, `--color-text-muted`, `--color-accent`, `--color-accent-hover`, `--color-accent-text`, `--color-accent-contrast`, `--color-border`, `--color-danger`, `--font-display`, `--font-body`, `--space-*`, `--text-*`, `--radius-card`, `--radius-pill`, `--dur-*`, `--ease-*`.

## Components

**Elements** (`atelier_ui::elements`): `Button`, `Badge` (a pill label with an optional leading dot or icon and a named remove button), `Card`, `Input`, `Textarea`, `Select` (a custom drop-down with keyboard support and optional option descriptions), `Combobox` (a text input with a list that narrows as you type; one value, or with `multiple` many, shown as removable chips), `ThemeToggle` (a light and dark switch, remembered, under `ThemeProvider`), `PalettePicker` (a drop-down of the seven palettes with their swatches, remembered), `Field` (label, hint and error wired for assistive technology, with an optional `maxlength` and a characters-left count spoken only near the limit), `Nav`, `Hero`, `Section`, `Footer`, `Kbd` (a key cap for shortcuts), `Spinner` (a status ring that holds still for reduced motion), `Checkbox` (with a mixed state), `Switch`, `Skeleton` (a loading placeholder), `Separator` (with an optional label), `AspectRatio`, `RadioGroup` (arrow keys with a roving tab stop), `Progress`, `EmptyState`, `Alert` (info, success, warning and danger, with an optional close), `Banner` (a full-width announcement bar with an action and a controlled dismiss), `Breadcrumb` (with `BreadcrumbItem`; collapses a long middle), `Avatar` and `AvatarGroup` (a picture or initials in a circle; a group counts the rest), `Slider` (a native range input), `Rating` (a star rating input as a radio group whose arrows follow the text direction, with optional half-star steps and a Clear button, or a read-only display with half stars), `StatTile` (a key figure that counts up, with a trend read as an arrow and words, coloured by whether the move is good), `PricingCard` (a plan card with a price, features marked included or not in words, a full-width call to action and a highlighted variant with a badge; `.pricing-card-grid` sets cards side by side at equal heights and stacks them on a phone), `Testimonial` (a quote in a figure with the person's avatar, name and role in its caption, large or compact), `FeatureGrid` (a list of features, each an icon, a title and its text, in up to 2, 3 or 4 auto-fit columns, one on a phone; a feature with a link is one focus target named by its title), `Timeline` (an ordered list of dated events joined by a line, done, current or upcoming in shape and fill as well as colour, oldest or newest first), `Toggle` and `ToggleGroup` (pressed buttons; a group presses one or many, with a roving tab stop), `ButtonGroup` (buttons joined into one control), `InputGroup` (an input with a text, icon or button prefix or suffix inside one border), `OtpInput` (a one-time code, one box per character, with auto-advance, paste and backspace), `Pagination` (page links with an ellipsis and a compact form), `Stepper` (numbered steps marked done, current or upcoming in words and by marker shape; done steps can go back), `ScrollArea` (a scroll container with edge shadows and keyboard focus), `TreeView` (a WAI-ARIA tree that expands and collapses, such as a file tree, with arrow keys, type-ahead and one selected row), `Table` (a semantic, responsive table with a sticky header and row states), `Tooltip` (a hover and focus tip with a delay and Escape), `CodeBlock` (a code block with a language label and a copy button), `CopyButton` (copies text anywhere and confirms it, with a polite announcement and an icon-only form), `Message` and `Bubble` (one turn of a conversation, for the person or the reply, with an actions slot), `PromptInput` (a growing message box with a send button; Enter sends, Shift+Enter adds a line), `Suggestions` and `Suggestion` (short prompts that send in one click), `Reasoning` (a collapsible block for a reply's thinking), `Attachments` and `Attachment` (file chips with a type icon or image preview, a size and a remove button), `Dropzone` (a file picker and drop target in one that checks type and size, lists the files with remove buttons and announces what was added or turned away), `InlineCitation` and `Sources` (a numbered citation with a source card, and a sources list), `Streaming` (a caret or pulse that marks text still arriving), `Marquee` (a looping row of items that pauses on hover, on focus and with a Pause button, and holds still for reduced motion), `ToolCall` (a tool call card with a running, done or failed state), `ChainOfThought` and `ChainOfThoughtStep` (a summary that expands into the steps a reply took, with how long it thought), `Task` and `Queue` (steps with a pending, running, done or failed state; a queue splits them into remaining and done with counts), `Plan` (the planned steps with a progress bar and the current step marked), `SubagentRun` (a nested run with its own tool calls and result, folding away when done), `Trace` (a timeline of nested steps with duration bars on one scale), `Questionnaire` (multi-step single and multiple choice questions with an Other box and a review step), `Confirmation` (an approve or deny prompt for an action, with an optional always allow and the decision announced once), `Terminal` (a command and its streaming output with scrollback, ANSI colours mapped to tokens and a copy button), `StackTrace` (a failed call with collapsible library frames, the reader's own frames highlighted and a copy button), `TestResults` (a test run summary with counts, a proportion bar, suites that open on failures and the failure text), `Checkpoint` (a marker in a conversation with a Restore button, current or past), `ContextMeter` (a context window meter with a breakdown on hover or focus and warnings near the limit), `ModelSelector` (a model menu and an effort menu with descriptions in the lists), `ToastRegion` (a live region with a queue, auto-dismiss and pause on hover), `MessageScroller` (stays pinned to the bottom while text streams), `Popover` (content anchored to a trigger, with flip), `Drawer` and `Sheet` (a modal panel from any edge).

**Widgets** (`atelier_ui::widgets`): `Tabs` and `TabPanel`, `Accordion` and `AccordionGroup`, `Modal` (a `<dialog>` with focus handling), `Carousel` (keyboard and swipe).

**Typography** (CSS classes in `atelier-ui.css`, no component needed): `.h1` to `.h4` (heading styles for any element), `.lead` (a larger, quieter opening paragraph) and `.muted` (captions and supporting lines), plus `.prose`, a wrapper for long-form text that styles the plain `h1`-`h4`, `p`, `ul`/`ol`, `blockquote`, inline `code`, `pre`, `a` and `hr` inside it from the tokens.

**Motion** (`atelier_ui::motion`): `Reveal` (fade and rise on scroll, with stagger), `CountUp`, `PointerVars` (pointer position as CSS variables for spotlight, tilt and magnet effects), and the `Hover` effects (`Arrow`, `Underline`, `Roll` with `RollText`, `Zoom`, `IconPop`, `Glow`, `Shine`).

Run the gallery to see each one with its code.

## Accessibility

Controls are keyboard operable, state is exposed with ARIA, touch targets are at least 44px tall, and every animation is switched off under `prefers-reduced-motion` (`CountUp` jumps to its final value, `Reveal` shows everything at once). `prefers_reduced_motion()` is available if you need the check in Rust.

## Animation is wasm-only

The animation crates (`dioxus-motion`, `web-sys`, `wasm-bindgen`) are declared under `[target.'cfg(target_arch = "wasm32")'.dependencies]` in `crates/atelier-ui/Cargo.toml`. As a plain dependency, `dioxus-motion` breaks hydration in fullstack (server) builds. On the server the components render their final state, so the server HTML already reads correctly and the browser takes over.

If you add a motion feature to this library, keep browser-only crates under that wasm32 section and never as plain dependencies.

## Desktop

For a Dioxus desktop (webview) app, enable `desktop` on both crates:

```toml
dioxus = { version = "0.7.10", features = ["desktop"] }
atelier-ui = { git = "https://github.com/flynnsol/dioxus-atelier-ui", tag = "v0.1.0", features = ["desktop"] }
```

Then call `atelier_ui::desktop_links::use_desktop_links()` once in your root component. Without it, dioxus-desktop sends every link click, `#fragment` ones included, to the system opener. With it, in-page links scroll in the window and off-origin `http`, `https`, `mailto` and `tel` links open in the system browser. `use_desktop_links_with(|url| ...)` hands those off-origin URLs to your own function instead.

`crates/desktop-smoke` is a desktop app that renders one section for each of these components, across the categories: Button, Badge, Rating, Select, Combobox, CodeBlock, CopyButton, Dropzone, Tabs, Accordion, Modal, Popover, DropdownMenu, CommandPalette, ToastRegion, DataTable, Calendar, DatePicker, TreeView, CountUp, StatTile, Marquee, PointerVars, Carousel, Sidebar, Resizable and Drawer. The list of sections, each with the markup it must hold, is `SECTIONS` in `crates/desktop-smoke/src/lib.rs`. It does not reuse the gallery's demos, because the gallery is a web-only binary whose pages depend on its router and test helpers. It inlines `PALETTES_SRC`, `TOKENS_SRC` and `COMPONENTS_SRC` in `<style>` tags, because a plain `cargo run` has no `dx` bundle to serve `asset!` files from.

```sh
cargo run -p desktop-smoke                                  # open the window
ATELIER_SMOKE_EXIT_AFTER_MS=20000 cargo run -p desktop-smoke # or --smoke (10s): check the page, report, close
cargo test -p desktop-smoke                                  # the checks below
```

Three more sections check desktop fallbacks: a `Reveal` at the top, and a Modal and a Drawer that are open from the start. The Calendar has no value, so it opens on today. A modal `<dialog>` makes the rest of the page inert (nothing outside it can take focus), so the parts the DAU-198 to DAU-200 end states drive live inside the open-on-load Modal: a DropdownMenu, a HoverCard, and a `dir="rtl"` Rating, TreeView, Menubar and Resizable. `dropdown-menu-keys`, which needs focus, starts only once the command palette check is done and no other dialog (the palette's, or the open-on-load Drawer's) is open. On launch the page sets the window to 1024 by 800 logical pixels. Logical pixels are CSS pixels whatever the display's scale (here the default window was only 568 CSS pixels wide), so the page is at least 48rem wide and a HoverCard opens beside its trigger; `hover-card-opens` also requires `matchMedia('(min-width: 48rem)')` to match, so a screen too small for that window fails rather than passing unchecked.

With `ATELIER_SMOKE_EXIT_AFTER_MS` the app checks the page in the webview every 100ms. It stops when every section holds its component, the tokens apply and every end state in `END_STATES` holds, or when the given time has passed. Some end states script their own clicks, keys or pointer events in the page. Then it prints `atelier-smoke: ok sections=N/N styled=true ends=E/E missing=- utc-differs=true`, where N is the number of entries in `SECTIONS` and E the number in `END_STATES` (`utc-differs`: whether the webview's local date was not the UTC date) and closes itself with exit code 0, or prints `atelier-smoke: FAILED ...` (with `missing=` naming the end states that do not hold; one that knows why says so, as `dropdown-menu-keys(waits-for:drawer-dialog-open)`) and exits 1. After a complete report, it raises the window's minimum so the page (not the window) keeps 360×480, asks the window to shrink below it, and prints `atelier-smoke: min-size=ok WxH page=360x480 ...` (the window is 412x579 on GNOME Wayland, where the shadow and header bar count as inner), `min-size=unverified` when the window manager left the size unchanged (the launch test then warns), or `min-size=FAILED` (the page went below 360×480) and exits 1. If the check itself has not answered 10 seconds after that deadline, a watchdog prints `FAILED` and exits 2, so the app cannot hang.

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

[docs/desktop-fallbacks.md](docs/desktop-fallbacks.md) lists every wasm-only path in the library, what it does on desktop and how that was checked. Gaps fixed for desktop so far:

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

What is not verified:

- Interaction on desktop beyond the end states above: real clicks and keys, focus traps, a real OS drag and drop and the native file dialog (neither can be made in a test; `DroppedFile::path` is checked through the change event a pick becomes, see [docs/desktop-fallbacks.md](docs/desktop-fallbacks.md)), the real clipboard (only a stub is checked), closing dialogs, and opening the popover. The known desktop gaps are listed in [docs/desktop-fallbacks.md](docs/desktop-fallbacks.md) for DAU-196:
  - a `dir` changed after a component mounts is not seen on desktop.
- Motion beyond the end states above: whether the CSS animations look right in the webview, and whether WebKitGTK passes the system's reduced-motion setting to CSS.
- Visual appearance beyond "a token resolves". Nobody compares the window with the web gallery.
- Loading the stylesheets and fonts through `asset!` (the `Styles` and `Fonts` components, or `with_static_head`) in a `dx`-bundled desktop app. The fonts are not loaded in the smoke app.
- Every component not on the smoke page, and macOS and Windows (only Linux with WebKitGTK has been run).
- Most browser test suites on a desktop webview engine: `tests/desktop/run_webkit.py` runs 15 interactive checks in the system webkit2gtk (see [docs/desktop-engines.md](docs/desktop-engines.md)).

Building any part of the workspace natively (`cargo test --workspace` and `cargo clippy --workspace`) now needs the desktop system libraries: on Linux, webkit2gtk-4.1, GTK 3 and libxdo. To avoid them, run `cargo test -p atelier-ui -p gallery` (and `cargo clippy -p atelier-ui -p gallery --all-targets`), which leave the smoke crate out. `cargo check --workspace --target wasm32-unknown-unknown` still passes. On wasm32 the crate leaves out the desktop renderer, and its `main` does nothing.

## Develop

```sh
cargo test                 # library and gallery tests (server-side rendering)
cd gallery && dx serve     # run the gallery
```

Work is test-first: write the failing test, then the code. Tests render components with `dioxus-ssr`; the browser tests cover behaviour that needs a real browser (Playwright, Chromium and Firefox). Setup is in the docstring of `tests/browser/test_widgets.py`. Both browser test files share one build, server and set of settings (`GALLERY_URL`, `ATELIER_UI_TARGET_DIR`, `ATELIER_CHROME`, `ATELIER_FIREFOX`, and `ATELIER_BROWSERS`, which adds WebKit as an opt-in engine: see `docs/desktop-engines.md`) through `tests/browser/harness.py`, so running them together builds once:

```sh
.venv/bin/python -m unittest discover -s tests/browser     # every browser test
.venv/bin/python tests/browser/test_navigation.py          # or one file
```

### Adding a component

Each gallery page lives in one file, so a new component touches only its own file plus one line in two lists.

1. Create the library component in `crates/atelier-ui` (a `#[component] pub fn Name`), test-first.
2. Add `gallery/src/pages/<category>/<slug>.rs`, named after the slug with `_` for `-` (`radio-group` is `radio_group.rs`). It holds:
   - `pub fn demo() -> Element`, the live demo (usually `rsx! { NameDemo {} }` with the demo component below it);
   - `pub const SNIPPET: &str`, the code example shown under the demo;
   - `pub const MARKER: &str`, markup that only this page's demo renders;
   - a `#[cfg(test)] mod tests` for anything specific to this page.
3. In `gallery/src/pages/<category>/mod.rs`, add `pub mod <slug>;` and a `page!("<slug>", <slug>),` row to `PAGES`. The route, `snippets::snippet`, `snippets::all` and the shared page tests all read `PAGES`, so the new page's marker, snippet and code checks run without further edits. (Hover effects share one demo and are rows in the `effects!` list in `gallery/src/pages/hover.rs` instead.)
4. Add the registry line (name, category, slug, summary) to `gallery/src/registry.rs`, where it decides the sidebar, the URL and the previous and next links. A page that composes several components instead of showing one, such as Elements' Chat (a whole conversation), is an `Entry` of kind `EntryKind::Composition` listing them; its example must use each.
5. Run `cargo test -p gallery`.

## License

MIT. See [LICENSE](LICENSE).
