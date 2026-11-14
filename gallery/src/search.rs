//! Ctrl+K command palette (DAU-134): a search dialog over the registry that jumps to a component page.
//!
//! Covered only by the library `Modal` (native `<dialog>`), so a manual browser check: Escape closes the palette
//! through its `oncancel`, focus is trapped while open and returns to whatever was focused before it opened.

use crate::registry::{self, Entry};
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// Registry entries whose name or category contains `query`, ignoring case, in registry order.
fn matches(query: &str) -> Vec<&'static Entry> {
    let q = query.trim().to_lowercase();
    registry::all().iter().filter(|e| e.name.to_lowercase().contains(&q) || e.category.label().to_lowercase().contains(&q)).collect()
}

/// The announced result count.
fn status_text(len: usize) -> String {
    if len == 0 { "No components match".into() } else if len == 1 { "1 component".into() } else { format!("{len} components") }
}

/// What a key in the search box does, given the active option and how many options there are.
#[derive(Clone, Copy, Debug, PartialEq)]
enum KeyAction {
    Move(usize),
    Go(usize),
    Nothing,
}

/// Arrows move the active option (clamped to the list) and wrap at the ends; Enter chooses it. Nothing happens
/// mid IME composition, where Enter confirms the composed text. Home and End stay with the text box so they
/// still move the caret in the query.
fn key_action(key: &Key, composing: bool, active: usize, len: usize) -> KeyAction {
    if len == 0 || composing {
        return KeyAction::Nothing;
    }
    let active = active.min(len - 1);
    match key {
        Key::ArrowDown => KeyAction::Move((active + 1) % len),
        Key::ArrowUp => KeyAction::Move((active + len - 1) % len),
        Key::Enter => KeyAction::Go(active),
        _ => KeyAction::Nothing,
    }
}

/// The Ctrl+K (or Cmd+K) test. It runs in the browser as the condition in SHORTCUT_JS, so the two must stay in
/// sync; this copy exists so the predicate is unit-tested.
#[cfg_attr(not(test), allow(dead_code))]
fn is_shortcut(key: &str, ctrl: bool, meta: bool, shift: bool, alt: bool) -> bool {
    key.to_lowercase() == "k" && (ctrl || meta) && !shift && !alt
}

/// Sends `true` for Ctrl+K (Cmd+K on a Mac) anywhere on the page, and stops the browser's own use of it. Skips
/// IME composition, handled events and autofill keydowns with no key. A remount aborts the old listener first.
const SHORTCUT_JS: &str = "window.__atelierPalette?.abort(); const c = new AbortController(); window.__atelierPalette = c; \
document.addEventListener('keydown', e => { if (e.isComposing || e.defaultPrevented) return; \
if (typeof e.key === 'string' && e.key.toLowerCase() === 'k' && (e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey) \
{ e.preventDefault(); dioxus.send(true); } }, { signal: c.signal }); await new Promise(() => {});";

/// Removes the shortcut listener when the palette unmounts.
const UNINSTALL_JS: &str = "window.__atelierPalette?.abort(); window.__atelierPalette = undefined;";

/// Scrolls the active option into view after Dioxus has moved the `is-active` class, hence the next frame.
const SCROLL_ACTIVE_JS: &str = "requestAnimationFrame(() => document.querySelector('.palette-option.is-active')?.scrollIntoView({ block: 'nearest' }))";

