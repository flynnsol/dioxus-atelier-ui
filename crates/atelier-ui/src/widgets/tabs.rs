//! Tabs with a sliding underline and cross-fading panels, following the WAI-ARIA tabs pattern:
//! one tab is in the tab order at a time, Left/Right/Home/End move between tabs and selection
//! follows focus.

use dioxus::core::current_scope_id;
use dioxus::prelude::*;
use std::rc::Rc;

/// A movement requested from the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TabKey {
    Next,
    Previous,
    First,
    Last,
}

pub(crate) fn tab_key(name: &str) -> Option<TabKey> {
    match name {
        "ArrowRight" => Some(TabKey::Next),
        "ArrowLeft" => Some(TabKey::Previous),
        "Home" => Some(TabKey::First),
        "End" => Some(TabKey::Last),
        _ => None,
    }
}

/// The tab to select after `key`, wrapping at the ends.
pub(crate) fn next_index(current: usize, count: usize, key: TabKey) -> usize {
    if count == 0 {
        return 0;
    }
    match key {
        TabKey::Next => (current + 1) % count,
        TabKey::Previous => (current + count - 1) % count,
        TabKey::First => 0,
        TabKey::Last => count - 1,
    }
}

#[derive(Clone, Copy)]
struct TabsContext {
    selected: Signal<usize>,
    scope: usize,
}

fn tab_id(scope: usize, index: usize) -> String {
    format!("tab-{scope}-{index}")
}

fn panel_id(scope: usize, index: usize) -> String {
    format!("tabpanel-{scope}-{index}")
}

/// Scrolls the tab list, and only the tab list (`scrollIntoView` would move the page too), by the least amount
/// that brings the tab with `id` fully into view, clear of the list's scroll padding (the edge fades).
///
/// It works from the difference between the tab's and the list's screen rects and adds it to `scrollLeft`, which
/// moves the view the same way in left-to-right and right-to-left text (where `scrollLeft` runs from 0 down to
/// negative values), so it needs no direction of its own.
pub(crate) fn reveal_script(id: &str) -> String {
    format!(
        "(() => {{ const t = document.getElementById({id:?}), s = t && t.closest('.tab-scroll'); if (!s) return; \
         const a = t.getBoundingClientRect(), b = s.getBoundingClientRect(), cs = getComputedStyle(s); \
         const pl = Math.min(parseFloat(cs.scrollPaddingLeft) || 0, Math.max(0, (b.width - a.width) / 2)), \
         pr = Math.min(parseFloat(cs.scrollPaddingRight) || 0, Math.max(0, (b.width - a.width) / 2)); \
         const d = a.left < b.left + pl ? a.left - b.left - pl : a.right > b.right - pr ? a.right - b.right + pr : 0; \
         if (d) s.scrollLeft += d; }})()"
    )
}

/// A set of tabs. `labels` names the tabs in order; put one [`TabPanel`] per label inside, with the
/// matching `index`. `initial` picks the starting tab.
///
/// Ids come from the component's scope, which is the same on the server and in the browser.
#[component]
pub fn Tabs(labels: Vec<String>, #[props(default)] initial: usize, children: Element) -> Element {
    let scope = current_scope_id().0;
    let count = labels.len();
    let mut selected = use_signal(|| initial.min(count.saturating_sub(1)));
    use_context_provider(|| TabsContext { selected, scope });
    let mut mounted: Signal<Vec<Option<Rc<MountedData>>>> = use_signal(|| vec![None; count]);

    rsx! {
        div {
            class: "tabs",
            style: "--tab-index: {selected()}; --tab-count: {count}",
            // The list scrolls inside this wrapper when its labels do not fit; selecting a tab scrolls it into view.
            div { class: "tab-scroll",
                div { class: "tab-list", role: "tablist",
                    span { class: "tab-indicator", aria_hidden: "true" }
                    for (i, label) in labels.iter().cloned().enumerate() {
                        button {
                            key: "{i}",
                            id: tab_id(scope, i),
                            class: "tab",
                            r#type: "button",
                            role: "tab",
                            aria_selected: "{selected() == i}",
                            aria_controls: panel_id(scope, i),
                            tabindex: if selected() == i { "0" } else { "-1" },
                            onmounted: move |e: MountedEvent| {
                                let mut m = mounted.write();
                                if m.len() <= i {
                                    m.resize(i + 1, None);
                                }
                                m[i] = Some(e.data());
                                if i > 0 && selected() == i {
                                    document::eval(&reveal_script(&tab_id(scope, i)));
                                }
                            },
                            onclick: move |_| {
                                selected.set(i);
                                document::eval(&reveal_script(&tab_id(scope, i)));
                            },
                            onkeydown: move |evt: KeyboardEvent| {
                                if let Some(key) = tab_key(&evt.key().to_string()) {
                                    evt.prevent_default();
                                    let next = next_index(selected(), count, key);
                                    selected.set(next);
                                    document::eval(&reveal_script(&tab_id(scope, next)));
                                    let target = mounted.read().get(next).cloned().flatten();
                                    if let Some(target) = target {
                                        spawn(async move {
                                            let _ = target.set_focus(true).await;
                                        });
                                    }
                                }
                            },
                            "{label}"
                        }
                    }
                }
            }
            div { class: "tab-panels", {children} }
        }
    }
}

