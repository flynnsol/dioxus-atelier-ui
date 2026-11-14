# Gallery dogfood audit (DAU-189)

The gallery website should be built from the library it shows. This lists every part of the site outside the
component demos (the `demo()` bodies show components on purpose), what draws it, and, where it is still written by
hand, why. `the_site_chrome_is_built_from_library_components` in `gallery/src/testing.rs` fails if library markup is
hand-written again outside the demos; its `CHROME_ALLOWED` list holds the exceptions below, each with its reason.
`gallery_css_repeats_no_library_rule` fails if `gallery.css` repeats a rule `atelier-ui.css` already has.

| Surface | Uses | Why not the library, if not |
| --- | --- | --- |
| Header and primary nav (`layout.rs`) | `Nav`, router `Link`s with the library `link-draw` class | |
| Components dropdown | `NavigationMenu`, `NavigationTrigger`, `NavigationPanel`, `NavigationLinkCard`; group and title as the `navigation-menu-group` markup `NavigationPanel` documents | |
| Search button | `Kbd` inside a `button` with the library `btn` class | `Button` cannot pass `aria-haspopup`, `aria-expanded` or `aria-keyshortcuts`. Allow-listed. |
| Search dialog | `CommandPalette` | |
| Palette and theme controls | `PalettePicker`, `ThemeToggle` | |
| Skip link | `a.skip-link`, the library class | The library has the style but no component. |
| Components sidebar | Gallery `Sidebar` in `layout.rs` | The library `Sidebar` becomes a column from 48rem, the gallery's from 64rem (the header dropdown and the page need the width between); its labels end in an ellipsis, while the gallery's long names wrap between words (DAU-188); and the layout, sticky-sidebar and phone browser guards are written against the gallery's ids. A follow-up could add a breakpoint and wrapping to `Sidebar` and then switch. |
| Footer | `Footer`, with the library `brand` and `muted` classes | |
| Home | `Hero`, `Section`, `Card`, `Button` links (through the router) with `Arrow` | The category cards stay `Card`s: `FeatureGrid` needs an icon per feature and links with a full reload. |
| Not found | `Hero` (text to the start), a `Button` link with `Arrow` | Was a hand-written hero and button link. |
| Component page: title and summary | `section.section.container`, `h1.page-title`, `p.hero-lede` | `Section`'s title is an `h2`; a component page's title is its `h1`. Allow-listed. |
| Component page: code example | `CodeBlock` (language "Rust", named "Code example") | Was a hand-written `pre.code`; now it has a copy button too. |
| Component page: props | `Table` | |
| Component page: accessibility notes | A plain `ul` | No list component in the library. |
| Previous and next pager | Router `Link`s in a `nav.page-turn` | `Pagination` is numbered pages; the pager names the neighbouring components. |

## gallery.css

Removed: `.muted` (repeated the library rule) and `.code`, `.code code`, `.component-page-code .code` (the code
example is the library `CodeBlock`). What is left is page and demo layout, plus the styles of the hand-kept parts
above (the sidebar, the pager, the Search button's phone size) and header-only sizing of library parts
(`header.nav .palette-picker`, `.gallery-menu`). `.card h3` and `.card p` space the Home and demo card content.
