//! A command palette: a search-and-run dialog over groups of commands, with recent ones first, opened by a button or
//! a keyboard shortcut.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::Task;
use dioxus::prelude::*;

use super::popover::{js_str, stop_listening, Listening};
use crate::widgets::Modal;

/// The most options a [`CommandPalette`] draws at once; the status says when there are more.
pub const COMMAND_PALETTE_MAX: usize = 100;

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
/// is Ctrl+K or Cmd+K. Shift and Alt must be up, and a key held down does not repeat it. By default it does nothing
/// while you type in a text field, text area, select or editable element elsewhere on the page (in the palette's own
/// search box it still closes it); [`CommandShortcut::in_editable`] turns that off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandShortcut {
    /// The key, matched without regard to case.
    pub key: char,
    /// Whether it also works while focus is in an editable element outside the palette.
    pub in_editable: bool,
}

impl CommandShortcut {
    /// Ctrl or Cmd with `key`.
    pub fn new(key: char) -> Self {
        Self { key, in_editable: false }
    }
    /// Let it work while typing in a text field elsewhere on the page too.
    pub fn in_editable(self, yes: bool) -> Self {
        Self { in_editable: yes, ..self }
    }
    /// The `aria-keyshortcuts` value for the button that opens the palette: both keys, such as `Control+K Meta+K`.
    pub fn aria(self) -> String {
        let key: String = self.key.to_uppercase().collect();
        format!("Control+{key} Meta+{key}")
    }
}

/// Lower case with the common Latin accents taken off, so "e" finds "é" and "É".
fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'ď' | 'đ' => 'd',
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
            'ğ' => 'g',
            'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' | 'ı' => 'i',
            'ł' => 'l',
            'ñ' | 'ń' | 'ň' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => 'o',
            'ř' => 'r',
            'ś' | 'š' | 'ş' => 's',
            'ť' | 'ţ' => 't',
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => 'u',
            'ý' | 'ÿ' => 'y',
            'ź' | 'ż' | 'ž' => 'z',
            c => c,
        })
        .collect()
}

/// The fewest letters a query needs before its letters may match out of place, in order ("nwf" for "New file").
const IN_ORDER_MIN: usize = 3;

/// [`command_score`] for a query already trimmed and folded, and not empty.
fn score_folded(q: &str, item: &CommandItem) -> Option<u32> {
    let label = fold(&item.label);
    let in_order = || {
        let mut rest = label.chars();
        q.chars().count() >= IN_ORDER_MIN && q.chars().all(|c| rest.any(|l| l == c))
    };
    if label == q {
        Some(100)
    } else if label.starts_with(q) {
        Some(80)
    } else if label.split_whitespace().any(|w| w.starts_with(q)) {
        Some(60)
    } else if label.contains(q) {
        Some(40)
    } else if item.keywords.iter().any(|k| fold(k).contains(q)) {
        Some(30)
    } else if fold(&item.hint).contains(q) {
        Some(20)
    } else if in_order() {
        Some(10)
    } else {
        None
    }
}

/// How well `query` matches a command, higher is better, or `None` when it does not match. Case and the common Latin
/// accents are ignored. The label counts most: the whole label, then its start, then the start of one of its words,
/// then anywhere in it; then a keyword, then the hint; and last, for a query of three letters or more, its letters in
/// order in the label (so "nwf" finds "New file").
pub fn command_score(query: &str, item: &CommandItem) -> Option<u32> {
    let q = fold(query.trim());
    if q.is_empty() {
        Some(0)
    } else {
        score_folded(&q, item)
    }
}

/// Commands found, as `(group, item)` indices.
type Hits = Vec<(usize, usize)>;
/// Groups of commands found: `Some(group)`, or `None` for Recent, with its hits.
type FoundGroups = Vec<(Option<usize>, Hits)>;

