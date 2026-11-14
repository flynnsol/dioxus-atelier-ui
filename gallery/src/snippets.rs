//! Code examples shown under the demos. Plain text: the demos above them are the real, tested components.
//! A test fails if a public component in the library has no example here.

pub const THEME_PROVIDER: &str = r#"fn App() -> Element {
    rsx! {
        // Provides light/dark and the palette; reads and saves the reader's choice.
        ThemeProvider {
            Router::<Route> {}
        }
    }
}

// Anywhere below it:
let theme = use_theme();
for (choice, name) in [(Theme::Light, "Light"), (Theme::Dark, "Dark"), (Theme::System, "System")] {
    Toggle { pressed: theme.theme() == choice, onchange: move |_| theme.set(choice), "{name}" }
}
p { "Showing {theme.resolved().as_str()} in {theme.palette().label()}" }   // System follows the device
// theme.toggle() flips light and dark; theme.set_palette(Palette::OceanGlass) picks a palette."#;

pub const STYLES: &str = r#"// Fullstack apps (no static page head) link the stylesheets from the app:
fn Head() -> Element {
    rsx! {
        Styles {}   // atelier-tokens.css, then atelier-ui.css
    }
}

// Then build with the tokens, which follow light and dark:
div { style: "background: var(--color-surface); color: var(--color-text-muted)" }
// Override a token in your own stylesheet, loaded after them: :root { --color-accent: … }"#;

pub const FONTS: &str = r#"// Fullstack apps (no static page head) add the fonts from the app:
fn Head() -> Element {
    rsx! {
        Fonts {}   // Space Grotesk 700 and Inter 400 and 600, shown at once in a fallback (font-display: swap)
    }
}

// Then use them through the tokens:
p { style: "font-family: var(--font-display)", "Space Grotesk display" }
p { style: "font-family: var(--font-body)", "Body text in Inter" }"#;

pub const BUTTON: &str = r##"for (variant, name) in [(ButtonVariant::Primary, "Primary"), (ButtonVariant::Secondary, "Secondary"), (ButtonVariant::Ghost, "Ghost")] {
    for (size, label) in [(ButtonSize::Small, "Small"), (ButtonSize::Medium, "Medium"), (ButtonSize::Large, "Large")] {
        Button { variant, size, "{name} {label}" }
    }
}
Button { submit: true, "Submit a form" }

// In use
let mut clicks = use_signal(|| 0);
Button { variant: ButtonVariant::Primary, onclick: move |_| clicks += 1, "Clicked {clicks} times" }
Button { disabled: true, "Disabled" }
Button { href: "#main", "A link that looks like a button" }
Button { href: "#main", disabled: true, "A disabled link" }   // no href is written, so it cannot be followed
Button { variant: ButtonVariant::Primary, class: "btn--arrow", "With an arrow" Arrow {} }"##;

pub const BADGE: &str = r#"Badge { "Draft" }                                    // outline is the default fill
Badge { tone: BadgeTone::Accent, "New" }
Badge { fill: BadgeFill::Soft, "Archived" }
Badge { tone: BadgeTone::Accent, fill: BadgeFill::Soft, "Beta" }
Badge { fill: BadgeFill::Solid, "Live" }
Badge { tone: BadgeTone::Accent, fill: BadgeFill::Solid, "Featured" }
Badge { tone: BadgeTone::Success, "Paid" }              // also Warning, Danger and Info, in every fill
Badge { tone: BadgeTone::Danger, fill: BadgeFill::Solid, "Failed" }
Badge { size: BadgeSize::Small, "Small" }               // Medium is the default; also Large"#;

pub const SPINNER: &str = r#"Spinner {}                                // announces "Loading"
Spinner { label: "Saving your changes" }  // the label is read out, not shown

// It sizes with its text, so set the font size around it.
span { style: "font-size: var(--text-h2)", Spinner {} }

// In a button: a button's content is not a live region, so the spinner's label becomes the
// button's accessible name ("Saving"); hide the visible words so the name is not doubled.
Button { variant: ButtonVariant::Primary, disabled: true,
    Spinner { label: "Saving" }
    span { aria_hidden: "true", "Saving…" }
}"#;
pub const KBD: &str = r#"Kbd { "Esc" }
Kbd { label: "Command", "⌘" }   // shows the symbol, reads out the name

// A combination is keys with a plus between them.
Kbd { "Ctrl" } " + " Kbd { "Shift" } " + " Kbd { "P" }

// In running text.
p { "Press " Kbd { "Ctrl" } " + " Kbd { "K" } " to search." }"#;
pub const ASPECT_RATIO: &str = r#"AspectRatio { ratio: 16.0 / 9.0, img { src: "/photo.jpg", alt: "A view" } }
AspectRatio { video { src: "/clip.mp4" } }        // a square by default"#;

pub const SEPARATOR: &str = r#"Separator {}
Separator { label: "or" }   // the label is also its accessible name
Separator { orientation: SeparatorOrientation::Vertical, decorative: true }   // visual only"#;

pub const SKELETON: &str = r#"div { aria_busy: "true",          // the region announces the wait
    Skeleton { shape: SkeletonShape::Circle }
    Skeleton { width: "60%" }        // a line of text
    Skeleton { shape: SkeletonShape::Block, height: "6rem" }
}"#;

pub const SWITCH: &str = r#"let mut updates = use_signal(|| false);
Switch { checked: updates(), label: "Email me updates", onchange: move |on| updates.set(on) }"#;

pub const CHECKBOX: &str = r#"let mut updates = use_signal(|| false);
Checkbox { label: "Email me updates", checked: updates(), onchange: move |on| updates.set(on) }
Checkbox { label: "Select all", indeterminate: true }   // aria-checked="mixed""#;

pub const RADIO_GROUP: &str = r#"let mut size = use_signal(|| "m".to_string());
let mut turns = use_signal(|| 0usize);
let mut options = vec![SelectOption::new("s", "Small"), SelectOption::new("m", "Medium"), SelectOption::new("l", "Large")];
options.rotate_left(turns() % 3);   // reordering is fine: radios are keyed by value
RadioGroup {
    label: "Size",   // names the group
    id: "size",
    options,
    value: size(),
    onchange: move |v| size.set(v),   // the arrow keys move and check, Home/End jump
}
Button { onclick: move |_| turns += 1, "Move the first size to the end" }"#;

pub const PROGRESS: &str = r#"Progress { value: 40.0, label: "Uploading" }   // aria-valuenow="40" of 100
Progress { value: 3.0, max: 4.0, label: "Step 3 of 4" }
Progress { label: "Loading" }   // no value: indeterminate, still for reduced motion"#;

pub const SLIDER: &str = r#"let mut volume = use_signal(|| 40.0);
Slider {
    value: volume(),
    label: "Volume",
    step: 5.0,                          // min 0 and max 100 by default
    onchange: move |v| volume.set(v),   // arrows step, Home/End jump to the ends
}"#;


pub const EMPTY_STATE: &str = r#"EmptyState {
    icon: rsx! { "📭" },                 // decorative: hidden from screen readers
    title: "No messages yet",            // an h2 by default
    level: 3,                            // set `level` to change the heading
    action: rsx! { Button { variant: ButtonVariant::Primary, "Write one" } },
    "When someone writes to you, it shows up here."
}"#;

pub const ALERT: &str = r#"let mut shown = use_signal(|| true);
Alert { title: "Heads up", "The beta ends on Friday." }   // AlertTone::Info by default, role="status"
Alert { tone: AlertTone::Success, "Your changes are live." }
Alert { tone: AlertTone::Warning, "Your card expires next month." }   // role="alert"
if shown() {
    Alert { tone: AlertTone::Danger, title: "Payment failed", onclose: move |_| shown.set(false), "Check your card details." }
}"#;

