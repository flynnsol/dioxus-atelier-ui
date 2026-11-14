use super::HERO_IMAGE;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"role="group" aria-label="Reviewers""#;

pub const SNIPPET: &str = r#"let team = ["Grace Hopper", "Edsger Dijkstra", "Barbara Liskov", "Donald Knuth", "Margaret Hamilton", "Ken Thompson"];
let people = team.map(AvatarPerson::new).to_vec();
AvatarGroup { people: people.clone(), max: 3, label: "Reviewers" }   // the rest become "+3", read as "3 more"

// No max shows everyone; with no label the group is named "2 people".
AvatarGroup { people: vec![AvatarPerson::new("Grace Hopper").with_src("/grace.jpg"), AvatarPerson::new("Ken Thompson")] }

AvatarGroup { people: people.clone(), max: 4, size: AvatarSize::Small, label: "Small" }
AvatarGroup { people, max: 2, size: AvatarSize::Large, label: "Large" }"#;

pub fn demo() -> Element {
    rsx! { AvatarGroupDemo {} }
}

/// The people in the AvatarGroup demo: more than any of its limits, so each group has a count.
const TEAM: [&str; 6] = ["Grace Hopper", "Edsger Dijkstra", "Barbara Liskov", "Donald Knuth", "Margaret Hamilton", "Ken Thompson"];

/// Overlapping stacks: a +N count past `max`, everyone with no max, and the small and large sizes.
#[component]
fn AvatarGroupDemo() -> Element {
    let people = TEAM.map(AvatarPerson::new).to_vec();
    let pair = vec![AvatarPerson::new("Grace Hopper").with_src(HERO_IMAGE.to_string()), AvatarPerson::new("Ken Thompson")];
    rsx! {
        div {
            p { class: "muted", "Six reviewers with a limit of three: the rest are one more circle, read out as \"3 more\"." }
            div { class: "element-row",
                AvatarGroup { people: people.clone(), max: 3, label: "Reviewers" }
                AvatarGroup { people: pair }
            }
            h2 { class: "element-subtitle", "Sizes" }
            div { class: "element-row",
                AvatarGroup { people: people.clone(), max: 4, size: AvatarSize::Small, label: "Small" }
                AvatarGroup { people, max: 2, size: AvatarSize::Large, label: "Large" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn the_avatar_group_page_shows_a_count_everyone_and_two_sizes() {
        let demo = demo_html("avatar-group");
        assert_eq!(demo.matches(r#"class="avatar-group""#).count(), 4, "{demo}");
        assert!(demo.contains(r#"aria-label="Reviewers""#) && demo.contains(r#"aria-label="3 more""#), "past max 3: {demo}");
        assert!(demo.contains(r#"aria-label="2 people""#), "no max and no label: {demo}");
        assert!(demo.contains(r#"class="avatar avatar--sm avatar-overflow" role="img" aria-label="2 more""#), "{demo}");
        assert!(demo.contains(r#"class="avatar avatar--lg avatar-overflow" role="img" aria-label="4 more""#), "{demo}");
        for text in ["AvatarGroup {", "AvatarPerson::new", "with_src", "max: 3", "label: \"Reviewers\"", "AvatarSize::Small", "AvatarSize::Large"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        for name in super::TEAM {
            assert!(super::SNIPPET.contains(name), "the example leaves out {name}");
        }
    }
}
