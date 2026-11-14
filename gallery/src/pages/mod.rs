pub mod elements;
pub mod foundations;
mod home;
pub mod hover;
pub mod motion;
mod not_found;
pub mod widgets;

pub use home::Home;
pub use not_found::NotFound;

use crate::registry::Category;
use dioxus::prelude::*;

/// A component's own page: its live demo, the code that builds it, and a marker for the tests.
///
/// Each lives in the component's module, `pages/<category>/<slug>.rs`, and each category lists its pages once, in
/// `PAGES`. The route, `snippets::snippet`, `snippets::all` and the page tests all read that list.
pub struct Page {
    /// The registry slug, the last path segment of the page.
    pub slug: &'static str,
    /// The live demo, shown in the page's demo slot.
    pub demo: fn() -> Element,
    /// The code example, shown in the page's Code section.
    pub snippet: &'static str,
    /// Markup only this page's demo renders. Read only by the tests, which look for it in the demo slot.
    #[cfg_attr(not(test), allow(dead_code))]
    pub marker: &'static str,
}

/// The [`Page`] at `slug` built from a component module's `demo`, `SNIPPET` and `MARKER`.
macro_rules! page {
    ($slug:literal, $module:ident) => {
        $crate::pages::Page { slug: $slug, demo: $module::demo, snippet: $module::SNIPPET, marker: $module::MARKER }
    };
}
pub(crate) use page;

/// Every page of a category. Every category is listed, so a new one will not compile until it is handled here.
pub fn pages(category: Category) -> &'static [Page] {
    match category {
        Category::Foundations => foundations::PAGES,
        Category::Motion => motion::PAGES,
        Category::Hover => hover::PAGES,
        Category::Widgets => widgets::PAGES,
        Category::Elements => elements::PAGES,
    }
}

/// The page for a registry entry's own page, by its category and slug.
pub fn find(category: Category, slug: &str) -> Option<&'static Page> {
    pages(category).iter().find(|p| p.slug == slug)
}

#[cfg(test)]
mod tests {
    use super::{find, pages};
    use crate::registry::{self, Category, EntryKind};
    use crate::testing::render_at;

    #[test]
    fn every_registry_entry_has_one_page_in_its_category_list_and_every_page_an_entry() {
        for entry in registry::all() {
            let found = pages(entry.category).iter().filter(|p| p.slug == entry.slug).count();
            assert_eq!(found, 1, "{} is listed {found} times in its category's PAGES", entry.slug);
        }
        for category in Category::ALL {
            for p in pages(category) {
                assert!(registry::find(category.slug(), p.slug).is_some(), "{:?} lists {}, which is not a registry entry of it", category, p.slug);
            }
        }
        assert!(find(Category::Elements, "nope").is_none());
    }