pub const BREADCRUMB: &str = r#"Breadcrumb {
    max_items: 3,   // keeps the first and last two; a "…" button holds the rest
    items: vec![
        BreadcrumbItem::link("Home", "/"),
        BreadcrumbItem::link("Docs", "/docs"),
        BreadcrumbItem::link("Components", "/docs/components"),
        BreadcrumbItem::link("Elements", "/elements"),
        BreadcrumbItem::text("Breadcrumb"),   // the last item gets aria-current="page"
    ],
}"#;

pub const AVATAR: &str = r#"Avatar { name: "Alan Turing", size: AvatarSize::Small }
Avatar { name: "Alan Turing" }   // Medium is the default
Avatar { name: "Alan Turing", size: AvatarSize::Large }

// A picture, with the name as its alt text. With no src, or one that fails to load,
// it shows the initials instead, read out as the full name.
Avatar { name: "Ada Lovelace", src: "/ada.jpg", size: AvatarSize::Large }
Avatar { name: "Ada Lovelace", size: AvatarSize::Large }"#;

pub const AVATAR_GROUP: &str = r#"let team = ["Grace Hopper", "Edsger Dijkstra", "Barbara Liskov", "Donald Knuth", "Margaret Hamilton", "Ken Thompson"];
let people = team.map(AvatarPerson::new).to_vec();
AvatarGroup { people: people.clone(), max: 3, label: "Reviewers" }   // the rest become "+3", read as "3 more"

// No max shows everyone; with no label the group is named "2 people".
AvatarGroup { people: vec![AvatarPerson::new("Grace Hopper").with_src("/grace.jpg"), AvatarPerson::new("Ken Thompson")] }

AvatarGroup { people: people.clone(), max: 4, size: AvatarSize::Small, label: "Small" }
AvatarGroup { people, max: 2, size: AvatarSize::Large, label: "Large" }"#;

pub const TOGGLE: &str = r#"let mut bold = use_signal(|| false);
Toggle { pressed: bold(), onchange: move |on| bold.set(on), "Bold" }   // aria-pressed follows `pressed`
Toggle { pressed: false, disabled: true, "Disabled" }

// Controlled: the page owns the state, so anything else can read or set it.
let mut pinned = use_signal(|| true);
Toggle { pressed: pinned(), label: "Pin", onchange: move |on| pinned.set(on), "📌" }   // label names an icon-only toggle
span { aria_live: "polite", if pinned() { "Pinned" } else { "Not pinned" } }
Button { onclick: move |_| pinned.set(false), "Unpin" }"#;

pub const TOGGLE_GROUP: &str = r#"// Tab reaches the group once; the arrow keys move between its toggles.
let mut align = use_signal(|| vec!["left".to_string()]);
ToggleGroup {   // presses one, or none
    label: "Alignment",
    options: vec![SelectOption::new("left", "Left"), SelectOption::new("center", "Center"), SelectOption::new("right", "Right")],
    value: align(),
    onchange: move |v| align.set(v),
}

let mut styles = use_signal(|| vec!["bold".to_string()]);
ToggleGroup {   // presses any number
    label: "Text style",
    multiple: true,
    options: vec![SelectOption::new("bold", "Bold"), SelectOption::new("italic", "Italic"), SelectOption::new("underline", "Underline")],
    value: styles(),
    onchange: move |v| styles.set(v),
}"#;

pub const BUTTON_GROUP: &str = r#"ButtonGroup { label: "Text alignment", attached: true,   // role="group", named by the label
    Button { "Left" }
    Button { "Centre" }
    Button { "Right" }
}
ButtonGroup { label: "Zoom", orientation: ButtonGroupOrientation::Vertical,
    Button { size: ButtonSize::Small, "Zoom in" }
    Button { size: ButtonSize::Small, "Zoom out" }
}"#;

pub const PAGINATION: &str = r#"let mut page = use_signal(|| 4);
Pagination {   // a nav landmark; pages are 1-based
    page: page(),
    total: 12,
    label: "Results pages",
    onchange: move |p| page.set(p),   // buttons that call back
}
Pagination { page: 2, total: 12, href: "/posts?page=" }   // links to /posts?page=1, /posts?page=3 and so on"#;
pub const SCROLL_AREA: &str = r#"ScrollArea { label: "Release notes", max_height: "12rem",   // a named region and a tab stop
    for n in (1..=12).rev() { p { "Version 1.{n}" } }               // arrow keys scroll it once focused
}
ScrollArea { label: "Tags", orientation: ScrollAreaOrientation::Horizontal,
    div { style: "display: flex; gap: var(--space-2); width: max-content;", /* badges */ }
}"#;
pub const TOOLTIP: &str = r#"Tooltip { content: "Copy the link to this page",   // shows after 300ms of hover or focus; Escape hides it
    Button { "Copy link" }                           // gets aria-describedby pointing at the tip
}
Tooltip { content: "Opens in a new tab", placement: TooltipPlacement::Bottom, delay_ms: 600,
    Button { href: "https://dioxuslabs.com", "Dioxus" }
}"#;
pub const TABLE: &str = r#"let mut picked = use_signal(|| "INV-002".to_string());
Table {
    caption: "Invoices",   // names the table and its scroll region
    columns: vec![TableColumn::new("Invoice"), TableColumn::new("Client"), TableColumn::end("Amount")],
    rows: vec![
        TableRow::new("INV-001", ["INV-001", "Acme", "$120.00"]),
        TableRow::new("INV-002", ["INV-002", "Globex", "$89.50"]).state(TableRowState::Selected),
        TableRow::new("INV-004", ["INV-004", "Umbrella", "$45.00"]).state(TableRowState::Disabled),
    ],
    onselect: move |key| picked.set(key),   // optional: rows become tab stops; Enter or Space picks
}   // the header is sticky by default; cap the height with --table-max-height"#;
pub const CODE_BLOCK: &str = r#"CodeBlock { language: "Rust", code: "let total = price * qty;" }   // the code region is named "Rust code"
// In rsx a literal brace is written twice: code: "fn main() {{}}"
CodeBlock { language: "Shell", label: "Install command", code: "cargo add atelier-ui" }
// The copy button reads Copied for two seconds and a live region announces it."#;

pub const SUGGESTIONS: &str = r#"let mut sent = use_signal(|| None);   // the last prompt sent
let mut busy = use_signal(|| false);
Switch { checked: busy(), label: "A reply is on its way", onchange: move |on| busy.set(on) }
Suggestions {
    label: "Try asking",   // names the group for a screen reader
    items: vec!["Summarise this thread".into(), "Draft a reply".into(), "List the open questions".into()],
    disabled: busy(),   // every chip at once
    onselect: move |prompt: String| sent.set(Some(prompt)),   // one click sends it
}   // the row wraps onto more lines on a phone
Suggestions {
    label: "More prompts",
    scroll: true,   // one line that scrolls sideways instead
    items: vec!["Plan a trip to Lisbon".into(), "Write a haiku about rain".into(), "Compare two laptops".into()],
    disabled: busy(),
    onselect: move |prompt: String| sent.set(Some(prompt)),
}
p { role: "status", if let Some(s) = sent() { "Sent: {s}" } else { "Pick a prompt." } }"#;

