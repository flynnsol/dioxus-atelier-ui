use dioxus::prelude::*;

/// How large an [`Avatar`] is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum AvatarSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// One person in an [`AvatarGroup`]: a name, and a picture if there is one.
#[derive(Clone, Debug, PartialEq)]
pub struct AvatarPerson {
    pub name: String,
    pub src: Option<String>,
}

impl AvatarPerson {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), src: None }
    }

    pub fn with_src(self, src: impl Into<String>) -> Self {
        Self { src: Some(src.into()), ..self }
    }
}

impl AvatarSize {
    fn class(self) -> &'static str {
        match self {
            Self::Small => "avatar avatar--sm",
            Self::Medium => "avatar avatar--md",
            Self::Large => "avatar avatar--lg",
        }
    }
}

/// The first letters of the first and last words, upper-cased: "Ada Lovelace" is "AL". "?" for no name.
pub(crate) fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let Some(first) = words.next() else { return "?".into() };
    let mut letters: String = first.chars().take(1).collect();
    if let Some(last) = words.last() {
        letters.extend(last.chars().take(1));
    }
    letters.to_uppercase()
}

/// A person's picture in a circle. `name` is the image's alt text, so it is always read out.
///
/// Without a `src`, or if the image fails to load, it shows the name's initials instead; the circle then
/// takes `role="img"` and the full name, since the letters alone would be spelled out.
#[component]
pub fn Avatar(#[props(into)] name: String, #[props(into)] src: Option<String>, #[props(default)] size: AvatarSize) -> Element {
    // The src that failed, so a new src gets a fresh try.
    let mut failed = use_signal(|| None::<String>);
    let image = src.filter(|s| failed.read().as_ref() != Some(s));
    match image {
        Some(src) => rsx! {
            span { class: size.class(),
                img {
                    class: "avatar-image",
                    src: "{src}",
                    alt: "{name}",
                    onerror: move |_| failed.set(Some(src.clone())),
                }
            }
        },
        None => rsx! {
            span { class: size.class(), role: "img", aria_label: "{name}",
                span { class: "avatar-initials", aria_hidden: "true", {initials(&name)} }
            }
        },
    }
}

