use super::data_table::id_part;
use super::dropdown_menu::{focus_script, menu_type_ahead, typeahead_buffer};
use super::select::now_ms;
use dioxus::prelude::*;
use std::collections::HashSet;

/// The decorative icon before a [`TreeNode`]'s label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeIcon {
    /// A folder, drawn open while its node is expanded.
    Folder,
    /// A page with a folded corner.
    File,
}

/// One node of a [`TreeView`]: a unique `id`, the `label` people read and type to, its `children` (a node with any is
/// a parent that expands) and an optional decorative `icon`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    /// Unique in the whole tree; handed to `onactivate`, `onselect` and the expanded set.
    pub id: String,
    /// The visible name.
    pub label: String,
    /// The nodes under this one.
    pub children: Vec<TreeNode>,
    /// A folder or file icon before the label, hidden from screen readers.
    pub icon: Option<TreeIcon>,
}

impl TreeNode {
    /// A node with no children and no icon.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), children: Vec::new(), icon: None }
    }

    /// A folder: a parent with the folder icon.
    pub fn folder(id: impl Into<String>, label: impl Into<String>, children: Vec<TreeNode>) -> Self {
        Self::new(id, label).children(children).icon(TreeIcon::Folder)
    }

    /// A file: a leaf with the file icon.
    pub fn file(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(id, label).icon(TreeIcon::File)
    }

    /// Sets the children.
    pub fn children(mut self, children: Vec<TreeNode>) -> Self {
        self.children = children;
        self
    }

    /// Sets the icon.
    pub fn icon(mut self, icon: TreeIcon) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// One visible row of a tree, in reading order, with the position its ARIA attributes report. Counted from the data,
/// never from the order the rows were mounted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRow {
    /// The node's id.
    pub id: String,
    /// The node's label.
    pub label: String,
    /// Its icon.
    pub icon: Option<TreeIcon>,
    /// `aria-level`: 1 for the top nodes.
    pub level: usize,
    /// `aria-setsize`: how many siblings it has, itself included.
    pub setsize: usize,
    /// `aria-posinset`: its place among them, from 1.
    pub posinset: usize,
    /// The row of its parent, if it has one.
    pub parent: Option<usize>,
    /// Whether it has children (and so `aria-expanded`).
    pub has_children: bool,
    /// Whether its children are shown.
    pub expanded: bool,
}