pub const SUGGESTION: &str = r#"let mut sent = use_signal(|| 0);
// A native button: Enter and Space press it, and onselect gets its text.
Suggestion { text: "Explain this error", onselect: move |_: String| sent += 1 }
Suggestion { text: "Waiting for a reply", disabled: true }
p { role: "status", "Sent {sent} times" }"#;
pub const MESSAGE: &str = r#"Message { time: "09:41", "Can you summarise this thread?" }   // MessageRole::User is the default; read as "You"
Message { role: MessageRole::Assistant, "Of course." }   // with no author it is read as "Assistant"
Message {
    role: MessageRole::Assistant,
    author: "Atelier",   // names the article and shows above the text
    avatar: "",          // a picture src, or "" for initials; hidden from screen readers
    time: "09:41", datetime: "2026-11-11T09:41",
    actions_label: "Reply actions",   // names the group; "Message actions" by default
    actions: rsx! { Button { "Copy" } Button { "Retry" } Button { "Share" } },   // 44px each, after the text
    "Three people agreed to ship on Friday."
}"#;
pub const BUBBLE: &str = r#"Bubble { role: MessageRole::User, "Can you summarise this thread?" }   // the accent, its end corner squared
Bubble { role: MessageRole::Assistant, "Three people agreed." }   // the surface with a border, its start corner squared
// A bubble has no alignment of its own; place it in your layout (Message does this for you).
div { style: "display: grid; gap: var(--space-2);",
    div { style: "justify-self: end; max-width: 80%;", Bubble { role: MessageRole::User, "Mine" } }
    div { style: "justify-self: start; max-width: 80%;", Bubble { role: MessageRole::Assistant, "The reply" } }
}
Bubble { role: MessageRole::Assistant, p { "It holds any content:" } ul { li { "lists" } li { "and paragraphs" } } }"#;
pub const PROMPT_INPUT: &str = r#"let mut draft = use_signal(String::new);
PromptInput {
    id: "prompt",
    label: "Message the assistant",   // names the box; the button is named by send_label ("Send")
    placeholder: "Ask anything",
    value: draft(),
    onchange: move |t| draft.set(t),
    onsubmit: move |t: String| { send(t); draft.set(String::new()); },   // trimmed; never blank
    max_rows: 6,   // grows one row per line, then scrolls
}   // Enter sends, Shift+Enter adds a line, Enter while composing (IME) only confirms the word"#;
pub const REASONING: &str = r#"Reasoning { streaming: true, "Reading the thread..." }   // open, labelled Thinking
Reasoning { "Done thinking." }                               // closed, labelled Thought
Reasoning {
    streaming: is_streaming(),   // opens while true, closes when false, unless the user toggled it
    label: "Planning",           // replaces Thinking and Thought
    open: Some(true),            // overrides everything; listen with ontoggle
    ontoggle: move |open: bool| log(open),
    "The thinking goes here."
}"#;
pub const ATTACHMENTS: &str = r#"let mut files = use_signal(|| vec![("report.pdf", 1_258_291), ("photo.svg", 48_230)]);
let total: u64 = files().iter().map(|(_, size)| size).sum();
p { role: "status", "{files().len()} files, {format_size(total)}" }   // the count is yours to show
Attachments { label: "Files to send",   // a list named for a screen reader; each chip is a list item
    for (i, (name, size)) in files().into_iter().enumerate() {
        Attachment { key: "{name}", name, size, onremove: move |_| { files.write().remove(i); } }
    }
}   // the chips wrap onto new lines, and a long name is cut short with an ellipsis"#;
pub const ATTACHMENT: &str = r#"Attachment { name: "brief.pdf", size: 1_258_291 }   // PDF icon, "Document, 1.2 MB"
Attachment { name: "photo.svg", size: 48_230, preview: "/photo.svg" }   // the src goes only in an img src
Attachment { name: "interview.mp3", size: 4_299_161 }   // the kind comes from the extension: Audio
Attachment { name: "readme", kind: AttachmentKind::Document }   // or set it: a DOC icon; with no size only the kind shows
Attachment { name: "brief.pdf", onremove: move |_| remove() }   // a 44px button named "Remove brief.pdf""#;
pub const INLINE_CITATION: &str = r##"p {
    "Dioxus renders on the web, the desktop and the server"
    InlineCitation { index: 1, title: "Dioxus guide", href: "https://dioxuslabs.com/learn", id: "cite-1" }   // a new tab
    ", and every colour comes from the tokens"
    InlineCitation { index: 2, title: "Atelier tokens", href: "/foundations/theme-provider" }   // stays in the tab
    "."
    InlineCitation { index: 3, title: "A printed style guide" }   // no href: a button; the card has the title only
}   // hover or focus opens the card (a sheet at the foot of a phone); Escape closes it; javascript: is never written"##;
pub const SOURCES: &str = r##"Sources {
    id: "references",      // each item gets references-N, so a citation can use href: "#references-N"
    label: "References",   // names the list; "Sources" by default
    items: vec![
        Source::new("Dioxus guide", "https://dioxuslabs.com/learn"),   // a new tab, rel="noopener noreferrer"
        Source::new("Atelier tokens", "/foundations/theme-provider"),  // a relative link stays in the tab
        Source::unlinked("A printed style guide"),                     // just the title
        Source::new("Not a link", "javascript:alert(1)"),              // an unsafe href is dropped
    ],
}   // an ordered list; each link is a 44px target"##;
pub const STREAMING: &str = r#"Streaming { active: is_streaming(), "{reply}" }   // a blinking caret after the text while true
Streaming {
    active: true,
    style: StreamingMarker::Pulse,   // a pulsing dot instead of the caret
    label: "Writing",                // the polite status read while active; "Typing" by default
    "Three people agreed"
}   // the marker is aria-hidden; under reduced motion it stops blinking but stays shown"#;
pub const TOOL_CALL: &str = r#"ToolCall { name: "search_docs", input: "{{ \"query\": \"signals\" }}" }   // Running, closed
ToolCall {
    name: "read_file",
    state: ToolCallState::Done,   // Running, Done or Failed: shown as text and an icon
    input: "src/main.rs",         // each part sits in a labelled code region
    output: "fn main() { ... }",
    open: Some(true),             // overrides the user's toggle; closed by default
}"#;
pub const TOAST: &str = r#"ToastRegion { label: "Notifications", max_visible: 3,   // a polite live region; the rest queue
    App {}   // anything inside can push toasts
}
let toasts = use_toasts();   // in a component inside the region
toasts.push(Toast::new("Saved").body("Your draft is safe.").tone(AlertTone::Success));   // goes after 5s
toasts.push(
    Toast::new("Message archived")
        .action("Undo", Callback::new(move |_| undo()))   // pressing it also dismisses the toast
        .duration_ms(0),   // 0 stays until dismissed; hover or focus pauses every countdown
);"#;
pub const MESSAGE_SCROLLER: &str = r#"MessageScroller {
    id: "chat",                  // required: the follow and jump scripts find the region by it
    label: "Conversation",       // names the region for a screen reader
    max_height: "30rem",         // 20rem by default
    jump_label: "Newest",        // "Jump to latest" by default; the button is a 44px target
    threshold: 48.0,             // pixels from the bottom that still count as the bottom; 32 by default
    for m in messages() { Message { key: "{m.id}", role: m.role, "{m.text}" } }
}   // pinned while text streams; scroll up to release; under reduced motion the jump is instant"#;
pub const POPOVER: &str = r#"Popover { label: "Share this page", trigger: rsx! { "Share" },   // the label names the dialog
    p { "Anyone with the link can view this page." }
    Button { "Copy link" }   // focus moves to the first control when it opens
}   // Escape or a click outside closes it; Escape puts focus back on the trigger
Popover {
    label: "About tokens",
    placement: PopoverPlacement::Top,   // Top, Bottom (the default), Start or End; flips when there is no room
    open: Some(is_open()),              // held open or shut by the owner
    onopenchange: move |open: bool| is_open.set(open),
    trigger: rsx! { "What is a token?" },
    "A named value that every component reads from the theme."
}"#;
pub const NAVIGATION_MENU: &str = r#"NavigationMenu { label: "Main",   // names the nav landmark; a row from 48rem, a disclosure list below
    variant: NavigationMenuStyle::Underline,   // Plain (default), Underline, Pill or Segmented
    NavigationTrigger { label: "Components",   // a button: click, Enter, Space or the down arrow opens its panel
        NavigationPanel {
            div { class: "navigation-menu-group",
                NavigationLinkCard { href: "/button", title: "Button", description: "Actions in three variants" }
            }
        }
    }
    NavigationItem { href: "/pricing", current: true, "Pricing" }   // the current link: an accent bar under it
}   // Escape returns focus to the trigger; Left and Right move along the row; one panel open at a time
NavigationMenu { label: "Account", variant: NavigationMenuStyle::Pill, /* the current one filled with the accent */ }
NavigationMenu { label: "Views", variant: NavigationMenuStyle::Segmented, /* the current one a raised tile */ }"#;
pub const NAVIGATION_ITEM: &str = r#"NavigationMenu { label: "Workspace", variant: NavigationMenuStyle::Pill,
    NavigationItem { href: "/overview", current: true,   // aria-current="page": filled, bold
        icon: rsx! { svg { /* decorative, hidden from screen readers */ } },
        "Overview"
    }
    NavigationItem { href: "/inbox", badge: "12", "Inbox" }   // read as "Inbox 12"
    NavigationItem { href: "/reports", icon: rsx! { svg { /* chart */ } }, "Reports" }
    NavigationItem { href: "/billing", badge: "New", "Billing" }
}   // hover tints a link with a pointer; the arrows, Home and End move between items"#;
pub const NAVIGATION_TRIGGER: &str = r#"NavigationMenu { label: "Docs", variant: NavigationMenuStyle::Segmented,
    NavigationTrigger { label: "Products",   // a text trigger: the label and a chevron that turns over
        NavigationPanel { layout: NavigationPanelLayout::Compact, /* link cards */ }
    }
    NavigationItem { href: "/docs", "Docs" }
    NavigationTrigger { label: "More docs", icon_only: true,   // just the chevron, named "More docs"
        NavigationPanel { layout: NavigationPanelLayout::Compact, /* link cards */ }
    }
    NavigationTrigger { label: "Updates", count: 3,   // a count chip before the chevron: "Updates 3"
        NavigationPanel { layout: NavigationPanelLayout::Compact, /* link cards */ }
    }
}   // click, Enter, Space or the down arrow opens; Escape returns here"#;
pub const NAVIGATION_PANEL: &str = r#"NavigationMenu { label: "Site", default_open: 0usize,   // item 0's panel open from the start
    NavigationTrigger { label: "Platform",
        NavigationPanel {
            layout: NavigationPanelLayout::Mega,   // up to 64rem: rules between the groups, an accent edge
            featured: rsx! {   // the accent-filled column, last (below the groups on a phone)
                p { class: "navigation-menu-group-title", "New" }
                p { "Release 2.0" }
                a { href: "/changelog", "Read the notes" }
            },
            div { class: "navigation-menu-group",
                p { class: "navigation-menu-group-title", "Build" }
                NavigationLinkCard { href: "/editor", title: "Editor", description: "Write and preview" }
            }
            div { class: "navigation-menu-group", /* one column each */ }
        }
    }
    NavigationTrigger { label: "Company",
        NavigationPanel { layout: NavigationPanelLayout::Compact,   // one 20rem column
            div { class: "navigation-menu-group", /* NavigationLinkCards */ }
        }
    }
}   // from 48rem a panel is moved and narrowed to stay inside its region: the nearest
    // ancestor with a data-navigation-bounds attribute, else the nearest main, else the viewport"#;