/// A row of overlapping avatars. With `max`, the first `max` people are shown and the rest become a "+N"
/// count, read out as "N more". The row is a `role="group"` named by `label`, or "N people" if unset.
#[component]
pub fn AvatarGroup(
    people: Vec<AvatarPerson>,
    max: Option<usize>,
    #[props(default)] size: AvatarSize,
    #[props(into, default)] label: String,
) -> Element {
    let shown = max.unwrap_or(people.len()).min(people.len());
    let hidden = people.len() - shown;
    let label = match (label.is_empty(), people.len()) {
        (false, _) => label,
        (true, 1) => "1 person".into(),
        (true, n) => format!("{n} people"),
    };
    let overflow = format!("{} avatar-overflow", size.class());
    rsx! {
        div { class: "avatar-group", role: "group", aria_label: "{label}",
            for person in people.into_iter().take(shown) {
                Avatar { name: person.name, src: person.src, size }
            }
            if hidden > 0 {
                span { class: "{overflow}", role: "img", aria_label: "{hidden} more",
                    span { aria_hidden: "true", "+{hidden}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::COMPONENTS_SRC;

    /// The CSS declarations of the first rule whose selector is exactly `selector`.
    fn declarations(selector: &str) -> String {
        let at = COMPONENTS_SRC.find(&format!("\n{selector} {{")).unwrap_or_else(|| panic!("{selector} rule missing"));
        let body = &COMPONENTS_SRC[at..];
        body[body.find('{').unwrap() + 1..body.find('}').unwrap()].to_string()
    }

    #[test]
    fn initials_take_the_first_and_last_words() {
        assert_eq!(initials("Ada Lovelace"), "AL");
        assert_eq!(initials("grace brewster murray hopper"), "GH");
        assert_eq!(initials("  Plato "), "P");
        assert_eq!(initials("élodie ñuñez"), "ÉÑ");
        assert_eq!(initials(""), "?");
    }

    #[test]
    fn an_image_is_named_by_its_alt_text() {
        fn app() -> Element {
            rsx! { Avatar { name: "Ada Lovelace", src: "/ada.jpg" } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<span class="avatar avatar--md">"#), "{html}");
        assert!(html.contains(r#"<img class="avatar-image" src="/ada.jpg" alt="Ada Lovelace""#), "{html}");
        assert!(!html.contains("avatar-initials") && !html.contains("role="), "{html}");
    }

    #[test]
    fn without_an_image_it_falls_back_to_initials_named_for_assistive_tech() {
        fn app() -> Element {
            rsx! { Avatar { name: "Ada Lovelace", size: AvatarSize::Large } }
        }
        let html = render(app);
        assert!(html.contains(r#"class="avatar avatar--lg""#), "{html}");
        // role="img" with the full name: the letters alone would read out as "A L".
        assert!(html.contains(r#"role="img""#) && html.contains(r#"aria-label="Ada Lovelace""#), "{html}");
        assert!(html.contains(r#"<span class="avatar-initials" aria-hidden="true">AL</span>"#), "{html}");
        assert!(!html.contains("<img"), "{html}");
    }

    #[test]
    fn a_group_is_a_named_group_with_an_overflow_count() {
        fn app() -> Element {
            let people = ["Ada Lovelace", "Alan Turing", "Grace Hopper", "Edsger Dijkstra", "Barbara Liskov"]
                .map(AvatarPerson::new)
                .to_vec();
            rsx! { AvatarGroup { people, max: 3, size: AvatarSize::Small } }
        }
        let html = render(app);
        assert!(html.starts_with(r#"<div class="avatar-group" role="group" aria-label="5 people">"#), "{html}");
        assert_eq!(html.matches(r#"class="avatar avatar--sm""#).count(), 3, "{html}");
        assert!(html.contains("Grace Hopper") && !html.contains("Edsger"), "{html}");
        assert!(html.contains(r#"class="avatar avatar--sm avatar-overflow" role="img" aria-label="2 more""#), "{html}");
        assert!(html.contains(r#"<span aria-hidden="true">+2</span>"#), "{html}");
    }

    #[test]
    fn a_group_within_its_limit_has_no_count_and_takes_a_label() {
        fn app() -> Element {
            let people = vec![AvatarPerson::new("Ada Lovelace").with_src("/ada.jpg"), AvatarPerson::new("Alan Turing")];
            rsx! { AvatarGroup { people, max: 2, label: "Reviewers" } }
        }
        let html = render(app);
        assert!(html.contains(r#"aria-label="Reviewers""#), "{html}");
        assert!(html.contains(r#"alt="Ada Lovelace""#) && html.contains(">AT<"), "{html}");
        assert!(!html.contains("avatar-overflow"), "{html}");
    }

    #[test]
    fn a_group_of_one_is_named_for_one_person() {
        fn app() -> Element {
            rsx! { AvatarGroup { people: vec![AvatarPerson::new("Ada Lovelace")] } }
        }
        assert!(render(app).contains(r#"aria-label="1 person""#));
    }

    #[test]
    fn avatars_are_drawn_from_tokens_and_overlap_in_a_group() {
        let avatar = declarations(".avatar");
        assert!(avatar.contains("var(--color-surface-alt)") && avatar.contains("var(--color-text)"), "{avatar}");
        assert!(avatar.contains("var(--radius-pill)"), "{avatar}");
        let overlap = declarations(".avatar-group > .avatar + .avatar");
        assert!(overlap.contains("margin-inline-start: calc("), "{overlap}");
        assert!(declarations(".avatar-group > .avatar").contains("var(--color-bg)"));
        // The next circle covers 30% of each but the last, plus its 2px ring: the initials centre in the rest (DAU-185).
        let initials = declarations(".avatar-group > .avatar:not(:last-child) > .avatar-initials");
        assert!(initials.contains("margin-inline-end: calc(var(--avatar-size) * 0.3 + 2px)"), "{initials}");
    }
}