/// [`command_results`] by index: each group as `Some(group)` (or `None` for Recent) with its commands as
/// `(group, item)` pairs.
pub(crate) fn command_found(groups: &[CommandGroup], recent: &[String], query: &str) -> FoundGroups {
    let q = fold(query.trim());
    let mut out = Vec::new();
    if q.is_empty() {
        let mut found: Vec<(usize, usize)> = Vec::new();
        for id in recent {
            let at = groups.iter().enumerate().find_map(|(g, group)| group.items.iter().position(|i| &i.id == id).map(|j| (g, j)));
            if let Some(at) = at.filter(|at| !found.contains(at)) {
                found.push(at);
            }
        }
        if !found.is_empty() {
            out.push((None, found));
        }
        out.extend(groups.iter().enumerate().filter(|(_, g)| !g.items.is_empty()).map(|(g, group)| (Some(g), (0..group.items.len()).map(|j| (g, j)).collect())));
        return out;
    }
    let mut ranked: Vec<(u32, usize, Hits)> = Vec::new();
    for (g, group) in groups.iter().enumerate() {
        let mut scored: Vec<(u32, usize)> = group.items.iter().enumerate().filter_map(|(j, i)| score_folded(&q, i).map(|s| (s, j))).collect();
        // Stable sorts, so equal scores keep the caller's order.
        scored.sort_by_key(|&(s, _)| std::cmp::Reverse(s));
        if let Some(&(best, _)) = scored.first() {
            ranked.push((best, g, scored.into_iter().map(|(_, j)| (g, j)).collect()));
        }
    }
    // The group with the best match comes first, so Enter on the first result runs the best command.
    ranked.sort_by_key(|&(best, ..)| std::cmp::Reverse(best));
    ranked.into_iter().map(|(_, g, items)| (Some(g), items)).collect()
}

/// The groups to show for `query`: with nothing typed, a "Recent" group of the `recent` ids that exist (in that
/// order, unknown ids skipped, duplicates dropped) and then every group; otherwise only the matching commands of each
/// group, best first (ties keep their order), the group with the best match first, and no group left empty.
pub fn command_results<'a>(groups: &'a [CommandGroup], recent: &[String], query: &str) -> Vec<(String, Vec<&'a CommandItem>)> {
    command_found(groups, recent, query)
        .into_iter()
        .map(|(g, items)| (g.map_or_else(|| "Recent".to_string(), |g| groups[g].heading.clone()), items.into_iter().map(|(g, j)| &groups[g].items[j]).collect()))
        .collect()
}

/// The first `max` results, in order, with any group left empty dropped, and how many there were in all.
pub(crate) fn command_cap(found: &[(Option<usize>, Hits)], max: usize) -> (FoundGroups, usize) {
    let total = found.iter().map(|(_, items)| items.len()).sum();
    let mut left = max;
    let mut out = Vec::new();
    for (g, items) in found {
        if left == 0 {
            break;
        }
        let take: Vec<(usize, usize)> = items.iter().copied().take(left).collect();
        left -= take.len();
        out.push((*g, take));
    }
    (out, total)
}