pub const NAVIGATION_LINK_CARD: &str = r#"NavigationLinkCard {
    href: "/analytics",
    title: "Analytics",
    description: "See what happens",   // one line, cut off with an ellipsis
    icon: rsx! { svg { /* decorative */ } },   // in a tinted tile
    current: false,   // true on the page you are on: aria-current, underlined and bolder
    onnavigate: move |href: String| { navigator().push(href); },   // plain clicks via the router
}
NavigationLinkCard { href: "/launch", title: "Launch week", description: "Five days of releases",
    icon: rsx! { svg {} },
    variant: NavigationLinkCardStyle::Feature,   // a large tile: a filled icon over two lines
}
NavigationLinkCard { href: "/status", title: "Status", description: "All systems normal",
    variant: NavigationLinkCardStyle::Compact,   // a short row with an arrow at the end
}   // works inside a NavigationPanel or on its own"#;
pub const DRAWER: &str = r#"let mut side = use_signal(|| None);   // which edge is open, if any
Button { onclick: move |_| side.set(Some(DrawerSide::Start)), "From Start" }   // and End, Top, Bottom
Drawer {
    open: side().is_some(),                 // the single source of truth
    onclose: move |_| side.set(None),       // Escape, the backdrop, the close button or a drag
    side: side().unwrap_or_default(),       // DrawerSide::Start, End (default), DrawerSide::Top or DrawerSide::Bottom
    label: "Filters",                       // the visible heading and the accessible name
    p { "Narrow the list." }
}   // Start and End follow the writing direction; the slide is off under reduced motion"#;
pub const SHEET: &str = r#"let mut open = use_signal(|| false);
Button { onclick: move |_| open.set(true), "Share" }
Sheet {
    open: open(),
    onclose: move |_| open.set(false),   // Escape, the backdrop, the close button or a drag down
    label: "Share",                      // the visible heading and the accessible name
    div { style: "display: grid; gap: var(--space-2);",
        Button { onclick: move |_| { copy(); open.set(false); }, "Copy link" }
        Button { "Email" }
    }
}   // from the bottom, with rounded top corners and a 44px handle to drag it closed"#;
pub const TYPOGRAPHY: &str = r#"h1 { class: "h1", "Display heading" }   // also .h2, .h3 and .h4, on any element
p { class: "lead", "An opening paragraph, larger and quieter." }
p { class: "muted", "A caption or supporting line." }
// .prose styles the plain tags inside it: h1-h4, p, ul, ol, blockquote, code, pre, a and hr
article { class: "prose",
    h2 { "Release notes" }
    p { "Run " code { "cargo add atelier-ui" } " and read the " a { href: "/docs", "guide" } "." }
    ul { li { "Typography classes" } li { "A prose wrapper" } }
    blockquote { p { "Type is the voice of the page." } }
    hr {}
}"#;

pub const CARD: &str = r#"Card { h3 { "Plain" } p { "A surface with a border." } }
Card { highlight: true, h3 { "Highlighted" } }   // one per page
Card { class: "glow", h3 { "With a hover effect" } }"#;

pub const FIELD: &str = r#"form { onsubmit: move |e| { e.prevent_default(); /* check the fields, set `error`, or finish */ }, novalidate: "true",
    Field {
        id: "email",
        label: "Email",
        input_type: InputType::Email,
        autocomplete: "email",
        required: true,
        hint: "We never share it.",
        value: email(),
        error: error(),            // empty means no error; set it to announce one
        oninput: move |v: String| email.set(v),
    }
    Field { id: "nickname", label: "Nickname", hint: "Optional.", value: nickname(), oninput: move |v: String| nickname.set(v) }
    Field {                                  // the same label, hint and error around the custom Select
        id: "role",
        label: "Role",
        control: FieldControl::Select,
        options: vec![SelectOption::new("design", "Designer"), SelectOption::new("dev", "Developer"), SelectOption::new("lead", "Manager")],
        placeholder: "Choose a role",
        value: role(),
        oninput: move |v: String| role.set(v),
    }
    Field { id: "about", label: "About you", control: FieldControl::Textarea, hint: "Optional.", value: about(), oninput: move |v: String| about.set(v) }
    Field { id: "plan", label: "Plan", value: "Free", disabled: true }      // a disabled field is skipped by the keyboard
    Button { submit: true, variant: ButtonVariant::Primary, "Sign up" }
    if let Some(address) = done() { p { role: "status", "Thanks, {address}." } }
}"#;

