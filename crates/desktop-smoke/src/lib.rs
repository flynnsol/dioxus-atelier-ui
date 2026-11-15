//! The page the desktop smoke app shows: one section per curated component, covering every category (elements,
//! widgets, motion), with the library styles inlined.
//!
//! The gallery's own demos are not reused: the gallery is a web-only binary and its page modules reach into its
//! router, registry and test helpers, so this page is a curated set written from the gallery's code examples.

use atelier_ui::prelude::*;
use atelier_ui::styles::{COMPONENTS_SRC, PALETTES_SRC, TOKENS_SRC};
use dioxus::prelude::*;

/// Every section on the page, by its `data-smoke` name, with markup only that component renders (read by the tests
/// and checked again in the webview by the binary).
pub const SECTIONS: &[(&str, &str)] = &[
    ("reveal", r#"class="reveal"#),
    ("button", r#"class="btn btn--primary""#),
    ("badge", r#"class="pill pill--success""#),
    ("rating", r#"role="radiogroup""#),
    ("select", r#"class="input dropdown-button""#),
    ("combobox", r#"class="input combobox-input""#),
    ("code-block", r#"class="code-block-pre""#),
    ("copy-button", r#"class="btn copy-button-btn""#),
    ("dropzone", r#"class="dropzone-area""#),
    ("tabs", r#"role="tablist""#),
    ("accordion", r#"class="accordion-head""#),
    ("modal", r#"<dialog class="modal""#),
    ("modal-open", r#"<dialog class="modal""#),
    ("popover", r#"class="popover-panel""#),
    ("dropdown-menu", r#"aria-haspopup="menu""#),
    ("command-palette", r#"class="command-palette-host""#),
    ("toast", r#"class="toast-region""#),
    ("data-table", r#"class="data-table-sortable""#),
    ("calendar", r#"class="calendar""#),
    ("date-picker", r#"class="input date-picker-input""#),
    ("tree-view", r#"role="tree""#),
    ("count-up", r#"data-target="12500""#),
    ("stat-tile", r#"class="stat-tile""#),
    ("marquee", r#"class="marquee""#),
    ("carousel", r#"aria-roledescription="carousel""#),
    ("sidebar", r#"class="sidebar-nav""#),
];

/// The end states the desktop fallbacks must reach in the real window with no interaction (docs/desktop-fallbacks.md):
/// each a name and a JS expression that is true once it holds. `q(name, selector)` finds `selector` in that section.
pub const END_STATES: &[(&str, &str)] = &[
    // The motion tween is wasm32-only: on desktop the number is the final one from the first render.
    ("count-up-final", "q('count-up', '.stat-number > [aria-hidden=true]')?.textContent === '12,500'"),
    // `onvisible` must fire in the webview, or the content stays at opacity 0.
    ("reveal-shown", "(e => e && e.classList.contains('in') && getComputedStyle(e).opacity === '1')(q('reveal', '.reveal'))"),
    ("marquee-visible", "(e => e && e.offsetWidth > 0 && getComputedStyle(e).visibility === 'visible')(q('marquee', '.marquee-group'))"),
    ("carousel-active", "(e => e && e.offsetWidth > 0 && getComputedStyle(e).opacity !== '0')(q('carousel', '.carousel-card.active'))"),
    // Opening the native <dialog> is web-sys on the web; on desktop it must go through the webview.
    ("modal-opens", "q('modal-open', 'dialog.modal')?.open === true"),
    // ThemeProvider's stored-preference and matchMedia scripts run in the webview.
    ("theme-applied", "['light', 'dark'].includes(document.documentElement.dataset.theme)"),
    // Natively the clock gives the UTC date. The Calendar has no value, so it opens on today: the local day's cell
    // must be drawn and be the one marked today. Only meaningful when the two dates differ (`utc-differs`).
    ("calendar-local-today", "(() => { const n = new Date(), p = (v) => String(v).padStart(2, '0'); \
        const t = document.getElementById(`smoke-calendar-${n.getFullYear()}-${p(n.getMonth() + 1)}-${p(n.getDate())}`); \
        return !!t && q('calendar', '[aria-current=date]') === t; })()"),
    // Dioxus does not carry `keyCode` to Rust, so on desktop the palette saw no 229 (WebKit's Enter that confirms an
    // IME composition comes after `compositionend`, with `isComposing` false and key code 229). Open the palette,
    // send a composition and that Enter: nothing may run. Then a plain Enter must run the first command.
    ("palette-ime-enter", "(() => { const s = (window.__smokeIme ||= { step: 0 }), ran = () => q('command-palette', '[data-ran]')?.dataset.ran; \
        if (s.step === 0) { q('command-palette', 'button')?.click(); s.step = 1; return false; } \
        if (s.step === 3) return s.composed === '' && ran() === 'new'; \
        const i = q('command-palette', 'dialog[open] .command-palette-input'); if (!i) return false; \
        const enter = (init, code) => { const e = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true, ...init }); \
            if (code) Object.defineProperty(e, 'keyCode', { value: code }); i.dispatchEvent(e); }; \
        if (s.step === 1) { i.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true, data: '' })); enter({ isComposing: true }, 229); \
            i.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true, data: 'に' })); enter({}, 229); s.at = Date.now(); s.step = 2; return false; } \
        if (Date.now() - s.at < 300) return false; s.composed = ran(); enter({}, 13); s.step = 3; return false; })()"),
    // The copy goes through the webview's clipboard. Never the real one: both ways to copy are stubbed, and nothing is
    // clicked unless both stubs took. A copy reads Copied and reports true; a refused one (a clipboard that rejects
    // and an `execCommand` that fails) reads Copy failed, says so and reports false.
    ("copy-button-stub", "(() => { const s = (window.__smokeCopy ||= { step: 0 }), b = q('copy-button', 'button.copy-button-btn'); if (!b) return false; \
        const stub = (writeText) => { Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText } }); \
            document.execCommand = (c) => { (window.__execCopies ||= []).push(c); return false; }; return navigator.clipboard?.writeText === writeText; }; \
        const said = () => q('copy-button', '[role=status]')?.textContent.trim(), words = () => b.textContent.trim(); \
        if (s.step === 0) { if (!stub((t) => { window.__copied = t; return Promise.resolve(); })) return false; b.click(); s.step = 1; return false; } \
        if (s.step === 1) { if (b.dataset.state !== 'copied') return false; s.ok = [window.__copied, words(), said()]; \
            if (!stub(() => Promise.reject(new Error('refused')))) return false; b.click(); s.step = 2; return false; } \
        if (s.step === 2) { if (b.dataset.state !== 'failed') return false; s.refused = [words(), said()]; s.step = 3; } \
        return JSON.stringify([s.ok, s.refused, window.__execCopies, q('copy-button', '[data-results]')?.dataset.results]) === \
            JSON.stringify([['https://atelier.example/invite/7f3k', 'Copied', 'Copied'], ['Copy failed', 'Copy failed: select the text'], ['copy'], 'true,false']); })()"),
];

/// The script the binary runs in the webview once the page is up: how many sections hold their marker, whether
/// the tokens stylesheet applies (a token resolves on `<html>`), how many [`END_STATES`] hold, and whether the
/// webview's local date differs from the UTC date. Returns `"found/total styled held/total missing utc-differs"`,
/// where `missing` lists the end states that do not hold (or `-`).
pub fn check_script() -> String {
    let sections: Vec<String> = SECTIONS.iter().map(|(name, marker)| format!("[{name:?}, {marker:?}]")).collect();
    let ends: Vec<String> = END_STATES.iter().map(|(name, test)| format!("[{name:?}, () => {test}]")).collect();
    format!(
        "const all = [{}];\n\
         const found = all.filter(([n, m]) => {{ const s = document.querySelector(`[data-smoke=\"${{n}}\"]`); return s && s.innerHTML.includes(m); }});\n\
         const styled = getComputedStyle(document.documentElement).getPropertyValue('--space-4').trim() !== '';\n\
         const q = (n, sel) => document.querySelector(`[data-smoke=\"${{n}}\"] ${{sel}}`);\n\
         const ends = [{}];\n\
         const missing = ends.filter(([, t]) => {{ try {{ return !t(); }} catch (e) {{ return true; }} }}).map(([n]) => n);\n\
         const now = new Date(), differs = now.getUTCDate() !== now.getDate();\n\
         return `${{found.length}}/${{all.length}} ${{styled}} ${{ends.length - missing.length}}/${{ends.length}} ${{missing.join(',') || '-'}} ${{differs}}`;",
        sections.join(", "),
        ends.join(", ")
    )
}

/// A labelled section the webview check counts.
#[component]
fn Smoke(name: &'static str, children: Element) -> Element {
    rsx! {
        section { "data-smoke": name, style: "margin-block: var(--space-6)",
            h2 { "{name}" }
            {children}
        }
    }
}

/// The whole page. The stylesheets are inlined from the crate's raw sources: a plain `cargo run` has no dx bundle to
/// serve `asset!` files from.
#[component]
pub fn Showcase() -> Element {
    rsx! {
        style { {PALETTES_SRC} }
        style { {TOKENS_SRC} }
        style { {COMPONENTS_SRC} }
        ThemeProvider {
            main { id: "smoke", style: "padding: var(--space-6)",
                h1 { "Atelier UI desktop smoke" }
                // First, so it is in view at load: a Reveal shows once it is scrolled into view.
                Smoke { name: "reveal", Reveal { p { "Revealed on load." } } }
                Elements {}
                Overlays {}
                Data {}
                Motion {}
                Navigation {}
            }
        }
    }
}

#[component]
fn Elements() -> Element {
    let mut clicks = use_signal(|| 0u32);
    let mut stars = use_signal(|| 3u8);
    let options = vec![SelectOption::new("question", "A question"), SelectOption::new("bug", "A bug")];
    let cities = ["Berlin", "Lagos", "Lisbon", "Osaka"].map(|c| SelectOption::new(c.to_lowercase(), c)).to_vec();
    let mut topic = use_signal(String::new);
    let mut city = use_signal(String::new);
    let mut copies = use_signal(Vec::<bool>::new);
    rsx! {
        Smoke { name: "button",
            Button { variant: ButtonVariant::Primary, onclick: move |_| clicks += 1, "Clicked {clicks} times" }
            Button { variant: ButtonVariant::Ghost, disabled: true, "Disabled" }
        }
        Smoke { name: "badge", Badge { tone: BadgeTone::Success, "Shipped" } }
        Smoke { name: "rating",
            Rating { label: "Your rating", value: stars() as f64, onchange: move |v: u8| stars.set(v) }
        }
        Smoke { name: "select",
            label { r#for: "smoke-topic", "Topic" }
            Select { id: "smoke-topic", options, placeholder: "Choose a topic", value: topic(), oninput: move |v: String| topic.set(v) }
        }
        Smoke { name: "combobox",
            label { id: "smoke-city-label", r#for: "smoke-city", "City" }
            Combobox { id: "smoke-city", label_id: "smoke-city-label", options: cities, value: city(), oninput: move |v: String| city.set(v) }
        }
        Smoke { name: "code-block", CodeBlock { language: "Rust", code: "let total = price * qty;" } }
        Smoke { name: "copy-button",
            CopyButton { text: "https://atelier.example/invite/7f3k", label: "Copy link", onresult: move |ok: bool| copies.push(ok) }
            // Each copy's reported result, read by `copy-button-stub`.
            p { "data-results": copies.iter().map(|ok| ok.to_string()).collect::<Vec<_>>().join(","), "Copies: {copies.len()}" }
        }
        Smoke { name: "dropzone", Dropzone { label: "Drop PDFs or images here, or choose them", accept: ".pdf,image/*" } }
    }
}

#[component]
fn Overlays() -> Element {
    let mut modal_open = use_signal(|| false);
    let shown_modal = use_signal(|| true);
    let mut palette_open = use_signal(|| false);
    let mut ran = use_signal(String::new);
    let groups = vec![
        CommandGroup::new("Files", vec![CommandItem::new("new", "New file"), CommandItem::new("rename", "Rename file")]),
        CommandGroup::new("Theme", vec![CommandItem::new("dark", "Switch to dark theme")]),
    ];
    rsx! {
        Smoke { name: "tabs",
            Tabs { labels: vec!["Overview".to_string(), "Specifications".to_string()],
                TabPanel { index: 0, p { "What it is." } }
                TabPanel { index: 1, p { "What it is made of." } }
            }
        }
        Smoke { name: "accordion",
            Accordion { title: "Order #1042", ul { li { "Linen shirt, size M" } li { "Canvas tote" } } }
        }
        Smoke { name: "modal",
            Button { onclick: move |_| modal_open.set(true), "Open the modal" }
            Modal { open: modal_open, title: "Unlock higher limits", p { "One clear action per modal." } }
        }
        // Open from the start, so the window shows that a dialog opens on desktop without a click.
        Smoke { name: "modal-open",
            Modal { open: shown_modal, title: "Opened on load", p { "Close it to see the page." } }
        }
        Smoke { name: "popover",
            Popover { label: "Share this page", trigger: rsx! { "Share" }, p { "Anyone with the link can view this page." } }
        }
        Smoke { name: "dropdown-menu",
            DropdownMenu { trigger: rsx! { "Actions" },
                DropdownMenuItem { label: "Edit" }
                DropdownMenuSeparator {}
                DropdownMenuItem { label: "Delete" }
            }
        }
        Smoke { name: "command-palette",
            Button { onclick: move |_| palette_open.set(true), "Open the commands" }
            CommandPalette { id: "smoke-commands", open: palette_open, groups, onrun: move |id| ran.set(id) }
            // The last command run, read by `palette-ime-enter`.
            p { "data-ran": "{ran}", "Last run: {ran}" }
        }
        Smoke { name: "toast",
            ToastRegion { label: "Notifications", ToastButton {} }
        }
    }
}

/// Inside the region, so it can push to it.
#[component]
fn ToastButton() -> Element {
    let toasts = use_toasts();
    rsx! {
        Button {
            onclick: move |_| {
                toasts.push(Toast::new("Saved").body("Your draft is safe."));
            },
            "Show a toast"
        }
    }
}

#[component]
fn Data() -> Element {
    // No value, so it opens on today (on desktop, the webview's local date): see `calendar-local-today`.
    let mut visit = use_signal(|| None::<CivilDate>);
    let mut departure = use_signal(|| None::<CivilDate>);
    rsx! {
        Smoke { name: "data-table",
            DataTable {
                caption: "Deployments",
                columns: vec![DataColumn::text("Service"), DataColumn::number("Requests"), DataColumn::date("Deployed")],
                rows: vec![
                    TableRow::new("api", ["api-gateway", "12,840", "2026-11-12"]),
                    TableRow::new("search", ["search", "3,410", "2026-11-09"]),
                ],
            }
        }
        Smoke { name: "calendar",
            Calendar { id: "smoke-calendar", value: visit(), onchange: move |day| visit.set(Some(day)) }
        }
        Smoke { name: "date-picker",
            DatePicker { id: "smoke-departure", value: departure(), onchange: move |day: Option<CivilDate>| departure.set(day) }
        }
        Smoke { name: "tree-view",
            TreeView {
                label: "Project files",
                nodes: vec![
                    TreeNode::folder("src", "src", vec![TreeNode::file("main", "main.rs")]),
                    TreeNode::file("readme", "README.md"),
                ],
                default_expanded: vec!["src".to_string()],
            }
        }
    }
}

#[component]
fn Motion() -> Element {
    rsx! {
        Smoke { name: "count-up", CountUp { target: 12500 } }
        Smoke { name: "stat-tile",
            StatTile { label: "Revenue", value: 48200, prefix: "$", trend: Trend::up("12% vs last week") }
        }
        Smoke { name: "marquee",
            Marquee { label: "Teams that build with Atelier", span { "Northwind" } span { "Globex" } span { "Initech" } }
        }
        Smoke { name: "carousel",
            Carousel {
                label: "Customer stories",
                items: vec![rsx! { p { "First story" } }, rsx! { p { "Second story" } }],
            }
        }
    }
}

#[component]
fn Navigation() -> Element {
    rsx! {
        Smoke { name: "sidebar",
            Sidebar { label: "Documentation",
                SidebarSection { title: "Get started",
                    SidebarItem { href: "#install", current: true, "Install" }
                    SidebarItem { href: "#theming", "Theming" }
                }
            }
        }
    }
}