/// The announced result count: `shown` of `total`, counted in `one` and `many` (`"command"`, `"commands"` in the
/// palette by default).
pub fn command_status(shown: usize, total: usize, one: &str, many: &str) -> String {
    match (shown, total) {
        (_, 0) => format!("No {many} match"),
        (_, 1) => format!("1 {one}"),
        (s, t) if s < t => format!("First {s} of {t} {many} shown"),
        (_, t) => format!("{t} {many}"),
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

/// Down and Up move the highlight, wrapping at the ends, and Enter runs it; nothing happens mid IME composition (see
/// [`command_composing`]) or with no results. Home, End and the side arrows stay with the text box, for the caret.
/// `active` past the end is taken as the last result.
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

/// Whether a key press belongs to an IME composition: the event says so, or (Safari, which sends the Enter that
/// confirms a composition after it ends) its key is `Process` or its key code 229.
pub fn command_composing(is_composing: bool, key: &str, key_code: u32) -> bool {
    is_composing || key == "Process" || key_code == 229
}

/// The legacy key code of a key press, for [`command_composing`]. Only in the browser.
#[cfg(all(target_arch = "wasm32", feature = "web"))]
fn key_code(e: &KeyboardEvent) -> u32 {
    use dioxus::web::WebEventExt;
    e.data().as_web_event().key_code()
}

/// Off the web renderer Dioxus does not carry `keyCode` to Rust, so this is 0 and [`IME_KEY_CODE_JS`] marks the
/// 229 case as `isComposing` in the webview instead.
#[cfg(not(all(target_arch = "wasm32", feature = "web")))]
fn key_code(_e: &KeyboardEvent) -> u32 {
    0
}

/// Off the web renderer, one capture listener on the document (added once per page) marks a keydown with key code 229
/// in a palette's search box as `isComposing`, before Dioxus reads the event. WebKit sends the Enter that confirms an
/// IME composition after `compositionend`, with `isComposing` false and key code 229; Dioxus keeps the first and drops
/// the second, so without this that Enter would run a command.
#[cfg(not(all(target_arch = "wasm32", feature = "web")))]
const IME_KEY_CODE_JS: &str = "(() => { if (window.__atelierImeKeyCode) return; window.__atelierImeKeyCode = true; \
     document.addEventListener('keydown', (e) => { \
     if (e.keyCode === 229 && !e.isComposing && e.target instanceof Element && e.target.closest('.command-palette-input')) \
     Object.defineProperty(e, 'isComposing', { value: true }); }, true); })()";

/// The script that carries key code 229 to Rust, where Dioxus does not: none in the browser, which reads the key code
/// itself.
#[cfg(not(all(target_arch = "wasm32", feature = "web")))]
fn key_code_fallback_js() -> Option<&'static str> {
    Some(IME_KEY_CODE_JS)
}

#[cfg(all(target_arch = "wasm32", feature = "web"))]
fn key_code_fallback_js() -> Option<&'static str> {
    None
}

/// Listen on the document for `shortcut` and, each time it is pressed, send whether the palette should now be open:
/// the opposite of whether its dialog is open on screen, a state rather than a toggle, so a message handled late cannot
/// flip it back (and stop the browser's own use of the key). It sends on the next task, not during the key press:
/// a modal dialog opened while Chromium is still dispatching the keydown that opened it is sometimes closed again at
/// once. It skips IME composition, held-down repeats, keys something else has handled, autofill keydowns with no key
/// and, unless `in_editable`, keys typed into an editable element outside the element `host`. The listener goes as soon as Rust sends the eval any message (see [`stop_listening`]),
/// and a new listener for the same host removes any earlier one first (kept in `window.__atelierShortcuts`), so there
/// is never more than one: two would each send their own answer for one key press. While it is live,
/// `data-listening` on `host` counts it, so a test can wait for it.
fn shortcut_script(host: &str, shortcut: CommandShortcut) -> String {
    let key: String = shortcut.key.to_lowercase().collect();
    format!(
        "(() => {{ const h = document.getElementById('{host}'); let live = true; \
         const reg = (window.__atelierShortcuts ||= {{}}); reg['{host}']?.(); \
         const on = (e) => {{ if (e.isComposing || e.repeat || e.defaultPrevented || typeof e.key !== 'string') return; \
         if (e.key.toLowerCase() !== '{key}' || !(e.ctrlKey || e.metaKey) || e.shiftKey || e.altKey) return; \
         const t = e.target; if (!{edit} && t instanceof Element && !h?.contains(t) && (t.closest('input, textarea, select') || t.isContentEditable)) return; \
         e.preventDefault(); const want = !h?.querySelector('dialog')?.open; setTimeout(() => dioxus.send(want), 0); }}; \
         const stop = () => {{ if (!live) return; live = false; document.removeEventListener('keydown', on); if (reg['{host}'] === stop) delete reg['{host}']; \
         if (h) {{ const n = (+h.dataset.listening || 1) - 1; if (n > 0) h.dataset.listening = n; else delete h.dataset.listening; }} }}; \
         reg['{host}'] = stop; document.addEventListener('keydown', on); if (h) h.dataset.listening = (+h.dataset.listening || 0) + 1; \
         dioxus.recv().then(stop); }})()",
        host = js_str(host),
        key = js_str(&key),
        edit = shortcut.in_editable,
    )
}

