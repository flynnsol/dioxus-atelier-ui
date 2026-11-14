use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="demo-commands""#;

pub const SNIPPET: &str = r#"let mut open = use_signal(|| false);
let mut recent = use_signal(Vec::<String>::new);
let groups = vec![
    CommandGroup::new("Files", vec![
        CommandItem::new("new", "New file").hint("Ctrl N"),             // a note at the end of the row, searched too
        CommandItem::new("rename", "Rename file").keywords(["move"]),  // found by "move" as well
    ]),
    CommandGroup::new("Theme", vec![CommandItem::new("dark", "Switch to dark theme")]),
];
let shortcut = CommandShortcut::new('/');   // Ctrl+/ or Cmd+/ opens and closes it anywhere on the page
button { class: "btn", r#type: "button", aria_haspopup: "dialog", aria_keyshortcuts: shortcut.aria(),
    onclick: move |_| open.set(true), "Commands" }
CommandPalette { id: "demo-commands", open, groups, shortcut,
    recent: recent(),                        // newest first, under "Recent" while nothing is typed
    placeholder: "Type a command",
    onrun: move |id: String| recent.with_mut(|r| { r.retain(|x| *x != id); r.insert(0, id); r.truncate(3) }),
}"#;

pub fn demo() -> Element {
    rsx! { CommandPaletteDemo {} }
}

/// An editor's commands in three groups, opened by a button or Ctrl+/ (Cmd+/), with the last three run kept as recent.
#[component]
fn CommandPaletteDemo() -> Element {
    let mut open = use_signal(|| false);
    let mut recent = use_signal(Vec::<String>::new);
    let mut last = use_signal(|| "Nothing yet".to_string());
    let groups = vec![
        CommandGroup::new(
            "Files",
            vec![
                CommandItem::new("new", "New file").hint("Ctrl N"),
                CommandItem::new("open", "Open file").hint("Ctrl O"),
                CommandItem::new("save", "Save all").hint("Ctrl S"),
                CommandItem::new("rename", "Rename file").keywords(["move"]),
            ],
        ),
        CommandGroup::new(
            "Go to",
            vec![
                CommandItem::new("go-settings", "Settings").hint("Page"),
                CommandItem::new("go-billing", "Billing").hint("Page"),
                CommandItem::new("go-team", "Team members").hint("Page").keywords(["people", "users"]),
            ],
        ),
        CommandGroup::new(
            "Theme",
            vec![CommandItem::new("dark", "Switch to dark theme").keywords(["night"]), CommandItem::new("light", "Switch to light theme").keywords(["day"])],
        ),
    ];
    let shortcut = CommandShortcut::new('/');
    rsx! {
        div { style: "display: grid; gap: var(--space-4); justify-items: start; min-width: 0;",
            button {
                class: "btn",
                id: "demo-commands-open",
                r#type: "button",
                aria_haspopup: "dialog",
                aria_keyshortcuts: shortcut.aria(),
                onclick: move |_| open.set(true),
                "Commands "
                span { aria_hidden: "true", Kbd { "Ctrl /" } }
            }
            p { class: "muted", id: "demo-commands-last", role: "status", "Last run: {last}" }
            CommandPalette {
                id: "demo-commands",
                open,
                groups,
                shortcut,
                recent: recent(),
                placeholder: "Type a command",
                onrun: move |id: String| {
                    last.set(id.clone());
                    recent.with_mut(|r| {
                        r.retain(|x| *x != id);
                        r.insert(0, id);
                        r.truncate(3);
                    });
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::demo_html;

    #[test]
    fn its_demo_opens_a_grouped_palette_from_a_button_or_a_shortcut_and_keeps_recent_commands() {
        let demo = demo_html("command-palette");
        assert!(demo.contains(r#"id="demo-commands-open" type="button" aria-haspopup="dialog" aria-keyshortcuts="Control+/""#), "{demo}");
        assert!(demo.contains(r#"<div class="command-palette-host" id="demo-commands">"#), "{demo}");
        assert!(demo.contains(r#"placeholder="Type a command""#), "{demo}");
        for heading in ["Files", "Go to", "Theme"] {
            assert!(demo.contains(&format!(r#"role="presentation">{heading}</div>"#)), "{heading}: {demo}");
        }
        assert!(!demo.contains(">Recent</div>"), "nothing has run yet: {demo}");
        assert_eq!(demo.matches(r#"role="option""#).count(), 9, "{demo}");
        assert!(demo.contains(r#"role="status">Last run: Nothing yet<"#), "{demo}");
        for text in ["CommandPalette {", "CommandGroup::new", "CommandItem::new", "hint(", "keywords(", "CommandShortcut::new", "recent:", "onrun:", "aria_keyshortcuts"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
