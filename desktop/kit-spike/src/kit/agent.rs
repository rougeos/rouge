//! The window's AccessKit tree, kept up to date from Masonry's incremental updates, with
//! author ids attached, and exported as JSON for agents.

use std::collections::{BTreeMap, HashMap};

use accesskit::{Action, Affine, Node, NodeId, Rect, Role, TreeUpdate};
use serde_json::{Value, json};

#[derive(Default)]
pub struct AccessTree {
    nodes: HashMap<NodeId, Node>,
    root: Option<NodeId>,
    focus: Option<NodeId>,
    tree_id: Option<accesskit::TreeId>,
}

const ACTIONS: &[(Action, &str)] = &[
    (Action::Click, "click"),
    (Action::Focus, "focus"),
    (Action::SetValue, "setValue"),
    (Action::ReplaceSelectedText, "replaceSelectedText"),
    (Action::SetTextSelection, "setTextSelection"),
    (Action::ScrollUp, "scrollUp"),
    (Action::ScrollDown, "scrollDown"),
    (Action::ScrollIntoView, "scrollIntoView"),
    (Action::Increment, "increment"),
    (Action::Decrement, "decrement"),
    (Action::Expand, "expand"),
    (Action::Collapse, "collapse"),
];

pub fn action_from_name(name: &str) -> Option<Action> {
    ACTIONS.iter().find(|(_, n)| n.eq_ignore_ascii_case(name)).map(|(a, _)| *a)
}

impl AccessTree {
    /// Merge an update, then make every node carry the author id the app registered for it.
    /// Returns the nodes whose author id had to change, so the same fix can be forwarded to
    /// the AT-SPI adapter (Masonry only re-sends nodes that changed).
    pub fn apply(&mut self, update: &TreeUpdate, ids: &HashMap<NodeId, String>) -> Vec<(NodeId, Node)> {
        for (id, node) in &update.nodes {
            self.nodes.insert(*id, node.clone());
        }
        if let Some(tree) = &update.tree {
            self.root = Some(tree.root);
        }
        self.focus = Some(update.focus);
        self.tree_id = Some(update.tree_id);
        // Prune first: re-sending a node that is no longer reachable makes the AT-SPI
        // adapter (accesskit_consumer) panic on an "updated" node missing from the tree.
        self.prune();
        let mut fixed = Vec::new();
        for (id, node) in self.nodes.iter_mut() {
            let want = ids.get(id).map(String::as_str);
            if node.author_id() != want {
                match want {
                    Some(a) => node.set_author_id(a),
                    None => node.clear_author_id(),
                }
                fixed.push((*id, node.clone()));
            }
        }
        fixed
    }

    /// The whole current tree as one update, for an AT-SPI adapter that has just activated.
    pub fn snapshot(&self) -> Option<TreeUpdate> {
        let root = self.root?;
        Some(TreeUpdate {
            nodes: self.nodes.iter().map(|(k, v)| (*k, v.clone())).collect(),
            tree: Some(accesskit::TreeInfo::new(root)),
            tree_id: self.tree_id?,
            focus: self.focus.unwrap_or(root),
        })
    }

    pub fn focus(&self) -> Option<NodeId> {
        self.focus
    }