pub const INPUT: &str = r#"let mut name = use_signal(String::new);
// Without Field: lay out the label yourself and give the input an id for its `for`.
label { r#for: "input-name", "Name" }
Input { id: "input-name", value: name(), placeholder: "Ada Lovelace", oninput: move |v: String| name.set(v) }
// The type picks the phone keyboard and the browser's autofill.
Input { id: "input-password", input_type: InputType::Password, autocomplete: "current-password" }
Input { id: "input-search", input_type: InputType::Search }
Input { id: "input-number", input_type: InputType::Number }
Input { id: "input-tel", input_type: InputType::Tel, autocomplete: "tel" }
Input { id: "input-url", input_type: InputType::Url }
Input { id: "input-email", input_type: InputType::Email, required: true }
Input { id: "input-locked", value: "Read only for now", disabled: true }   // skipped by Tab
Input { id: "input-code", value: "AB-12", invalid: true, describedby: "input-code-error" }   // aria-invalid
p { id: "input-code-error", "Codes are four digits." }
// For a prefix or suffix inside the border, wrap it in an InputGroup; Field adds the label, hint and error for you."#;

pub const INPUT_GROUP: &str = r#"let mut site = use_signal(String::new);
label { r#for: "site", "Website" }
InputGroup { prefix: rsx! { "https://" }, suffix: rsx! { ".com" },   // text addons are read with the input
    Input { id: "site", value: site(), oninput: move |v: String| site.set(v) }
}
label { r#for: "q", "Search" }
InputGroup { label: "Search", suffix: rsx! { Button { "Go" } },   // a button keeps its own tab stop
    Input { id: "q", input_type: InputType::Search }
}"#;

pub const OTP_INPUT: &str = r#"let mut code = use_signal(String::new);
label { r#for: "otp-0", "Verification code" }   // the first box is {id}-0
OtpInput {
    id: "otp",
    label: "Verification code",   // names the group; each box is "Digit N of 6"
    value: code(),
    onchange: move |c| code.set(c),   // typing, Backspace and paste all report the whole code
    oncomplete: move |c| verify(c),   // once every box is full
}
OtpInput { id: "recovery", length: 8, numeric: false, name: "recovery" }   // letters too, submitted with a form"#;

pub const TEXTAREA: &str = r#"const LIMIT: usize = 280;   // the page enforces it: Textarea has no limit of its own
let mut message = use_signal(String::new);
let mut summary = use_signal(String::new);
let count = message().chars().count();
let over = count > LIMIT;
// Spoken only at 20 left and at none left, not on every keystroke; past the limit the error speaks.
let notice = match LIMIT.checked_sub(count) { Some(0) => "No characters left.", Some(1..=20) => "20 characters or fewer left.", _ => "" };
label { r#for: "message", "Message" }
Textarea {
    id: "message",
    rows: 6,                             // the starting height; the reader can drag it taller
    placeholder: "What would you like to tell us?",
    value: message(),
    invalid: over,
    describedby: if over { "message-count message-error" } else { "message-count" },   // read on focus
    oninput: move |v: String| message.set(v),
}
p { id: "message-count", "{count} of {LIMIT} characters" }   // no aria-live: it changes on every key
Button { disabled: count == 0, onclick: move |_| message.set(String::new()), "Clear" }   // clears the box, typed or not
span { class: "sr-only", aria_live: "polite", "{notice}" }
p { id: "message-error", aria_live: "polite", if over { "Keep it to {LIMIT} characters." } }
label { r#for: "summary", "Summary" }   // 4 rows by default, and a 7rem floor: fewer rows look the same
Textarea { id: "summary", value: summary(), oninput: move |v: String| summary.set(v) }
Textarea { id: "archived", value: "Closed in March.", disabled: true }
Textarea { id: "steps", invalid: true, describedby: "steps-error" }   // aria-invalid
p { id: "steps-error", "Add the steps that lead to the bug." }"#;

pub const SELECT: &str = r#"let mut topic = use_signal(String::new);
let mut city = use_signal(String::new);
let mut sort = use_signal(|| "new".to_string());
let options = vec![SelectOption::new("question", "A question"), SelectOption::new("bug", "A bug"), SelectOption::new("idea", "An idea")];
let cities = ["Amsterdam", "Berlin", "Bogotá", "Lagos", "Lima", "Lisbon", "London", "Osaka", "Oslo", "Seoul"]
    .map(|c| SelectOption::new(c.to_lowercase(), c))
    .to_vec();
let sorts = vec![SelectOption::new("new", "Newest first"), SelectOption::new("old", "Oldest first"), SelectOption::new("name", "By name")];
let regions = vec![SelectOption::new("eu", "Europe"), SelectOption::new("us", "Americas")];
Field {                                  // the label, hint and error, wired to the Select
    id: "topic",
    label: "Topic",
    control: FieldControl::Select,
    options,
    placeholder: "Choose a topic",       // shown while the value is empty
    hint: "Arrows, Home and End move, Enter or Space chooses, Escape closes, and typing jumps to a label.",
    value: topic(),
    oninput: move |v: String| topic.set(v),
}
label { r#for: "city", "City" }
// Typed quickly, "li" reaches Lima and "lis" Lisbon; "l" again and again steps through the L cities.
Select { id: "city", name: "city", options: cities, placeholder: "Choose a city", value: city(), oninput: move |v: String| city.set(v) }
Select {                                 // in a toolbar: no visible label, so name it
    aria_label: "Sort by",
    leading: rsx! { span { aria_hidden: "true", "↕" } },   // decorative, before the label
    options: sorts,
    value: sort(),
    oninput: move |v: String| sort.set(v),
}
label { r#for: "region", "Region" }
Select { id: "region", options: regions, value: "eu", disabled: true }   // skipped by Tab"#;

pub const HERO: &str = r#"Hero {
    variant: HeroVariant::Split,         // media at the end; the default, Centered, shows none unless placed
    level: 2,                            // the headline is the page's h1; use 2 for a second hero
    // Plain (the default glow), Gradient, Mesh, or Image("/hero.jpg".into()) under a readable scrim
    background: HeroBackground::Mesh,
    align: HeroAlign::Start,             // Start, Centre or End; left out, the variant decides
    size: HeroSize::Medium,              // Small, Medium (the default) or Large
    width: HeroWidth::Full,              // Full (the default), Wide or Narrow caps the text column
    tag: "Split hero",
    title: "Text on one side, the product on the other",
    lede: "The media can be a screenshot, a device or any block.",
    actions: rsx! {
        Button { variant: ButtonVariant::Primary, "Get started" }
        Button { "Learn more" }
    },
    media: rsx! { div { class: "demo-image", role: "img", aria_label: "A placeholder for product media" } },
    // Where the media sits from tablet up: End (the split default), Start, Above, Below, Background
    // (behind the text under the image scrim, in place of `background`) or None (text only).
    media_position: HeroMedia::End,
    // Or an image, which takes precedence over `media`: alt text is required. HeroImage::decorative("/hero.svg") says
    // it is decoration and renders alt="".
    media_image: HeroImage::new("/hero.svg", "An abstract landscape: a low sun over two hills"),
    media_ratio: HeroRatio::Wide,        // Auto (the default, its own shape), Wide 16:9, Standard 4:3 or Square
    media_frame: true,                   // a border and a soft shadow
    media_first: true,                   // before the text in reading order and on a phone; left out, the placement decides
    // A full-width row under the text and media: key figures, or a LogoStrip as below.
    footer: rsx! {
        HeroStats {
            label: "Key figures",
            items: vec![
                HeroStat::counting(12500, "teams").suffix("+"),   // counts up as it scrolls into view
                HeroStat::new("99.9%", "uptime"),
            ],
        }
    },
}

// In the footer instead: names (or images, with .src("/logo.svg")), muted until hovered or focused.
LogoStrip { label: "Trusted by", logos: vec![LogoItem::new("Kestrel"), LogoItem::new("Brightfold").href("/customers")] }

// In the actions instead: a labelled email field. An empty or malformed address is announced as an
// error; a valid one is passed to onsubmit, trimmed, once.
EmailCapture { button: "Join", onsubmit: move |email: String| subscribe(email) }"#;

pub const HERO_STATS: &str = r#"Hero {
    title: "Ship with confidence",
    footer: rsx! {                       // a full-width row under the hero's text and media
        HeroStats {
            label: "Key figures",        // the list's accessible name
            items: vec![
                HeroStat::counting(12500, "teams").suffix("+"),   // counts up as it scrolls into view
                HeroStat::counting(48, "countries"),
                HeroStat::new("99.9%", "uptime"),                // a fixed value
            ],
        }
    },
}"#;

pub const LOGO_STRIP: &str = r#"LogoStrip {
    label: "Trusted by",                 // shown, and names the list
    logos: vec![
        LogoItem::new("Kestrel"),                          // a wordmark
        LogoItem::new("Brightfold").src("/logos/brightfold.svg"),   // an image; the name is its alt text
        LogoItem::new("Quillon").href("/customers/quillon"),        // a 44px link: a URL you trust, never user input
    ],
}"#;

pub const EMAIL_CAPTURE: &str = r#"let mut joined = use_signal(|| 0);
EmailCapture {
    label: "Email address",
    button: "Join",
    success: "Thanks, you are on the list.",
    // Only a valid address arrives here, trimmed, once per submit. An empty or malformed one is
    // announced as an error instead.
    onsubmit: move |email: String| {
        subscribe(email);
        joined += 1;
    },
}"#;

pub const NAV: &str =r#"Nav {
    label: "Example navigation",
    variant: NavVariant::Centered,   // Bar (default), Centered, Floating or Minimal
    brand: rsx! { span { class: "brand", "Brand" } },   // first in the tab order, though drawn in the middle
    actions: rsx! { Button { size: ButtonSize::Small, variant: ButtonVariant::Ghost, "Sign in" } },   // their own column
    li { a { class: "link-draw", href: "/docs", "Docs" } }   // before the brand
    li { a { class: "link-draw", href: "/pricing", "Pricing" } }
    end_links: rsx! {   // after the brand; below the first list on a phone
        li { a { class: "link-draw", href: "/about", "About" } }
        li { a { class: "link-draw", href: "/blog", "Blog" } }
    },
}
Nav { label: "Floating", variant: NavVariant::Floating,   // a pill with a shadow, clear of the edges
    brand: rsx! { span { class: "brand", "Brand" } },
    li { a { href: "/docs", "Docs" } }
}
Nav { label: "Minimal", variant: NavVariant::Minimal,   // a strong rule; the current link has an accent bar
    brand: rsx! { span { class: "brand", "Brand" } },
    // Optional: stays beside the menu button on a phone.
    actions: rsx! { Button { size: ButtonSize::Small, variant: ButtonVariant::Primary, "Sign up" } },
    li { a { href: "/docs", aria_current: "page", "Docs" } }
}"#;

pub const FOOTER: &str = r#"Footer {
    brand: rsx! {
        p { class: "brand", "Brand" }
        p { class: "muted", "A short line about the brand." }
    },
    legal: "© 2026 Brand",
    a { class: "link-draw", href: "/privacy", "Privacy" }
    a { class: "link-draw", href: "/terms", "Terms" }
}"#;

pub const ACCORDION_GROUP: &str = r#"let mut multiple = use_signal(|| false);
rsx! {
    Switch { checked: multiple(), label: "Several open at once", onchange: move |on| multiple.set(on) }
    // Exclusive by default: opening one closes the others. multiple: true lets several stay open.
    // Up/Down move between headers (stopping at the ends), Home/End jump to the first and last.
    AccordionGroup { multiple: multiple(),
        Accordion { title: "What is it?", initially_open: true, p { "A component library." } }
        Accordion { title: "Does it work without a mouse?", p { "Yes." } }
        Accordion { title: "What about reduced motion?", p { "Motion is switched off." } }
    }
    // Groups nest: each moves focus only among its own headers, and keys in a field stay there.
    AccordionGroup { multiple: true,
        Accordion { title: "Profile", initially_open: true,
            Field { label: "Display name", value: "Ada" }
        }
        Accordion { title: "Notifications", initially_open: true,
            AccordionGroup {
                Accordion { title: "Email", p { "A weekly summary." } }
                Accordion { title: "Push", p { "Only mentions." } }
            }
        }
        Accordion { title: "Privacy", p { "Your profile is visible to your team." } }
    }
}"#;

// The live demo links to #main instead of /orders/1042, so clicking it does not navigate away from the page.
pub const ACCORDION: &str = r#"let mut open = use_signal(|| true);
rsx! {
    button { class: "btn", r#type: "button", onclick: move |_| open.toggle(),
        if open() { "Hide the order" } else { "Show the order" }
    }
    // Controlled: open decides and onchange asks for a change. Leave both out and
    // initially_open sets the start instead. The title names the button; header adds to it.
    Accordion {
        title: "Order #1042",
        header: rsx! {
            Badge { tone: BadgeTone::Success, "Shipped" }
            span { "3 items" }
        },
        open: open(),
        onchange: move |next| open.set(next),
        ul {
            li { "Linen shirt, size M" }
            li { "Canvas tote" }
            li { "Wool socks, two pairs" }
        }
        a { class: "link-draw", href: "/orders/1042", "Track the parcel" }
    }
}"#;

pub const TABS: &str = r#"Tabs { labels: vec!["Overview".to_string(), "Specifications".to_string(), "Reviews".to_string()],
    initial: 1,                // starts on Specifications
    TabPanel { index: 0, p { "What it is." } }
    TabPanel { index: 1, p { "What it is made of." } }
    TabPanel { index: 2, p { "What people say." } }
}"#;

pub const TAB_PANEL: &str = r#"Tabs { labels: vec!["Plan".to_string(), "Usage".to_string()],
    TabPanel { index: 0,       // shown while labels[0], "Plan", is selected
        p { strong { "Pro plan" } " · billed monthly" }
        div { class: "element-row",
            Badge { tone: BadgeTone::Accent, "Current" }
            Badge { fill: BadgeFill::Soft, "Renews 1 December" }
        }
        div { class: "element-row", Button { variant: ButtonVariant::Secondary, "Change plan" } }
    }
    TabPanel { index: 1,       // the panel you leave is inert at once, so its Button cannot take focus mid-fade
        p { "12,400 of 50,000 requests used." }
        Button { variant: ButtonVariant::Primary, "Raise the limit" }
    }
}"#;

pub const MODAL: &str = r#"let mut open = use_signal(|| false);
button { onclick: move |_| open.set(true), "Open" }
Modal { open, title: "Unlock higher limits",
    p { "One clear action per modal." }
    Button { onclick: move |_| open.set(false), "Done" }
}"#;

pub const CAROUSEL: &str = r#"Carousel {
    label: "Customer stories",
    items: stories.iter().map(|s| rsx! { h3 { "{s.name}" } p { "{s.quote}" } }).collect::<Vec<_>>(),
}"#;

