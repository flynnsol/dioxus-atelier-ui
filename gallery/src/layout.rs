use crate::registry::{self, Category};
use crate::routes::{nav, Route};
use atelier_ui::elements::SidebarBreakpoint;
use atelier_ui::prelude::*;
use dioxus::prelude::*;
use dioxus::router::Navigator;

/// The Components nav link's `aria-current`. A section link is current on any page under it, but the router
/// marks a link only on its exact URL (the first entry's page), so this marks the rest of the section.
fn section_current(route: &Route) -> Option<&'static str> {
    (route.in_components() && *route != Route::components()).then_some("page")
}

/// How many entries of each category the Components dropdown lists.
const MENU_ENTRIES: usize = 4;
/// The rows each dropdown column spans (`--menu-rows`): title, blurb, the entries and the "All" link.
const MENU_ROWS: usize = MENU_ENTRIES + 3;

/// One line on what a category holds, under its name in the Components dropdown.
fn blurb(category: Category) -> &'static str {
    match category {
        Category::Foundations => "Theme, palettes, styles and fonts.",
        Category::Motion => "Counters, reveals and pointer vars.",
        Category::Hover => "Effects for links, cards and images.",
        Category::Widgets => "Accordions, tabs, modals, carousels.",
        Category::Elements => "Buttons, forms, overlays and chat.",
    }
}

/// An `onnavigate` handler that follows an in-app href through the router.
fn router_push(navigator: Navigator) -> impl FnMut(String) + Copy {
    move |href: String| {
        if let Ok(to) = href.parse::<Route>() {
            navigator.push(to);
        }
    }
}

/// Under a base path (the Pages build), prefixes every root-path `a` href in the page, now and as the page changes, so
/// a click, a new tab and a copied link stay in the site. The router prefixes its own `Link`s; the rest are written as
/// `/...`, which the demos must keep, since their source is the code example readers copy (DAU-224). The handlers
/// that route plain clicks read their href prop, never the attribute, so they see the unprefixed path. Prepended:
/// `const prefix = "/<base>";`.
const PREFIX_LINKS: &str = r#"
const fix = a => { const h = a.localName === 'a' && a.getAttribute('href');
  if (h && h[0] === '/' && h[1] !== '/' && h !== prefix && !h.startsWith(prefix + '/')) a.setAttribute('href', prefix + h); };
const scan = n => { if (n.nodeType !== 1) return; fix(n); n.querySelectorAll('a[href]').forEach(fix); };
scan(document.body);
new MutationObserver(ms => ms.forEach(m => m.type === 'attributes' ? fix(m.target) : m.addedNodes.forEach(scan)))
  .observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['href'] });"#;

