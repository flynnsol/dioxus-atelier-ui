use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"id="editor-menubar""#;

pub const SNIPPET: &str = r#"let mut wrap = use_signal(|| true);
let mut zoom = use_signal(|| "zoom-100".to_string());
let menus = vec![
    MenubarMenu::new("File", vec![
        MenubarItem::action("new", "New file").shortcut("Control+N"),   // a hint, named in aria-keyshortcuts
        MenubarItem::action("open", "Open…").shortcut("Control+O"),
        MenubarItem::separator(),
        MenubarItem::action("print", "Print").disabled(true),           // dimmed and skipped by the keys
    ]),
    MenubarMenu::new("View", vec![
        MenubarItem::checkbox("wrap", "Word wrap", wrap()),             // menuitemcheckbox
        MenubarItem::separator(),
        MenubarItem::radio("zoom-100", "Zoom 100%", zoom() == "zoom-100").group("Zoom"),   // a named radio group
        MenubarItem::radio("zoom-150", "Zoom 150%", zoom() == "zoom-150"),
    ]),
];
Menubar { id: "editor-menubar", label: "Editor", menus,
    onselect: move |id: String| match id.as_str() {
        "wrap" => wrap.toggle(),
        z if z.starts_with("zoom-") => zoom.set(id),
        _ => { /* run the command */ }
    },
}"#;

pub fn demo() -> Element {
    rsx! { MenubarDemo {} }
}

/// An editor's menu bar: commands with shortcut hints, a disabled item, a check box and a pair of radio choices,
/// over a line that says what was chosen last.
#[component]
fn MenubarDemo() -> Element {
    let mut wrap = use_signal(|| true);
    let mut zoom = use_signal(|| "zoom-100".to_string());
    let mut last = use_signal(|| "Nothing yet".to_string());
    let menus = vec![
        MenubarMenu::new(
            "File",
            vec![
                MenubarItem::action("new", "New file").shortcut("Control+N"),
                MenubarItem::action("open", "Open…").shortcut("Control+O"),
                MenubarItem::action("save", "Save").shortcut("Control+S"),
                MenubarItem::separator(),
                MenubarItem::action("print", "Print").disabled(true),
                MenubarItem::action("close", "Close window").shortcut("Control+W"),
            ],
        ),
        MenubarMenu::new(
            "Edit",
            vec![
                MenubarItem::action("undo", "Undo").shortcut("Control+Z").disabled(true),
                MenubarItem::action("redo", "Redo").shortcut("Control+Shift+Z").disabled(true),
                MenubarItem::separator(),
                MenubarItem::action("cut", "Cut").shortcut("Control+X"),
                MenubarItem::action("copy", "Copy").shortcut("Control+C"),
                MenubarItem::action("paste", "Paste").shortcut("Control+V"),
            ],
        ),
        MenubarMenu::new(
            "View",
            vec![
                MenubarItem::checkbox("wrap", "Word wrap", wrap()),
                MenubarItem::separator(),
                MenubarItem::radio("zoom-100", "Zoom 100%", zoom() == "zoom-100").group("Zoom"),
                MenubarItem::radio("zoom-150", "Zoom 150%", zoom() == "zoom-150"),
            ],
        ),
        MenubarMenu::new("Help", vec![MenubarItem::action("docs", "Documentation"), MenubarItem::action("about", "About Atelier")]),
    ];
    rsx! {
        div { style: "display: grid; gap: var(--space-4); min-width: 0;",
            Menubar {
                id: "editor-menubar",
                label: "Editor",
                menus,
                onselect: move |id: String| {
                    match id.as_str() {
                        "wrap" => wrap.toggle(),
                        z if z.starts_with("zoom-") => zoom.set(id.clone()),
                        _ => {}
                    }
                    last.set(id);
                },
            }
            p { class: "muted", id: "editor-menubar-last", role: "status", "Last chosen: {last}" }
            p { class: "muted", "A wider bar: on a phone it scrolls sideways inside itself, and its last menus open toward the start so they stay on screen." }
            Menubar { id: "sheet-menubar", label: "Spreadsheet", menus: sheet_menus(), onselect: move |id: String| last.set(id) }
        }
    }
}

/// The wider bar: nine short menus.
fn sheet_menus() -> Vec<MenubarMenu> {
    let menu = |label: &str, items: [(&str, &str); 2]| MenubarMenu::new(label, items.iter().map(|(id, text)| MenubarItem::action(*id, *text)).collect());
    vec![
        menu("Sheet", [("sheet-new", "New sheet"), ("sheet-copy", "Duplicate sheet")]),
        menu("Insert", [("insert-row", "Row above"), ("insert-column", "Column to the left")]),
        menu("Format", [("format-number", "Number format"), ("format-clear", "Clear formatting")]),
        menu("Data", [("data-sort", "Sort range"), ("data-filter", "Create a filter")]),
        menu("Tools", [("tools-spell", "Spelling"), ("tools-macros", "Macros")]),
        menu("Extensions", [("ext-add", "Add-ons"), ("ext-scripts", "Scripts")]),
        menu("Window", [("window-split", "Split view"), ("window-freeze", "Freeze the top row")]),
        menu("Account", [("account-profile", "Profile"), ("account-sign-out", "Sign out")]),
        menu("Support", [("support-contact", "Contact the support team"), ("support-shortcuts", "Keyboard shortcuts")]),
    ]
}

#[cfg(test)]
mod tests {
    use super::super::demo_html;

    #[test]
    fn its_demo_is_an_editor_bar_with_shortcuts_a_disabled_item_a_check_box_and_radio_choices() {
        let demo = demo_html("menubar");
        assert!(demo.contains(r#"<div class="menubar-bar" role="menubar" aria-label="Editor">"#), "{demo}");
        for label in ["File", "Edit", "View", "Help"] {
            assert!(demo.contains(&format!(r#"tabindex="{}">{label}</button>"#, if label == "File" { 0 } else { -1 })), "{label}: {demo}");
        }
        assert!(demo.contains(r#"aria-keyshortcuts="Control+N""#) && demo.contains(">Ctrl N<"), "{demo}");
        assert!(demo.contains(r#"aria-disabled="true"><span class="menubar-item-label">Print</span>"#), "{demo}");
        assert!(demo.contains(r#"role="menuitemcheckbox" tabindex="-1" aria-checked="true""#), "{demo}");
        assert_eq!(demo.matches(r#"role="menuitemradio""#).count(), 2, "{demo}");
        assert!(demo.contains(r#"role="status">Last chosen: Nothing yet<"#), "{demo}");
        assert!(demo.contains(r#"<div class="menubar-group" role="group" aria-label="Zoom">"#), "{demo}");
        assert!(demo.contains(r#"<div class="menubar-bar" role="menubar" aria-label="Spreadsheet">"#), "a second, wider bar: {demo}");
        assert_eq!(demo.matches(r#"aria-haspopup="menu""#).count(), 13, "{demo}");
        for text in ["Menubar {", "MenubarMenu::new", "MenubarItem::action", "shortcut(", "disabled(true)", "checkbox(", "radio(", "group(", "separator()", "onselect:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
