use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = "section--accent";

pub const SNIPPET: &str = r#"Section { title: "Base", lede: "The page background.", p { "The content goes here." } }
Section { tone: SectionTone::Surface, tag: "Surface", title: "Surface", lede: "A little different, with a border above and below.", p { "The content goes here." } }
Section { tone: SectionTone::Accent, title: "Accent", lede: "Filled with the accent. One per page.", p { "The content goes here." } }"#;

pub fn demo() -> Element {
    rsx! { SectionsDemo {} }
}

/// The Section demo: (tone, tag, title, lede). The demo is built from this, and a test checks that `SNIPPET` is
/// written from it too, so the two agree.
const DEMOS: [(&str, &str, &str, &str); 3] = [
    ("SectionTone::Base", "", "Base", "The page background."),
    ("SectionTone::Surface", "Surface", "Surface", "A little different, with a border above and below."),
    ("SectionTone::Accent", "", "Accent", "Filled with the accent. One per page."),
];

/// Page sections in each tone.
#[component]
fn SectionsDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "One job and one headline each. Alternate the tones down a page, with at most one accent section." }
            div { class: "demo-frame",
                // Built from the same data as the example below (a test checks it), so the two cannot disagree.
                for (tone, tag, title, lede) in DEMOS {
                    Section {
                        key: "{title}",
                        tone: match tone {
                            "SectionTone::Surface" => SectionTone::Surface,
                            "SectionTone::Accent" => SectionTone::Accent,
                            _ => SectionTone::Base,
                        },
                        tag,
                        title,
                        lede,
                        p { "The content goes here." }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DEMOS, SNIPPET};
    use crate::testing::render_at;

    #[test]
    fn the_example_is_written_from_the_demo_data() {
        let written: Vec<String> = DEMOS
            .iter()
            .map(|(tone, tag, title, lede)| {
                let tone = if *tone == "SectionTone::Base" { String::new() } else { format!("tone: {tone}, ") };
                let tag = if tag.is_empty() { String::new() } else { format!(r#"tag: "{tag}", "#) };
                format!("Section {{ {tone}{tag}title: \"{title}\", lede: \"{lede}\", p {{ \"The content goes here.\" }} }}")
            })
            .collect();
        assert_eq!(SNIPPET, written.join("\n"));
    }

    #[test]
    fn the_section_demo_and_its_code_are_built_from_the_same_data() {
        let html = render_at("/elements/section");
        let code = SNIPPET;
        for (tone, tag, title, _) in DEMOS {
            assert!(html.contains(&format!(">{title}<")), "the demo shows the title {title}");
            assert!(code.contains(&format!(r#"title: "{title}""#)), "{code}");
            if !tag.is_empty() {
                assert!(html.contains(&format!(">{tag}<")), "the demo shows the tag {tag}");
                assert!(code.contains(&format!(r#"tag: "{tag}""#)), "{code}");
            }
            assert!(code.contains(tone) || tone == "SectionTone::Base", "{tone}");
        }
        assert!(!code.contains("Why"), "the old example named a tag the demo does not show");
    }
}
