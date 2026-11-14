use atelier_ui::prelude::*;
use dioxus::prelude::*;

/// What only this page's demo renders, for the page tests.
pub const MARKER: &str = r#"aria-label="Project files""#;

pub const SNIPPET: &str = r#"let mut selected = use_signal(|| None::<String>);
TreeView {
    label: "Project files",                    // names the tree
    nodes: vec![
        TreeNode::folder("src", "src", vec![
            TreeNode::file("main", "main.rs"),
            TreeNode::folder("ui", "ui", vec![TreeNode::file("button", "button.rs")]),
        ]),
        TreeNode::file("readme", "README.md"),
    ],
    default_expanded: vec!["src".to_string()], // or expanded + onexpandedchange to keep it yourself
    selected: selected(),                      // aria-selected; you keep it
    onselect: move |id: String| selected.set(Some(id)),
    onactivate: move |id: String| println!("open {id}"),   // Enter, Space or a click
}
// Up/Down, Home/End, Right opens or enters, Left closes or climbs, * opens siblings,
// letters jump to a label; one row is in the tab order."#;

/// The demo's files: a small project.
fn files() -> Vec<TreeNode> {
    vec![
        TreeNode::folder("src", "src", vec![
            TreeNode::file("main", "main.rs"),
            TreeNode::file("lib", "lib.rs"),
            TreeNode::folder("ui", "ui", vec![
                TreeNode::file("button", "button.rs"),
                TreeNode::file("card", "card.rs"),
                TreeNode::folder("forms", "forms", vec![TreeNode::file("field", "field.rs"), TreeNode::file("input", "input.rs")]),
            ]),
        ]),
        TreeNode::folder("docs", "docs", vec![TreeNode::file("guide", "guide.md"), TreeNode::file("changelog", "CHANGELOG.md")]),
        TreeNode::folder("tests", "tests", vec![TreeNode::file("smoke", "smoke.rs")]),
        TreeNode::file("cargo", "Cargo.toml"),
        TreeNode::file("readme", "README.md"),
    ]
}

pub fn demo() -> Element {
    rsx! { TreeViewDemo {} }
}

/// A project's files: choose one to select it, and the line under the tree says what was opened last.
#[component]
fn TreeViewDemo() -> Element {
    let mut selected = use_signal(|| None::<String>);
    let mut opened = use_signal(|| "nothing yet".to_string());
    rsx! {
        div { style: "display: grid; gap: var(--space-4); max-width: 28rem;",
            TreeView {
                id: "tree-demo",
                label: "Project files",
                nodes: files(),
                default_expanded: vec!["src".to_string()],
                selected: selected(),
                onselect: move |id: String| selected.set(Some(id)),
                onactivate: move |id: String| opened.set(id),
            }
            p { id: "tree-demo-opened", class: "muted", style: "margin: 0;", aria_live: "polite", "Activated: {opened}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::render_at;

    #[test]
    fn its_page_shows_a_file_tree_with_src_open_like_its_example() {
        let html = render_at("/elements/tree-view");
        assert!(html.contains(r#"<ul id="tree-demo" class="tree-view" role="tree" aria-label="Project files">"#), "{html}");
        assert!(html.contains(r#"id="tree-demo-item-src" class="tree-item" role="treeitem" aria-labelledby="tree-demo-item-src-label" aria-level="1" aria-setsize="5" aria-posinset="1" aria-expanded="true" aria-selected="false" tabindex="0""#), "{html}");
        assert_eq!(html.matches(r#"role="treeitem""#).count(), 8, "five top nodes and src's three children: {html}");
        for text in ["TreeView {", "TreeNode::folder", "TreeNode::file", "default_expanded:", "onselect:", "onactivate:", "selected:"] {
            assert!(super::SNIPPET.contains(text), "the example leaves out {text:?}");
        }
        assert!(crate::snippets::all().contains(&super::SNIPPET));
    }
}
