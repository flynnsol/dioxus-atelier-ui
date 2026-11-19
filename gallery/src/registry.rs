//! The one list of every component, CSS hover effect and CSS class set the gallery shows. It is the single source
//! for the routes, the sidebar, the previous and next links and the command palette.

use crate::routes::Route;

/// A group of components: a path segment and a sidebar heading.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category { Foundations, Motion, Hover, Widgets, Elements }

impl Category {
    pub const ALL: [Category; 5] = [Category::Foundations, Category::Motion, Category::Hover, Category::Widgets, Category::Elements];

    /// The path segment, e.g. `elements` in `/elements/button`.
    pub fn slug(self) -> &'static str {
        match self {
            Category::Foundations => "foundations",
            Category::Motion => "motion",
            Category::Hover => "hover",
            Category::Widgets => "widgets",
            Category::Elements => "elements",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Category::Foundations => "Foundations",
            Category::Motion => "Motion",
            Category::Hover => "Hover",
            Category::Widgets => "Widgets",
            Category::Elements => "Elements",
        }
    }
}

/// What an entry is, and so what its code example must use.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EntryKind {
    /// A library component, written `Name { … }`.
    Component,
    /// A CSS hover effect, named after its `Hover` variant; the example uses its classes.
    HoverEffect,
    /// A set of CSS classes, not a component; the example uses each of these classes.
    CssClasses(&'static [&'static str]),
    /// A page that composes these library components into one example, such as a whole chat; it is not a component
    /// itself, and the example uses each of them.
    Composition(&'static [&'static str]),
}

/// One component in the gallery.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    /// The component's Rust name, as written in `rsx!`; for a hover effect its `Hover` variant's Debug name; for
    /// CSS classes the name of the set.
    pub name: &'static str,
    pub category: Category,
    /// The last path segment of its page, unique across the registry.
    pub slug: &'static str,
    pub summary: &'static str,
    /// Read only by the tests that check each entry has the right kind of example.
    #[cfg_attr(not(test), allow(dead_code))]
    pub kind: EntryKind,
}

impl Entry {
    /// The component's own page, `/<category>/<slug>`.
    pub fn route(&self) -> Route {
        Route::ComponentPage { category: self.category.slug().to_string(), slug: self.slug.to_string() }
    }
}

/// A component entry.
const fn e(name: &'static str, category: Category, slug: &'static str, summary: &'static str) -> Entry {
    Entry { name, category, slug, summary, kind: EntryKind::Component }
}

/// A CSS hover effect entry.
const fn fx(name: &'static str, slug: &'static str, summary: &'static str) -> Entry {
    Entry { name, category: Category::Hover, slug, summary, kind: EntryKind::HoverEffect }
}

