//! A command palette: a search-and-run dialog over groups of commands, with recent ones first, opened by a button or
//! a keyboard shortcut.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;

use super::popover::{js_str, stop_listening, Listening};
use crate::widgets::Modal;

/// One command a [`CommandPalette`] can run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandItem {
    /// What `onrun` receives, and what `recent` names; unique across the palette.
    pub id: String,
    /// The command's name, shown and searched.
    pub label: String,
    /// A short note at the end of the row, such as a shortcut ("Ctrl S") or where it goes; also searched. Left out
    /// when empty.
    pub hint: String,
    /// Other words it is found by ("theme" for "Switch to dark"), searched but not shown.
    pub keywords: Vec<String>,
}

impl CommandItem {
    /// A command called `label` that runs as `id`.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), ..Self::default() }
    }
    /// Show `hint` at the end of the row.
    pub fn hint(self, hint: impl Into<String>) -> Self {
        Self { hint: hint.into(), ..self }
    }
    /// Find it by these words as well.
    pub fn keywords<W: Into<String>>(self, words: impl IntoIterator<Item = W>) -> Self {
        Self { keywords: words.into_iter().map(Into::into).collect(), ..self }
    }
}

/// A named group of commands, shown under its heading.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandGroup {
    /// The heading, which also names the group for screen readers.
    pub heading: String,
    /// The commands, in the order they show when nothing is typed.
    pub items: Vec<CommandItem>,
}

impl CommandGroup {
    /// A group called `heading` holding `items`.
    pub fn new(heading: impl Into<String>, items: Vec<CommandItem>) -> Self {
        Self { heading: heading.into(), items }
    }
}

/// The key that opens (and closes) a [`CommandPalette`] with Control, or Command on a Mac: `CommandShortcut::new('k')`
/// is Ctrl+K or Cmd+K. Shift and Alt must be up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandShortcut {
    /// The key, matched without regard to case.
    pub key: char,
}

impl CommandShortcut {
    /// Ctrl or Cmd with `key`.
    pub fn new(key: char) -> Self {
        Self { key }
    }
    /// The `aria-keyshortcuts` value for the button that opens the palette, such as `Control+K`.
    pub fn aria(self) -> String {
        format!("Control+{}", self.key.to_uppercase())
    }
    /// Whether a key press is this shortcut. The browser listener runs the same test (see `shortcut_script`).
    pub fn matches(self, key: &str, ctrl: bool, meta: bool, shift: bool, alt: bool) -> bool {
        let mut chars = key.chars();
        let same = match (chars.next(), chars.next()) {
            (Some(c), None) => c.to_lowercase().eq(self.key.to_lowercase()),
            _ => false,
        };
        same && (ctrl || meta) && !shift && !alt
    }
}

/// How well `query` matches a command, higher is better, or `None` when it does not match. Case is ignored. The
/// label counts most: the whole label, then its start, then the start of one of its words, then anywhere in it; then
/// a keyword, then the hint; and last, the query's letters in order in the label (so "nwf" finds "New file").
pub fn command_score(query: &str, item: &CommandItem) -> Option<u32> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Some(0);
    }
    let label = item.label.to_lowercase();
    let in_order = || {
        let mut rest = label.chars();
        q.chars().all(|c| rest.any(|l| l == c))
    };
    if label == q {
        Some(100)
    } else if label.starts_with(&q) {
        Some(80)
    } else if label.split_whitespace().any(|w| w.starts_with(&q)) {
        Some(60)
    } else if label.contains(&q) {
        Some(40)
    } else if item.keywords.iter().any(|k| k.to_lowercase().contains(&q)) {
        Some(30)
    } else if item.hint.to_lowercase().contains(&q) {
        Some(20)
    } else if in_order() {
        Some(10)
    } else {
        None
    }
}

