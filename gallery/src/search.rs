//! Ctrl+K command palette (DAU-134): a search dialog over the registry that jumps to a component page.

use crate::registry::{self, Entry};
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// Registry entries whose name or category contains `query`, ignoring case, in registry order.
fn matches(query: &str) -> Vec<&'static Entry> {
    let q = query.trim().to_lowercase();
    registry::all().iter().filter(|e| e.name.to_lowercase().contains(&q) || e.category.label().to_lowercase().contains(&q)).collect()
}

/// What reaches the palette's open state. Escape is not here: the library Modal's `oncancel` closes it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum PaletteInput {
    Shortcut,
    Button,
    Choose,
}

/// The palette's next open state: the shortcut and the button open it (again is a no-op), choosing closes it.
fn palette_step(_open: bool, input: PaletteInput) -> bool {
    matches!(input, PaletteInput::Shortcut | PaletteInput::Button)
}

/// What a key in the search box does, given the active option and how many options there are.
#[derive(Clone, Copy, Debug, PartialEq)]
enum KeyAction {
    Move(usize),
    Go(usize),
    Nothing,
}

/// Arrows move the active option and wrap at the ends; Enter chooses it. Home and End stay with the text box.
fn key_action(key: &Key, active: usize, len: usize) -> KeyAction {
    if len == 0 {
        return KeyAction::Nothing;
    }
    match key {
        Key::ArrowDown => KeyAction::Move((active + 1) % len),
        Key::ArrowUp => KeyAction::Move((active + len - 1) % len),
        Key::Enter => KeyAction::Go(active.min(len - 1)),
        _ => KeyAction::Nothing,
    }
}

/// Sends `true` for Ctrl+K (Cmd+K on a Mac) anywhere on the page, and stops the browser's own use of it.
const SHORTCUT_JS: &str = "document.addEventListener('keydown', e => { if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); dioxus.send(true); } }); await new Promise(() => {});";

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
            onclick: move |_| open.set(palette_step(open(), PaletteInput::Button)),
            "Search"
            span { class: "search-open-keys", aria_hidden: "true", Kbd { "Ctrl K" } }
        }
    }
}

