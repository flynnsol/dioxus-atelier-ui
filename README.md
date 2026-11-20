<p align="center">
  <img src="docs/images/banner.png" alt="Atelier UI" width="100%">
</p>

Animated, themeable Dioxus component library built from the Atelier recipes.

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/rust-1.98-orange.svg)
![Dioxus](https://img.shields.io/badge/dioxus-0.7-blueviolet.svg)

Atelier UI turns the Atelier design recipes into reusable [Dioxus](https://dioxuslabs.com) 0.7 components, so new sites start polished instead of rebuilding the same hero, tabs and modal each time. It is plain CSS plus Rust components: CSS does the motion, Rust decides when. It has light and dark themes, seven palettes, bundled fonts, keyboard and ARIA support and reduced-motion handling throughout. It works on the web, in fullstack apps and on the desktop.

It is designed to be used with Claude Code: the components follow the Atelier skills, so Claude can build pages from them.

## See it

The [live gallery](https://flynnsol.github.io/dioxus-atelier-ui/) shows every component with its code.

![The Atelier UI gallery home page in the light theme](docs/images/gallery.png)

## Install

Add it by git, with the feature for your target. It is not published to crates.io (`publish = false`).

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

For a desktop app, use the `desktop` feature: see [Desktop](docs/desktop.md).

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

`dx` links the stylesheets and fonts in the page `<head>` at build time. Your own CSS overrides them in any order, because the library's CSS is in cascade layers.

## Theming

`ThemeProvider` follows the system's light or dark setting until the user picks one, and remembers the choice and the palette. Change them with `use_theme()`, or restyle with CSS variables such as `--color-accent`. See [Styles and theming](docs/styles-and-theming.md).

## Components

| Category | Module | For example |
| --- | --- | --- |
| Elements | `atelier_ui::elements` | `Button`, `Select`, `Combobox`, `Table`, `Tooltip`, `Drawer`, chat and agent UI such as `PromptInput` and `ToolCall` |
| Widgets | `atelier_ui::widgets` | `Tabs`, `Accordion`, `Modal`, `Carousel` |
| Typography | CSS classes | `.h1` to `.h4`, `.lead`, `.muted`, `.prose` |
| Motion | `atelier_ui::motion` | `Reveal`, `CountUp`, `PointerVars`, the `Hover` effects |

The [gallery](https://flynnsol.github.io/dioxus-atelier-ui/) has the full set. [Components](docs/components.md) lists each one with what it does.

## Documentation

- [Components](docs/components.md): every component, accessibility, and why animation is wasm-only
- [Styles and theming](docs/styles-and-theming.md): stylesheets, cascade layers, first paint, fonts, themes, palettes and tokens
- [Desktop](docs/desktop.md): desktop setup, the smoke app and what is verified
- [Desktop fallbacks](docs/desktop-fallbacks.md): each wasm-only path and what it does on desktop
- [Desktop engines](docs/desktop-engines.md): the browser tests on WebKit
- [Gallery dogfood audit](docs/gallery-dogfood-audit.md): how the gallery is built from the library
- [Contributing](docs/contributing.md): repository layout, develop, tests and adding a component

## License

MIT. See [LICENSE](LICENSE).