/// Every component and hover effect the gallery shows, grouped by category in page order.
pub fn all() -> &'static [Entry] {
    use Category::*;
    const ENTRIES: &[Entry] = &[
        e("ThemeProvider", Foundations, "theme-provider", "Holds the theme and palette and applies them to the page."),
        e("Styles", Foundations, "styles", "Links the library stylesheets, for apps that do not add them at build time."),
        e("Fonts", Foundations, "fonts", "Links the library fonts, for apps that do not add them at build time."),
        e("CountUp", Motion, "count-up", "Counts a number up from zero when it scrolls into view."),
        e("Reveal", Motion, "reveal", "Fades and lifts its children in as they scroll into view."),
        e("PointerVars", Motion, "pointer-vars", "Feeds the pointer position to CSS for spotlight, tilt and magnet effects."),
        e("Arrow", Hover, "arrow", "An arrow that slides forward when its button is hovered."),
        fx("Underline", "underline", "A link underline that draws in from the left on hover."),
        e("RollText", Hover, "roll-text", "Text that rolls up to a copy of itself on hover."),
        fx("Zoom", "zoom", "An image that zooms gently inside its frame on hover."),
        fx("IconPop", "icon-pop", "An icon that tilts and grows a little on hover."),
        fx("Glow", "glow", "A card border that glows in the accent on hover."),
        fx("Shine", "shine", "A band of light that sweeps across a button on hover."),
        fx("Row", "row", "A list or table row whose highlight slides in on hover."),
        fx("Spotlight", "spotlight", "A soft glow on a card that follows the pointer."),
        fx("Tilt", "tilt", "A card that leans toward the pointer, for one product shot a page."),
        fx("Magnet", "magnet", "A small button that shifts toward the pointer as it nears."),
        e("AccordionGroup", Widgets, "accordion-group", "Groups accordions: one open at a time, or several, with arrow keys between headers."),
        e("Accordion", Widgets, "accordion", "A heading that shows and hides a panel, on its own or controlled, with an optional rich header."),
        e("Tabs", Widgets, "tabs", "A row of tabs that switches between panels, with arrow-key support."),
        e("TabPanel", Widgets, "tab-panel", "One panel of content inside Tabs."),
        e("Modal", Widgets, "modal", "A dialog over the page that traps focus until it is closed."),
        e("Carousel", Widgets, "carousel", "A row of slides with previous and next controls."),
        e("Button", Elements, "button", "A button or a link styled as one, in several variants and sizes."),
        e("Badge", Elements, "badge", "A small pill that labels or counts something."),
        e("Spinner", Elements, "spinner", "Shows that something is loading."),
        e("Checkbox", Elements, "checkbox", "A tick box with a label and a mixed state."),
        e("Switch", Elements, "switch", "An on/off switch that toggles with Space or Enter."),
        e("Skeleton", Elements, "skeleton", "A shimmering placeholder shown while content loads."),
        e("Separator", Elements, "separator", "A hairline divider with an optional centred label."),
        e("RadioGroup", Elements, "radio-group", "A group of radios that picks one option, with arrow-key support."),
        e("Progress", Elements, "progress", "A bar that shows how far a task has got, or that it is still going."),
        e("Slider", Elements, "slider", "A range slider that picks a number, with arrow-key support."),
        e("Rating", Elements, "rating", "A star rating input with arrow keys and 44px stars, or a read-only display with half stars, named in words."),
        e("EmptyState", Elements, "empty-state", "An icon, headline, text and action for a screen with nothing to show."),
        e("Alert", Elements, "alert", "An inline info, success, warning or danger message with an optional close."),
        e("Banner", Elements, "banner", "A full-width announcement bar in a status tone, with an optional action and a dismiss button the caller controls."),
        e("Breadcrumb", Elements, "breadcrumb", "A trail of links to this page that can fold a long middle away."),
        e("Avatar", Elements, "avatar", "A picture of a person in a circle, or their initials when there is none."),
        e("Pagination", Elements, "pagination", "Previous, next and page links with an ellipsis, folding to Page N of M on a phone."),
        e("Stepper", Elements, "stepper", "Numbered steps marked done, current or upcoming in words and by marker shape, where done steps can be chosen to go back."),
        e("AvatarGroup", Elements, "avatar-group", "A row of overlapping avatars with a +N count for the rest."),
        e("Toggle", Elements, "toggle", "A button that stays pressed until it is clicked again."),
        e("ToggleGroup", Elements, "toggle-group", "A row of toggles that presses one, or any number, with arrow-key support."),
        e("ButtonGroup", Elements, "button-group", "A named set of related buttons in a row or column, optionally attached."),
        e("ScrollArea", Elements, "scroll-area", "A named, focusable scroll box with soft shadows at the edges that have more."),
        e("Table", Elements, "table", "A data table with a caption, a sticky header and selected or disabled rows."),
        e("DataTable", Elements, "data-table", "A table with sortable columns, row checkboxes with select all and a polite count, and an empty state."),
        e("BarChart", Elements, "bar-chart", "Grouped or stacked bars in SVG with a value axis, a legend, patterned series, a tooltip, arrow keys and a data table."),
        e("LineChart", Elements, "line-chart", "A line through the values of each series, broken at gaps, with a marker shape and dash per series, arrow keys and a data table."),
        e("AreaChart", Elements, "area-chart", "Filled areas down to zero or stacked on each other, with markers, a tooltip, arrow keys and a data table."),
        e("FlowChart", Elements, "flow-chart", "A flow (Sankey) chart: labelled nodes in columns joined by curved bands as wide as their amounts, with lit flows and a table."),
        e("Calendar", Elements, "calendar", "A month grid that picks one date, with arrow, page and Home/End keys and min, max and unavailable days."),
        e("DatePicker", Elements, "date-picker", "A date field that takes a typed YYYY-MM-DD date or opens a calendar beside it, a sheet on a phone."),
        e("Item", Elements, "item", "A 44px list row with leading media, a title, a description and trailing actions, as a link, a button or plain."),
        e("ItemGroup", Elements, "item-group", "A named list of item rows on one surface, with hairlines between them or none."),
        e("Tooltip", Elements, "tooltip", "A short hint on hover or focus, after a delay, that Escape dismisses."),
        e("CodeBlock", Elements, "code-block", "A block of code with a language label and a copy button that confirms the copy."),
        e("CopyButton", Elements, "copy-button", "A button that copies text anywhere and confirms it for two seconds, with a polite announcement and an icon-only form."),
        e("Message", Elements, "message", "One turn of a conversation, for the person or the reply, with an author, a time and an actions slot."),
        e("Bubble", Elements, "bubble", "The rounded box that holds the text of one turn, in the accent for the person or on the surface for the reply."),
        e("PromptInput", Elements, "prompt-input", "A message box that grows with its text and sends on Enter, with Shift+Enter for a new line."),
        e("Suggestions", Elements, "suggestions", "A named row of prompt chips that send in one click, wrapping or scrolling sideways."),
        e("Suggestion", Elements, "suggestion", "One 44px prompt chip that sends its text in one click."),
        e("Attachments", Elements, "attachments", "A named list of file chips that wraps onto new lines."),
        e("Attachment", Elements, "attachment", "One file chip with a type icon or image preview, its name and size, and a 44px remove button."),
        e("Reasoning", Elements, "reasoning", "The thinking behind a reply, in a block that opens while it streams and closes when it is done."),
        e("InlineCitation", Elements, "inline-citation", "A small numbered citation in running text that opens a card with its source on hover or focus."),
        e("Sources", Elements, "sources", "A named, numbered list of sources whose numbers match the citations, with safe links."),
        e("Streaming", Elements, "streaming", "Text still arriving, followed by a blinking caret or pulse that holds still for reduced motion."),
        e("Popover", Elements, "popover", "A button that opens a small non-modal dialog beside it, closed by Escape or a click outside."),
        e("HoverCard", Elements, "hover-card", "A link or button that opens a rich preview card on hover or focus; the pointer can move onto it and Escape dismisses it."),
        e("DropdownMenu", Elements, "dropdown-menu", "A button that opens a menu of actions, with arrow keys, typeahead, submenus and a sheet on a phone; Escape returns to the button."),
        e("DropdownMenuItem", Elements, "dropdown-menu-item", "Part of DropdownMenu: one action, chosen by click, Enter or Space, that closes the menu; disabled ones are skipped."),
        e("DropdownMenuCheckboxItem", Elements, "dropdown-menu-checkbox-item", "Part of DropdownMenu: a setting that switches on and off with a tick, and can leave the menu open."),
        e("DropdownMenuRadioItem", Elements, "dropdown-menu-radio-item", "Part of DropdownMenu: one choice of several, marked with a dot, in a named group."),
        e("DropdownMenuSeparator", Elements, "dropdown-menu-separator", "Part of DropdownMenu: a hairline between sets of items that the arrow keys pass over."),
        e("DropdownMenuGroup", Elements, "dropdown-menu-group", "Part of DropdownMenu: a set of items under a small label that names it."),
        e("DropdownMenuSub", Elements, "dropdown-menu-sub", "Part of DropdownMenu: an item that opens a submenu beside it, by the right arrow or a resting pointer, in place on a phone."),
        e("ContextMenu", Elements, "context-menu", "A menu for an area that opens at the pointer on a right click or a long press, or from the keyboard with Shift+F10; a sheet on a phone."),
        e("ToolCall", Elements, "tool-call", "One tool call in a reply, from input to output, marked running, done or failed in text."),
        e("ChainOfThought", Elements, "chain-of-thought", "A summary of what a reply thought through, which expands into the steps it took and says how long it took."),
        e("ChainOfThoughtStep", Elements, "chain-of-thought-step", "Part of ChainOfThought: one step it took, with an icon for a search, a read, a write or a check and an optional detail."),
        e("Task", Elements, "task", "One step of work with a pending, running, done or failed icon, read as words before its title."),
        e("Queue", Elements, "queue", "A list of steps split into remaining and done, with counts and one polite summary line."),
        e("Plan", Elements, "plan", "The steps a plan will take and how far along it is, with a progress bar and the current step marked."),
        e("SubagentRun", Elements, "subagent-run", "A run handed to a subagent, with its own tool calls, steps and result, that folds away once it is done."),
        e("Trace", Elements, "trace", "A timeline of the steps a run took, with nested steps that fold and bars scaled to the whole run."),
        e("Questionnaire", Elements, "questionnaire", "Questions asked one step at a time, with single and multiple choice, an Other box and a review before sending."),
        e("Confirmation", Elements, "confirmation", "An approve or deny prompt for an action before it runs, with the safe choice first and the decision announced once."),
        e("Terminal", Elements, "terminal", "A command and its streaming output with scrollback that sticks to the bottom, ANSI colours from the tokens and a copy button."),
        e("StackTrace", Elements, "stack-trace", "A failed call with its frames, the reader's own code marked and library frames folded behind a count, and a copy button."),
        e("TestResults", Elements, "test-results", "A test run summed up: pass, fail and skip counts with a bar, suites that open on their failures and a Failed filter."),
        e("Checkpoint", Elements, "checkpoint", "A marker in a conversation to return to: a rule with a label and a time, and a Restore button on the past ones."),
        e("ContextMeter", Elements, "context-meter", "How much of a context window is used, with a breakdown by kind on hover or focus and warnings near the limit."),
        e("ModelSelector", Elements, "model-selector", "Two labelled menus in a row: one picks the model, the other how hard it thinks, each option with a line on what it is for."),
        e("ToastRegion", Elements, "toast-region", "A polite live region of queued toasts that go by themselves, pause on hover or focus and can carry an action."),
        e("MessageScroller", Elements, "message-scroller", "A transcript that stays pinned to the newest text while it streams and lets go when the reader scrolls up."),
        Entry {
            name: "Chat",
            category: Elements,
            slug: "chat",
            summary: "A whole conversation built from the conversation components: a reply that thinks, calls a tool, cites and streams, under a prompt box.",
            kind: EntryKind::Composition(&[
                "MessageScroller", "Message", "Attachments", "Attachment", "Reasoning", "ToolCall", "InlineCitation", "CodeBlock", "Sources",
                "Streaming", "Suggestions", "PromptInput",
            ]),
        },
        e("Drawer", Elements, "drawer", "A modal panel that slides in from any edge, keeps focus inside and closes on Escape, the backdrop or a drag."),
        e("Sheet", Elements, "sheet", "A bottom drawer with rounded top corners and a 44px handle that drags it closed on touch."),
        e("AlertDialog", Elements, "alert-dialog", "A confirm dialog that interrupts until it is answered, with focus on the safe answer; Escape cancels and a press outside does not."),
        e("AspectRatio", Elements, "aspect-ratio", "Keeps its children at a fixed shape as the width changes."),
        e("Kbd", Elements, "kbd", "A keyboard key or shortcut."),
        e("Field", Elements, "field", "A labelled form control with a hint and an error message."),
        e("Input", Elements, "input", "A single-line text input."),
        e("InputGroup", Elements, "input-group", "An input with a text, icon or button prefix or suffix inside one shared border."),
        e("OtpInput", Elements, "otp-input", "A one-time code in one box per character, with auto-advance, paste and backspace."),
        e("Textarea", Elements, "textarea", "A multi-line text input."),
        e("Select", Elements, "select", "A dropdown that picks one option, with keyboard support."),
        e("ThemeToggle", Elements, "theme-toggle", "A 44px round button that switches between the light and dark themes and is remembered, named for what it does."),
        e("PalettePicker", Elements, "palette-picker", "A drop-down of the seven palettes, each with its own accent swatch, that applies the choice to the page and remembers it."),
        e("Combobox", Elements, "combobox", "A text input with a list of options that narrows as you type, picked by mouse or keyboard, with free text if you allow it."),
        e("Dropzone", Elements, "dropzone", "A file picker and drop target in one, that checks type and size, lists the files with remove buttons and says what was added or turned away."),
        e("Hero", Elements, "hero", "The opening block of a page, with media beside, above, below or behind the text, or none."),
        e("HeroStats", Elements, "hero-stats", "A named row of key figures for a hero, each a value and a label, that can count up."),
        e("LogoStrip", Elements, "logo-strip", "A named row of logos or names, muted until hovered or focused."),
        e("Marquee", Elements, "marquee", "A looping row of items that scrolls by itself, pauses on hover, on focus and with its Pause button, and holds still for reduced motion."),
        e("EmailCapture", Elements, "email-capture", "A labelled email field and button that checks the address and announces any problem."),
        e("StatTile", Elements, "stat-tile", "A key figure that counts up, with its label, a trend read as an arrow and words, coloured by whether the move is good, and helper text."),
        e("PricingCard", Elements, "pricing-card", "A plan card with a price, features marked included or not in words, a full-width call to action and a highlighted variant with a badge."),
        e("Testimonial", Elements, "testimonial", "A quote in a figure with the person's avatar, name and role in its caption, large or compact, with a decorative quote mark."),
        e("FeatureGrid", Elements, "feature-grid", "A list of features, each an icon, a title and its text, in up to 2, 3 or 4 columns that fit a phone; a feature with a link is one focus target."),
        e("Timeline", Elements, "timeline", "An ordered list of dated events joined by a line, done, current or upcoming in shape and fill as well as colour, oldest or newest first."),
        e("Card", Elements, "card", "A surface that groups related content."),
        e("Section", Elements, "section", "A full-width page band in a base, surface or accent tone."),
        e("Nav", Elements, "nav", "The site header with brand, links and actions, collapsing on a phone: a bar, centred, floating or minimal."),
        e("NavigationMenu", Elements, "navigation-menu", "A header menu of links and triggers that open panels of link cards, a disclosure list on a phone; plain, underline, pill or segmented."),
        e("NavigationItem", Elements, "navigation-item", "Part of NavigationMenu: a plain top-level link, marked when it is the current page, with an optional icon and badge."),
        e("NavigationTrigger", Elements, "navigation-trigger", "Part of NavigationMenu: the top-level button that opens its panel on a click, a key or a resting pointer; with text, as a chevron only or with a count."),
        e("NavigationPanel", Elements, "navigation-panel", "Part of NavigationMenu: the card a trigger opens, with groups of link cards and an optional featured block; in columns, as a mega panel or as a compact list."),
        e("NavigationLinkCard", Elements, "navigation-link-card", "Part of NavigationMenu: a link with a title, a one-line description and an optional icon; standard, a large feature tile or a compact row."),
        e("Menubar", Elements, "menubar", "An application menu bar: menus of commands, check boxes and radio choices that the arrow keys move between; a sideways-scrolling row on a phone."),
        e("CommandPalette", Elements, "command-palette", "A search-and-run dialog over grouped commands, recent ones first, opened by a button or a Ctrl or Cmd shortcut."),
        e("Sidebar", Elements, "sidebar", "A side navigation of grouped links: a menu button on a phone, a sticky column that scrolls inside itself from 48rem, or a rail of icons."),
        e("SidebarSection", Elements, "sidebar-section", "Part of Sidebar: a list of items under an optional title that names it."),
        e("SidebarItem", Elements, "sidebar-item", "Part of Sidebar: one link with an optional icon, marked when it is the current page; Up, Down, Home and End move between items."),
        e("TreeView", Elements, "tree-view", "A keyboard-operable tree of nodes that expand and collapse, such as a file tree, with one selected row and type-ahead."),
        e("Resizable", Elements, "resizable", "Panels side by side or stacked, split by handles that drag or take the arrow keys; a plain stack on a phone."),
        e("ResizablePanel", Elements, "resizable-panel", "Part of Resizable: one panel with a label that names its handle, and the smallest and largest share it may take."),
        e("Footer", Elements, "footer", "The site footer with brand and links."),
        Entry {
            name: "Typography",
            category: Elements,
            slug: "typography",
            summary: "Heading, lead and muted classes, and a prose wrapper that styles long-form text.",
            kind: EntryKind::CssClasses(&["h1", "lead", "muted", "prose"]),
        },
    ];
    ENTRIES
}

