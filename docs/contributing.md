# Contributing

The repository layout, how to build and test it, and how to add a component. Back to the [README](../README.md).

## Repository layout

- `crates/atelier-ui`: the library
- `gallery`: a web app showing every component with its code (`cd gallery && dx serve`)
- `crates/desktop-smoke`: a Dioxus desktop app that renders a curated set of components (see [Desktop](desktop.md))
- `tests/browser`: browser tests for the widgets and the gallery's navigation

## Requirements

- Rust (2021 edition) with the `wasm32-unknown-unknown` target
- The Dioxus CLI (`dx`) to run the gallery

## Develop

```sh
cargo test                 # library and gallery tests (server-side rendering)
cd gallery && dx serve     # run the gallery
```

`cargo test --workspace` also builds the desktop smoke app, which needs the desktop system libraries: see [Building the workspace natively](desktop.md#building-the-workspace-natively). Keep browser-only crates wasm32-only: see [Animation is wasm-only](components.md#animation-is-wasm-only).

## Continuous integration and the live gallery

`.github/workflows/ci.yml` runs on pushes to `main`, on pull requests and on manual dispatch: `cargo test --workspace` (with `ATELIER_SMOKE_SKIP_LAUNCH=1`, since CI has no display), clippy with `-D warnings` and the wasm32 check, on the Rust version pinned in the workflow (`RUST_VERSION`). On `main` (and on a manual dispatch) it then builds the gallery with `tools/build_pages.sh` and deploys it to GitHub Pages at <https://flynnsol.github.io/dioxus-atelier-ui/>. The deploy job runs only for `main`, and skips itself while the repository is private.

`tools/build_pages.sh [out-dir]` builds the same site locally (default `target/pages`). It passes `--base-path dioxus-atelier-ui` to `dx build`, so the site only works when served under `/dioxus-atelier-ui/`; `dx serve` and the browser tests keep serving at `/`.

## Tests

Work is test-first: write the failing test, then the code. Tests render components with `dioxus-ssr`; the browser tests cover behaviour that needs a real browser (Playwright, Chromium and Firefox). Setup is in the docstring of `tests/browser/test_widgets.py`. Both browser test files share one build, server and set of settings (`GALLERY_URL`, `ATELIER_UI_TARGET_DIR`, `ATELIER_CHROME`, `ATELIER_FIREFOX`, and `ATELIER_BROWSERS`, which adds WebKit as an opt-in engine: see [desktop-engines.md](desktop-engines.md)) through `tests/browser/harness.py`, so running them together builds once:

```sh
.venv/bin/python -m unittest discover -s tests/browser     # every browser test
.venv/bin/python tests/browser/test_navigation.py          # or one file
```

## Adding a component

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
