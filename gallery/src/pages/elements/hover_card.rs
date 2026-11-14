use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"class="hover-card-panel""#;

pub const SNIPPET: &str = r#"HoverCard {
    label: "Ada Lovelace",                 // names the card
    href: "/people/ada",                   // the trigger is a link; without an href it is a button
    trigger: rsx! { "Ada Lovelace" },
    span { "Writes about analytical engines." }
    a { href: "/people/ada/notes", "Read her notes" }   // reachable by Tab: it follows the trigger
}   // from 48rem a mouse opens it after 500ms; focus (or a tap on a button trigger) at once
    // Escape dismisses it wherever focus is, and in a Modal it closes only the card
HoverCard {
    label: "Grace Hopper",
    placement: HoverCardPlacement::Top,    // Bottom (the default) or Top, from 48rem; a sheet on a phone
    open_delay_ms: 300,
    close_delay_ms: 500,                   // time to cross from the trigger onto the card
    trigger: rsx! { "Grace Hopper" },
    "Built the first compiler."
}"#;

pub fn demo() -> Element {
    rsx! { HoverCardDemo {} }
}

/// One person's preview, shown in each card.
#[component]
fn Person(name: &'static str, role: &'static str, bio: &'static str, link: &'static str, link_text: &'static str) -> Element {
    rsx! {
        span { style: "display: flex; align-items: center; gap: var(--space-3);",
            Avatar { name, src: None }
            span { style: "display: grid;",
                strong { "{name}" }
                span { class: "muted", "{role}" }
            }
        }
        span { "{bio}" }
        a { href: link, "{link_text}" }
    }
}

/// Two contributors whose names open a preview card: a link opening below, a button opening above; and one in a
/// dialog, where Escape closes the card and leaves the dialog open.
#[component]
fn HoverCardDemo() -> Element {
    let mut team_open = use_signal(|| false);
    rsx! {
        div {
            p { class: "muted", "Rest the pointer on a name, or Tab to it. The pointer can move onto the card, and Escape dismisses it." }
            ul { style: "display: flex; flex-wrap: wrap; gap: var(--space-2) var(--space-8); list-style: none; margin: 0; padding: var(--space-8) 0 var(--space-4);",
                li {
                    HoverCard { id: "hc-ada", label: "Ada Lovelace", href: "/elements/avatar", trigger: rsx! { "Ada Lovelace" },
                        Person { name: "Ada Lovelace", role: "Maintainer", bio: "Writes the motion and theme code, and reviews every new component.", link: "/elements/card", link_text: "See her cards" }
                    }
                }
                li {
                    HoverCard { id: "hc-grace", label: "Grace Hopper", placement: HoverCardPlacement::Top, trigger: rsx! { "Grace Hopper" },
                        Person { name: "Grace Hopper", role: "Contributor", bio: "Built the form controls and keeps the keyboard support honest.", link: "/elements/field", link_text: "See her fields" }
                    }
                }
            }
            Button { id: "hc-team-open", onclick: move |_| team_open.set(true), "Meet the team" }
            Modal { open: team_open, title: "The team",
                p { "Ask "
                    HoverCard { id: "hc-alan", label: "Alan Turing", trigger: rsx! { "Alan Turing" },
                        Person { name: "Alan Turing", role: "Reviewer", bio: "Reads every pull request and asks the hard questions.", link: "/elements/code-block", link_text: "See his code" }
                    }
                    " about the release."
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::pages::elements::demo_html;

    #[test]
    fn its_page_demonstrates_a_link_and_a_button_trigger_that_match_their_example() {
        let demo = demo_html("hover-card");
        assert!(demo.contains(r#"<span class="hover-card hover-card--bottom" id="hc-ada" data-state="closed">"#), "{demo}");
        assert!(demo.contains(r#"<a class="hover-card-trigger" id="hc-ada-trigger" href="/elements/avatar" aria-details="hc-ada-card">"#), "{demo}");
        assert!(demo.contains(r#"class="hover-card hover-card--top" id="hc-grace""#) && demo.contains(r#"<button class="hover-card-trigger" id="hc-grace-trigger""#), "{demo}");
        assert!(demo.contains(r#"role="group" aria-label="Grace Hopper""#) && demo.contains(r#"href="/elements/field""#), "{demo}");
        for text in ["HoverCard {", "label:", "href:", "trigger: rsx!", "HoverCardPlacement::Top", "open_delay_ms", "close_delay_ms"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