/// The entry at `/<category>/<slug>`, if there is one.
pub fn find(category: &str, slug: &str) -> Option<&'static Entry> {
    all().iter().find(|e| e.category.slug() == category && e.slug == slug)
}

/// The entries just before and after `entry`, for the previous and next links on its page. The order is the flat
/// `all()` order, running straight on across categories (the last Foundations entry leads to the first Motion one),
/// with no wrap-around: the first entry has no previous and the last no next.
pub fn neighbours(entry: &Entry) -> (Option<&'static Entry>, Option<&'static Entry>) {
    let all = all();
    // Slugs are unique, so one scan finds the entry.
    let Some(i) = all.iter().position(|e| e.slug == entry.slug) else { return (None, None) };
    (i.checked_sub(1).map(|p| &all[p]), all.get(i + 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::render_at;
    use std::collections::HashSet;

    /// Every `#[component] pub fn Name` in the library source.
    fn library_components() -> HashSet<String> {
        fn walk(dir: &std::path::Path, names: &mut HashSet<String>) {
            for path in std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()) {
                if path.is_dir() {
                    walk(&path, names);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    for chunk in std::fs::read_to_string(&path).unwrap().split("#[component]\n").skip(1) {
                        if let Some(rest) = chunk.strip_prefix("pub fn ") {
                            names.insert(rest.split(['(', '<']).next().unwrap().to_string());
                        }
                    }
                }
            }
        }
        let mut names = HashSet::new();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/atelier-ui/src"), &mut names);
        names
    }

    #[test]
    fn the_registry_lists_every_component_the_gallery_shows() {
        let library = library_components();
        assert!(library.len() >= 24, "the scan found only {library:?}");
        // An entry is a component exactly when the library has a component of its name.
        for entry in all() {
            assert_eq!(entry.kind == EntryKind::Component, library.contains(entry.name), "{} has the wrong kind {:?}", entry.name, entry.kind);
        }
        let listed: HashSet<String> = all().iter().filter(|e| e.kind == EntryKind::Component).map(|e| e.name.to_string()).collect();
        assert_eq!(listed, library, "the registry and the library's components differ");
        let examples = crate::snippets::all().join("\n");
        use atelier_ui::prelude::Hover;
        for entry in all() {
            match entry.kind {
                EntryKind::Component => assert!(examples.contains(&format!("{} {{", entry.name)), "{} has no example in the gallery", entry.name),
                EntryKind::HoverEffect => {
                    let hover = Hover::ALL.into_iter().find(|h| format!("{h:?}") == entry.name);
                    let hover = hover.filter(|_| entry.category == Category::Hover).unwrap_or_else(|| panic!("{} is not a hover effect", entry.name));
                    assert!(crate::pages::hover::code(hover).contains(hover.class()), "{} has no example in the gallery", entry.name);
                }
                EntryKind::CssClasses(classes) => {
                    let code = crate::snippets::snippet(entry.slug).unwrap_or_else(|| panic!("{} has no example", entry.name));
                    for class in classes {
                        assert!(code.contains(&format!(r#"class: "{class}""#)), "{}: the example does not use {class}", entry.name);
                    }
                }
                EntryKind::Composition(parts) => {
                    let code = crate::snippets::snippet(entry.slug).unwrap_or_else(|| panic!("{} has no example", entry.name));
                    for part in parts {
                        assert!(library.contains(*part), "{}: {part} is not a library component", entry.name);
                        assert!(crate::snippets::uses(code, part), "{}: the example does not use {part} as a whole name", entry.name);
                    }
                }
            }
        }
    }

    #[test]
    fn the_chat_page_composes_the_conversation_components() {
        let chat = find("elements", "chat").expect("a Chat entry");
        let EntryKind::Composition(parts) = chat.kind else { panic!("Chat is a composition: {:?}", chat.kind) };
        assert_eq!(
            parts,
            [
                "MessageScroller", "Message", "Attachments", "Attachment", "Reasoning", "ToolCall", "InlineCitation", "CodeBlock", "Sources",
                "Streaming", "Suggestions", "PromptInput",
            ]
        );
    }

    #[test]
    fn slugs_are_unique_and_url_safe() {
        let mut seen = HashSet::new();
        for entry in all() {
            assert!(seen.insert(entry.slug), "duplicate slug {}", entry.slug);
            let url_safe = entry.slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            assert!(!entry.slug.is_empty() && url_safe, "bad slug {:?}", entry.slug);
        }
    }

    #[test]
    fn every_entry_is_filled_in_and_no_category_is_empty() {
        for entry in all() {
            assert!(!entry.name.is_empty() && !entry.summary.is_empty(), "{entry:?}");
            assert!(!entry.category.slug().is_empty() && !entry.category.label().is_empty(), "{entry:?}");
        }
        for category in Category::ALL {
            assert!(all().iter().any(|e| e.category == category), "{category:?} has no components");
        }
    }

    #[test]
    fn every_entry_has_a_page_at_its_category_and_slug() {
        for entry in all() {
            let path = format!("/{}/{}", entry.category.slug(), entry.slug);
            assert_eq!(entry.route().to_string(), path);
            assert_eq!(path.parse::<Route>().ok(), Some(entry.route()), "{path} does not parse to its route");
            let html = render_at(&path);
            assert!(!html.contains("Page not found"), "{path} is not found");
            assert!(html.contains(&format!(">{}<", entry.name)) && html.contains(&crate::testing::ssr_escaped(entry.summary)), "{path}: {html}");
        }
    }

    #[test]
    fn neighbours_run_straight_on_across_categories_and_stop_at_the_ends() {
        let all = all();
        let n = all.len();
        assert_eq!(neighbours(&all[0]), (None, Some(&all[1])));
        assert_eq!(neighbours(&all[n - 1]), (Some(&all[n - 2]), None));
        for i in 1..n - 1 {
            assert_eq!(neighbours(&all[i]), (Some(&all[i - 1]), Some(&all[i + 1])), "{}", all[i].name);
        }
        let fonts = find("foundations", "fonts").unwrap();
        assert_eq!(neighbours(fonts).1.map(|e| e.category), Some(Category::Motion), "the last Foundations entry leads on to Motion");
    }

    /// Every URL the Pages build gives its own index.html so a deep link answers 200 (`/` already has one): each
    /// entry's page, and the section and category URLs that redirect to one.
    fn pages_routes() -> Vec<String> {
        let redirects = std::iter::once("components").chain(Category::ALL.map(Category::slug)).map(|s| format!("/{s}"));
        redirects.chain(all().iter().map(|e| e.route().to_string())).collect()
    }

    /// Run by tools/build_pages.sh, which keeps the marked lines.
    #[test]
    #[ignore = "prints the Pages routes for tools/build_pages.sh"]
    fn print_pages_routes() {
        for route in pages_routes() {
            println!("pages-route: {route}");
        }
    }

    #[test]
    fn the_pages_routes_cover_every_entry_once_and_open_a_page() {
        let routes = pages_routes();
        let unique: HashSet<&String> = routes.iter().collect();
        assert_eq!(unique.len(), routes.len(), "duplicate Pages routes: {routes:?}");
        for entry in all() {
            let path = entry.route().to_string();
            assert_eq!(routes.iter().filter(|r| **r == path).count(), 1, "{path} is not a Pages route");
        }
        for route in &routes {
            // Pages answers a directory's URL by redirecting to it with a trailing slash.
            for url in [route.clone(), format!("{route}/")] {
                let parsed = url.parse::<Route>().unwrap_or_else(|e| panic!("{url}: {e}"));
                assert!(!matches!(parsed, Route::NotFound { .. }), "{url} is not found");
            }
        }
    }

    #[test]
    fn an_unknown_component_is_not_found() {
        assert!(render_at("/elements/nope").contains("Page not found"));
        assert!(render_at("/nope/button").contains("Page not found"));
    }
}