/// The rows a reader can see, top to bottom: every top node, and the children of every expanded parent whose own
/// parents are expanded. Ids in `expanded` that are not parents, or are hidden under a collapsed one, change nothing.
pub fn tree_rows(nodes: &[TreeNode], expanded: &HashSet<String>) -> Vec<TreeRow> {
    fn walk(nodes: &[TreeNode], level: usize, parent: Option<usize>, expanded: &HashSet<String>, out: &mut Vec<TreeRow>) {
        for (i, node) in nodes.iter().enumerate() {
            let at = out.len();
            let has_children = !node.children.is_empty();
            let open = has_children && expanded.contains(&node.id);
            out.push(TreeRow {
                id: node.id.clone(),
                label: node.label.clone(),
                icon: node.icon,
                level,
                setsize: nodes.len(),
                posinset: i + 1,
                parent,
                has_children,
                expanded: open,
            });
            if open {
                walk(&node.children, level + 1, Some(at), expanded, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(nodes, 1, None, expanded, &mut out);
    out
}

/// Whether every node in the tree has its own id (a [`TreeView`] needs it: ids name the rows and the expanded set).
pub fn tree_ids_unique(nodes: &[TreeNode]) -> bool {
    fn walk<'a>(nodes: &'a [TreeNode], seen: &mut HashSet<&'a str>) -> bool {
        nodes.iter().all(|n| seen.insert(n.id.as_str()) && walk(&n.children, seen))
    }
    walk(nodes, &mut HashSet::new())
}

/// A key a [`TreeView`] answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeKey {
    /// Down: the next visible row.
    Next,
    /// Up: the row above.
    Previous,
    /// Home: the first row.
    First,
    /// End: the last visible row.
    Last,
    /// Right (Left right to left): open a closed parent, or go to the first child of an open one.
    Expand,
    /// Left (Right right to left): close an open parent, or go to the parent.
    Collapse,
    /// `*`: open every closed parent beside the focused row.
    ExpandSiblings,
    /// Enter or Space: activate the row (and select it, when the tree selects).
    Activate,
}

/// The [`TreeKey`] for a `KeyboardEvent.key`, with the arrows mirrored right to left.
pub fn tree_key(key: &str, rtl: bool) -> Option<TreeKey> {
    match key {
        "ArrowDown" => Some(TreeKey::Next),
        "ArrowUp" => Some(TreeKey::Previous),
        "Home" => Some(TreeKey::First),
        "End" => Some(TreeKey::Last),
        "ArrowRight" => Some(if rtl { TreeKey::Collapse } else { TreeKey::Expand }),
        "ArrowLeft" => Some(if rtl { TreeKey::Expand } else { TreeKey::Collapse }),
        "*" => Some(TreeKey::ExpandSiblings),
        "Enter" | " " => Some(TreeKey::Activate),
        _ => None,
    }
}

/// What a key does to a tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeAction {
    /// Move focus to this row.
    Focus(usize),
    /// Open these parents.
    Expand(Vec<String>),
    /// Close this parent.
    Collapse(String),
    /// Activate this row.
    Activate(usize),
    /// Nothing (at an end, or a key with nothing to do).
    Stay,
}

/// What `key` does with focus on row `at` of `rows`, following the WAI-ARIA tree pattern. Up and Down stop at the
/// ends rather than wrap.
pub fn tree_step(rows: &[TreeRow], at: usize, key: TreeKey) -> TreeAction {
    let Some(last) = rows.len().checked_sub(1) else { return TreeAction::Stay };
    let at = at.min(last);
    let row = &rows[at];
    match key {
        TreeKey::Next if at < last => TreeAction::Focus(at + 1),
        TreeKey::Previous if at > 0 => TreeAction::Focus(at - 1),
        TreeKey::First => TreeAction::Focus(0),
        TreeKey::Last => TreeAction::Focus(last),
        TreeKey::Expand if row.has_children && !row.expanded => TreeAction::Expand(vec![row.id.clone()]),
        // An open parent's first child is the next row.
        TreeKey::Expand if row.expanded => TreeAction::Focus(at + 1),
        TreeKey::Collapse if row.expanded => TreeAction::Collapse(row.id.clone()),
        TreeKey::Collapse => row.parent.map_or(TreeAction::Stay, TreeAction::Focus),
        TreeKey::ExpandSiblings => {
            let closed: Vec<String> = rows.iter().filter(|r| r.parent == row.parent && r.has_children && !r.expanded).map(|r| r.id.clone()).collect();
            if closed.is_empty() { TreeAction::Stay } else { TreeAction::Expand(closed) }
        }
        TreeKey::Activate => TreeAction::Activate(at),
        _ => TreeAction::Stay,
    }
}

/// The row in the tab order: the focused one while it is visible, else the selected one, else the first.
pub fn tree_tab_stop(rows: &[TreeRow], focused: Option<&str>, selected: Option<&str>) -> usize {
    let find = |id: Option<&str>| id.and_then(|id| rows.iter().position(|r| r.id == id));
    find(focused).or_else(|| find(selected)).unwrap_or(0)
}

/// `open` with `ids` added (`add`) or removed, keeping its order and adding no duplicates.
pub fn tree_expanded(open: &[String], ids: &[String], add: bool) -> Vec<String> {
    let mut next: Vec<String> = open.iter().filter(|id| add || !ids.contains(id)).cloned().collect();
    if add {
        for id in ids {
            if !next.contains(id) {
                next.push(id.clone());
            }
        }
    }
    next
}

/// Whether the element `id` is laid out right to left, so the arrows mirror. Off the browser, never.
pub(crate) fn is_rtl(id: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let window = web_sys::window();
        let element = window.as_ref().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id));
        if let (Some(window), Some(element)) = (window, element) {
            if let Ok(Some(style)) = window.get_computed_style(&element) {
                return style.get_property_value("direction").is_ok_and(|d| d == "rtl");
            }
        }
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = id;
        false
    }
}

