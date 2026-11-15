# Desktop fallbacks (DAU-194)

`dioxus-motion`, `web-sys` and `wasm-bindgen` are wasm32-only dependencies of `atelier-ui`, and the `web` feature
is off in a desktop build. So on Dioxus desktop every `cfg(target_arch = "wasm32")` or
`cfg(all(target_arch = "wasm32", feature = "web"))` branch in `crates/atelier-ui/src` takes its other branch. This
table lists each of those paths, what it does on desktop, and how that was checked.

How it was found: a grep of `crates/atelier-ui/src` for `target_arch`, `web_sys`, `wasm_bindgen`, `dioxus_motion`,
`document::eval`, `window()`, `matchMedia`, `clipboard`, `localStorage`, `requestAnimationFrame`,
`ResizeObserver`/`MutationObserver`/`IntersectionObserver` and `performance`.

"Window" means the real desktop window: `cargo test -p desktop-smoke` (`tests/launch.rs`) opens it, and the page must
reach each named end state in `END_STATES` (`crates/desktop-smoke/src/lib.rs`) with no clicks or keys. "Lib test"
means a native unit or `dioxus-ssr` test in the library.

## Rust paths that are wasm-only

| Path | What is wasm-only | Native/desktop behaviour | Verified how |
| --- | --- | --- | --- |
| `motion/count_up.rs` `counter` | The `dioxus-motion` tween | No tween. The number shows the final value from the first render, and no 0 is left waiting for a tween | Lib test `off_the_browser_the_visible_number_is_the_final_one_from_the_start`; window `count-up-final` (StatTile uses the same counter) |
| `motion/reduced.rs` `prefers_reduced_motion` | `matchMedia` via web-sys | Always `false`. Only CountUp's tween asks, and there is no tween on desktop. The CSS `prefers-reduced-motion` rules still apply in the webview | Lib test `host_builds_never_ask_the_browser`. Whether WebKitGTK reports the system setting to CSS has not been checked |
| `motion/pointer_vars.rs` `PointerVars` | Writes `--mx`, `--my`, `--px`, `--py` via web-sys | Never written. Spotlight sits at its CSS default (the centre), and Tilt and Magnet do not follow the pointer. Nothing is hidden | Read from the code; DAU-196 (pointer) |
| `elements/calendar.rs` `CivilDate::today` | The browser's local `Date` | Natively it is the UTC date, so for some hours each day it was the wrong day. **Fixed:** without a `today` prop, a Calendar asks the webview once for its local date (`use_today`, `LOCAL_DATE_JS`). It shows the UTC date until the webview answers. When the answer comes, a Calendar with no `value` whose focus has not moved goes to the local day once (`reseed_focus`), so the grid shows its month and today's ring | Lib tests `off_wasm_today_comes_from_the_webviews_local_clock`, `the_local_date_moves_the_grid_only_if_nothing_else_set_the_focus`; window `calendar-local-today` (the local day's cell must exist and be the one marked). The launch test sets `TZ` to UTC+14 or UTC-12, at least an hour clear of that zone's date change, requires `utc-differs=true`, and relaunches once after a straddle at midnight UTC. With the fix disabled, the window fails on exactly that end state |
| `elements/select.rs` `now_ms` (Select, DropdownMenu, TreeView type-ahead) | `performance.now()` | Was always 0, so the 700ms type-ahead buffer never reset on desktop: every key ever typed stayed in it. **Fixed:** natively it is a steady clock (`Instant` since the first call) | Lib test `off_the_browser_the_clock_still_runs_so_type_ahead_forgets_old_keys` |
| `elements/drawer.rs` `now_ms` | `performance.now()` | Same gap, so a flick had speed 0. **Fixed:** the Drawer now uses the shared `select::now_ms` | Covered by the clock test above |
| `elements/drawer.rs` `size()` | The panel's size via web-sys | 0, so a drag on the handle closes the Drawer only as a flick (≥ 0.5 px/ms), not past a third of the panel. The close button, Escape and the backdrop work as before | Read from the code; DAU-196 (touch and drag) |
| `widgets/modal.rs` `use_native_dialog` (Modal, Drawer, AlertDialog) | `showModal()`, `close()` and the `close` listener via web-sys | Was a no-op: **no Modal, Drawer or AlertDialog ever opened on desktop.** **Fixed:** off the web renderer, scripts in the webview open and close the `<dialog>`, found by a `data-dialog` key that only non-web builds render. The key is a process-wide counter, not the scope id, because scope ids are reused once a scope drops. Nothing is sent until the dialog's `onmounted` arrives. From then on, a listener reports a native `close` to the owner, as `report_close` does on the web. On unmount, a script removes the listener and then closes the dialog if it is still open. The webview's own top layer and focus handling apply. The extra Tab wrap stays web-only | Lib tests `off_the_web_renderer_the_webview_opens_and_closes_the_dialog`, `on_unmount_the_listener_goes_before_the_dialog_closes`, `dialog_keys_are_never_reused`, `a_dialog_that_never_mounted_unmounts_quietly`, `off_the_web_renderer_every_native_dialog_carries_the_key_the_scripts_find_it_by`; window `modal-opens` (an open-on-load Modal). Closing, the `close` report and unmounting are not checked in the window (interaction) |
| `widgets/carousel.rs` `capture_pointer` | Pointer capture via web-sys | No capture, so a swipe that ends off the track is missed. The buttons, the keys and the active slide work as before | Window `carousel-active`; swipe left to DAU-196 |
| `elements/resizable.rs` `pair_px`, `capture` | Panel sizes and pointer capture via web-sys | `pair_px` is 0, so `resizable_drag` keeps the start size: **pointer drags do not resize on desktop**. The keys (arrows, Home, End) still do | Read from the code (`resizable_drag` returns `start` unmeasured); DAU-196 |
| `elements/hover_card.rs` `wide()` | `matchMedia('(min-width: 48rem)')` via web-sys | `false`, so a mouse hover never opens a HoverCard on desktop. Focus and tap still do | Read from the code; DAU-196 (needs an async check that does not race pointer-leave) |
| `elements/dropdown_menu.rs` `dom_items` | Reads the menu's items from the DOM via web-sys | Empty, so **arrow keys, Home, End and type-ahead do nothing inside an open DropdownMenu on desktop**. Opening by key still focuses the first item (`focus_now` falls back to the focus script) | Read from the code; DAU-196 (keyboard) |
| `elements/dropdown_menu.rs` `pointer_moved` | Reads `data-pointer` via web-sys | `false`, so hovering an item does not move focus to it. Clicks work | Read from the code; DAU-196 |
| `elements/menu_core.rs` `focus_now` | Focuses an element at once via web-sys | `false`, so callers fall back to `focus_script` (a frame later). Keys faster than frames may go to the previous item | Lib test `focus_now(...)` is false off the browser; DAU-196 |
| `elements/menu_core.rs` `is_rtl` (Menubar, TreeView, Rating, Resizable) | `getComputedStyle(...).direction` via web-sys | `false`, so in right-to-left pages the arrow keys are not mirrored on desktop. Left-to-right is unaffected | Lib test `is_rtl` false off the browser; DAU-196 |
| `elements/command_palette.rs` `key_code` | `keyCode` via web-sys | 0: Dioxus desktop serializes `keyCode`, but its `KeyCode` has no 229, so the value is lost before Rust. WebKit sends the Enter that confirms an IME composition after `compositionend`, with `isComposing` false and key code 229, so that Enter ran a command on desktop. **Fixed (DAU-204):** off the web renderer, the palette adds one capture listener to the document (`IME_KEY_CODE_JS`, once per page). For a keydown in a palette's search box with key code 229, it sets `isComposing` on the event before Dioxus reads it, and `command_composing` then sees a composition. `isComposing` and `Process` work as before. Composition events were not tracked instead, because the key code covers the case without guessing how long after `compositionend` an Enter still belongs to it | Lib tests `an_ime_composition_is_seen_however_the_browser_reports_it`, `off_the_web_renderer_the_webview_marks_key_code_229_as_composing_in_the_search_box_only`; window `palette-ime-enter`: the check opens the palette and sends `compositionstart`, an Enter with `isComposing`, `compositionend` and then an Enter with key code 229. No command may run within 300ms, and then a plain Enter must run the first one. Before the fix, the window failed on exactly that end state. These are synthetic events: what a real IME sends in WebKitGTK was not recorded, because there is no IME on the test machine |

## Scripts sent through `document::eval`

These run in the webview on desktop exactly as in a browser. Every script is a plain JS string. None of them
refers to wasm-bindgen, web-sys or any wasm global (a grep for `wbindgen` and `__wasm` finds nothing), and each
uses only DOM APIs that WebKit has: `matchMedia`, `localStorage`, `navigator.clipboard`, `requestAnimationFrame`,
`setTimeout`, `ResizeObserver`, `MutationObserver`, `getBoundingClientRect`, `focus` and `scrollIntoView`.

| Path | Script | Native/desktop behaviour | Verified how |
| --- | --- | --- | --- |
| `theme.rs` `ThemeProvider` | Reads and stores the theme and palette in `localStorage`, follows `prefers-color-scheme`, sets `data-theme` and `data-palette` | Runs in the webview. Storage is wrapped in `try`, so a webview without storage falls back to `system` and the default palette | Window `theme-applied` (`<html data-theme>` is `light` or `dark`). Whether the choice persists across launches is not checked |
| `motion/reveal.rs` `Reveal` | None. It needs the renderer's `onvisible` (an IntersectionObserver in the Dioxus interpreter) | Dioxus desktop delivers `onvisible`, so the content gains `.in` and ends at opacity 1 | Window `reveal-shown` |
| `elements/marquee.rs` `Marquee` | None (CSS animation only) | Visible and scrolling | Window `marquee-visible` |
| `elements/toast.rs` `TICK_SCRIPT` | A 250ms `setTimeout` beat | Runs in the webview | Not checked in the window (needs a toast pushed) |
| `elements/tooltip.rs`, `popover.rs`, `context_menu.rs`, `dropdown_menu.rs`, `menubar.rs`, `navigation_menu.rs`, `hover_card.rs`, `combobox.rs`, `command_palette.rs`, `date_picker.rs`, `calendar.rs`, `select.rs`, `sidebar.rs`, `tree_view.rs`, `accordion.rs`, `tabs.rs`, `rating.rs`, `chart.rs`, `flow_chart.rs`, `breadcrumb.rs`, `nav.rs`, `otp_input.rs`, `prompt_input.rs`, `questionnaire.rs`, `dropzone.rs`, `citation.rs` | Focus, scroll-into-view, placement (`getBoundingClientRect`, `matchMedia('(min-width: 48rem)')`), Escape and outside-press listeners, delays | Run in the webview unchanged | Grep only (no wasm-only API). They need interaction, so DAU-195 (the suites on WebKit) and DAU-196 cover them |
| `elements/button_group.rs` | `ResizeObserver` and `MutationObserver` to mark line ends | Runs in the webview | Grep only |
| `elements/message_scroller.rs`, `terminal.rs` | Follow-the-bottom scrolling, `matchMedia('(prefers-reduced-motion: reduce)')` | Runs in the webview | Grep only |
| `elements/clipboard.rs` (CodeBlock, Terminal, StackTrace, CopyButton) | `navigator.clipboard.writeText`, with a hidden textarea and `execCommand('copy')` as the fallback | Runs in the webview. If the webview refuses the clipboard, the fallback is tried, and the button reads "Copy failed" rather than failing silently | Lib tests of the script and texts; the real copy is left to DAU-196 (clipboard permission) |

## Not covered here

- Everything marked DAU-196 above: pointer drags and capture (Resizable, Carousel swipe, Drawer handle), hover
  (HoverCard, DropdownMenu), keyboard inside DropdownMenu, right-to-left arrows, focus timing, and the clipboard.
- macOS (WKWebView) and Windows (WebView2): only Linux with WebKitGTK was run.
- Fonts and stylesheets loaded through `asset!` in a `dx`-bundled desktop app.