/// Opens the palette. The key hint is hidden from screen readers; `aria-keyshortcuts` names it instead.
#[component]
pub fn SearchButton(open: Signal<bool>) -> Element {
    rsx! {
        button {
            class: "btn search-open",
            id: "search-open",
            r#type: "button",
            aria_haspopup: "dialog",
            aria_expanded: if open() { "true" } else { "false" },
            aria_keyshortcuts: "Control+K",
            onclick: move |_| open.set(true),
            // Below 48rem the button is a magnifier and the label is visually hidden, still its accessible name (DAU-164).
            svg { class: "search-open-icon", view_box: "0 0 16 16", "aria-hidden": "true", "focusable": "false",
                circle { cx: "7", cy: "7", r: "4.5", fill: "none", stroke: "currentColor", stroke_width: "1.5" }
                path { d: "M10.5 10.5L14 14", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round" }
            }
            span { class: "search-open-label", "Search" }
            span { class: "search-open-keys", aria_hidden: "true", Kbd { "Ctrl K" } }
        }
    }
}

/// The search dialog, on the library `Modal` (native `<dialog>`): the focus trap, Escape and the return of
/// focus to whatever was focused before it opened all come from there. It mounts on first open, so the server
/// renders no dialog, then stays mounted so the browser can return focus when it closes. The status fills one
/// render after each open, so the count is announced as a change.
#[component]
pub fn Palette(open: Signal<bool>) -> Element {
    let mut query = use_signal(String::new);
    let mut active = use_signal(|| 0usize);
    let mut announce = use_signal(|| false);
    let opened = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(false)));
    use_effect(move || {
        let now = open();
        if !now {
            query.set(String::new());
            active.set(0);
        }
        announce.set(now);
    });
    use_future(move || async move {
        let mut shortcut = document::eval(SHORTCUT_JS);
        while shortcut.recv::<bool>().await.is_ok() {
            open.set(true);
        }
    });
    use_drop(|| _ = document::eval(UNINSTALL_JS));
    if open() {
        opened.set(true);
    }
    rsx! {
        div { class: "palette-host", "data-palette": if open() { "open" } else { "closed" },
            if opened.get() {
                PaletteDialog { open, query, active, announce: announce() }
            }
        }
    }
}