/// The icon's SVG: a folder (open while expanded) or a page with a folded corner. Decorative.
fn icon_svg(icon: TreeIcon, open: bool) -> Element {
    let path = match (icon, open) {
        (TreeIcon::Folder, false) => "M2 4.5h4.5l1.5 2H14v6.5H2z",
        (TreeIcon::Folder, true) => "M2 4.5h4.5l1.5 2H13v1.5H4.5L2.5 13zM2.5 13l2-5h10.5l-2 5z",
        (TreeIcon::File, _) => "M4 2h5l3 3v9H4zM9 2v3h3",
    };
    rsx! {
        svg { class: "tree-icon", "data-icon": if icon == TreeIcon::Folder { "folder" } else { "file" }, view_box: "0 0 16 16", "aria-hidden": "true", "focusable": "false",
            path { d: path, fill: "none", stroke: "currentColor", stroke_width: "1.25", stroke_linejoin: "round" }
        }
    }
}

/// A tree of nodes that expand and collapse, such as a file tree, following the WAI-ARIA tree pattern:
/// `TreeView { label: "Files", nodes: vec![TreeNode::folder("src", "src", vec![TreeNode::file("main", "main.rs")])] }`.
///
/// A `role="tree"` named by `label`; each node a `treeitem` with `aria-level`, `aria-setsize` and `aria-posinset`
/// counted from `nodes` (never from mount order), and `aria-expanded` on parents, whose children sit in a
/// `role="group"`. One row is in the tab order (roving tabindex). Up and Down move between visible rows, Home and End
/// to the ends; Right opens a parent or goes to its first child, Left closes it or goes to the parent (mirrored right
/// to left); `*` opens every parent beside the focused row; typing letters moves to the next row whose label starts
/// with them. Enter, Space or a click activates a row (`onactivate`) and toggles a parent. With `onselect` the tree
/// selects one row (`aria-selected`), shown from `selected`, which you keep. Expanded parents are kept by the tree,
/// starting from `default_expanded`, unless you pass `expanded` (then it shows only that and reports changes to
/// `onexpandedchange`). Rows are 44px; labels wrap and the indent stops growing after eight levels, so it never
/// scrolls sideways. Icons are decorative.
#[component]
pub fn TreeView(
    nodes: Vec<TreeNode>,
    #[props(into)] label: String,
    #[props(default)] default_expanded: Vec<String>,
    #[props(default)] expanded: Option<Vec<String>>,
    #[props(default)] onexpandedchange: Option<EventHandler<Vec<String>>>,
    #[props(into, default)] selected: Option<String>,
    #[props(default)] onselect: Option<EventHandler<String>>,
    #[props(default)] onactivate: Option<EventHandler<String>>,
    #[props(into, default)] id: Option<String>,
) -> Element {
    debug_assert!(tree_ids_unique(&nodes), "TreeView node ids must be unique");
    let tree_id = id.unwrap_or_else(|| format!("tree-{}", dioxus::core::current_scope_id().0));
    let mut own = use_signal(|| default_expanded.clone());
    let controlled = expanded.is_some();
    let open: Vec<String> = expanded.unwrap_or_else(|| own.cloned());
    let rows = tree_rows(&nodes, &open.iter().cloned().collect());
    let mut focused = use_signal(|| None::<String>);
    let mut typed = use_signal(|| (String::new(), f64::NEG_INFINITY));
    let stop = tree_tab_stop(&rows, focused().as_deref(), selected.as_deref());
    let item_id = {
        let tree_id = tree_id.clone();
        move |id: &str| format!("{tree_id}-item-{}", id_part(id))
    };

    let act = {
        let (rows, open, item_id) = (rows.clone(), open.clone(), item_id.clone());
        use_callback(move |action: TreeAction| {
            let mut change = |next: Vec<String>| {
                if !controlled {
                    own.set(next.clone());
                }
                if let Some(h) = onexpandedchange {
                    h.call(next);
                }
            };
            match action {
                TreeAction::Focus(i) => {
                    if let Some(row) = rows.get(i) {
                        focused.set(Some(row.id.clone()));
                        document::eval(&focus_script(&item_id(&row.id)));
                    }
                }
                TreeAction::Expand(ids) => change(tree_expanded(&open, &ids, true)),
                TreeAction::Collapse(id) => change(tree_expanded(&open, &[id], false)),
                TreeAction::Activate(i) => {
                    let Some(row) = rows.get(i) else { return };
                    if let Some(h) = onselect {
                        h.call(row.id.clone());
                    }
                    if let Some(h) = onactivate {
                        h.call(row.id.clone());
                    }
                    if row.has_children {
                        change(tree_expanded(&open, std::slice::from_ref(&row.id), !row.expanded));
                    }
                }
                TreeAction::Stay => {}
            }
        })
    };

    let onkeydown = {
        let (rows, root_id, selected) = (rows.clone(), tree_id.clone(), selected.clone());
        move |e: KeyboardEvent| {
            let m = e.modifiers();
            if m.ctrl() || m.meta() || m.alt() || rows.is_empty() {
                return;
            }
            let at = tree_tab_stop(&rows, focused.peek().as_deref(), selected.as_deref());
            let key = e.key().to_string();
            if let Some(k) = tree_key(&key, is_rtl(&root_id)) {
                e.prevent_default();
                act.call(tree_step(&rows, at, k));
            } else if key.chars().count() == 1 {
                let now = now_ms();
                let (so_far, then) = typed.peek().clone();
                let buffer = typeahead_buffer(&so_far, then, now, &key);
                typed.set((buffer.clone(), now));
                let labels: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
                if let Some(i) = menu_type_ahead(&labels, &vec![false; labels.len()], Some(at), &buffer) {
                    e.prevent_default();
                    act.call(TreeAction::Focus(i));
                }
            }
        }
    };

    let selectable = onselect.is_some();
    let ctx = Items { rows: &rows, stop, selected: selected.as_deref(), selectable, item_id: &item_id, act, focused };
    rsx! {
        ul { id: "{tree_id}", class: "tree-view", role: "tree", aria_label: "{label}", onkeydown,
            {ctx.items(None)}
        }
    }
}