pub const COUNT_UP: &str = r#"CountUp { target: 12500 }              // counts from 0 when it scrolls into view
CountUp { target: 99, ms: 1000 }"#;

pub const REVEAL: &str = r#"for (i, card) in cards.iter().enumerate() {
    Reveal { index: i as u32, speed: RevealSpeed::Normal,    // Slow, Normal or Fast
        Card { h3 { "{card.title}" } }
    }
}"#;

/// The Section demo: (tone, tag, title, lede). The page and the example are both built from this, so they agree.
pub const SECTION_DEMOS: [(&str, &str, &str, &str); 3] = [
    ("SectionTone::Base", "", "Base", "The page background."),
    ("SectionTone::Surface", "Surface", "Surface", "A little different, with a border above and below."),
    ("SectionTone::Accent", "", "Accent", "Filled with the accent. One per page."),
];

/// The Section example, written from [`SECTION_DEMOS`].
pub fn section() -> &'static str {
    static CODE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CODE.get_or_init(|| {
        SECTION_DEMOS
            .iter()
            .map(|(tone, tag, title, lede)| {
                let tone = if *tone == "SectionTone::Base" { String::new() } else { format!("tone: {tone}, ") };
                let tag = if tag.is_empty() { String::new() } else { format!(r#"tag: "{tag}", "#) };
                format!("Section {{ {tone}{tag}title: \"{title}\", lede: \"{lede}\", p {{ \"The content goes here.\" }} }}")
            })
            .collect::<Vec<_>>()
            .join("\n")
    })
}

pub const SPOTLIGHT: &str = r#"PointerVars { class: "spotlight card",
    h3 { "Spotlight" }
    p { "A soft glow follows the cursor inside the card." }
}"#;