/// The content for one tab of the enclosing [`Tabs`].
///
/// A panel that is not selected is `inert` and `aria-hidden` from the moment it stops being selected, so while
/// it fades out its controls cannot take focus, clicks or a screen reader's attention.
#[component]
pub fn TabPanel(index: usize, children: Element) -> Element {
    let ctx = use_context::<TabsContext>();
    let active = (ctx.selected)() == index;
    rsx! {
        div {
            id: panel_id(ctx.scope, index),
            class: if active { "tab-panel active" } else { "tab-panel" },
            role: "tabpanel",
            aria_labelledby: tab_id(ctx.scope, index),
            tabindex: if active { Some("0") } else { None },
            aria_hidden: if active { None } else { Some("true") },
            // Present or absent: the browser reads inert="false" as inert.
            inert: if active { None } else { Some("true") },
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::render;

    fn three() -> Element {
        rsx! {
            Tabs { labels: vec!["One".to_string(), "Two".to_string(), "Three".to_string()],
                TabPanel { index: 0, p { "first" } }
                TabPanel { index: 1, p { "second" } }
                TabPanel { index: 2, p { "third" } }
            }
        }
    }

    #[test]
    fn arrow_keys_wrap_and_home_end_jump() {
        assert_eq!(next_index(0, 3, TabKey::Next), 1);
        assert_eq!(next_index(2, 3, TabKey::Next), 0, "wraps forward");
        assert_eq!(next_index(0, 3, TabKey::Previous), 2, "wraps back");
        assert_eq!(next_index(1, 3, TabKey::First), 0);
        assert_eq!(next_index(1, 3, TabKey::Last), 2);
        assert_eq!(next_index(0, 1, TabKey::Next), 0, "a single tab stays put");
    }

    #[test]
    fn key_names_map_to_movements() {
        assert_eq!(tab_key("ArrowRight"), Some(TabKey::Next));
        assert_eq!(tab_key("ArrowLeft"), Some(TabKey::Previous));
        assert_eq!(tab_key("Home"), Some(TabKey::First));
        assert_eq!(tab_key("End"), Some(TabKey::Last));
        assert_eq!(tab_key("a"), None);
    }

    #[test]
    fn has_the_tab_roles_and_one_selected_tab() {
        let html = render(three);
        assert_eq!(html.matches(r#"role="tablist""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"role="tab""#).count(), 3);
        assert_eq!(html.matches(r#"role="tabpanel""#).count(), 3);
        assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1);
        assert_eq!(html.matches(r#"aria-selected="false""#).count(), 2);
    }

    #[test]
    fn only_the_selected_tab_is_in_the_tab_order() {
        let html = render(three);
        assert_eq!(html.matches(r#"tabindex="0""#).count(), 2, "selected tab and active panel: {html}");
        assert_eq!(html.matches(r#"tabindex="-1""#).count(), 2, "the other two tabs");
    }

    #[test]
    fn tabs_and_panels_point_at_each_other() {
        let html = render(three);
        for i in 0..3 {
            let tab = html.split(r#"role="tab""#).nth(i + 1).unwrap();
            let controls = tab.split(r#"aria-controls=""#).nth(1).unwrap().split('"').next().unwrap();
            assert!(html.contains(&format!(r#"id="{controls}""#)), "panel {controls} exists: {html}");
        }
        for i in 0..3 {
            let panel = html.split(r#"role="tabpanel""#).nth(i + 1).unwrap();
            let by = panel.split(r#"aria-labelledby=""#).nth(1).unwrap().split('"').next().unwrap();
            assert!(html.contains(&format!(r#"id="{by}""#)), "tab {by} exists: {html}");
        }
    }

    #[test]
    fn can_start_on_another_tab() {
        fn app() -> Element {
            rsx! {
                Tabs { labels: vec!["A".to_string(), "B".to_string()], initial: 1,
                    TabPanel { index: 0, "a" }
                    TabPanel { index: 1, "b" }
                }
            }
        }
        let html = render(app);
        assert!(html.contains("--tab-index: 1"), "{html}");
        assert_eq!(html.matches(r#"class="tab-panel active""#).count(), 1);
    }

    #[test]
    fn indicator_gets_its_position_variables_and_is_decorative() {
        let html = render(three);
        assert!(html.contains("--tab-count: 3") && html.contains("--tab-index: 0"), "{html}");
        assert!(html.contains(r#"class="tab-indicator""#) && html.contains(r#"aria-hidden="true""#));
    }

    #[test]
    fn two_tab_sets_do_not_share_ids() {
        fn app() -> Element {
            rsx! {
                Tabs { labels: vec!["A".to_string()], TabPanel { index: 0, "a" } }
                Tabs { labels: vec!["B".to_string()], TabPanel { index: 0, "b" } }
            }
        }
        let html = render(app);
        let ids: Vec<&str> = html.split(r#" id=""#).skip(1).map(|s| s.split('"').next().unwrap()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len(), "duplicate ids: {ids:?}");
    }

    /// The opening tags in `html`, in document order (each the text between `<` and `>`).
    fn open_tags(html: &str) -> Vec<&str> {
        html.split('<').skip(1).filter(|t| !t.starts_with('/')).map(|t| t.split('>').next().unwrap()).collect()
    }

    /// The declarations of every rule (at any @media depth) whose selector list contains exactly `selector`.
    fn rules(css: &str, selector: &str) -> Vec<String> {
        let mut plain = String::new();
        let mut rest = css;
        while let Some(at) = rest.find("/*") {
            plain.push_str(&rest[..at]);
            rest = rest[at..].split_once("*/").map_or("", |(_, after)| after);
        }
        plain.push_str(rest);
        let mut found = Vec::new();
        let mut start = 0;
        for (i, c) in plain.char_indices() {
            match c {
                '{' => {
                    let prelude = plain[start..i].trim();
                    if !prelude.starts_with('@') && prelude.split(',').any(|s| s.trim() == selector) {
                        let body = &plain[i + 1..];
                        found.push(body[..body.find('}').unwrap()].to_string());
                    }
                    start = i + 1;
                }
                '}' | ';' => start = i + 1,
                _ => {}
            }
        }
        found
    }

    #[test]
    fn non_selected_panels_are_inert_and_hidden_from_assistive_technology() {
        let html = render(three);
        let tags = open_tags(&html);
        let panels: Vec<&&str> = tags.iter().filter(|t| t.contains(r#"role="tabpanel""#)).collect();
        assert_eq!(panels.len(), 3, "{html}");
        for (i, p) in panels.iter().enumerate() {
            if i == 0 {
                // Present or absent: the browser reads inert="false" as inert, so the selected panel has neither.
                assert!(p.contains(r#"class="tab-panel active""#) && !p.contains("inert") && !p.contains("aria-hidden"), "{p}");
            } else {
                // Inert at once, so a fading-out panel's controls cannot take focus or clicks mid-fade.
                assert!(p.contains(r#"inert="true""#) && p.contains(r#"aria-hidden="true""#), "{p}");
            }
        }
    }

    #[test]
    fn the_tab_list_is_revealed_by_scrolling_only_itself_in_either_direction() {
        let js = reveal_script("tab-4-1");
        assert!(js.contains(r#"getElementById("tab-4-1")"#) && js.contains(".tab-scroll"), "{js}");
        // A delta between the two rects is the same in LTR and RTL; offsetLeft and an absolute scrollLeft are not.
        assert!(js.contains("getBoundingClientRect") && js.contains("scrollLeft +="), "{js}");
        assert!(!js.contains("offsetLeft") && !js.contains("scrollIntoView"), "scrollIntoView would also scroll the page: {js}");
    }

    #[test]
    fn labels_stay_on_one_line_and_the_list_scrolls_inside_itself() {
        let css = crate::styles::COMPONENTS_SRC;
        for sel in [".tabs", ".tab-scroll", ".tab-list", ".tab", ".tab-indicator"] {
            for r in rules(css, sel) {
                assert!(!r.contains("overflow-wrap: anywhere"), "{sel}: labels must not break inside words: {r}");
            }
        }
        assert!(rules(css, ".tab").iter().any(|r| r.contains("white-space: nowrap")));
        let scroll = rules(css, ".tab-scroll").concat();
        for want in ["overflow-x: auto", "scroll-snap-type: x", "scrollbar-width: none"] {
            assert!(scroll.contains(want), "{want}: {scroll}");
        }
        let html = render(three);
        let tags = open_tags(&html);
        let at = tags.iter().position(|t| t.contains(r#"class="tab-scroll""#)).expect("a scroll wrapper");
        assert!(tags[at + 1].contains(r#"role="tablist""#), "the tablist sits right inside it: {html}");
    }

    #[test]
    fn inactive_panels_are_hidden_and_touch_targets_are_big_enough() {
        let css = crate::styles::COMPONENTS_SRC;
        assert!(rules(css, ".tab-panel").iter().any(|r| r.contains("visibility: hidden")));
        assert!(rules(css, ".tab").iter().any(|r| r.contains("min-height: 44px")));
        let rm = css.split("prefers-reduced-motion").skip(1).find(|b| b.contains(".tab-indicator")).expect("reduced-motion covers the indicator");
        assert!(rm.split(".tab-indicator").nth(1).unwrap().split('}').next().unwrap().contains("transition: none"));
    }
}