/// Scroll option `id` into view once Dioxus has moved the highlight to it, hence the next frame.
fn scroll_script(id: &str) -> String {
    format!("requestAnimationFrame(() => document.getElementById('{}')?.scrollIntoView({{ block: 'nearest' }}))", js_str(id))
}

/// Wait a moment, then send: typing restarts the wait, so the count is announced once typing pauses.
const SETTLE_JS: &str = "await new Promise((r) => setTimeout(r, 400)); dioxus.send(true);";

/// The results to draw and how many there are in all; empty while the palette is closed.
type Found = Rc<(FoundGroups, usize)>;

/// The drawn options, in order, as `(group, item)` indices.
fn flat(found: &Found) -> Vec<(usize, usize)> {
    found.0.iter().flat_map(|(_, items)| items.iter().copied()).collect()
}

/// A search-and-run palette: a modal dialog with a search box over a list of commands in groups, a "Recent" group
/// first, such as `CommandPalette { open, groups, recent, onrun: move |id| run(id) }`.
///
/// It is the library [`Modal`] (a native `<dialog>`): focus goes to the search box when it opens, stays inside while
/// it is open and goes back to whatever had it when it closes, by Escape, the close button, the backdrop or running a
/// command. The search box is a `combobox` over a `listbox` of options in named `group`s; the highlighted option is
/// named by `aria-activedescendant` and marked by an accent edge as well as its tint. Typing filters and ranks the
/// commands (see [`command_score`]), the group with the best match first; Down and Up move the highlight, wrapping,
/// and Enter or a press runs it: `onrun` gets its id and the palette closes. A press in the list keeps focus in the
/// search box, and the pointer only moves the highlight when it really moves. With nothing typed, the `recent` ids
/// come first under "Recent". At most `max_items` options are drawn, [`COMMAND_PALETTE_MAX`] unless the caller says
/// otherwise. Once you type, a polite status
/// announces the count when typing pauses (not on opening), and an empty list says that nothing matches. The search
/// starts empty each time it opens. The results are worked out only while it is open, and again only when the query,
/// `groups` or `recent` change.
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
    groups: ReadSignal<Vec<CommandGroup>>,
    /// Called with a command's `id` when it runs, before the palette closes.
    #[props(default)]
    onrun: EventHandler<String>,
    /// Called each time the palette closes, however it was closed; not when it is unmounted while open.
    #[props(default)]
    onclose: EventHandler<()>,
    /// Ids of recently run commands, newest first, shown under "Recent" while nothing is typed. Keep it short.
    #[props(default)]
    recent: ReadSignal<Vec<String>>,
    /// The search box's placeholder.
    #[props(default = "Type a command or search".to_string(), into)]
    placeholder: String,
    /// The dialog's title.
    #[props(default = "Commands".to_string(), into)]
    title: String,
    /// The search box's name for screen readers.
    #[props(default = "Search commands".to_string(), into)]
    search_label: String,
    /// The list's name for screen readers.
    #[props(default = "Results".to_string(), into)]
    results_label: String,
    /// Ctrl or Cmd with this key opens and closes the palette from anywhere on the page.
    #[props(default)]
    shortcut: Option<CommandShortcut>,
    /// The host's id, and the prefix of the list's (`{id}-list`), each heading's (`{id}-group-{n}`) and each option's
    /// (`{id}-option-{n}`, counted down the whole list). Made up when empty.
    #[props(default)]
    id: String,
    /// The most options drawn at once; the status says when there are more. `usize::MAX` draws them all.
    #[props(default = COMMAND_PALETTE_MAX)]
    max_items: usize,
    /// What the status and the empty list count, singular and plural: `("component", "components")` reads "12
    /// components" and "No components match".
    #[props(default = ("command", "commands"))]
    noun: (&'static str, &'static str),
) -> Element {
    let base = if id.is_empty() { format!("command-palette-{}", dioxus::core::current_scope_id().0) } else { id };
    let mut query = use_signal(String::new);
    let mut active = use_signal(|| 0usize);
    let mut typed = use_signal(|| false);
    let mut status = use_signal(String::new);
    let was_open = use_hook(|| Rc::new(Cell::new(false)));
    let pointer = use_hook(|| Rc::new(Cell::new(None::<(f64, f64)>)));
    let settling = use_hook(|| Rc::new(Cell::new(None::<Task>)));
    let listening = use_hook(|| Rc::new(Listening::default()));

    let shown = open();
    let (opening, resting) = (was_open.clone(), pointer.clone());
    use_effect(use_reactive!(|shown| {
        let before = opening.replace(shown);
        if shown && !before {
            // A fresh search each time it opens, so the closing fade never shows the list unfiltered.
            query.set(String::new());
            active.set(0);
            typed.set(false);
            resting.set(None);
        } else if before && !shown {
            onclose.call(());
        }
    }));

    let found: Memo<Found> = use_memo(use_reactive!(|max_items| {
        if !open() {
            return Rc::new((Vec::new(), 0));
        }
        let all = command_found(&groups.read(), &recent.read(), &query());
        Rc::new(command_cap(&all, max_items))
    }));
    let results = found();
    let total = results.1;
    let options = flat(&results);
    let len = options.len();
    let current = active().min(len.saturating_sub(1));
    let option = |k: usize| format!("{base}-option-{k}");

    let wait = settling.clone();
    let was_typed = typed();
    use_effect(use_reactive!(|(len, total, shown, was_typed, noun)| {
        if let Some(t) = wait.take() {
            t.cancel();
        }
        if !shown || !was_typed {
            status.set(String::new());
            return;
        }
        wait.set(Some(spawn(async move {
            if document::eval(SETTLE_JS).recv::<bool>().await.is_ok() {
                status.set(command_status(len, total, noun.0, noun.1));
            }
        })));
    }));

    use_effect(|| {
        if let Some(js) = key_code_fallback_js() {
            document::eval(js);
        }
    });

    let (host, slot) = (base.clone(), listening.clone());
    use_effect(use_reactive!(|shortcut| {
        stop_listening(&slot);
        let Some(keys) = shortcut else { return };
        let mut pressed = document::eval(&shortcut_script(&host, keys));
        let mut open = open;
        let task = spawn(async move {
            while let Ok(want) = pressed.recv::<bool>().await {
                if *open.peek() != want {
                    open.set(want);
                }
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

    // Reads the drawn options when it runs, not when the closure was made.
    let mut run = move |k: usize| {
        let at = flat(&found.peek()).get(k).copied();
        if let Some((g, j)) = at {
            let id = groups.peek()[g].items[j].id.clone();
            onrun.call(id);
            open.set(false);
        }
    };
    let scroll_base = base.clone();
    let all = groups.read();
    let mut next = 0usize;
    // Each group's index, heading and drawn options as (number down the whole list, label, hint).
    type Row<'a> = (usize, &'a str, Vec<(usize, &'a str, &'a str)>);
    let rows: Vec<Row> = results
        .0
        .iter()
        .enumerate()
        .map(|(n, (g, items))| {
            let heading = g.map_or("Recent", |g| all[g].heading.as_str());
            let drawn = items
                .iter()
                .map(|&(g, j)| {
                    next += 1;
                    (next - 1, all[g].items[j].label.as_str(), all[g].items[j].hint.as_str())
                })
                .collect();
            (n, heading, drawn)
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
                        aria_label: "{search_label}",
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
                            typed.set(true);
                        },
                        onkeydown: move |e: KeyboardEvent| {
                            // The state as it is now: two quick keys can land before the next render.
                            let len = flat(&found.peek()).len();
                            let current = (*active.peek()).min(len.saturating_sub(1));
                            let key = e.key().to_string();
                            match command_key(&key, command_composing(e.is_composing(), &key, key_code(&e)), current, len) {
                                CommandKey::Move(i) => {
                                    e.prevent_default();
                                    active.set(i);
                                    document::eval(&scroll_script(&format!("{scroll_base}-option-{i}")));
                                }
                                CommandKey::Run(i) => {
                                    e.prevent_default();
                                    run(i);
                                }
                                CommandKey::Nothing => {}
                            }
                        },
                    }
                    p { class: "command-palette-status", role: "status", "{status}" }
                    if shown {
                        div {
                            class: "command-palette-list",
                            id: "{base}-list",
                            role: "listbox",
                            aria_label: "{results_label}",
                            // A press in the list must not take focus from the search box.
                            onmousedown: move |e| e.prevent_default(),
                            for (n, heading, drawn) in rows {
                                div { key: "{n}-{heading}", class: "command-palette-group", role: "group", aria_labelledby: "{base}-group-{n}",
                                    div { class: "command-palette-heading", id: "{base}-group-{n}", role: "presentation", "{heading}" }
                                    for (k, label, hint) in drawn {
                                        div {
                                            key: "{k}",
                                            class: if k == current { "command-palette-option is-active" } else { "command-palette-option" },
                                            id: option(k),
                                            role: "option",
                                            aria_selected: if k == current { "true" } else { "false" },
                                            onclick: move |_| run(k),
                                            // Only a pointer that really moved: a list scrolling under a resting
                                            // mouse sends moves at the same spot.
                                            onpointermove: {
                                                let last = pointer.clone();
                                                move |e: PointerEvent| {
                                                    let at = e.client_coordinates();
                                                    let prev = last.replace(Some((at.x, at.y)));
                                                    let moved = prev.is_some_and(|p| p != (at.x, at.y));
                                                    if moved && e.pointer_type() == "mouse" && *active.peek() != k {
                                                        active.set(k);
                                                    }
                                                }
                                            },
                                            span { class: "command-palette-label", "{label}" }
                                            if !hint.is_empty() {
                                                span { class: "command-palette-hint", "{hint}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if len == 0 {
                            p { class: "command-palette-empty", "No {noun.1} match" }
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
        assert_eq!(command_score("cafe", &CommandItem::new("c", "Café")), Some(100), "accents are folded away");
        assert_eq!(command_score("resume", &CommandItem::new("r", "Résumé builder")), Some(80));
        assert_eq!(command_score("nf", &item), None, "two letters out of place are too few to count");
        assert_eq!(score("nwfe"), Some(10), "three or more may");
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
    fn the_group_with_the_best_match_comes_first_so_enter_runs_it() {
        let groups = vec![
            CommandGroup::new("Edit", vec![CommandItem::new("undo", "Undo").keywords(["revert theme"])]),
            CommandGroup::new("Theme", vec![CommandItem::new("dark", "Theme: dark")]),
        ];
        // Undo matches "theme" only by a keyword; "Theme: dark" starts with it, so its later group goes first.
        assert_eq!(ids(&command_results(&groups, &[], "theme")), [row("Theme", &["dark"]), row("Edit", &["undo"])]);
        // Equal best scores keep the caller's order.
        let tie = vec![CommandGroup::new("A", vec![CommandItem::new("a", "Go")]), CommandGroup::new("B", vec![CommandItem::new("b", "Go")])];
        assert_eq!(ids(&command_results(&tie, &[], "go")), [row("A", &["a"]), row("B", &["b"])]);
        // Nothing typed: the caller's order.
        assert_eq!(ids(&command_results(&groups, &[], "")), [row("Edit", &["undo"]), row("Theme", &["dark"])]);
    }

    #[test]
    fn at_most_the_cap_is_drawn_across_groups_and_the_total_is_kept() {
        let found = vec![(None, vec![(0, 0)]), (Some(0), vec![(0, 0), (0, 1), (0, 2)]), (Some(1), vec![(1, 0), (1, 1)])];
        assert_eq!(command_cap(&found, 3), (vec![(None, vec![(0, 0)]), (Some(0), vec![(0, 0), (0, 1)])], 6));
        assert_eq!(command_cap(&found, 100).0, found);
        assert_eq!(command_cap(&found, 0), (vec![], 6));
        assert_eq!(command_cap(&[], 5), (vec![], 0));
        let many: Vec<CommandItem> = (0..250).map(|n| CommandItem::new(format!("c{n}"), format!("Command {n}"))).collect();
        let (drawn, total) = command_cap(&command_found(&[CommandGroup::new("All", many)], &[], "command"), COMMAND_PALETTE_MAX);
        assert_eq!((drawn[0].1.len(), total), (100, 250));
    }

    #[test]
    fn the_status_counts_the_results_and_says_when_only_the_first_are_shown() {
        let status = |shown, total| command_status(shown, total, "command", "commands");
        assert_eq!(status(0, 0), "No commands match");
        assert_eq!(status(1, 1), "1 command");
        assert_eq!(status(12, 12), "12 commands");
        assert_eq!(status(100, 250), "First 100 of 250 commands shown");
        let status = |shown, total| command_status(shown, total, "component", "components");
        assert_eq!(status(0, 0), "No components match", "in the caller's words");
        assert_eq!(status(1, 1), "1 component");
        assert_eq!(status(142, 142), "142 components");
        assert_eq!(status(100, 142), "First 100 of 142 components shown");
    }

    #[test]
    fn an_ime_composition_is_seen_however_the_browser_reports_it() {
        assert!(command_composing(true, "Enter", 13));
        assert!(command_composing(false, "Process", 0), "Chromium's key during a composition");
        assert!(command_composing(false, "Enter", 229), "Safari's Enter that confirms a composition");
        assert!(!command_composing(false, "Enter", 13));
        assert!(!command_composing(false, "ArrowDown", 0));
    }

    #[cfg(not(all(target_arch = "wasm32", feature = "web")))]
    #[test]
    fn off_the_web_renderer_the_webview_marks_key_code_229_as_composing_in_the_search_box_only() {
        // Dioxus does not carry `keyCode` across, so the webview folds 229 into the `isComposing` Rust does see.
        assert_eq!(key_code_fallback_js(), Some(IME_KEY_CODE_JS));
        for part in [
            "if (window.__atelierImeKeyCode) return; window.__atelierImeKeyCode = true;",
            "document.addEventListener('keydown', (e) => {",
            "e.keyCode === 229 && !e.isComposing",
            "e.target instanceof Element && e.target.closest('.command-palette-input')",
            "Object.defineProperty(e, 'isComposing', { value: true })",
            "}, true)",
        ] {
            assert!(IME_KEY_CODE_JS.contains(part), "{part}: {IME_KEY_CODE_JS}");
        }
        // What Rust then decides for that key, whose key code it sees as 0: the Enter runs nothing.
        assert_eq!(command_key("Enter", command_composing(true, "Enter", 0), 0, 3), CommandKey::Nothing);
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
    fn the_shortcut_names_both_keys_and_works_in_text_fields_only_when_asked() {
        let k = CommandShortcut::new('k');
        assert_eq!(k.aria(), "Control+K Meta+K");
        assert_eq!(CommandShortcut::new('/').aria(), "Control+/ Meta+/");
        assert!(!k.in_editable && k.in_editable(true).in_editable);
        assert!(shortcut_script("p", k).contains("if (!false && t instanceof Element && !h?.contains(t)"), "skips editable targets outside the palette");
        assert!(shortcut_script("p", k.in_editable(true)).contains("if (!true &&"), "or not");
    }

    #[test]
    fn the_shortcut_listener_is_ctrl_or_cmd_and_the_key_only_counts_itself_and_goes_when_told() {
        let js = shortcut_script("p'1", CommandShortcut::new('\''));
        for part in [
            r"getElementById('p\'1')",
            r"e.key.toLowerCase() !== '\''",
            "!(e.ctrlKey || e.metaKey)",
            "e.shiftKey || e.altKey) return",
            "e.isComposing",
            "e.repeat",
            r"reg['p\'1']?.()",
            r"reg['p\'1'] = stop",
            r"if (reg['p\'1'] === stop) delete reg['p\'1']",
            "e.defaultPrevented",
            "t.closest('input, textarea, select') || t.isContentEditable",
            "preventDefault()",
            "const want = !h?.querySelector('dialog')?.open; setTimeout(() => dioxus.send(want), 0)",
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
            CommandPalette { id: "cp", open, groups: groups(), recent: vec!["dark".to_string()], placeholder: "Find a command" }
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
            r#"aria-label="Search commands""#,
            r#"aria-expanded="true""#,
            r#"aria-controls="cp-list""#,
            r#"aria-autocomplete="list""#,
            r#"aria-activedescendant="cp-option-0""#,
            r#"placeholder="Find a command""#,
            r#"autocomplete="off""#,
            "autofocus",
        ] {
            assert!(input.contains(attr), "{attr}: {input}");
        }
        assert!(html.contains(r#"<div class="command-palette-list" id="cp-list" role="listbox" aria-label="Results">"#), "a name of its own: {html}");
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
        assert!(html.contains(r#"<p class="command-palette-status" role="status"></p>"#), "the status is there but quiet until you type: {html}");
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
        assert!(html.contains(">Run</h2>"), "{html}");
    }

    #[test]
    fn a_caller_can_draw_fewer_or_more_options_and_name_them_in_its_own_words() {
        fn few() -> Element {
            let open = use_signal(|| true);
            rsx! { CommandPalette { id: "cp", open, groups: groups(), max_items: 2 } }
        }
        assert_eq!(render(few).matches(r#"role="option""#).count(), 2);
        fn many() -> Element {
            let open = use_signal(|| true);
            let all: Vec<CommandItem> = (0..150).map(|n| CommandItem::new(format!("c{n}"), format!("Command {n}"))).collect();
            rsx! { CommandPalette { id: "cp", open, groups: vec![CommandGroup::new("All", all)], max_items: usize::MAX } }
        }
        assert_eq!(render(many).matches(r#"role="option""#).count(), 150, "past COMMAND_PALETTE_MAX when asked");
        fn files() -> Element {
            let open = use_signal(|| true);
            rsx! { CommandPalette { id: "cp", open, groups: vec![], noun: ("file", "files") } }
        }
        assert!(render(files).contains(r#"<p class="command-palette-empty">No files match</p>"#));
    }

    #[test]
    fn closed_it_draws_no_list_and_works_nothing_out() {
        fn app() -> Element {
            let open = use_signal(|| false);
            rsx! { CommandPalette { id: "cp", open, groups: groups() } }
        }
        let html = render(app);
        assert!(!html.contains(r#"role="option""#) && !html.contains(r#"id="cp-list""#) && !html.contains("command-palette-empty"), "{html}");
        assert!(html.contains(r#"role="status""#), "the live region stays, so a later count is announced");
    }

    fn rule(selector: &str) -> &'static str {
        css::rule(css::section("CommandPalette"), selector)
    }

    /// The lengths the palette writes itself, each with its reason.
    const OWN: [&str; 6] = [
        "1px",   // the visually hidden status's box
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
        let quiet = rule(".command-palette-status:empty");
        assert!(quiet.contains("clip: rect(0 0 0 0)") && !quiet.contains("display: none"), "an empty status stays in the accessibility tree: {quiet}");
        let reduced = css::section("CommandPalette").split("@media (prefers-reduced-motion: reduce) {").nth(1).expect("a reduced-motion block");
        assert!(reduced.contains(".command-palette-option") && reduced.contains("transition: none !important"), "{reduced}");
    }
}