pub const TILT: &str = r#"PointerVars { class: "pointer-zone",
    div { class: "tilt card",
        h3 { "Tilt" }
        p { "Leans toward the pointer." }
    }
}"#;

pub const MAGNET: &str = r#"PointerVars { class: "pointer-zone",
    button { class: "btn btn--primary magnet", r#type: "button", "Magnetic button" }
}"#;

/// The PointerVars page's example: spotlight, tilt and magnet together, as its demo shows them.
pub fn pointer_vars() -> &'static str {
    static CODE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CODE.get_or_init(|| [SPOTLIGHT, TILT, MAGNET].join("\n\n"))
}

/// The code for one hover effect, as the Hover page demo builds it.
pub fn hover(effect: atelier_ui::prelude::Hover) -> &'static str {
    use atelier_ui::prelude::Hover;
    match effect {
        Hover::Arrow => r#"button { class: "btn btn--primary btn--arrow", "Get started" Arrow {} }"#,
        Hover::Underline => r#"a { class: "link-draw", href: "/docs", "Read the docs" }"#,
        Hover::Roll => r#"button { class: "btn btn--roll", RollText { text: "Join the list" } }"#,
        Hover::Zoom => r#"div { class: "zoom-frame",
    img { class: "zoom-target", src: "/photo.jpg", alt: "A photo" }
}"#,
        Hover::IconPop => r#"span { class: "icon-pop", aria_hidden: "true", "★" }"#,
        Hover::Glow => r#"article { class: "card glow", p { "An information card." } }"#,
        Hover::Shine => r#"button { class: "btn btn--primary btn--shine", "Shine" }"#,
        Hover::Row => r#"ul { class: "row-list",
    li { class: "row-hover",
        span { "Tokens" }
        span { class: "row-chevron", aria_hidden: "true", "→" }
    }
}"#,
        Hover::Spotlight => r#"PointerVars { class: "spotlight card", p { "Move over this card." } }"#,
        Hover::Tilt => r#"PointerVars { class: "pointer-zone",
    div { class: "tilt card", p { "Leans toward the pointer." } }
}"#,
        Hover::Magnet => r#"PointerVars { class: "pointer-zone",
    button { class: "btn magnet", r#type: "button", "Magnetic" }
}"#,
    }
}

/// The registry slug of a hover effect's page. Roll is shown by its component, so its slug is `roll-text`.
pub fn hover_slug(effect: atelier_ui::prelude::Hover) -> &'static str {
    use atelier_ui::prelude::Hover;
    match effect {
        Hover::Arrow => "arrow",
        Hover::Underline => "underline",
        Hover::Roll => "roll-text",
        Hover::Zoom => "zoom",
        Hover::IconPop => "icon-pop",
        Hover::Glow => "glow",
        Hover::Shine => "shine",
        Hover::Row => "row",
        Hover::Spotlight => "spotlight",
        Hover::Tilt => "tilt",
        Hover::Magnet => "magnet",
    }
}

/// The code example for a registry entry, by its slug (slugs are unique across the registry).
/// This is the only slug-to-example mapping: the component pages' demos take their code from here.
/// Every entry has an example of its own (a test forbids two pages sharing one).
pub fn snippet(slug: &str) -> Option<&'static str> {
    use atelier_ui::prelude::Hover;
    Some(match slug {
        "theme-provider" => THEME_PROVIDER,
        "styles" => STYLES,
        "fonts" => FONTS,
        "count-up" => COUNT_UP,
        "reveal" => REVEAL,
        "pointer-vars" => pointer_vars(),
        "accordion-group" => ACCORDION_GROUP,
        "accordion" => ACCORDION,
        "tabs" => TABS,
        "tab-panel" => TAB_PANEL,
        "modal" => MODAL,
        "carousel" => CAROUSEL,
        "button" => BUTTON,
        "badge" => BADGE,
        "spinner" => SPINNER,
        "checkbox" => CHECKBOX,
        "switch" => SWITCH,
        "skeleton" => SKELETON,
        "separator" => SEPARATOR,
        "radio-group" => RADIO_GROUP,
        "progress" => PROGRESS,
        "slider" => SLIDER,
        "empty-state" => EMPTY_STATE,
        "alert" => ALERT,
        "breadcrumb" => BREADCRUMB,
        "avatar" => AVATAR,
        "avatar-group" => AVATAR_GROUP,
        "pagination" => PAGINATION,
        "toggle" => TOGGLE,
        "toggle-group" => TOGGLE_GROUP,
        "button-group" => BUTTON_GROUP,
        "scroll-area" => SCROLL_AREA,
        "table" => TABLE,
        "tooltip" => TOOLTIP,
        "code-block" => CODE_BLOCK,
        "message" => MESSAGE,
        "bubble" => BUBBLE,
        "prompt-input" => PROMPT_INPUT,
        "suggestions" => SUGGESTIONS,
        "suggestion" => SUGGESTION,
        "attachments" => ATTACHMENTS,
        "attachment" => ATTACHMENT,
        "reasoning" => REASONING,
        "inline-citation" => INLINE_CITATION,
        "sources" => SOURCES,
        "streaming" => STREAMING,
        "popover" => POPOVER,
        "tool-call" => TOOL_CALL,
        "toast-region" => TOAST,
        "message-scroller" => MESSAGE_SCROLLER,
        "drawer" => DRAWER,
        "sheet" => SHEET,
        "aspect-ratio" => ASPECT_RATIO,
        "kbd" => KBD,
        "field" => FIELD,
        "input" => INPUT,
        "input-group" => INPUT_GROUP,
        "otp-input" => OTP_INPUT,
        "textarea" => TEXTAREA,
        "select" => SELECT,
        "hero" => HERO,
        "hero-stats" => HERO_STATS,
        "logo-strip" => LOGO_STRIP,
        "email-capture" => EMAIL_CAPTURE,
        "card" => CARD,
        "section" => section(),
        "nav" => NAV,
        "navigation-menu" => NAVIGATION_MENU,
        "navigation-item" => NAVIGATION_ITEM,
        "navigation-trigger" => NAVIGATION_TRIGGER,
        "navigation-panel" => NAVIGATION_PANEL,
        "navigation-link-card" => NAVIGATION_LINK_CARD,
        "footer" => FOOTER,
        "typography" => TYPOGRAPHY,
        // A hover effect, by its slug: `arrow`, `icon-pop`, `roll-text` and so on.
        _ => return Hover::ALL.into_iter().find(|h| hover_slug(*h) == slug).map(hover),
    })
}

