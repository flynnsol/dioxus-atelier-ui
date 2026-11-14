# Gallery dogfood audit (DAU-189)

The gallery website should be built from the library it shows. This lists every part of the site outside the
component demos (the `demo()` bodies show components on purpose), what draws it, and, where it is still written by
hand, why.

## What the tests enforce

`the_site_chrome_is_built_from_library_components` (`gallery/src/testing.rs`) scans every source file under
`gallery/src/` except the demo modules (`pages/elements`, `pages/foundations`, `pages/hover.rs`, `pages/motion`,
`pages/widgets`), with unit tests and line comments cut. It looks for these hand-written library parts:

- whole classes in a `class:` value: `btn`, `arrow`, `card`, `hero`, `pill`, `kbd`, `nav`, `sidebar`, `sidebar-nav`,
  `dropdown`, `brand`, `muted`
- rsx elements: `pre`, `header`, `footer`, `section`, `nav`, `button`, `a`, `ul`

Any use not in its `CHROME_ALLOWED` list fails. Each entry there is a file, the markup, an exact count and a reason, so
one more use fails, and so does one fewer (a stale entry). The entries are exactly these:

| File | Markup | Count | Why |
| --- | --- | --- | --- |
| `search.rs` | `button` element, `btn` class | 1 each | Search button: `Button` cannot pass `aria-haspopup`, `aria-expanded` or `aria-keyshortcuts` |
| `layout.rs` | `a` element | 1 | Skip link: the library styles `.skip-link` but has no component |
| `layout.rs` | `nav` element, `sidebar` class | 1 each | Components sidebar: the library `Sidebar` is a column from 48rem, not 64rem, and cuts long names short |
| `layout.rs` | `button` element | 1 | Components sidebar: its phone menu button |
| `layout.rs` | `ul` element | 1 | Components sidebar: its lists |
| `layout.rs` | `brand` class | 2 | Header and footer brand: `Nav` and `Footer` take the brand as markup; the library has no brand text component |
| `layout.rs` | `muted` class | 1 | Footer line: the library has no muted text component; `.muted` is its text helper |
| `pages/home.rs` | `muted` class | 1 | Home card counts: as above |
| `component_page.rs` | `section` element | 1 | Component page: `Section`'s title is an `h2`; the page's title is its `h1` |
| `component_page.rs` | `nav` element | 1 | Previous and next pager: `Pagination` is numbered pages, not named neighbours |
| `component_page.rs` | `ul` element | 1 | Accessibility notes: the library has no list component |

`gallery_css_repeats_no_library_rule` reads both stylesheets brace by brace, splits selector lists, and fails if
gallery.css has a rule with the same selector, inside the same at-rules, as atelier-ui.css. Its `CSS_OVERRIDES`
list (an intended override, with its reason) is empty.

The code-example checks find the library `CodeBlock` named "Code example" by its class and name, in any
attribute order.

## Every surface

| Surface | Uses | Why not the library, if not |
| --- | --- | --- |
| Header and primary nav (`layout.rs`) | `Nav`, router `Link`s with the library `link-draw` class; the brand is a `Link` with `.brand` | See `brand` above. |
| Components dropdown | `NavigationMenu`, `NavigationTrigger`, `NavigationPanel`, `NavigationLinkCard`; group and title as the `navigation-menu-group` markup `NavigationPanel` documents | |
| Search button | `Kbd` inside a hand-written `button.btn` | Allow-listed: see above. |
| Search dialog | `CommandPalette` | |
| Palette and theme controls | `PalettePicker`, `ThemeToggle` | |
| Skip link | `a.skip-link` | Allow-listed: see above. |
| Components sidebar | The gallery's own `nav.sidebar` in `layout.rs` | Allow-listed: see above, and Follow-ups. Its labels wrap between words (DAU-188), and the layout, sticky-sidebar and phone browser guards use its ids. |
| Footer | `Footer`, with `.brand` and `.muted` text | Allow-listed: see above. |
| Home | `Hero`, `Section`, `Card`, `Button` links (through the router) with `Arrow` | The category cards stay `Card`s: `FeatureGrid` needs an icon per feature, and its links reload the page. |
| Not found | `Hero` (text to the start), a `Button` link with `Arrow` | |
| Component page: title and summary | `section.section.container`, `h1.page-title`, `p.hero-lede` | Allow-listed: see above. |
| Component page: code example | `CodeBlock` (language "Rust", named "Code example") | |
| Component page: props | `Table` | |
| Component page: accessibility notes | `ul` | Allow-listed: see above. |
| Previous and next pager | Router `Link`s in `nav.page-turn` | Allow-listed: see above. |

## gallery.css

Removed: `.muted` (repeated the library rule) and `.code`, `.code code`, `.component-page-code .code` (the code
example is the library `CodeBlock`). What is left is page and demo layout, plus the styles of the hand-kept parts
above (the sidebar, the pager, the Search button's phone size) and header-only sizing of library parts
(`header.nav .palette-picker`, `.gallery-menu`). `.card h3` and `.card p` space the Home and demo card content.

## Follow-ups

- **Button: ARIA and router pass-through.** Let `Button` take extra ARIA attributes (`aria-haspopup`,
  `aria-expanded`, `aria-keyshortcuts`) and follow a router route on a plain click. The Search button could then be a
  `Button`, and the gallery's `routes::follow` helper could go.
- **Sidebar: breakpoint and wrapping options.** Let `Sidebar` choose the width it becomes a column at (the gallery
  needs 64rem) and let long labels wrap instead of ending in an ellipsis. The components sidebar could then be the
  library `Sidebar`, once the browser guards are moved to its ids.
