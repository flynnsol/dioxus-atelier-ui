use super::HERO_IMAGE;
use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"<span class="avatar-initials" aria-hidden="true">AT</span>"#;

pub const SNIPPET: &str = r#"Avatar { name: "Alan Turing", size: AvatarSize::Small }
Avatar { name: "Alan Turing" }   // Medium is the default
Avatar { name: "Alan Turing", size: AvatarSize::Large }

// A picture, with the name as its alt text. With no src, or one that fails to load,
// it shows the initials instead, read out as the full name.
Avatar { name: "Ada Lovelace", src: "/ada.jpg", size: AvatarSize::Large }
Avatar { name: "Ada Lovelace", size: AvatarSize::Large }"#;

pub fn demo() -> Element {
    rsx! { AvatarDemo {} }
}

/// One avatar in its three sizes, then a picture beside the initials it falls back to.
#[component]
fn AvatarDemo() -> Element {
    rsx! {
        div {
            p { class: "muted", "Small, medium (the default) and large." }
            div { class: "element-row",
                Avatar { name: "Alan Turing", size: AvatarSize::Small }
                Avatar { name: "Alan Turing" }
                Avatar { name: "Alan Turing", size: AvatarSize::Large }
            }
            h2 { class: "element-subtitle", "Picture or initials" }
            p { class: "muted", "The name is the picture's alt text. With no picture, or one that fails to load, the initials show and are read as the full name." }
            div { class: "element-row",
                Avatar { name: "Ada Lovelace", src: HERO_IMAGE.to_string(), size: AvatarSize::Large }
                Avatar { name: "Ada Lovelace", size: AvatarSize::Large }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn the_avatar_page_shows_its_sizes_and_a_picture_beside_its_initials() {
        let demo = demo_html("avatar");
        for size in ["sm", "md", "lg"] {
            assert!(demo.contains(&format!(r#"<span class="avatar avatar--{size}" role="img" aria-label="Alan Turing">"#)), "{size}: {demo}");
        }
        assert!(demo.contains(r#"<img class="avatar-image" src="#) && demo.contains(r#"alt="Ada Lovelace""#), "a picture: {demo}");
        assert!(demo.contains(r#"<span class="avatar-initials" aria-hidden="true">AL</span>"#), "its fallback: {demo}");
        assert!(!demo.contains("avatar-group"), "{demo}");
        for text in ["AvatarSize::Small", "AvatarSize::Large", "src:", "Avatar { name: \"Ada Lovelace\", size"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(!super::SNIPPET.contains("AvatarGroup"), "{}", super::SNIPPET);
    }
}