/// The search dialog, on the library `Modal` (native `<dialog>`): the focus trap, Escape and the return of
/// focus to whatever was focused before it opened all come from there. It mounts on first open, so the server
/// renders no dialog, then stays mounted so the browser can return focus when it closes. The search box is a
/// combobox over a listbox, with `aria-activedescendant` naming the active option.
#[component]
pub fn Palette(open: Signal<bool>) -> Element {
    let mut query = use_signal(String::new);
    let mut active = use_signal(|| 0usize);
    let opened = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(false)));
    use_effect(move || {
        if !open() {
            query.set(String::new());
            active.set(0);
        }
    });
    use_future(move || async move {
        let mut shortcut = document::eval(SHORTCUT_JS);
        while shortcut.recv::<bool>().await.is_ok() {
            let next = palette_step(*open.peek(), PaletteInput::Shortcut);
            open.set(next);
        }
    });
    if open() {
        opened.set(true);
    }
    if !opened.get() {
        return rsx! {};
    }
    let found = matches(&query());
    let len = found.len();
    let current = active().min(len.saturating_sub(1));
    let active_id = found.get(current).map(|e| format!("palette-{}", e.slug));
    let status = if len == 0 { "No components match".to_string() } else { format!("{len} components") };
    let mut go = move |i: usize| {
        if let Some(entry) = matches(&query.peek()).get(i) {
            dioxus::router::navigator().push(entry.route());
            open.set(palette_step(true, PaletteInput::Choose));
        }
    };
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
                    aria_expanded: "true",
                    aria_controls: "palette-list",
                    aria_autocomplete: "list",
                    aria_activedescendant: active_id,
                    value: "{query}",
                    oninput: move |e| {
                        query.set(e.value());
                        active.set(0);
                    },
                    onkeydown: move |e: KeyboardEvent| match key_action(&e.key(), current, len) {
                        KeyAction::Move(i) => {
                            e.prevent_default();
                            active.set(i);
                            document::eval("requestAnimationFrame(() => document.querySelector('.palette-option.is-active')?.scrollIntoView({ block: 'nearest' }))");
                        }
                        KeyAction::Go(i) => {
                            e.prevent_default();
                            go(i);
                        }
                        KeyAction::Nothing => {}
                    },
                }
                p { class: "palette-count", role: "status", "{status}" }
                ul { id: "palette-list", role: "listbox", aria_label: "Components", class: "palette-list",
                    for (i, entry) in found.iter().enumerate() {
                        li {
                            key: "{entry.slug}",
                            id: "palette-{entry.slug}",
                            role: "option",
                            aria_selected: if i == current { "true" } else { "false" },
                            class: if i == current { "palette-option is-active" } else { "palette-option" },
                            onclick: move |_| go(i),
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
        assert_eq!(names, ["Toggle", "ToggleGroup"]);
        assert_eq!(matches("BUTTON")[0].name, "Button", "ignores case");
        assert_eq!(matches("motion").len(), all().iter().filter(|e| e.category.label() == "Motion").count());
        assert!(matches("zzzz").is_empty());
    }

    #[test]
    fn the_shortcut_and_button_open_it_and_choosing_closes_it() {
        assert!(palette_step(false, PaletteInput::Shortcut));
        assert!(palette_step(false, PaletteInput::Button));
        assert!(palette_step(true, PaletteInput::Shortcut), "Ctrl+K again keeps it open");
        assert!(!palette_step(true, PaletteInput::Choose));
        assert!(SHORTCUT_JS.contains("e.ctrlKey || e.metaKey") && SHORTCUT_JS.contains("preventDefault"), "{SHORTCUT_JS}");
    }

    #[test]
    fn arrows_move_and_wrap_and_enter_chooses_the_active_option() {
        assert_eq!(key_action(&Key::ArrowDown, 0, 3), KeyAction::Move(1));
        assert_eq!(key_action(&Key::ArrowDown, 2, 3), KeyAction::Move(0));
        assert_eq!(key_action(&Key::ArrowUp, 0, 3), KeyAction::Move(2));
        assert_eq!(key_action(&Key::ArrowUp, 2, 3), KeyAction::Move(1));
        assert_eq!(key_action(&Key::Enter, 1, 3), KeyAction::Go(1));
        assert_eq!(key_action(&Key::Character("a".into()), 1, 3), KeyAction::Nothing);
        for key in [Key::ArrowDown, Key::ArrowUp, Key::Enter] {
            assert_eq!(key_action(&key, 0, 0), KeyAction::Nothing, "no options: {key:?}");
        }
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
        assert!(html.contains(r#"role="status""#), "the result count is announced");
    }

    #[test]
    fn the_header_has_a_search_button_and_the_palette_is_not_rendered_until_opened() {
        let html = render_at("/");
        let header = html.split("</header>").next().unwrap();
        let at = header.find(r#"id="search-open""#).expect("a search button in the header");
        let button = &header[header[..at].rfind("<button").unwrap()..];
        let button = &button[..button.find('>').unwrap()];
        for attr in [r#"type="button""#, r#"aria-haspopup="dialog""#, r#"aria-expanded="false""#, r#"aria-keyshortcuts="Control+K""#] {
            assert!(button.contains(attr), "{attr}: {button}");
        }
        assert!(!html.contains("palette-list"), "the dialog mounts on first open");
    }

    #[test]
    fn the_palette_css_is_tokens_only_and_reduced_motion_safe() {
        let css = include_str!("../assets/gallery.css");
        let block = css.split("Command palette (DAU-134)").nth(1).expect("a palette block");
        assert!(block.contains("@media (prefers-reduced-motion: reduce)"), "{block}");
        assert!(!block.contains('#'), "no raw colours");
        assert!(!block.contains("64px") && block.contains("var(--sidebar-top)"), "the header height comes from the sidebar block");
    }
}