/// What every row of one render needs, for [`Items::items`].
struct Items<'a, F: Fn(&str) -> String> {
    rows: &'a [TreeRow],
    stop: usize,
    selected: Option<&'a str>,
    selectable: bool,
    item_id: &'a F,
    act: Callback<TreeAction>,
    focused: Signal<Option<String>>,
}

impl<F: Fn(&str) -> String> Items<'_, F> {
    /// The items whose parent is the row `parent` (the top level for `None`), each with its open group.
    fn items(&self, parent: Option<usize>) -> Element {
        let act = self.act;
        let mut focused = self.focused;
        rsx! {
            for (k, row) in self.rows.iter().enumerate().filter(|(_, r)| r.parent == parent) {
                li {
                    key: "{row.id}",
                    id: (self.item_id)(&row.id),
                    class: "tree-item",
                    role: "treeitem",
                    // Named by its own label only, not by the text of the open group inside it.
                    aria_labelledby: "{(self.item_id)(&row.id)}-label",
                    aria_level: "{row.level}",
                    aria_setsize: "{row.setsize}",
                    aria_posinset: "{row.posinset}",
                    aria_expanded: row.has_children.then(|| row.expanded.to_string()),
                    aria_selected: self.selectable.then(|| (self.selected == Some(row.id.as_str())).to_string()),
                    tabindex: if k == self.stop { "0" } else { "-1" },
                    onfocus: {
                        let id = row.id.clone();
                        move |e: FocusEvent| {
                            e.stop_propagation();
                            focused.set(Some(id.clone()));
                        }
                    },
                    div {
                        class: "tree-row",
                        style: "--tree-depth: {row.level - 1};",
                        onclick: move |_| {
                            act.call(TreeAction::Focus(k));
                            act.call(TreeAction::Activate(k));
                        },
                        span { class: "tree-chevron", "data-open": if row.has_children { Some(row.expanded.to_string()) } else { None }, aria_hidden: "true" }
                        if let Some(icon) = row.icon {
                            {icon_svg(icon, row.expanded)}
                        }
                        span { id: "{(self.item_id)(&row.id)}-label", class: "tree-label", "{row.label}" }
                    }
                    if row.expanded {
                        ul { class: "tree-group", role: "group", {self.items(Some(k))} }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::render;
    use crate::styles::css;

    /// src/ (main.rs, ui/ (button.rs, card.rs)), docs/ (guide.md), README.md
    fn files() -> Vec<TreeNode> {
        vec![
            TreeNode::folder("src", "src", vec![
                TreeNode::file("main", "main.rs"),
                TreeNode::folder("ui", "ui", vec![TreeNode::file("button", "button.rs"), TreeNode::file("card", "card.rs")]),
            ]),
            TreeNode::folder("docs", "docs", vec![TreeNode::file("guide", "guide.md")]),
            TreeNode::file("readme", "README.md"),
        ]
    }

    fn open(ids: &[&str]) -> HashSet<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }

    fn ids(rows: &[TreeRow]) -> Vec<&str> {
        rows.iter().map(|r| r.id.as_str()).collect()
    }

    #[test]
    fn collapsed_only_the_top_nodes_show_counted_from_the_data() {
        let rows = tree_rows(&files(), &open(&[]));
        assert_eq!(ids(&rows), ["src", "docs", "readme"]);
        assert_eq!(rows.iter().map(|r| (r.level, r.posinset, r.setsize)).collect::<Vec<_>>(), [(1, 1, 3), (1, 2, 3), (1, 3, 3)]);
        assert_eq!(rows.iter().map(|r| (r.has_children, r.expanded, r.parent)).collect::<Vec<_>>(), [(true, false, None), (true, false, None), (false, false, None)]);
    }

    #[test]
    fn expanded_parents_show_their_children_in_reading_order() {
        let rows = tree_rows(&files(), &open(&["src", "ui", "docs"]));
        assert_eq!(ids(&rows), ["src", "main", "ui", "button", "card", "docs", "guide", "readme"]);
        let ui = &rows[2];
        assert_eq!((ui.level, ui.posinset, ui.setsize, ui.parent, ui.expanded), (2, 2, 2, Some(0), true));
        let card = &rows[4];
        assert_eq!((card.level, card.posinset, card.setsize, card.parent), (3, 2, 2, Some(2)));
        assert_eq!(rows[6].parent, Some(5), "guide's parent is the docs row");
    }

    #[test]
    fn a_child_open_under_a_closed_parent_stays_hidden_and_leaves_or_unknown_ids_change_nothing() {
        assert_eq!(ids(&tree_rows(&files(), &open(&["ui"]))), ["src", "docs", "readme"]);
        let rows = tree_rows(&files(), &open(&["readme", "nope", "src"]));
        assert_eq!(ids(&rows), ["src", "main", "ui", "docs", "readme"]);
        assert!(!rows[4].expanded, "a leaf is never expanded");
        assert!(tree_rows(&[], &open(&["src"])).is_empty());
    }

    #[test]
    fn a_deep_tree_counts_every_level() {
        let mut node = TreeNode::new("d12", "leaf");
        for depth in (0..12).rev() {
            node = TreeNode::new(format!("d{depth}"), format!("level {depth}")).children(vec![node]);
        }
        let all: HashSet<String> = (0..13).map(|d| format!("d{d}")).collect();
        let rows = tree_rows(&[node], &all);
        assert_eq!(rows.len(), 13);
        assert_eq!(rows.last().map(|r| (r.level, r.parent)), Some((13, Some(11))));
        assert!(rows.iter().all(|r| r.setsize == 1 && r.posinset == 1));
    }

    #[test]
    fn ids_must_be_unique_across_the_whole_tree() {
        assert!(tree_ids_unique(&files()));
        assert!(tree_ids_unique(&[]));
        let twice = vec![TreeNode::folder("a", "A", vec![TreeNode::file("b", "B")]), TreeNode::file("b", "B again")];
        assert!(!tree_ids_unique(&twice));
        assert!(!tree_ids_unique(&[TreeNode::folder("a", "A", vec![TreeNode::file("a", "A")])]), "a child may not share its parent's id");
    }

    #[test]
    fn keys_map_to_the_tree_pattern_and_mirror_right_to_left() {
        assert_eq!(tree_key("ArrowDown", false), Some(TreeKey::Next));
        assert_eq!(tree_key("ArrowUp", false), Some(TreeKey::Previous));
        assert_eq!(tree_key("Home", false), Some(TreeKey::First));
        assert_eq!(tree_key("End", false), Some(TreeKey::Last));
        assert_eq!(tree_key("ArrowRight", false), Some(TreeKey::Expand));
        assert_eq!(tree_key("ArrowLeft", false), Some(TreeKey::Collapse));
        assert_eq!(tree_key("ArrowRight", true), Some(TreeKey::Collapse));
        assert_eq!(tree_key("ArrowLeft", true), Some(TreeKey::Expand));
        assert_eq!(tree_key("*", false), Some(TreeKey::ExpandSiblings));
        assert_eq!(tree_key("Enter", false), Some(TreeKey::Activate));
        assert_eq!(tree_key(" ", false), Some(TreeKey::Activate));
        assert_eq!(tree_key("a", false), None, "letters are type-ahead");
        assert_eq!(tree_key("Tab", false), None);
    }

    #[test]
    fn up_down_home_and_end_move_between_visible_rows_and_stop_at_the_ends() {
        let rows = tree_rows(&files(), &open(&["src"]));   // src main ui docs readme
        assert_eq!(tree_step(&rows, 0, TreeKey::Next), TreeAction::Focus(1));
        assert_eq!(tree_step(&rows, 4, TreeKey::Next), TreeAction::Stay);
        assert_eq!(tree_step(&rows, 0, TreeKey::Previous), TreeAction::Stay);
        assert_eq!(tree_step(&rows, 3, TreeKey::Previous), TreeAction::Focus(2));
        assert_eq!(tree_step(&rows, 3, TreeKey::First), TreeAction::Focus(0));
        assert_eq!(tree_step(&rows, 0, TreeKey::Last), TreeAction::Focus(4));
        assert_eq!(tree_step(&rows, 99, TreeKey::Previous), TreeAction::Focus(3), "an out-of-range row is the last");
        assert_eq!(tree_step(&[], 0, TreeKey::Next), TreeAction::Stay);
    }

    #[test]
    fn right_opens_or_enters_and_left_closes_or_climbs() {
        let rows = tree_rows(&files(), &open(&["src"]));   // src main ui docs readme
        assert_eq!(tree_step(&rows, 2, TreeKey::Expand), TreeAction::Expand(vec!["ui".into()]), "a closed parent opens");
        assert_eq!(tree_step(&rows, 0, TreeKey::Expand), TreeAction::Focus(1), "an open parent goes to its first child");
        assert_eq!(tree_step(&rows, 1, TreeKey::Expand), TreeAction::Stay, "a leaf does nothing");
        assert_eq!(tree_step(&rows, 0, TreeKey::Collapse), TreeAction::Collapse("src".into()), "an open parent closes");
        assert_eq!(tree_step(&rows, 2, TreeKey::Collapse), TreeAction::Focus(0), "a closed one goes to its parent");
        assert_eq!(tree_step(&rows, 1, TreeKey::Collapse), TreeAction::Focus(0), "a leaf goes to its parent");
        assert_eq!(tree_step(&rows, 3, TreeKey::Collapse), TreeAction::Stay, "a closed top node stays");
        assert_eq!(tree_step(&rows, 4, TreeKey::Activate), TreeAction::Activate(4));
    }

    #[test]
    fn star_opens_every_closed_parent_beside_the_focused_row() {
        let rows = tree_rows(&files(), &open(&[]));
        assert_eq!(tree_step(&rows, 2, TreeKey::ExpandSiblings), TreeAction::Expand(vec!["src".into(), "docs".into()]));
        let rows = tree_rows(&files(), &open(&["src"]));
        assert_eq!(tree_step(&rows, 0, TreeKey::ExpandSiblings), TreeAction::Expand(vec!["docs".into()]), "src is open already");
        assert_eq!(tree_step(&rows, 1, TreeKey::ExpandSiblings), TreeAction::Expand(vec!["ui".into()]), "only siblings, not the top");
        let rows = tree_rows(&files(), &open(&["src", "docs"]));
        assert_eq!(tree_step(&rows, 0, TreeKey::ExpandSiblings), TreeAction::Stay);
    }

    #[test]
    fn the_tab_stop_is_the_focused_row_else_the_selected_one_else_the_first() {
        let rows = tree_rows(&files(), &open(&["src"]));
        assert_eq!(tree_tab_stop(&rows, Some("ui"), Some("docs")), 2);
        assert_eq!(tree_tab_stop(&rows, Some("button"), Some("docs")), 3, "a hidden focused row gives way to the selected one");
        assert_eq!(tree_tab_stop(&rows, None, Some("card")), 0);
        assert_eq!(tree_tab_stop(&[], None, None), 0);
    }

    #[test]
    fn the_expanded_set_adds_without_duplicates_and_removes() {
        let set = vec!["src".to_string()];
        assert_eq!(tree_expanded(&set, &["docs".into(), "src".into()], true), ["src", "docs"]);
        assert_eq!(tree_expanded(&set, &["src".into()], false), Vec::<String>::new());
        assert_eq!(tree_expanded(&set, &["nope".into()], false), ["src"]);
    }

    #[test]
    fn typeahead_reuses_the_menus_search_on_visible_labels() {
        let rows = tree_rows(&files(), &open(&["src"]));
        let labels: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
        let none = vec![false; labels.len()];
        assert_eq!(menu_type_ahead(&labels, &none, Some(0), "d"), Some(3));
        assert_eq!(menu_type_ahead(&labels, &none, Some(3), "r"), Some(4), "case aside");
        assert_eq!(menu_type_ahead(&labels, &none, Some(0), "ma"), Some(1));
        assert_eq!(menu_type_ahead(&labels, &none, Some(0), "zz"), None);
    }

    #[test]
    fn it_renders_a_named_tree_of_items_with_their_levels_and_a_roving_tab_stop() {
        fn app() -> Element {
            rsx! { TreeView { id: "files", label: "Project files", nodes: files(), default_expanded: vec!["src".to_string()] } }
        }
        let html = render(app);
        assert!(html.contains(r#"<ul id="files" class="tree-view" role="tree" aria-label="Project files">"#), "{html}");
        assert!(html.contains(r#"<li id="files-item-src" class="tree-item" role="treeitem" aria-labelledby="files-item-src-label" aria-level="1" aria-setsize="3" aria-posinset="1" aria-expanded="true" tabindex="0">"#), "{html}");
        assert!(html.contains(r#"<li id="files-item-ui" class="tree-item" role="treeitem" aria-labelledby="files-item-ui-label" aria-level="2" aria-setsize="2" aria-posinset="2" aria-expanded="false" tabindex="-1">"#), "{html}");
        assert!(html.contains(r#"<li id="files-item-readme" class="tree-item" role="treeitem" aria-labelledby="files-item-readme-label" aria-level="1" aria-setsize="3" aria-posinset="3" tabindex="-1">"#), "a leaf has no aria-expanded: {html}");
        assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "one tab stop: {html}");
        assert_eq!(html.matches(r#"role="group""#).count(), 1, "only the open parent's group: {html}");
        assert!(html.contains(r#"<ul class="tree-group" role="group"><li id="files-item-main""#), "{html}");
        assert!(!html.contains("files-item-button"), "a closed parent's children are not rendered: {html}");
        assert!(!html.contains("aria-selected"), "no selection without onselect: {html}");
        assert!(html.contains(r#"<span id="files-item-main-label" class="tree-label">main.rs</span>"#), "{html}");
        assert!(html.contains(r#"data-icon="folder""#) && html.contains(r#"data-icon="file""#) && html.contains(r#"aria-hidden="true" focusable="false""#), "{html}");
        assert!(html.contains(r#"style="--tree-depth: 1;""#), "{html}");
    }

    #[test]
    fn with_onselect_every_item_says_whether_it_is_selected_and_the_selected_one_takes_the_tab_stop() {
        fn app() -> Element {
            rsx! { TreeView { id: "pick", label: "Pick", nodes: files(), expanded: vec!["src".to_string()], selected: "ui", onselect: move |_| {} } }
        }
        let html = render(app);
        assert_eq!(html.matches(r#"aria-selected="true""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"aria-selected="false""#).count(), 4, "{html}");
        assert!(html.contains(r#"id="pick-item-ui" class="tree-item" role="treeitem" aria-labelledby="pick-item-ui-label" aria-level="2" aria-setsize="2" aria-posinset="2" aria-expanded="false" aria-selected="true" tabindex="0""#), "{html}");
    }

    #[test]
    fn it_is_drawn_from_tokens_with_44px_rows_and_an_indent_that_stops_growing() {
        css::assert_tokens_only("TreeView", &OWN_LENGTHS);
        let s = css::section("TreeView");
        assert!(s.contains("min-height: 44px"), "{s}");
        assert!(s.contains("min(var(--tree-depth), 8)"), "{s}");
        assert!(s.contains(".tree-item:focus-visible > .tree-row"), "{s}");
        assert!(s.contains(r#".tree-item[aria-selected="true"] > .tree-row"#), "{s}");
        // The selected edge is on the start side in either direction: a logical border, not a physical inset shadow.
        assert!(s.contains("border-inline-start: 2px solid var(--color-accent-text)") && !s.contains("box-shadow: inset"), "{s}");
        assert!(s.contains("overflow-wrap: anywhere"), "{s}");
    }

    /// The lengths the tree writes itself, each with its reason.
    const OWN_LENGTHS: [&str; 3] = [
        "25%",  // centres the chevron's turned corner in its box
        "2px",  // the focus ring, the chevron's strokes and the selected row's edge
        "44px", // the rows' touch target
    ];
}
