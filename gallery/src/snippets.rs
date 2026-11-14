//! The code examples shown under the demos, looked up by registry slug. Plain text: the demos above them are the
//! real, tested components. Each example lives beside its demo, as `SNIPPET` in its component's module
//! (`pages/<category>/<slug>.rs`); these lookups are derived from each category's `PAGES`, so there is no second list.
//! A test fails if a public component in the library has no example.

use crate::pages::pages;
use crate::registry::Category;

/// The code example for a registry entry, by its slug (slugs are unique across the registry).
/// Every entry has an example of its own (a test forbids two pages sharing one).
pub fn snippet(slug: &str) -> Option<&'static str> {
    Category::ALL.iter().flat_map(|c| pages(*c)).find(|p| p.slug == slug).map(|p| p.snippet)
}

/// Every example, for the tests that check each public component has one.
pub fn all() -> Vec<&'static str> {
    Category::ALL.iter().flat_map(|c| pages(*c)).map(|p| p.snippet).collect()
}

/// Whether `code` writes `name {` as a whole name: `Input {` is not found in `PromptInput {`. For the tests that
/// check an example uses a component.
#[cfg(test)]
pub(crate) fn uses(code: &str, name: &str) -> bool {
    let call = format!("{name} {{");
    code.match_indices(&call).any(|(i, _)| code[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric() && c != '_'))
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::pages::{elements, foundations, hover};
    use crate::registry::EntryKind;
    use atelier_ui::prelude::Hover;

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
                    let effect = Hover::ALL.into_iter().find(|h| hover::slug(*h) == entry.slug).unwrap_or_else(|| panic!("{} is not a hover effect", entry.slug));
                    assert!(code.contains(effect.class()), "{}: the snippet does not use {:?}: {code}", entry.name, effect.class());
                }
                EntryKind::Component => assert!(uses(code, entry.name), "{}: the snippet does not use it: {code}", entry.name),
                // A page built from several components: its example uses each of them.
                EntryKind::Composition(parts) => {
                    for part in parts {
                        assert!(uses(code, part), "{}: the snippet does not use {part}: {code}", entry.name);
                    }
                }
            }
        }
    }

    #[test]
    fn entries_that_once_shared_an_example_get_their_own() {
        let expected = [
            ("theme-provider", foundations::theme_provider::SNIPPET),
            ("styles", foundations::styles::SNIPPET),
            ("fonts", foundations::fonts::SNIPPET),
            ("avatar", elements::avatar::SNIPPET),
            ("avatar-group", elements::avatar_group::SNIPPET),
            ("suggestions", elements::suggestions::SNIPPET),
            ("suggestion", elements::suggestion::SNIPPET),
            ("input", elements::input::SNIPPET),
            ("select", elements::select::SNIPPET),
            ("roll-text", hover::code(Hover::Roll)),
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
            ("message", elements::message::SNIPPET),
            ("bubble", elements::bubble::SNIPPET),
            ("attachments", elements::attachments::SNIPPET),
            ("attachment", elements::attachment::SNIPPET),
            ("inline-citation", elements::inline_citation::SNIPPET),
            ("sources", elements::sources::SNIPPET),
            ("drawer", elements::drawer::SNIPPET),
            ("sheet", elements::sheet::SNIPPET),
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
        assert_eq!(Hover::ALL.map(hover::slug), slugs);
        for effect in Hover::ALL {
            let code = snippet(hover::slug(effect)).unwrap_or_else(|| panic!("{effect:?} has no snippet"));
            assert_eq!(code, hover::code(effect), "{effect:?}");
            assert!(code.contains(effect.class()), "{effect:?}: {code}");
        }
    }

    /// The names a snippet calls `.set(` on: each must be declared in the snippet (`let mut name`), or be a field or
    /// a parameter the snippet shows (`name:` or `|name`), so the example compiles when copied.
    fn undeclared_signals(code: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (at, _) in code.match_indices(".set(") {
            let name: String = code[..at].chars().rev().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>().chars().rev().collect();
            if name.is_empty() || !name.starts_with(|c: char| c.is_ascii_lowercase()) {
                continue;
            }
            let declared = [format!("let mut {name}"), format!("let {name}"), format!("{name}:"), format!("|{name}"), format!("mut {name}:")];
            if !declared.iter().any(|d| code.contains(d.as_str())) && !out.contains(&name) {
                out.push(name);
            }
        }
        out
    }

    #[test]
    fn the_signal_check_finds_a_set_with_no_declaration() {
        assert_eq!(undeclared_signals("let mut a = use_signal(|| 1);\nonclick: move |_| a.set(2)"), Vec::<String>::new());
        assert_eq!(undeclared_signals("onopenchange: move |open: bool| menu_open.set(open)"), ["menu_open"]);
        assert_eq!(undeclared_signals("x.0.set(1); Foo.set(2)"), Vec::<String>::new(), "not a plain lower-case name");
    }

    #[test]
    fn every_snippet_declares_the_signals_it_sets() {
        let bad: Vec<(&str, Vec<String>)> = Category::ALL
            .iter()
            .flat_map(|c| pages(*c))
            .map(|p| (p.slug, undeclared_signals(p.snippet)))
            .filter(|(_, names)| !names.is_empty())
            .collect();
        assert!(bad.is_empty(), "snippets that set a signal they never declare: {bad:?}");
    }
}
