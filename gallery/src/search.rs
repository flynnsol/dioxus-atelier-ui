//! Ctrl+K search (DAU-134, DAU-180): the library `CommandPalette` over the registry, so the gallery dogfoods it.
//!
//! One group per category, each entry a command named after it that opens its page. The palette brings the focus
//! trap, Escape, focus return, ranking and the Ctrl+K (Cmd+K) listener; the gallery adds the header button and the
//! navigation.

use crate::registry::{self, Category, Entry};
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// The palette's host id, and the prefix of its list (`gallery-search-list`) and option ids.
pub const SEARCH_ID: &str = "gallery-search";

/// What the palette's count and empty list call the entries.
const NOUN: (&str, &str) = ("component", "components");

/// Ctrl+K or Cmd+K, from anywhere on the page, a text field included, as before the library palette.
fn shortcut() -> CommandShortcut {
    CommandShortcut::new('k').in_editable(true)
}

/// The commands: a group per category in `Category::ALL` order, each entry found by its name and its category.
fn search_groups() -> Vec<CommandGroup> {
    Category::ALL
        .map(|c| {
            let items = registry::all().iter().filter(|e| e.category == c).map(|e| CommandItem::new(e.slug, e.name).keywords([c.label()])).collect();
            CommandGroup::new(c.label(), items)
        })
        .into_iter()
        .filter(|g| !g.items.is_empty())
        .collect()
}

/// The entry a command runs: its id is the entry's slug, unique across the registry.
fn entry(slug: &str) -> Option<&'static Entry> {
    registry::all().iter().find(|e| e.slug == slug)
}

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
            aria_keyshortcuts: shortcut().aria(),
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

/// The palette, mounted once the app has started in the browser: the server renders no dialog, so a page's own
/// dialogs stay the first in it and its HTML is the page alone.
#[component]
pub fn Palette(open: Signal<bool>) -> Element {
    let mut started = use_signal(|| false);
    use_effect(move || started.set(true));
    rsx! {
        if started() {
            SearchPalette { open }
        }
    }
}