/// The groups to show for `query`: with nothing typed, a "Recent" group of the `recent` ids that exist (in that
/// order, unknown ids skipped, duplicates dropped) and then every group; otherwise only the matching commands of each
/// group, best first (ties keep their order), and no group left empty.
pub fn command_results<'a>(groups: &'a [CommandGroup], recent: &[String], query: &str) -> Vec<(String, Vec<&'a CommandItem>)> {
    let mut out = Vec::new();
    if query.trim().is_empty() {
        let mut found: Vec<&CommandItem> = Vec::new();
        for id in recent {
            let item = groups.iter().flat_map(|g| &g.items).find(|i| &i.id == id);
            if let Some(item) = item.filter(|i| !found.iter().any(|f| f.id == i.id)) {
                found.push(item);
            }
        }
        if !found.is_empty() {
            out.push(("Recent".to_string(), found));
        }
    }
    for g in groups {
        let mut scored: Vec<(u32, &CommandItem)> = g.items.iter().filter_map(|i| command_score(query, i).map(|s| (s, i))).collect();
        // A stable sort, so equal scores keep the group's order.
        scored.sort_by_key(|&(score, _)| std::cmp::Reverse(score));
        if !scored.is_empty() {
            out.push((g.heading.clone(), scored.into_iter().map(|(_, i)| i).collect()));
        }
    }
    out
}

/// The announced result count.
pub fn command_status(len: usize) -> String {
    match len {
        0 => "No commands match".into(),
        1 => "1 command".into(),
        n => format!("{n} commands"),
    }
}

/// What a key in the search box does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandKey {
    /// Highlight result `i`.
    Move(usize),
    /// Run result `i`.
    Run(usize),
    /// Leave the key to the text box.
    Nothing,
}

/// Down and Up move the highlight, wrapping at the ends, and Enter runs it; nothing happens mid IME composition or
/// with no results. Home, End and the side arrows stay with the text box, for the caret. `active` past the end is
/// taken as the last result.
pub fn command_key(key: &str, composing: bool, active: usize, len: usize) -> CommandKey {
    if len == 0 || composing {
        return CommandKey::Nothing;
    }
    let active = active.min(len - 1);
    match key {
        "ArrowDown" => CommandKey::Move((active + 1) % len),
        "ArrowUp" => CommandKey::Move((active + len - 1) % len),
        "Enter" => CommandKey::Run(active),
        _ => CommandKey::Nothing,
    }
}

/// Listen on the document for `shortcut` and send `true` each time it is pressed (and stop the browser's own use of
/// it); skip IME composition, keys something else has handled, and autofill keydowns with no key. The listener goes
/// as soon as Rust sends the eval any message (see [`stop_listening`]). While it is live, `data-listening` on the
/// element `host` counts it, so a test can wait for it.
fn shortcut_script(host: &str, shortcut: CommandShortcut) -> String {
    let key: String = shortcut.key.to_lowercase().collect();
    format!(
        "(() => {{ const h = document.getElementById('{host}'); let live = true; \
         const on = (e) => {{ if (e.isComposing || e.defaultPrevented || typeof e.key !== 'string') return; \
         if (e.key.toLowerCase() === '{key}' && (e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey) {{ e.preventDefault(); dioxus.send(true); }} }}; \
         const stop = () => {{ if (!live) return; live = false; document.removeEventListener('keydown', on); \
         if (h) {{ const n = (+h.dataset.listening || 1) - 1; if (n > 0) h.dataset.listening = n; else delete h.dataset.listening; }} }}; \
         document.addEventListener('keydown', on); if (h) h.dataset.listening = (+h.dataset.listening || 0) + 1; \
         dioxus.recv().then(stop); }})()",
        host = js_str(host),
        key = js_str(&key),
    )
}

/// Scroll option `id` into view once Dioxus has moved the highlight to it, hence the next frame.
fn scroll_script(id: &str) -> String {
    format!("requestAnimationFrame(() => document.getElementById('{}')?.scrollIntoView({{ block: 'nearest' }}))", js_str(id))
}