/// Every fixed example, for the registry test that checks each public component has one. Test-only.
#[cfg(test)]
pub fn all() -> Vec<&'static str> {
    let mut all = vec![
        THEME_PROVIDER, STYLES, FONTS, BUTTON, BADGE, CARD, FIELD, INPUT, TEXTAREA, SELECT, HERO, NAV, FOOTER, ACCORDION_GROUP, ACCORDION, TABS, TAB_PANEL, MODAL,
        CAROUSEL, COUNT_UP, REVEAL, SPOTLIGHT, TILT, MAGNET, section(),
    ];
    all.extend(atelier_ui::prelude::Hover::ALL.map(hover));
    all.extend([HERO_STATS, LOGO_STRIP, EMAIL_CAPTURE]);
    all.push(SPINNER);
    all.push(KBD);
    all.push(ASPECT_RATIO);

    all.push(SEPARATOR);

    all.push(SKELETON);

    all.push(SWITCH);

    all.push(CHECKBOX);

    all.push(RADIO_GROUP);

    all.push(PROGRESS);

    all.push(EMPTY_STATE);

    all.push(ALERT);

    all.push(BREADCRUMB);
    all.push(AVATAR);
    all.push(AVATAR_GROUP);
    all.push(SLIDER);
    all.push(TOGGLE);
    all.push(TOGGLE_GROUP);

    all.push(BUTTON_GROUP);
    all.push(INPUT_GROUP);
    all.push(OTP_INPUT);
    all.push(PAGINATION);
    all.push(SCROLL_AREA);
    all.push(TABLE);
    all.push(TOOLTIP);
    all.push(CODE_BLOCK);
    all.push(MESSAGE);
    all.push(BUBBLE);
    all.push(PROMPT_INPUT);
    all.push(SUGGESTIONS);
    all.push(SUGGESTION);
    all.push(REASONING);
    all.push(ATTACHMENTS);
    all.push(ATTACHMENT);
    all.push(INLINE_CITATION);
    all.push(SOURCES);
    all.push(STREAMING);
    all.push(TOOL_CALL);
    all.push(TOAST);
    all.push(MESSAGE_SCROLLER);
    all.push(POPOVER);
    all.push(DRAWER);
    all.push(SHEET);
    all.extend([NAVIGATION_MENU, NAVIGATION_ITEM, NAVIGATION_TRIGGER, NAVIGATION_PANEL, NAVIGATION_LINK_CARD]);
    all.push(TYPOGRAPHY);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::registry::EntryKind;
    use atelier_ui::prelude::Hover;

    /// Whether `code` writes `name {` as a whole name: `Input {` is not found in `PromptInput {`.
    fn uses(code: &str, name: &str) -> bool {
        let call = format!("{name} {{");
        code.match_indices(&call).any(|(i, _)| code[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric() && c != '_'))
    }

    #[test]
    fn a_name_is_only_found_whole() {
        assert!(uses("Input { id }", "Input"));
        assert!(uses("label {}\nInput { id }", "Input"));
        assert!(!uses("PromptInput { id }", "Input"));
        assert!(!uses("OtpInput { id }", "Input"));
        assert!(!uses("MultiSelect { id }", "Select"));
    }

    #[test]
    fn every_registry_entry_has_a_snippet_that_uses_it() {
        for entry in crate::registry::all() {
            let code = snippet(entry.slug).unwrap_or_else(|| panic!("{} ({}) has no snippet", entry.name, entry.slug));
            match entry.kind {
                // Classes, not a component: the example is markup that uses each of them.
                EntryKind::CssClasses(classes) => {
                    for class in classes {
                        assert!(code.contains(&format!(r#"class: "{class}""#)), "{}: the snippet does not use {class}: {code}", entry.name);
                    }
                }
                // A CSS-only effect: its example is markup with the effect's class names.
                EntryKind::HoverEffect => {
                    let effect = Hover::ALL.into_iter().find(|h| hover_slug(*h) == entry.slug).unwrap_or_else(|| panic!("{} is not a hover effect", entry.slug));
                    assert!(code.contains(effect.class()), "{}: the snippet does not use {:?}: {code}", entry.name, effect.class());
                }
                EntryKind::Component => assert!(uses(code, entry.name), "{}: the snippet does not use it: {code}", entry.name),
            }
        }
    }

    #[test]
    fn entries_that_once_shared_an_example_get_their_own() {
        let expected = [
            ("theme-provider", THEME_PROVIDER),
            ("styles", STYLES),
            ("fonts", FONTS),
            ("avatar", AVATAR),
            ("avatar-group", AVATAR_GROUP),
            ("suggestions", SUGGESTIONS),
            ("suggestion", SUGGESTION),
            ("input", INPUT),
            ("select", SELECT),
            ("roll-text", hover(Hover::Roll)),
        ];
        for (slug, code) in expected {
            assert_eq!(snippet(slug), Some(code), "{slug}");
        }
    }

    /// Message and Bubble, Attachments and Attachment, InlineCitation and Sources, and Drawer and Sheet used to
    /// share one example per pair (DAU-167); each now has its own.
    #[test]
    fn each_half_of_the_split_pairs_has_its_own_example() {
        let expected = [
            ("message", MESSAGE),
            ("bubble", BUBBLE),
            ("attachments", ATTACHMENTS),
            ("attachment", ATTACHMENT),
            ("inline-citation", INLINE_CITATION),
            ("sources", SOURCES),
            ("drawer", DRAWER),
            ("sheet", SHEET),
        ];
        for (i, (slug, code)) in expected.iter().enumerate() {
            assert_eq!(snippet(slug), Some(*code), "{slug}");
            assert!(all().contains(code), "{slug} is missing from all()");
            for (other, theirs) in &expected[i + 1..] {
                assert_ne!(code, theirs, "{slug} and {other} share an example");
            }
        }
    }

    #[test]
    fn an_unknown_slug_has_no_snippet() {
        assert_eq!(snippet("nope"), None);
        assert_eq!(snippet(""), None);
        assert_eq!(snippet("roll"), None, "Roll is reached by its component's slug, roll-text");
    }

    #[test]
    fn every_hover_effect_has_a_slug_and_an_example_with_its_class() {
        let slugs = ["arrow", "underline", "roll-text", "zoom", "icon-pop", "glow", "shine", "row", "spotlight", "tilt", "magnet"];
        assert_eq!(Hover::ALL.map(hover_slug), slugs);
        for effect in Hover::ALL {
            let code = snippet(hover_slug(effect)).unwrap_or_else(|| panic!("{effect:?} has no snippet"));
            assert_eq!(code, hover(effect), "{effect:?}");
            assert!(code.contains(effect.class()), "{effect:?}: {code}");
        }
    }
}
