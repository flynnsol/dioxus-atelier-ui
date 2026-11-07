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
                        },
                        onclick: move |_| selected.set(i),
                        onkeydown: move |evt: KeyboardEvent| {
                            if let Some(key) = tab_key(&evt.key().to_string()) {
                                evt.prevent_default();
                                let next = next_index(selected(), count, key);
                                selected.set(next);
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
            div { class: "tab-panels", {children} }
        }
    }
}

/// The content for one tab of the enclosing [`Tabs`].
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

    #[test]
    fn inactive_panels_are_hidden_and_touch_targets_are_big_enough() {
        let css = crate::styles::COMPONENTS_SRC;
        let panel = css.split(".tab-panel {").nth(1).unwrap().split('}').next().unwrap();
        assert!(panel.contains("visibility: hidden"), "{panel}");
        let tab = css.split(".tab {").nth(1).unwrap().split('}').next().unwrap();
        assert!(tab.contains("min-height: 44px"), "{tab}");
        let rm = css.split("prefers-reduced-motion").skip(1).find(|b| b.contains(".tab-indicator")).expect("reduced-motion covers the indicator");
        assert!(rm.split(".tab-indicator").nth(1).unwrap().split('}').next().unwrap().contains("transition: none"));
    }
}