    /// Built from every category's PAGES, so a new component's page is checked as soon as it is listed.
    #[test]
    fn every_page_shows_its_demo_with_its_marker_and_its_own_snippet_as_one_code_example() {
        for entry in registry::all() {
            let slug = entry.slug;
            let own = find(entry.category, slug).unwrap_or_else(|| panic!("{slug} has no page"));
            let html = render_at(&entry.route().to_string());
            assert_eq!(html.matches("<h1").count(), 1, "{slug}");
            assert!(html.contains(&format!(">{}</h1>", entry.name)), "{slug}: {html}");
            let page = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{slug} has no demo: {html}"));
            let (demo, code) = page.split_once(r#"class="component-page-code""#).unwrap_or_else(|| panic!("{slug} has no code: {page}"));
            assert!(demo.contains(r#"class="component-page-demo-fill""#), "{slug}: the demo does not fill its slot: {demo}");
            assert!(!own.marker.is_empty() && demo.contains(own.marker), "{slug}: the demo has no {}: {demo}", own.marker);
            assert!(!demo.contains(r#"<pre class="code""#), "{slug}: the demo repeats the code the page shows below it: {demo}");
            assert_eq!(code.matches(r#"<pre class="code" tabindex="0" aria-label="Code example">"#).count(), 1, "{slug}: {code}");
            // A component is written `Name {`; a set of CSS classes is used as `class: "…"` for each class; a hover
            // effect shows each of its classes.
            let uses: Vec<String> = match entry.kind {
                EntryKind::CssClasses(classes) => classes.iter().map(|c| format!("class: &#34;{c}&#34;")).collect(),
                EntryKind::HoverEffect => {
                    let effect = super::hover::effect(slug).unwrap_or_else(|| panic!("{slug} is not a hover effect"));
                    effect.class().split_whitespace().map(String::from).collect()
                }
                EntryKind::Component => vec![format!("{} {{", entry.name)],
                // Each part as a whole name, so `Message {` is not found in `Message` only as part of `MessageScroller`.
                EntryKind::Composition(parts) => {
                    for part in parts {
                        assert!(crate::snippets::uses(code, part), "{slug}: the code does not use {part}: {code}");
                    }
                    vec![]
                }
            };
            for u in uses {
                assert!(code.contains(&u), "{slug}: the code does not use {u}: {code}");
            }
            assert!(code.contains(&format!("<code>{}</code>", crate::testing::ssr_escaped(own.snippet))), "{slug}: the code is not its own snippet: {code}");
        }
    }

    #[test]
    fn every_page_shows_a_different_snippet() {
        let all: Vec<_> = Category::ALL.iter().flat_map(|c| pages(*c)).collect();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a.snippet, b.snippet, "{} and {} show the same snippet", a.slug, b.slug);
            }
        }
    }

    /// Categories whose demos are not checked yet. The Motion demos keep their headings on purpose: their rows (such
    /// as Spotlight, Tilt and Reveal) add information rather than repeat the page title.
    const DEMO_HEADING_CHECK_SKIPS: [Category; 1] = [Category::Motion];

    /// The text of every `<h1>`..`<h6>` in `html`, in order, tags stripped.
    fn headings(html: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = html;
        while let Some(at) = rest.match_indices("<h").map(|(i, _)| i).find(|i| rest.as_bytes().get(i + 2).is_some_and(|b| (b'1'..=b'6').contains(b))) {
            let close = format!("</h{}>", rest.as_bytes()[at + 2] as char);
            let Some(end) = rest[at..].find(&close).map(|e| at + e) else { break };
            let mut text = String::new();
            let mut in_tag = false;
            for c in rest[at..end].chars() {
                match c {
                    '<' => in_tag = true,
                    '>' => in_tag = false,
                    c if !in_tag => text.push(c),
                    _ => {}
                }
            }
            out.push(text.trim().to_string());
            rest = &rest[end + close.len()..];
        }
        out
    }

    /// Whether `heading` restates `entry`'s page: its name (case and spaces aside, singular or plural) or, for a
    /// heading of more than one word, a phrase of its summary.
    ///
    /// Limitation: a one-word heading is checked against the name only, so a one-word heading that is a word of the
    /// summary (but not the name) passes. This is on purpose: the Section demo's own "Base" section is the component
    /// on show, and "base" is in its summary.
    fn repeats_page(heading: &str, entry: &registry::Entry) -> bool {
        let squashed = |s: &str| s.to_lowercase().split_whitespace().collect::<String>();
        let (h, name) = (squashed(heading), squashed(entry.name));
        let repeats_name = h == name || h == format!("{name}s") || format!("{h}s") == name;
        let in_summary = heading.split_whitespace().count() > 1 && entry.summary.to_lowercase().contains(&heading.to_lowercase());
        repeats_name || in_summary
    }

    #[test]
    fn no_demo_heading_repeats_its_page_title_or_summary() {
        for entry in registry::all().iter().filter(|e| !DEMO_HEADING_CHECK_SKIPS.contains(&e.category)) {
            assert!(find(entry.category, entry.slug).is_some(), "{} has no demo", entry.slug);
            let html = render_at(&entry.route().to_string());
            let demo = html.split(r#"class="component-page-demo""#).nth(1).unwrap_or_else(|| panic!("{} has no demo", entry.slug));
            let demo = demo.split(r#"class="component-page-code""#).next().unwrap();
            for heading in headings(demo) {
                assert!(!repeats_page(&heading, entry), "{}: the demo has the heading {heading:?}, which repeats the page", entry.slug);
            }
        }
    }

    #[test]
    fn the_heading_check_catches_the_old_demo_headings_and_nothing_else() {
        let html = r#"<p>x</p><h2 class="t">Radio <b>group</b></h2><header>no</header><h3>In use</h3>"#;
        assert_eq!(headings(html), ["Radio group", "In use"]);
        assert!(headings("<header><hr/><p>none</p></header>").is_empty());
        let entry = |slug| registry::find("elements", slug).unwrap();
        for (heading, slug) in [("Buttons", "button"), ("Radio group", "radio-group"), ("hero", "hero"), ("A keyboard key", "kbd")] {
            assert!(repeats_page(heading, entry(slug)), "{heading:?} should repeat the {slug} page");
        }
        for (heading, slug) in [("Base", "section"), ("In use", "button"), ("Keyboard keys", "spinner")] {
            assert!(!repeats_page(heading, entry(slug)), "{heading:?} does not repeat the {slug} page");
        }
    }
}