/// The header's Components dropdown from 48rem (a phone keeps the plain link). The Components link before it still
/// opens the first page, so its trigger is an icon-only chevron named "Browse components". One column per category:
/// what it holds, its first `MENU_ENTRIES` entries and, if it has more, its first page. The current entry's card is
/// `aria-current`; its category's title is underlined. Plain clicks on a card go through the router, not a reload.
#[component]
fn ComponentsMenu(current: Option<registry::Entry>) -> Element {
    let go = router_push(navigator());
    rsx! {
        div { class: "gallery-menu",
            NavigationMenu { id: "gallery-menu", label: "Component categories",
                NavigationTrigger { label: "Browse components", icon_only: true,
                    NavigationPanel {
                        div { class: "gallery-menu-columns", style: "--menu-rows: {MENU_ROWS}",
                            for (category, entries) in Category::ALL.map(|c| (c, registry::all().iter().filter(|e| e.category == c).collect::<Vec<_>>())) {
                                div { class: "navigation-menu-group", key: "{category.slug()}",
                                    p { class: if current.is_some_and(|e| e.category == category) { "navigation-menu-group-title is-current" } else { "navigation-menu-group-title" },
                                        "{category.label()}"
                                    }
                                    p { class: "gallery-menu-blurb", "{blurb(category)}" }
                                    for entry in entries.iter().take(MENU_ENTRIES) {
                                        NavigationLinkCard { key: "{entry.slug}", href: entry.route().to_string(), title: entry.name, current: current == Some(**entry), onnavigate: go }
                                    }
                                    if entries.len() > MENU_ENTRIES {
                                        div { class: "gallery-menu-all",
                                            NavigationLinkCard { href: Route::first_of(category).to_string(), title: format!("All {} in {}", entries.len(), category.label()), onnavigate: go }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Page frame: skip link, header with navigation, the Components dropdown, Search, palette picker and theme toggle,
/// content, footer. The components section adds the sidebar beside the content; other pages take the full width.
#[component]
pub fn Shell() -> Element {
    let route = use_route::<Route>();
    let search = use_signal(|| false);
    let sidebar = route.in_components();
    let components = Route::components();
    let entry = match &route {
        Route::ComponentPage { category, slug } => registry::find(category, slug).copied(),
        _ => None,
    };
    // The history's prefix, as the router's `Link`s use it: `None` at `/`, where the links already stay in the site.
    let prefix = router().prefix();
    use_effect(move || {
        if let Some(prefix) = &prefix {
            document::eval(&format!("const prefix = {prefix:?};{PREFIX_LINKS}"));
        }
    });
    rsx! {
        a { class: "skip-link", href: "#main", "Skip to content" }
        Nav {
            label: "Primary",
            brand: rsx! { Link { class: "brand", to: Route::Home {}, "Atelier UI" } },
            actions: rsx! {
                ComponentsMenu { current: entry }
                crate::search::SearchButton { open: search }
                PalettePicker {}
                ThemeToggle {}
            },
            for (label, to) in nav() {
                li { key: "{label}",
                    if to == components {
                        Link { class: "link-draw", aria_current: section_current(&route), to: to, "{label}" }
                    } else {
                        Link { class: "link-draw", to: to, "{label}" }
                    }
                }
            }
        }
        div { class: if sidebar { "shell-body shell-body--sidebar" } else { "shell-body" },
            if sidebar {
                ComponentsSidebar {}
            }
            main { id: "main", tabindex: "-1",
                // Keyed by route so the page-in animation replays on navigation.
                div { class: "page", key: "{route}", Outlet::<Route> {} }
            }
            // Inside .shell-body so the dialog inherits --sidebar-top; after main so a page's own dialogs come first.
            // It mounts in the browser only, so the server's footer still follows main.
            crate::search::Palette { open: search }
            // Inside .shell-body so that beside the sidebar it sits under the page, not under the sidebar (DAU-154).
            Footer {
                brand: rsx! {
                    p { class: "brand", "Atelier UI" }
                    p { class: "muted", "Components for Dioxus, designed with the Atelier skills." }
                },
            }
        }
    }
}

/// Every registry entry, grouped by category, in the library Sidebar: a menu button below 64rem, a sticky column below
/// the header from it. The current page is `aria-current`; plain clicks go through the router, not a reload.
#[component]
fn ComponentsSidebar() -> Element {
    let route = use_route::<Route>();
    let go = router_push(navigator());
    rsx! {
        Sidebar { id: "sidebar", label: "Components", breakpoint: SidebarBreakpoint::Lg, wrap_labels: true, sticky_top: "var(--sidebar-top)",
            for category in Category::ALL {
                SidebarSection { key: "{category.slug()}", title: category.label(),
                    for entry in registry::all().iter().filter(|e| e.category == category) {
                        SidebarItem { key: "{entry.slug}", href: entry.route().to_string(), current: route == entry.route(), onnavigate: go,
                            // A break chance between camel-case words, so a long name wraps at a word (DAU-188).
                            for (i, word) in words(entry.name).into_iter().enumerate() {
                                if i > 0 { wbr {} }
                                "{word}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A name split before each capital that follows a lower-case letter: "DropdownMenuItem" is Dropdown, Menu, Item.
fn words(name: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut prev_lower = false;
    for (i, c) in name.char_indices() {
        if c.is_uppercase() && prev_lower {
            out.push(&name[start..i]);
            start = i;
        }
        prev_lower = c.is_lowercase();
    }
    out.push(&name[start..]);
    out
}

#[cfg(test)]
mod tests {
    use super::words;
    use crate::registry::{all, Category};
    use crate::routes::{nav, Route};
    use crate::testing::render_at;

    /// The sidebar's HTML, from its landmark to its end.
    fn sidebar(html: &str) -> &str {
        let at = html.find(r#"aria-label="Components""#).unwrap_or_else(|| panic!("no sidebar: {html}"));
        let rest = &html[at..];
        &rest[..rest.find("</nav>").unwrap()]
    }

    #[test]
    fn the_sidebar_lists_every_registry_entry_under_its_category() {
        let html = render_at("/components");
        let side = sidebar(&html);
        // Counted from the registry itself, so an entry whose category is missing from Category::ALL fails here.
        assert_eq!(side.matches("<li").count(), all().len(), "every entry is listed once: {side}");
        let mut distinct: Vec<Category> = Vec::new();
        for e in all() {
            if !distinct.contains(&e.category) {
                distinct.push(e.category);
            }
        }
        let groups: Vec<&str> = side.split(r#"class="sidebar-nav-section""#).skip(1).collect();
        assert_eq!(groups.len(), distinct.len(), "one group per category in use: {side}");
        assert_eq!(groups.len(), Category::ALL.len(), "{side}");
        for (category, group) in Category::ALL.iter().zip(groups) {
            assert!(group.contains(&format!(">{}<", category.label())), "{group}");
            let entries: Vec<_> = all().iter().filter(|e| e.category == *category).collect();
            assert_eq!(group.matches("<li").count(), entries.len(), "{group}");
            for entry in entries {
                assert!(group.contains(&format!(r#"href="{}""#, entry.route())), "{} missing from {}", entry.name, category.label());
            }
        }
    }

    const CURRENT: &str = r#"aria-current="page""#;

    /// The page header, which holds the primary nav.
    fn header(html: &str) -> &str {
        html.split("</header>").next().unwrap()
    }

    /// Page-wide, `aria-current` is on `href` in the sidebar, Components in the primary nav and, when the dropdown
    /// shows the entry, its card there; nowhere else.
    fn assert_current(html: &str, href: &str) {
        let side = sidebar(html);
        assert_eq!(side.matches(CURRENT).count(), 1, "{side}");
        let link = side.split("<a").find(|a| a.contains(&format!(r#"href="{href}""#))).unwrap();
        assert!(link.contains(CURRENT), "{link}");
        let nav = header(html).split(r#"<div class="nav-actions">"#).next().unwrap();
        assert_eq!(nav.matches(CURRENT).count(), 1, "{nav}");
        assert!(components_link(html).contains(CURRENT), "{}", components_link(html));
        let card = format!(r#"href="{href}" aria-current="page""#);
        assert_eq!(dropdown(html).matches(CURRENT).count(), usize::from(dropdown(html).contains(&card)), "{}", dropdown(html));
        assert_eq!(html.matches(CURRENT).count(), 2 + dropdown(html).matches(CURRENT).count(), "nowhere else: {html}");
    }

    #[test]
    fn long_sidebar_names_can_wrap_between_their_words() {
        assert_eq!(words("DropdownMenuCheckboxItem"), ["Dropdown", "Menu", "Checkbox", "Item"]);
        assert_eq!(words("Button"), ["Button"]);
        assert_eq!(words("Input OTP"), ["Input OTP"]);
        let side = render_at("/elements/kbd");
        assert!(sidebar(&side).contains(r#"<span class="sidebar-nav-label">Dropdown<wbr/>Menu<wbr/>Checkbox<wbr/>Item</span></a>"#), "{side}");
    }

    #[test]
    fn the_current_component_page_is_marked_in_the_sidebar() {
        assert_current(&render_at("/elements/button"), "/elements/button");
    }

    #[test]
    fn components_opens_the_first_entry_with_it_marked_current() {
        let html = render_at("/components");
        assert_eq!(html.matches("<h1").count(), 1, "{html}");
        assert_eq!(html.matches("<main").count(), 1, "{html}");
        let first = all().first().expect("a registry entry");
        assert!(html.contains(&format!(">{}</h1>", first.name)), "{html}");
        assert_current(&html, &first.route().to_string());
    }

    #[test]
    fn on_a_phone_the_sidebar_is_a_closed_menu_behind_a_button() {
        let html = render_at("/components");
        let at = html.find("sidebar-toggle").expect("a menu button");
        let button = &html[html[..at].rfind("<button").unwrap()..];
        let button = &button[..button.find('>').unwrap()];
        assert!(button.contains(r#"type="button""#) && button.contains(r#"aria-expanded="false""#), "{button}");
        assert!(button.contains(r#"aria-controls="sidebar-panel""#), "{button}");
        assert!(html.contains(r#"id="sidebar-panel""#), "the button controls the list");
    }

    /// The library Sidebar, a column from 64rem (a menu button below), with long names wrapping, below the header.
    #[test]
    fn the_sidebar_is_the_library_sidebar_from_64rem_with_wrapping_names() {
        let html = render_at("/components");
        let side = sidebar(&html);
        let nav = &html[html[..html.find(side).unwrap()].rfind("<nav").unwrap()..];
        let nav = &nav[..nav.find('>').unwrap()];
        assert!(nav.contains(r#"class="sidebar-nav sidebar-nav--lg sidebar-nav--wrap""#) && nav.contains(r#"id="sidebar""#), "{nav}");
        assert!(nav.contains(r#"style="--sidebar-nav-top: var(--sidebar-top);""#), "{nav}");
        assert!(!html.contains("sidebar-link") && !html.contains("sidebar-group"), "no hand-written sidebar left: {side}");
    }

    /// Home, every primary nav destination outside the components section, and not-found paths.
    fn other_pages() -> Vec<String> {
        let nav = nav().into_iter().map(|(_, to)| to).filter(|to| !to.in_components()).map(|to| to.to_string());
        let mut pages: Vec<String> = ["/", "/nope", "/nope/nothing"].into_iter().map(String::from).chain(nav).collect();
        pages.sort();
        pages.dedup();
        assert_eq!(pages, ["/", "/nope", "/nope/nothing"], "Home is the only nav destination outside the components section");
        pages
    }

    /// `/components` and every registry entry's own page.
    fn component_paths() -> Vec<String> {
        std::iter::once("/components".to_string()).chain(all().iter().map(|e| e.route().to_string())).collect()
    }

    #[test]
    fn the_sidebar_is_only_in_the_components_section() {
        for path in component_paths() {
            let html = render_at(&path);
            assert!(html.contains(r#"id="sidebar-panel""#), "{path} has no sidebar");
            assert!(html.contains(r#"class="shell-body shell-body--sidebar""#), "{path}");
        }
        for path in other_pages() {
            let html = render_at(&path);
            assert!(!html.contains(r#"id="sidebar-panel""#), "{path} has a sidebar");
            assert!(!html.contains("shell-body--sidebar"), "{path} has the sidebar layout");
            assert!(html.contains(r#"<div class="shell-body"><main"#), "{path}");
        }
    }

    /// Every link on every page is a fragment, another origin or a root path the base-path script prefixes: none is
    /// relative or protocol-relative, which it would leave alone (DAU-224).
    #[test]
    fn every_link_is_a_fragment_an_external_url_or_a_root_path() {
        for path in component_paths().into_iter().chain(other_pages()) {
            let html = render_at(&path);
            for href in html.split(r#" href=""#).skip(1).map(|s| s.split('"').next().unwrap()) {
                let external = ["https://", "http://", "mailto:", "tel:"].iter().any(|s| href.starts_with(s));
                let root = href.starts_with('/') && !href.starts_with("//");
                assert!(href.starts_with('#') || external || root, "{path}: {href:?}");
            }
        }
    }

    #[test]
    fn without_a_sidebar_the_page_takes_the_full_width() {
        let css = include_str!("../assets/gallery.css");
        let block = css.split("Sidebar (DAU-131)").nth(1).expect("a sidebar block");
        let wide = block.split("@media (min-width: 64rem)").nth(1).expect("a wide block");
        assert!(declarations(wide, ".shell-body--sidebar").contains("grid-template-columns:16rem"), "{wide}");
        assert!(!wide.contains(".shell-body {"), "only the sidebar layout is a grid: {wide}");
    }

    /// On every page the footer is the last child of `.shell-body`, straight after `main` (DAU-154).
    #[test]
    fn the_footer_follows_main_inside_the_shell_body() {
        for path in ["/components".to_string(), all()[0].route().to_string(), "/".into(), "/nope".into()] {
            let html = render_at(&path);
            let body = &html[html.find(r#"<div class="shell-body"#).unwrap_or_else(|| panic!("{path}: no shell body"))..];
            let after_main = &body[body.rfind("</main>").unwrap_or_else(|| panic!("{path}: no main")) + "</main>".len()..];
            assert!(after_main.starts_with(r#"<footer class="footer">"#), "{path}: {after_main}");
            let after_footer = &after_main[after_main.find("</footer>").unwrap() + "</footer>".len()..];
            assert!(after_footer.starts_with("</div>"), "{path}: the footer closes the shell body: {after_footer}");
        }
    }

    #[test]
    fn beside_the_sidebar_the_footer_is_under_the_page_and_the_sidebar_spans_both_rows() {
        let css = include_str!("../assets/gallery.css");
        let block = css.split("Sidebar (DAU-131)").nth(1).expect("a sidebar block");
        let wide = block.split("@media (min-width: 64rem)").nth(1).expect("a wide block");
        assert!(declarations(wide, ".shell-body--sidebar > .sidebar-nav").contains("grid-row:1/span2"), "{wide}");
        assert!(declarations(wide, ".shell-body--sidebar > main, .shell-body--sidebar > .footer").contains("grid-column:2"), "{wide}");
        assert!(declarations(wide, ".shell-body--sidebar").contains("grid-template-rows:1frauto"), "the footer row takes no spare height: {wide}");
    }

    /// The primary nav's Components link, which goes to the first entry's page.
    fn components_link(html: &str) -> &str {
        let header = header(html);
        let at = header.find(">Components</a>").unwrap_or_else(|| panic!("no Components link: {header}"));
        let link = &header[header[..at].rfind("<a").unwrap()..at];
        assert!(link.contains(&format!(r#"href="{}""#, Route::components())), "{link}");
        link
    }

    #[test]
    fn the_nav_marks_components_current_in_the_components_section_only() {
        for path in component_paths() {
            let html = render_at(&path);
            let link = components_link(&html);
            assert_eq!(link.matches(CURRENT).count(), 1, "{path}: {link}");
        }
        for path in other_pages() {
            let html = render_at(&path);
            assert!(!components_link(&html).contains("aria-current"), "{path}");
        }
    }

    /// The declarations of the first rule whose selector is exactly `selector`, with all whitespace removed.
    fn declarations(css: &str, selector: &str) -> String {
        let at = css.find(&format!("{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &css[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].split_whitespace().collect()
    }

    /// The header's Components dropdown panel, up to the end of its menu.
    fn dropdown(html: &str) -> &str {
        let h = header(html);
        let at = h.find(r#"id="gallery-menu-panel-0""#).unwrap_or_else(|| panic!("no Components dropdown: {h}"));
        &h[at..at + h[at..].find("</nav>").unwrap()]
    }

    fn groups(panel: &str) -> Vec<&str> {
        panel.split(r#"<div class="navigation-menu-group""#).skip(1).collect()
    }

    /// The value of `attr` on the first tag in `tag`, if it has one.
    fn attr<'a>(tag: &'a str, attr: &str) -> Option<&'a str> {
        let tag = &tag[..tag.find('>').unwrap()];
        tag.split(&format!(r#" {attr}=""#)).nth(1).map(|v| v.split('"').next().unwrap())
    }

    /// Per category: its title, first entries and, if it has more, its first page; every link a registered page. No
    /// group has more items than the rows it spans. The chevron is a button named for screen readers that controls it.
    #[test]
    fn the_components_dropdown_has_a_group_per_category_linking_registered_pages() {
        let html = render_at("/");
        let h = header(&html);
        let button = &h[h[..h.find(r#"id="gallery-menu-item-0""#).unwrap()].rfind("<button").unwrap()..];
        assert_eq!((attr(button, "type"), attr(button, "aria-expanded")), (Some("button"), Some("false")), "{button}");
        assert!(h.contains(&format!(r#"id="{}""#, attr(button, "aria-controls").unwrap())), "it controls the panel");
        let name = &button[button.find("navigation-menu-trigger-label").expect("a visually hidden name")..];
        assert!(name.starts_with(r#"navigation-menu-trigger-label">Browse components<"#), "{name}");
        let rows = format!("--menu-rows: {}", super::MENU_ROWS);
        assert!(dropdown(&html).contains(&format!(r#"<div class="gallery-menu-columns" style="{rows}">"#)), "{}", dropdown(&html));
        let groups = groups(dropdown(&html));
        assert_eq!(groups.len(), Category::ALL.len(), "{}", dropdown(&html));
        for (category, group) in Category::ALL.into_iter().zip(groups) {
            assert!(group.contains(&format!(r#"class="navigation-menu-group-title">{}</p>"#, category.label())), "{group}");
            let entries: Vec<_> = all().iter().filter(|e| e.category == category).collect();
            let shown = entries.len().min(super::MENU_ENTRIES);
            let mut wanted: Vec<String> = entries[..shown].iter().map(|e| e.route().to_string()).collect();
            wanted.extend((entries.len() > shown).then(|| Route::first_of(category).to_string()));
            let links: Vec<&str> = group.split(r#"href=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
            assert_eq!(links, wanted, "{group}");
            assert!(links.iter().all(|l| l.parse::<Route>().is_ok_and(|r| r.in_components())), "{links:?}");
            assert_eq!(group.matches(r#"class="gallery-menu-all""#).count(), usize::from(entries.len() > shown), "{group}");
            // Title, blurb, the cards (the "All" card inside its wrapper): never more than the rows a group spans.
            assert!(2 + links.len() <= super::MENU_ROWS, "{group}");
        }
    }

    #[test]
    fn the_dropdown_marks_the_current_entry_and_category_and_shows_from_48rem() {
        assert!(!dropdown(&render_at("/")).contains("aria-current") && !dropdown(&render_at("/")).contains("is-current"));
        for entry in Category::ALL.map(|c| all().iter().find(|e| e.category == c).unwrap()) {
            let html = render_at(&entry.route().to_string());
            let groups = groups(dropdown(&html));
            let current: Vec<&&str> = groups.iter().filter(|g| g.contains("is-current")).collect();
            assert_eq!(current.len(), 1, "{}: {current:?}", entry.slug);
            assert!(current[0].contains(&format!(r#"class="navigation-menu-group-title is-current">{}</p>"#, entry.category.label())));
            assert!(current[0].contains(&format!(r#"href="{}" aria-current="page""#, entry.route())), "{}", current[0]);
            assert_eq!(dropdown(&html).matches("aria-current").count(), 1, "only the entry's card, not the title");
        }
        let css = include_str!("../assets/gallery.css");
        assert!(declarations(css, ".gallery-menu").contains("display:none"), "the phone header keeps its plain Components link");
        let wide = css.split("Components dropdown (DAU-158)").nth(1).and_then(|b| b.split("@media (min-width: 48rem)").nth(1));
        assert!(declarations(wide.expect("a wide block"), ".gallery-menu").contains("display:block"));
        let title = declarations(css, ".gallery-menu .navigation-menu-group-title.is-current");
        assert!(title.contains("text-decoration-line:underline"), "not colour alone: {title}");
        assert!(css.contains("@supports not (grid-template-rows: subgrid)"), "without subgrid the entries just stack");
        assert!(declarations(css, ".gallery-menu .navigation-menu-group").contains("grid-row:spanvar(--menu-rows)"));
    }
}