    pub fn root(&self) -> Option<NodeId> {
        self.root
    }

    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(&id)
    }

    /// Drop nodes no longer reachable from the root.
    pub fn prune(&mut self) {
        let Some(root) = self.root else { return };
        let mut keep = std::collections::HashSet::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            if keep.insert(id)
                && let Some(n) = self.nodes.get(&id)
            {
                stack.extend(n.children().iter().copied());
            }
        }
        self.nodes.retain(|id, _| keep.contains(id));
    }

    /// The text a person would read for this node: its label, or the text of its descendants.
    pub fn name(&self, id: NodeId) -> Option<String> {
        let n = self.nodes.get(&id)?;
        if let Some(l) = n.label() {
            return Some(l.to_string());
        }
        if n.role() == Role::TextRun {
            return n.value().map(str::to_string);
        }
        if n.role() == Role::Label {
            return n.value().map(str::to_string).or_else(|| self.run_text(id));
        }
        if matches!(n.role(), Role::Button | Role::Link | Role::CheckBox | Role::ListItem) {
            let mut parts = Vec::new();
            for c in n.children() {
                if let Some(t) = self.name(*c) {
                    parts.push(t);
                }
            }
            if !parts.is_empty() {
                return Some(parts.join(" "));
            }
        }
        None
    }

    /// Text of the TextRun descendants (Masonry stores label and editor text there).
    pub fn run_text(&self, id: NodeId) -> Option<String> {
        let n = self.nodes.get(&id)?;
        let mut out = String::new();
        for c in n.children() {
            if let Some(child) = self.nodes.get(c) {
                if child.role() == Role::TextRun {
                    out.push_str(child.value().unwrap_or(""));
                } else if let Some(t) = self.run_text(*c) {
                    out.push_str(&t);
                }
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// JSON for agents. `scale` converts physical-pixel bounds to surface coordinates.
    /// When `compact`, unnamed layout containers are skipped and their children lifted.
    pub fn to_json(&self, scale: f64, compact: bool) -> Value {
        match self.root {
            Some(root) => {
                let mut out = self.node_json(root, Affine::IDENTITY, scale, compact);
                out.pop().unwrap_or(Value::Null)
            }
            None => Value::Null,
        }
    }

    fn node_json(&self, id: NodeId, parent: Affine, scale: f64, compact: bool) -> Vec<Value> {
        let Some(n) = self.nodes.get(&id) else { return vec![] };
        let abs = match n.transform() {
            Some(t) => parent * *t,
            None => parent,
        };
        let mut children = Vec::new();
        for c in n.children() {
            children.extend(self.node_json(*c, abs, scale, compact));
        }
        let role = n.role();
        let name = self.name(id);
        let author = n.author_id();
        let actions: Vec<&str> = ACTIONS
            .iter()
            .filter(|(a, _)| n.supports_action(*a))
            .map(|(_, s)| *s)
            .collect();
        let skippable = compact
            && author.is_none()
            && name.is_none()
            && n.value().is_none()
            && actions.is_empty()
            && matches!(role, Role::GenericContainer | Role::Unknown);
        if skippable {
            return children;
        }
        // Text runs inside text inputs duplicate the value; hide them in compact mode.
        if compact && role == Role::TextRun {
            return vec![];
        }
        let mut o = BTreeMap::new();
        o.insert("node", json!(id.0));
        o.insert("role", serde_json::to_value(role).unwrap_or(Value::Null));
        if let Some(a) = author {
            o.insert("id", json!(a));
        }
        if let Some(t) = name {
            o.insert("name", json!(t));
        }
        if matches!(role, Role::TextInput | Role::MultilineTextInput | Role::SearchInput) {
            let v = n.value().map(str::to_string).or_else(|| self.run_text(id)).unwrap_or_default();
            o.insert("value", json!(v));
        } else if let Some(v) = n.value()
            && role != Role::Label
        {
            o.insert("value", json!(v));
        }
        if let Some(p) = n.placeholder() {
            o.insert("placeholder", json!(p));
        }
        if let Some(v) = n.numeric_value() {
            o.insert("numericValue", json!(v));
        }
        if let Some(t) = n.toggled() {
            o.insert("toggled", json!(format!("{t:?}")));
        }
        if n.is_disabled() {
            o.insert("disabled", json!(true));
        }
        if self.focus == Some(id) {
            o.insert("focused", json!(true));
        }
        if let Some(b) = n.bounds() {
            let r: Rect = abs.transform_rect_bbox(b);
            o.insert(
                "bounds",
                json!([
                    (r.x0 / scale).round(),
                    (r.y0 / scale).round(),
                    ((r.x1 - r.x0) / scale).round(),
                    ((r.y1 - r.y0) / scale).round()
                ]),
            );
        }
        if !actions.is_empty() {
            o.insert("actions", json!(actions));
        }
        if !children.is_empty() {
            o.insert("children", Value::Array(children));
        }
        vec![serde_json::to_value(o).unwrap()]
    }
}