/// Wait a moment, then send: typing restarts the wait, so the count is announced once typing pauses.
const SETTLE_JS: &str = "await new Promise((r) => setTimeout(r, 400)); dioxus.send(true);";

/// A search-and-run palette: a modal dialog with a search box over a list of commands in groups, a "Recent" group
/// first, such as `CommandPalette { open, groups, recent, onrun: move |id| run(id) }`.
///
/// It is the library [`Modal`] (a native `<dialog>`): focus goes to the search box when it opens, stays inside while
/// it is open and goes back to whatever had it when it closes, by Escape, the close button, the backdrop or running a
/// command. The search box is a `combobox` over a `listbox` of options in named `group`s; the highlighted option is
/// named by `aria-activedescendant` and marked by an accent edge as well as its tint. Typing filters and ranks the
/// commands (see [`command_score`]); Down and Up move the highlight, wrapping, and Enter or a press runs it: `onrun`
/// gets its id and the palette closes. With nothing typed, the `recent` ids come first under "Recent". A polite
/// status announces the count once typing pauses, and an empty list says that nothing matches.
///
/// With `shortcut`, Ctrl or Cmd and that key open the palette anywhere on the page, and close it again; the listener
/// is added to the document on mount and removed on unmount, and `data-listening` on the host counts it. Give the
/// button that opens the palette `aria-keyshortcuts` from [`CommandShortcut::aria`]. Colours, spacing, radii and type
/// sizes come from tokens; reduced motion drops the fades.
#[component]
pub fn CommandPalette(
    /// Shows the palette; it sets this back to false when it closes.
    open: Signal<bool>,
    /// The commands, in groups.
    groups: Vec<CommandGroup>,
    /// Called with a command's `id` when it runs, before the palette closes.
    #[props(default)]
    onrun: EventHandler<String>,
    /// Called each time the palette closes, however it was closed.
    #[props(default)]
    onclose: EventHandler<()>,
    /// Ids of recently run commands, newest first, shown under "Recent" while nothing is typed. Keep it short.
    #[props(default)]
    recent: Vec<String>,
    /// The search box's placeholder.
    #[props(default = "Type a command or search".to_string(), into)]
    placeholder: String,
    /// The dialog's title, which also names the search box and the list.
    #[props(default = "Commands".to_string(), into)]
    title: String,
    /// Ctrl or Cmd with this key opens and closes the palette from anywhere on the page.
    #[props(default)]
    shortcut: Option<CommandShortcut>,
    /// The host's id, and the prefix of the list's (`{id}-list`), each heading's (`{id}-group-{n}`) and each option's
    /// (`{id}-option-{n}`, counted down the whole list). Made up when empty.
    #[props(default)]
    id: String,
) -> Element {
    let base = if id.is_empty() { format!("command-palette-{}", dioxus::core::current_scope_id().0) } else { id };
    let mut query = use_signal(String::new);
    let mut active = use_signal(|| 0usize);
    let mut status = use_signal(String::new);
    let was_open = use_hook(|| Rc::new(Cell::new(false)));
    let settling = use_hook(|| Rc::new(Cell::new(None::<Task>)));
    let listening = use_hook(|| Rc::new(Listening::default()));

    let shown = open();
    use_effect(use_reactive!(|shown| {
        if was_open.get() && !shown {
            query.set(String::new());
            active.set(0);
            onclose.call(());
        }
        was_open.set(shown);
    }));

    let results = command_results(&groups, &recent, &query());
    let ids: Rc<Vec<String>> = Rc::new(results.iter().flat_map(|(_, items)| items.iter().map(|i| i.id.clone())).collect());
    let len = ids.len();
    let current = active().min(len.saturating_sub(1));
    let option = |k: usize| format!("{base}-option-{k}");

    let wait = settling.clone();
    use_effect(use_reactive!(|(len, shown)| {
        if let Some(t) = wait.take() {
            t.cancel();
        }
        if !shown {
            status.set(String::new());
            return;
        }
        wait.set(Some(spawn(async move {
            if document::eval(SETTLE_JS).recv::<bool>().await.is_ok() {
                status.set(command_status(len));
            }
        })));
    }));

    let (host, slot) = (base.clone(), listening.clone());
    use_effect(use_reactive!(|shortcut| {
        stop_listening(&slot);
        let Some(keys) = shortcut else { return };
        let mut pressed = document::eval(&shortcut_script(&host, keys));
        let mut open = open;
        let task = spawn(async move {
            while pressed.recv::<bool>().await.is_ok() {
                let now = *open.peek();
                open.set(!now);
            }
        });
        slot.set(Some((task, pressed)));
    }));
    use_drop(move || {
        stop_listening(&listening);
        if let Some(t) = settling.take() {
            t.cancel();
        }
    });

    let run = {
        let ids = ids.clone();
        let mut open = open;
        move |k: usize| {
            if let Some(id) = ids.get(k) {
                onrun.call(id.clone());
                open.set(false);
            }
        }
    };
    let mut keyed = run.clone();
    let scroll_base = base.clone();
    let mut next = 0usize;
    // Each group's index and heading, and its items numbered down the whole list.
    type Row = (usize, String, Vec<(usize, CommandItem)>);
    let rows: Vec<Row> = results
        .iter()
        .enumerate()
        .map(|(g, (heading, items))| {
            let numbered: Vec<(usize, CommandItem)> = items
                .iter()
                .map(|i| {
                    next += 1;
                    (next - 1, (*i).clone())
                })
                .collect();
            (g, heading.clone(), numbered)
        })
        .collect();
    rsx! {
        div { class: "command-palette-host", id: "{base}",
            Modal { open, title: title.clone(),
                div { class: "command-palette",
                    input {
                        class: "input command-palette-input",
                        r#type: "text",
                        role: "combobox",
                        aria_label: "{title}",
                        aria_expanded: if len > 0 { "true" } else { "false" },
                        aria_controls: "{base}-list",
                        aria_autocomplete: "list",
                        aria_activedescendant: if len > 0 { Some(option(current)) } else { None },
                        placeholder: "{placeholder}",
                        autocomplete: "off",
                        autofocus: true,
                        value: "{query}",
                        oninput: move |e| {
                            query.set(e.value());
                            active.set(0);
                        },
                        onkeydown: move |e: KeyboardEvent| match command_key(&e.key().to_string(), e.is_composing(), current, len) {
                            CommandKey::Move(i) => {
                                e.prevent_default();
                                active.set(i);
                                document::eval(&scroll_script(&format!("{scroll_base}-option-{i}")));
                            }
                            CommandKey::Run(i) => {
                                e.prevent_default();
                                keyed(i);
                            }
                            CommandKey::Nothing => {}
                        },
                    }
                    p { class: "command-palette-status", role: "status", "{status}" }
                    div { class: "command-palette-list", id: "{base}-list", role: "listbox", aria_label: "{title}",
                        for (g, heading, items) in rows {
                            div { key: "{g}-{heading}", class: "command-palette-group", role: "group", aria_labelledby: "{base}-group-{g}",
                                div { class: "command-palette-heading", id: "{base}-group-{g}", role: "presentation", "{heading}" }
                                for (k, item) in items {
                                    CommandOption {
                                        key: "{k}",
                                        id: option(k),
                                        item,
                                        active: k == current,
                                        onpick: {
                                            let mut run = run.clone();
                                            move |_| run(k)
                                        },
                                        onpoint: move |_| active.set(k),
                                    }
                                }
                            }
                        }
                    }
                    if len == 0 {
                        p { class: "command-palette-empty", "No commands match" }
                    }
                }
            }
        }
    }
}

