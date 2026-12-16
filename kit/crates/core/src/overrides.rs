//! Temporary overrides for reviewing an interface: interaction and component states forced on
//! an element, and style overrides tried on an element without editing its source. Tools set
//! them through the inspect interface (`docs/backend.md`, "Reviewing"); an app never does.
//!
//! The core decides what they mean; a backend only calls [`Overrides::effective_style`] where it
//! resolves a node's style, so every backend paints them the same way:
//!
//! - `hover`, `press` and `focus` are the same forced interaction states as the `force` prop a
//!   component sets inside a `<Preview>` (`props::Forced`): a request and the prop are two ways
//!   to set them, joined here and painted by `Style::forced`. Hover and press merge the
//!   element's `hover` and `press` parts (the press part's colours only: a pressed control
//!   stays put); focus merges the `focus` part and draws the focus ring always, as keyboard
//!   focus shows it, without moving real focus. A forced `hover` on an element marked `group`
//!   also paints its descendants' hover parts (`group-hover:`). They work on any element, not
//!   only components.
//! - The component states (`open`, `checked`, `selected`, `highlighted`, `invalid`,
//!   `disabled`) select the style's state parts, as the element's own props would. They change
//!   the look only; to show a component behaving in a state (a menu with its popup open), the
//!   entry renders it so, with `<Preview>` and the component's `forceState`.
//! - A style override is a style object from the style compiler, merged after the element's
//!   `tw` and `style` (or replacing `tw` when `replace` is set).
//!
//! Overrides are keyed by the element's key (its `id` prop, or `n<id>`), so they survive a
//! re-render; the canvas clears them on every hot update.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::style::{Env, Ring, States, Style};
use crate::tree::Tree;
use crate::{NodeId, ROOT};

/// States a tool can force on an element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ForcedStates {
    pub hover: bool,
    pub press: bool,
    /// Keyboard focus with its ring shown.
    pub focus: bool,
    pub open: bool,
    pub checked: bool,
    pub selected: bool,
    pub highlighted: bool,
    pub invalid: bool,
    pub disabled: bool,
}

/// The state names a request may use.
pub const STATE_NAMES: [&str; 9] = ["hover", "press", "focus", "open", "checked", "selected", "highlighted", "invalid", "disabled"];

impl ForcedStates {
    fn slot(&mut self, name: &str) -> Option<&mut bool> {
        Some(match name {
            "hover" | "hovered" => &mut self.hover,
            "press" | "pressed" | "active" => &mut self.press,
            "focus" | "focus-visible" | "focused" => &mut self.focus,
            "open" | "expanded" => &mut self.open,
            "checked" => &mut self.checked,
            "selected" => &mut self.selected,
            "highlighted" => &mut self.highlighted,
            "invalid" => &mut self.invalid,
            "disabled" => &mut self.disabled,
            _ => return None,
        })
    }

    /// Sets one state by name; an unknown name is an error that lists the known ones.
    pub fn set(&mut self, name: &str, on: bool) -> Result<(), String> {
        *self.slot(name).ok_or_else(|| format!("unknown state {name:?}; known: {}", STATE_NAMES.join(", ")))? = on;
        Ok(())
    }

    pub fn any(&self) -> bool {
        *self != ForcedStates::default()
    }

    /// The names of the states that are on.
    pub fn names(&self) -> Vec<&'static str> {
        let on = [self.hover, self.press, self.focus, self.open, self.checked, self.selected, self.highlighted, self.invalid, self.disabled];
        STATE_NAMES.iter().zip(on).filter(|(_, o)| *o).map(|(n, _)| *n).collect()
    }

    /// The component states with these forced on top.
    pub fn apply(&self, s: States) -> States {
        States {
            open: s.open || self.open,
            checked: s.checked || self.checked,
            selected: s.selected || self.selected,
            highlighted: s.highlighted || self.highlighted,
            invalid: s.invalid || self.invalid,
            disabled: s.disabled || self.disabled,
        }
    }
}

/// A style tried on an element.
#[derive(Clone, Debug, PartialEq)]
pub struct StyleOverride {
    pub style: Style,
    /// The style as sent, for listing.
    pub raw: Value,
    /// Replace the element's compiled classes (`tw`) instead of merging after them.
    pub replace: bool,
    /// What the tool calls it (the class string it compiled), for listing.
    pub label: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Override {
    pub states: ForcedStates,
    pub style: Option<StyleOverride>,
}

/// Every override in effect, by element key.
#[derive(Clone, Debug, Default)]
pub struct Overrides {
    entries: BTreeMap<String, Override>,
}

impl Overrides {
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, key: &str) -> Option<&Override> {
        self.entries.get(key)
    }