/// The dialog: the search box is a combobox over a listbox, with `aria-activedescendant` naming the active option.
#[component]
fn PaletteDialog(open: Signal<bool>, query: Signal<String>, active: Signal<usize>, announce: bool) -> Element {
    let found = matches(&query());
    let len = found.len();
    let current = active().min(len.saturating_sub(1));
    let active_id = found.get(current).map(|e| format!("palette-{}", e.slug));
    let status = if announce { status_text(len) } else { String::new() };
    let mut go = move |entry: &'static Entry| {
        dioxus::router::navigator().push(entry.route());
        open.set(false);
    };
    let options = found.clone();
    rsx! {
        Modal { open, title: "Search components",
            div { class: "palette",
                input {
                    class: "input palette-input",
                    r#type: "search",
                    autofocus: true,
                    autocomplete: "off",
                    role: "combobox",
                    aria_label: "Search components",
                    aria_expanded: if len > 0 { "true" } else { "false" },
                    aria_controls: "palette-list",
                    aria_autocomplete: "list",
                    aria_activedescendant: active_id,
                    value: "{query}",
                    oninput: move |e| {
                        query.set(e.value());
                        active.set(0);
                    },
                    onkeydown: move |e: KeyboardEvent| match key_action(&e.key(), e.is_composing(), current, len) {
                        KeyAction::Move(i) => {
                            e.prevent_default();
                            active.set(i);
                            document::eval(SCROLL_ACTIVE_JS);
                        }
                        KeyAction::Go(i) => {
                            e.prevent_default();
                            go(found[i]);
                        }
                        KeyAction::Nothing => {}
                    },
                }
                p { class: "palette-count", role: "status", "{status}" }
                ul { id: "palette-list", role: "listbox", aria_label: "Components", class: "palette-list",
                    for (i, &entry) in options.iter().enumerate() {
                        li {
                            key: "{entry.slug}",
                            id: "palette-{entry.slug}",
                            role: "option",
                            aria_selected: if i == current { "true" } else { "false" },
                            class: if i == current { "palette-option is-active" } else { "palette-option" },
                            onclick: move |_| go(entry),
                            span { "{entry.name}" }
                            span { class: "palette-category", "{entry.category.label()}" }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::all;
    use crate::testing::render_at;

    #[test]
    fn an_empty_query_reaches_every_entry_and_typing_filters_by_name_or_category() {
        assert_eq!(matches("").len(), all().len());
        assert_eq!(matches("  ").len(), all().len());
        let names: Vec<&str> = matches("toggle").iter().map(|e| e.name).collect();
        assert_eq!(names, ["Toggle", "ToggleGroup", "ThemeToggle"]);
        assert_eq!(matches("BUTTON")[0].name, "Button", "ignores case");
        let names: Vec<&str> = matches("motion").iter().map(|e| e.name).collect();
        assert_eq!(names, ["CountUp", "Reveal", "PointerVars"], "a category-only query");
        assert!(matches("zzzz").is_empty());
    }

    #[test]
    fn only_ctrl_k_or_cmd_k_without_shift_or_alt_is_the_shortcut() {
        assert!(is_shortcut("k", true, false, false, false), "Ctrl+K");
        assert!(is_shortcut("K", true, false, false, false), "Ctrl+K with caps lock");
        assert!(is_shortcut("k", false, true, false, false), "Cmd+K");
        assert!(!is_shortcut("j", true, false, false, false), "Ctrl+J");
        assert!(!is_shortcut("k", false, false, false, false), "plain K");
        assert!(!is_shortcut("K", true, false, true, false), "Ctrl+Shift+K");
        assert!(!is_shortcut("k", true, false, false, true), "Ctrl+Alt+K");
        for part in ["typeof e.key === 'string'", "e.key.toLowerCase() === 'k'", "(e.ctrlKey || e.metaKey)", "!e.shiftKey", "!e.altKey", "e.isComposing", "e.defaultPrevented", "preventDefault", "dioxus.send(true)"] {
            assert!(SHORTCUT_JS.contains(part), "{part}: {SHORTCUT_JS}");
        }
        assert!(SHORTCUT_JS.contains("?.abort()") && SHORTCUT_JS.contains("{ signal: c.signal }") && UNINSTALL_JS.contains("?.abort()"), "one listener at most");
    }

    #[test]
    fn arrows_move_and_wrap_and_enter_chooses_the_active_option() {
        let key = |k: Key, active, len| key_action(&k, false, active, len);
        assert_eq!(key(Key::ArrowDown, 0, 3), KeyAction::Move(1));
        assert_eq!(key(Key::ArrowDown, 2, 3), KeyAction::Move(0));
        assert_eq!(key(Key::ArrowUp, 0, 3), KeyAction::Move(2));
        assert_eq!(key(Key::ArrowUp, 2, 3), KeyAction::Move(1));
        assert_eq!(key(Key::Enter, 1, 3), KeyAction::Go(1));
        assert_eq!(key(Key::Character("a".into()), 1, 3), KeyAction::Nothing);
        for k in [Key::ArrowDown, Key::ArrowUp, Key::Enter] {
            assert_eq!(key(k.clone(), 0, 0), KeyAction::Nothing, "no options: {k:?}");
        }
    }

    #[test]
    fn an_active_option_past_the_end_is_clamped_and_keys_mid_ime_composition_do_nothing() {
        assert_eq!(key_action(&Key::Enter, false, 7, 3), KeyAction::Go(2));
        assert_eq!(key_action(&Key::ArrowDown, false, 7, 3), KeyAction::Move(0));
        assert_eq!(key_action(&Key::ArrowUp, false, 7, 3), KeyAction::Move(1));
        for k in [Key::Enter, Key::ArrowDown, Key::ArrowUp] {
            assert_eq!(key_action(&k, true, 0, 3), KeyAction::Nothing, "composing: {k:?}");
        }
    }

    #[test]
    fn the_status_counts_the_results() {
        assert_eq!(status_text(0), "No components match");
        assert_eq!(status_text(1), "1 component");
        assert_eq!(status_text(12), "12 components");
    }

    fn open_palette() -> String {
        fn app() -> Element {
            let open = use_signal(|| true);
            rsx! { Palette { open } }
        }
        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
        dioxus_ssr::render(&vdom)
    }

    /// The palette's contents for a typed `query`, with the given option active and the status filled.
    fn body_for(query: &'static str, active: usize) -> String {
        #[component]
        fn App(q: &'static str, a: usize) -> Element {
            let (open, query, active) = (use_signal(|| true), use_signal(|| q.to_string()), use_signal(|| a));
            rsx! { PaletteDialog { open, query, active, announce: true } }
        }
        let mut vdom = VirtualDom::new_with_props(App, AppProps { q: query, a: active });
        vdom.rebuild_in_place();
        dioxus_ssr::render(&vdom)
    }

    #[test]
    fn the_open_palette_is_a_labelled_dialog_with_a_combobox_over_a_listbox_of_every_entry() {
        let html = open_palette();
        assert!(html.contains("<dialog"), "{html}");
        let by = html.split(r#"aria-labelledby=""#).nth(1).unwrap().split('"').next().unwrap();
        assert!(html.contains(&format!(r#"id="{by}">Search components<"#)), "{html}");
        let input = &html[html.find("<input").unwrap()..];
        let input = &input[..input.find('>').unwrap()];
        for attr in [r#"role="combobox""#, r#"aria-controls="palette-list""#, r#"aria-expanded="true""#, r#"aria-autocomplete="list""#, "autofocus"] {
            assert!(input.contains(attr), "{attr}: {input}");
        }
        let first = all()[0].slug;
        assert!(input.contains(&format!(r#"aria-activedescendant="palette-{first}""#)), "{input}");
        assert!(html.contains(r#"id="palette-list" role="listbox""#), "{html}");
        assert_eq!(html.matches(r#"role="option""#).count(), all().len(), "every entry with an empty query");
        assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1, "{html}");
        for entry in all() {
            assert!(html.contains(&format!(r#"id="palette-{}""#, entry.slug)), "{} unreachable", entry.name);
        }
        assert!(html.contains(r#"role="status""#), "the result count region is mounted with the dialog");
    }

    #[test]
    fn a_filtered_list_has_one_selected_option_and_announces_its_count() {
        let html = body_for("toggle", 1);
        assert_eq!(html.matches(r#"role="option""#).count(), 3, "{html}");
        assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1, "{html}");
        assert!(html.contains(r#"id="palette-toggle-group" role="option" aria-selected="true""#), "{html}");
        assert!(html.contains(r#"aria-activedescendant="palette-toggle-group""#), "{html}");
        assert!(html.contains(r#"role="status">3 components<"#), "{html}");
    }

    #[test]
    fn the_combobox_is_collapsed_when_nothing_matches() {
        let html = body_for("toggle", 0);
        assert!(html.contains(r#"aria-expanded="true""#), "{html}");
        let html = body_for("zzzz", 0);
        assert!(html.contains(r#"aria-expanded="false""#) && !html.contains("aria-activedescendant"), "{html}");
        assert!(html.contains(r#"role="status">No components match<"#), "{html}");
    }

    #[test]
    fn the_header_has_a_search_button_and_the_shell_mounts_a_closed_palette() {
        let html = render_at("/");
        let header = html.split("</header>").next().unwrap();
        let at = header.find(r#"id="search-open""#).expect("a search button in the header");
        let button = &header[header[..at].rfind("<button").unwrap()..];
        let button = &button[..button.find('>').unwrap()];
        for attr in [r#"type="button""#, r#"aria-haspopup="dialog""#, r#"aria-expanded="false""#, r#"aria-keyshortcuts="Control+K""#] {
            assert!(button.contains(attr), "{attr}: {button}");
        }
        let inside = &header[at..header[at..].find("</button>").unwrap() + at];
        assert!(inside.contains(r#"<span class="search-open-label">Search</span>"#), "the name stays in the text: {inside}");
        let icon = &inside[inside.find("<svg").expect("a magnifier")..];
        let icon = &icon[..icon.find('>').unwrap()];
        assert!(icon.contains(r#"class="search-open-icon""#) && icon.contains(r#"aria-hidden="true""#), "{icon}");
        let body = html.split(r#"class="shell-body""#).nth(1).expect("a shell body");
        assert!(body.contains(r#"<div class="palette-host" data-palette="closed">"#), "Shell mounts the Palette: {body}");
        assert!(!html.contains("palette-list"), "the dialog mounts on first open");
    }

    #[test]
    fn the_palette_css_is_tokens_only_and_reduced_motion_safe() {
        let css = include_str!("../assets/gallery.css");
        let block = css.split("Command palette (DAU-134)").nth(1).expect("a palette block");
        assert!(block.contains("@media (prefers-reduced-motion: reduce)"), "{block}");
        assert!(!block.contains('#'), "no raw colours");
        assert!(!block.contains("64px") && block.contains("var(--sidebar-top)"), "the header height comes from the sidebar block");
        assert!(block.contains(".palette-host { display: contents; }"), "the host takes no grid cell in .shell-body");
    }
}