/// The library palette over the registry; choosing an entry opens its page, then the palette closes and focus goes
/// back to whatever had it. `data-palette` on the host says whether it is open.
#[component]
fn SearchPalette(open: Signal<bool>) -> Element {
    let groups = use_hook(search_groups);
    rsx! {
        div { class: "palette-host", "data-palette": if open() { "open" } else { "closed" },
            CommandPalette {
                id: SEARCH_ID,
                open,
                groups,
                shortcut: shortcut(),
                title: "Search components",
                search_label: "Search components",
                results_label: "Components",
                placeholder: "Search components",
                // Every entry with nothing typed, as before the library palette.
                max_items: usize::MAX,
                noun: NOUN,
                onrun: move |slug: String| {
                    if let Some(entry) = entry(&slug) {
                        dioxus::router::navigator().push(entry.route());
                    }
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::all;
    use crate::testing::render_at;
    use atelier_ui::elements::{command_results, command_status};

    /// The names `query` finds, best first, as the palette lists them.
    fn found(query: &str) -> Vec<String> {
        let groups = search_groups();
        command_results(&groups, &[], query).into_iter().flat_map(|(_, items)| items.into_iter().map(|i| i.label.clone())).collect()
    }

    #[test]
    fn every_entry_is_a_command_under_its_category_that_opens_its_page() {
        let groups = search_groups();
        let headings: Vec<&str> = groups.iter().map(|g| g.heading.as_str()).collect();
        assert_eq!(headings, Category::ALL.map(Category::label), "a group per category, in order");
        assert_eq!(groups.iter().map(|g| g.items.len()).sum::<usize>(), all().len());
        for (group, category) in groups.iter().zip(Category::ALL) {
            let names: Vec<&str> = group.items.iter().map(|i| i.label.as_str()).collect();
            let wanted: Vec<&str> = all().iter().filter(|e| e.category == category).map(|e| e.name).collect();
            assert_eq!(names, wanted, "registry order");
            for item in &group.items {
                assert_eq!(item.keywords, [category.label()], "found by its category");
                assert_eq!(entry(&item.id).map(|e| e.name), Some(item.label.as_str()), "{} opens its page", item.label);
            }
        }
        assert!(entry("nope").is_none());
    }

    #[test]
    fn an_empty_query_reaches_every_entry_and_typing_finds_by_name_or_category() {
        assert_eq!(found("").len(), all().len());
        assert_eq!(found("  ").len(), all().len());
        let toggle = found("toggle");
        assert_eq!(toggle[..2], ["Toggle", "ToggleGroup"], "the closest names first: {toggle:?}");
        assert!(toggle.contains(&"ThemeToggle".to_string()), "{toggle:?}");
        assert_eq!(found("BUTTON")[0], "Button", "ignores case");
        assert_eq!(found("motion"), ["CountUp", "Reveal", "PointerVars"], "a category-only query");
        assert!(found("zzzz").is_empty());
    }

    #[test]
    fn the_count_is_in_components() {
        let (one, many) = NOUN;
        assert_eq!(command_status(all().len(), all().len(), one, many), format!("{} components", all().len()));
        assert_eq!(command_status(1, 1, one, many), "1 component");
        assert_eq!(command_status(0, 0, one, many), "No components match");
    }

    #[test]
    fn the_shortcut_is_ctrl_or_cmd_k_anywhere_on_the_page() {
        assert_eq!((shortcut().key, shortcut().in_editable), ('k', true));
    }

    /// The palette open, as the browser draws it once the app has started.
    fn open_palette() -> String {
        fn app() -> Element {
            let open = use_signal(|| true);
            rsx! { SearchPalette { open } }
        }
        let mut vdom = VirtualDom::new(app);
        vdom.rebuild_in_place();
        dioxus_ssr::render(&vdom)
    }

    #[test]
    fn the_open_palette_is_a_labelled_dialog_with_a_combobox_over_every_entry_by_category() {
        let html = open_palette();
        assert!(html.contains(&format!(r#"<div class="palette-host" data-palette="open"><div class="command-palette-host" id="{SEARCH_ID}">"#)), "{html}");
        assert!(html.contains("<dialog") && html.contains(">Search components</h2>"), "{html}");
        let input = &html[html.find("<input").unwrap()..];
        let input = &input[..input.find('>').unwrap()];
        for attr in [r#"role="combobox""#, r#"aria-label="Search components""#, r#"aria-controls="gallery-search-list""#, "autofocus"] {
            assert!(input.contains(attr), "{attr}: {input}");
        }
        assert!(html.contains(r#"id="gallery-search-list" role="listbox" aria-label="Components""#), "{html}");
        assert_eq!(html.matches(r#"role="option""#).count(), all().len(), "every entry with an empty query");
        for (n, entry) in all().iter().enumerate() {
            assert!(html.contains(&format!(r#"id="{SEARCH_ID}-option-{n}" role="option" aria-selected="{}"><span class="command-palette-label">{}</span>"#, n == 0, entry.name)), "{} unreachable", entry.name);
        }
        for category in Category::ALL {
            assert!(html.contains(&format!(r#"role="presentation">{}</div>"#, category.label())), "{html}");
        }
    }

    #[test]
    fn the_header_has_a_search_button_and_the_server_renders_no_palette() {
        let html = render_at("/");
        let header = html.split("</header>").next().unwrap();
        let at = header.find(r#"id="search-open""#).expect("a search button in the header");
        let button = &header[header[..at].rfind("<button").unwrap()..];
        let button = &button[..button.find('>').unwrap()];
        let keys = format!(r#"aria-keyshortcuts="{}""#, shortcut().aria());
        for attr in [r#"type="button""#, r#"aria-haspopup="dialog""#, r#"aria-expanded="false""#, &keys] {
            assert!(button.contains(attr), "{attr}: {button}");
        }
        let inside = &header[at..header[at..].find("</button>").unwrap() + at];
        assert!(inside.contains(r#"<span class="search-open-label">Search</span>"#), "the name stays in the text: {inside}");
        let icon = &inside[inside.find("<svg").expect("a magnifier")..];
        let icon = &icon[..icon.find('>').unwrap()];
        assert!(icon.contains(r#"class="search-open-icon""#) && icon.contains(r#"aria-hidden="true""#), "{icon}");
        assert!(!html.contains("palette-host") && !html.contains(SEARCH_ID) && !html.contains("<dialog"), "it mounts in the browser: {html}");
    }

    #[test]
    fn the_palette_css_is_tokens_only_and_leaves_the_rest_to_the_library() {
        let css = include_str!("../assets/gallery.css");
        let block = css.split("Command palette (DAU-134)").nth(1).expect("a palette block").split("/* ----------").next().unwrap();
        assert!(!block.contains('#'), "no raw colours");
        assert!(!block.contains("64px") && block.contains("var(--sidebar-top)"), "the header height comes from the sidebar block");
        assert!(block.contains(".palette-host { display: contents; }"), "the host takes no grid cell in .shell-body");
        assert!(block.contains(".palette-host .modal:has(.command-palette)"), "set just below the header: {block}");
        for dead in [".palette {", ".palette-count", ".palette-list", ".palette-option", ".palette-category"] {
            assert!(!css.contains(dead), "{dead}: the library draws the palette");
        }
    }
}