    /// The style a backend draws for node `id`, and the focus ring to draw always when focus is
    /// forced: its compiled classes, its inline style and any style override, resolved for the
    /// environment and its states (forced ones included), with the forced interaction states
    /// painted by [`Style::forced`]. Those are the node's own `force` prop joined with this
    /// review's requests: two ways to set the same thing. Without overrides this is exactly what
    /// the `force` prop alone gives.
    pub fn effective_style(&self, tree: &Tree, id: NodeId, env: &Env) -> (Style, Option<Ring>) {
        let Some(n) = tree.nodes.get(&id) else { return (Style::default(), None) };
        let p = &n.props;
        let o = self.entries.get(&n.key);
        let so = o.and_then(|o| o.style.as_ref());
        let mut st = Style::default();
        if !so.is_some_and(|s| s.replace)
            && let Some(t) = &p.tw
        {
            st.merge(t)
        }
        if let Some(s) = &p.style {
            st.merge(s)
        }
        if let Some(s) = so {
            st.merge(&s.style)
        }
        let states = o.map(|o| o.states.apply(p.states())).unwrap_or_else(|| p.states());
        let st = st.resolve(env, states);
        let mut f = p.forced();
        if let Some(o) = o {
            f.press |= o.states.press;
            f.focus |= o.states.focus;
            f.hover |= o.states.hover;
        }
        if !self.entries.is_empty() {
            f.hover |= self.group_hovered(tree, id);
        }
        st.forced(f)
    }

    /// Whether an ancestor marked `group` has a forced hover.
    fn group_hovered(&self, tree: &Tree, id: NodeId) -> bool {
        let mut at = tree.nodes.get(&id).map(|n| n.parent).unwrap_or(ROOT);
        while at != ROOT {
            let Some(n) = tree.nodes.get(&at) else { break };
            if self.entries.get(&n.key).is_some_and(|o| o.states.hover) && n.props.tw.as_ref().is_some_and(|t| t.group == Some(true)) {
                return true;
            }
            at = n.parent;
        }
        false
    }

    /// Forces states on or off on the element with this key.
    pub fn force(&mut self, tree: &mut Tree, key: &str, states: &[(String, bool)]) -> Result<(), String> {
        let id = tree.find_key(key).ok_or_else(|| format!("no element {key:?}"))?;
        let e = self.entries.entry(key.to_string()).or_default();
        for (name, on) in states {
            e.states.set(name, *on)?;
        }
        if !e.states.any() && e.style.is_none() {
            self.entries.remove(key);
        }
        touch(tree, id, true);
        Ok(())
    }

    /// Sets (or with `None`, removes) the style override of the element with this key.
    pub fn set_style(&mut self, tree: &mut Tree, key: &str, style: Option<StyleOverride>) -> Result<(), String> {
        let id = tree.find_key(key).ok_or_else(|| format!("no element {key:?}"))?;
        let e = self.entries.entry(key.to_string()).or_default();
        e.style = style;
        if !e.states.any() && e.style.is_none() {
            self.entries.remove(key);
        }
        touch(tree, id, false);
        Ok(())
    }

    /// Removes every override (or those of one element).
    pub fn clear(&mut self, tree: &mut Tree, key: Option<&str>) {
        let keys: Vec<String> = match key {
            Some(k) => vec![k.to_string()],
            None => self.entries.keys().cloned().collect(),
        };
        for k in keys {
            if self.entries.remove(&k).is_some()
                && let Some(id) = tree.find_key(&k)
            {
                touch(tree, id, true);
            }
        }
    }

    /// The overrides in effect, for listing.
    pub fn list(&self) -> Value {
        Value::Array(
            self.entries
                .iter()
                .map(|(k, o)| {
                    let mut v = json!({"id": k, "states": o.states.names()});
                    if let Some(s) = &o.style {
                        v["style"] = s.raw.clone();
                        v["replace"] = json!(s.replace);
                        if let Some(l) = &s.label {
                            v["label"] = json!(l);
                        }
                    }
                    v
                })
                .collect(),
        )
    }
}

/// Marks a node (and its ancestors, and with `deep` its descendants) changed, so a backend that
/// reuses unchanged subtrees builds it again.
pub fn touch(tree: &mut Tree, id: NodeId, deep: bool) {
    tree.rev += 1;
    let rev = tree.rev;
    if deep {
        let mut stack = vec![id];
        while let Some(at) = stack.pop() {
            if let Some(n) = tree.nodes.get_mut(&at) {
                n.ver = rev;
                stack.extend(n.children.iter().copied());
            }
        }
    }
    let mut at = id;
    while at != ROOT {
        let Some(n) = tree.nodes.get_mut(&at) else { break };
        n.ver = rev;
        at = n.parent;
    }
    tree.root_ver = rev;
}