/// One option row of a [`CommandPalette`].
#[component]
fn CommandOption(id: String, item: CommandItem, active: bool, onpick: EventHandler<()>, onpoint: EventHandler<()>) -> Element {
    rsx! {
        div {
            class: if active { "command-palette-option is-active" } else { "command-palette-option" },
            id: "{id}",
            role: "option",
            aria_selected: if active { "true" } else { "false" },
            onclick: move |_| onpick.call(()),
            onpointermove: move |e: PointerEvent| {
                if e.pointer_type() == "mouse" && !active {
                    onpoint.call(());
                }
            },
            span { class: "command-palette-label", "{item.label}" }
            if !item.hint.is_empty() {
                span { class: "command-palette-hint", "{item.hint}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::css;

    fn groups() -> Vec<CommandGroup> {
        vec![
            CommandGroup::new(
                "Files",
                vec![
                    CommandItem::new("new", "New file").hint("Ctrl N"),
                    CommandItem::new("open", "Open recent file"),
                    CommandItem::new("rename", "Rename").keywords(["move"]),
                ],
            ),
            CommandGroup::new("Theme", vec![CommandItem::new("dark", "Switch to dark").keywords(["theme", "night"]), CommandItem::new("light", "Switch to light")]),
        ]
    }

    fn ids(results: &[(String, Vec<&CommandItem>)]) -> Vec<(String, Vec<String>)> {
        results.iter().map(|(h, items)| (h.clone(), items.iter().map(|i| i.id.clone()).collect())).collect()
    }

    fn row(h: &str, ids: &[&str]) -> (String, Vec<String>) {
        (h.to_string(), ids.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn the_label_counts_most_then_its_start_its_words_anywhere_the_keywords_the_hint_and_letters_in_order() {
        let item = CommandItem::new("x", "New file").hint("Ctrl N").keywords(["create"]);
        let score = |q| command_score(q, &item);
        let order = [score("new file"), score("new"), score("fi"), score("w f"), score("crea"), score("ctrl"), score("nwf")];
        for pair in order.windows(2) {
            assert!(pair[0].unwrap() > pair[1].unwrap(), "{order:?}");
        }
        assert_eq!(score(""), Some(0), "nothing typed: everything, unranked");
        assert_eq!(score("   "), Some(0), "blank is nothing");
        assert_eq!(score("NEW"), score("new"), "case is ignored");
        assert_eq!(score("  new  "), score("new"), "spaces around are ignored");
        assert_eq!(score("fn"), None, "letters out of order");
        assert_eq!(score("xyz"), None);
        assert_eq!(score("new files"), None, "longer than the label");
        assert_eq!(command_score("é", &CommandItem::new("c", "Café")), command_score("É", &CommandItem::new("c", "Café")), "not just ASCII");
        assert_eq!(command_score("a", &CommandItem::new("e", "")), None, "an empty label");
    }

    #[test]
    fn nothing_typed_shows_recent_first_then_every_group() {
        let recent = ["dark".to_string(), "nope".to_string(), "new".to_string(), "dark".to_string()];
        let got = ids(&command_results(&groups(), &recent, ""));
        assert_eq!(got, [row("Recent", &["dark", "new"]), row("Files", &["new", "open", "rename"]), row("Theme", &["dark", "light"])]);
        assert_eq!(ids(&command_results(&groups(), &[], " ")), [row("Files", &["new", "open", "rename"]), row("Theme", &["dark", "light"])], "no recent group when there are none");
        assert!(command_results(&[], &recent, "").is_empty());
    }

    #[test]
    fn typing_keeps_the_matches_of_each_group_best_first_and_drops_empty_groups() {
        assert_eq!(ids(&command_results(&groups(), &["dark".into()], "switch")), [row("Theme", &["dark", "light"])], "ties keep their order; no recent group");
        assert_eq!(ids(&command_results(&groups(), &[], "file")), [row("Files", &["new", "open"])]);
        assert_eq!(ids(&command_results(&groups(), &[], "re")), [row("Files", &["rename", "open"])], "a label that starts with it beats one with a word that does");
        assert_eq!(ids(&command_results(&groups(), &[], "theme")), [row("Theme", &["dark"])], "by a keyword");
        assert_eq!(ids(&command_results(&groups(), &[], "n")), [row("Files", &["new", "open", "rename"]), row("Theme", &["dark"])], "Switch to dark by its keyword night");
        assert!(command_results(&groups(), &[], "zzz").is_empty());
    }

    #[test]
    fn the_status_counts_the_results() {
        assert_eq!(command_status(0), "No commands match");
        assert_eq!(command_status(1), "1 command");
        assert_eq!(command_status(12), "12 commands");
    }

    #[test]
    fn down_and_up_wrap_enter_runs_and_the_rest_stay_with_the_text_box() {
        assert_eq!(command_key("ArrowDown", false, 0, 3), CommandKey::Move(1));
        assert_eq!(command_key("ArrowDown", false, 2, 3), CommandKey::Move(0));
        assert_eq!(command_key("ArrowUp", false, 0, 3), CommandKey::Move(2));
        assert_eq!(command_key("ArrowUp", false, 2, 3), CommandKey::Move(1));
        assert_eq!(command_key("Enter", false, 1, 3), CommandKey::Run(1));
        assert_eq!(command_key("Enter", false, 7, 3), CommandKey::Run(2), "past the end is the last");
        assert_eq!(command_key("ArrowDown", false, 7, 3), CommandKey::Move(0));
        for key in ["Home", "End", "ArrowLeft", "ArrowRight", "a", "Escape", "Tab"] {
            assert_eq!(command_key(key, false, 0, 3), CommandKey::Nothing, "{key}");
        }
        for key in ["ArrowDown", "ArrowUp", "Enter"] {
            assert_eq!(command_key(key, false, 0, 0), CommandKey::Nothing, "no results: {key}");
            assert_eq!(command_key(key, true, 0, 3), CommandKey::Nothing, "composing: {key}");
        }
    }

    #[test]
    fn only_ctrl_or_cmd_with_the_key_and_no_shift_or_alt_is_the_shortcut() {
        let k = CommandShortcut::new('k');
        assert!(k.matches("k", true, false, false, false), "Ctrl+K");
        assert!(k.matches("K", true, false, false, false), "caps lock");
        assert!(k.matches("k", false, true, false, false), "Cmd+K");
        assert!(!k.matches("j", true, false, false, false));
        assert!(!k.matches("k", false, false, false, false), "plain K");
        assert!(!k.matches("k", true, false, true, false), "Ctrl+Shift+K");
        assert!(!k.matches("k", true, false, false, true), "Ctrl+Alt+K");
        assert!(!k.matches("", true, false, false, false));
        assert!(CommandShortcut::new('/').matches("/", true, false, false, false));
        assert_eq!(k.aria(), "Control+K");
        assert_eq!(CommandShortcut::new('/').aria(), "Control+/");
    }

    #[test]
    fn the_shortcut_listener_mirrors_the_test_counts_itself_and_goes_when_told() {
        let js = shortcut_script("p'1", CommandShortcut::new('\''));
        for part in [
            r"getElementById('p\'1')",
            r"e.key.toLowerCase() === '\''",
            "(e.ctrlKey || e.metaKey)",
            "!e.shiftKey",
            "!e.altKey",
            "e.isComposing",
            "e.defaultPrevented",
            "preventDefault()",
            "dioxus.send(true)",
            "addEventListener('keydown', on)",
            "removeEventListener('keydown', on)",
            "h.dataset.listening = (+h.dataset.listening || 0) + 1",
            "delete h.dataset.listening",
            "dioxus.recv().then(stop)",
        ] {
            assert!(js.contains(part), "{part}: {js}");
        }
    }

    fn sample() -> Element {
        let open = use_signal(|| true);
        rsx! {
            CommandPalette { id: "cp", open, groups: groups(), recent: vec!["dark".to_string()], placeholder: "Search commands" }
        }
    }

    #[test]
    fn it_is_a_dialog_with_a_combobox_over_a_listbox_of_grouped_options() {
        let html = render(sample);
        assert!(html.contains(r#"<div class="command-palette-host" id="cp">"#), "{html}");
        assert!(html.contains("<dialog") && html.contains(">Commands</h2>"), "the default title names the dialog: {html}");
        let input = &html[html.find("<input").unwrap()..];
        let input = &input[..input.find('>').unwrap()];
        for attr in [
            r#"class="input command-palette-input""#,
            r#"type="text""#,
            r#"role="combobox""#,
            r#"aria-label="Commands""#,
            r#"aria-expanded="true""#,
            r#"aria-controls="cp-list""#,
            r#"aria-autocomplete="list""#,
            r#"aria-activedescendant="cp-option-0""#,
            r#"placeholder="Search commands""#,
            r#"autocomplete="off""#,
            "autofocus",
        ] {
            assert!(input.contains(attr), "{attr}: {input}");
        }
        assert!(html.contains(r#"<div class="command-palette-list" id="cp-list" role="listbox" aria-label="Commands">"#), "{html}");
        assert!(
            html.contains(r#"<div class="command-palette-group" role="group" aria-labelledby="cp-group-0"><div class="command-palette-heading" id="cp-group-0" role="presentation">Recent</div>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<div class="command-palette-option is-active" id="cp-option-0" role="option" aria-selected="true"><span class="command-palette-label">Switch to dark</span></div>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<div class="command-palette-option" id="cp-option-1" role="option" aria-selected="false"><span class="command-palette-label">New file</span><span class="command-palette-hint">Ctrl N</span></div>"#),
            "{html}"
        );
        assert_eq!(html.matches(r#"role="option""#).count(), 6, "one recent and five commands: {html}");
        assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1);
        assert!(html.contains(r#"<p class="command-palette-status" role="status"></p>"#), "the status fills after a pause: {html}");
        assert!(!html.contains("command-palette-empty"), "{html}");
    }

    #[test]
    fn with_no_commands_it_says_so_and_the_combobox_is_collapsed() {
        fn app() -> Element {
            let open = use_signal(|| true);
            rsx! { CommandPalette { id: "cp", open, groups: vec![], title: "Run" } }
        }
        let html = render(app);
        assert!(html.contains(r#"aria-expanded="false""#) && !html.contains("aria-activedescendant"), "{html}");
        assert!(html.contains(r#"<p class="command-palette-empty">No commands match</p>"#), "{html}");
        assert!(html.contains(">Run</h2>") && html.contains(r#"aria-label="Run""#), "{html}");
    }

    fn rule(selector: &str) -> &'static str {
        css::rule(css::section("CommandPalette"), selector)
    }

    /// The lengths the palette writes itself, each with its reason.
    const OWN: [&str; 5] = [
        "92vw",  // the dialog's width on a phone, as the library modal's
        "36rem", // its widest
        "40vh",  // the tallest the list grows before it scrolls, so the dialog itself need not
        "44px",  // touch targets
        "3px",   // the highlighted option's accent edge, as the gallery palette's
    ];

    #[test]
    fn it_is_drawn_from_tokens_only_with_44px_options_and_holds_still_for_reduced_motion() {
        css::assert_tokens_only("CommandPalette", &OWN);
        assert!(rule(".command-palette-option").contains("min-height: 44px"));
        let active = rule(".command-palette-option.is-active");
        assert!(active.contains("box-shadow: inset 3px 0 0 var(--color-accent)"), "marked by more than colour: {active}");
        assert!(rule(".command-palette-list").contains("overflow-y: auto"));
        let reduced = css::section("CommandPalette").split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion block");
        assert!(reduced.contains(".command-palette-option") && reduced.contains("transition: none !important"), "{reduced}");
    }
}
