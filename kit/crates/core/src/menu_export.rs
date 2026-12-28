//! A window's menus in the form that the desktop reads (T741; the design is
//! docs/proposals/app-commands-on-the-desktop.md): the items of `com.canonical.dbusmenu`, from what the
//! window published ([`crate::protocol::Op::Commands`]), and what has changed as it publishes again.
//!
//! Nothing here knows of the bus, or of who asks. An item's number is the one that its window gave it,
//! which it keeps while the window is there, and which no other window of the app has
//! (docs/commands.md).

use std::collections::BTreeMap;

use serde_json::Value;

/// The number of what holds the menus of the bar, in the interface.
pub const BAR: i32 = 0;

/// What an item says of itself, by the interface's names. What is not said has the interface's own
/// value: it can be chosen, it is shown, it has no mark.
pub type Says = BTreeMap<&'static str, Said>;

#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    Text(String),
    Is(bool),
    Number(i32),
    /// A shortcut's strokes, each its modifiers and then its key.
    Strokes(Vec<Vec<String>>),
}

/// A menu, a line between items, or an item that can be chosen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub id: i32,
    pub says: Says,
    pub items: Vec<Item>,
}

impl Item {
    /// The menus of a published document (`CommandsDocument` of `@rouge-kit/commands`), in [`BAR`].
    pub fn read(doc: &Value) -> Item {
        // (Whose keys the app takes: docs/commands.md, `Mod`.)
        let of_mod = if doc["platform"] == "mac" { "Super" } else { "Control" };
        Item { id: BAR, says: menu_says(None), items: items(&doc["menus"], of_mod) }
    }

    /// Whether it is an item that can be chosen, now or at another time.
    pub fn is_command(&self) -> bool {
        !self.says.contains_key("type") && !self.says.contains_key("children-display")
    }

    /// The item with this number, itself or in it.
    pub fn find(&self, id: i32) -> Option<&Item> {
        if self.id == id { Some(self) } else { self.items.iter().find_map(|item| item.find(id)) }
    }
}

fn items(of: &Value, of_mod: &str) -> Vec<Item> {
    of.as_array().into_iter().flatten().filter_map(|of| item(of, of_mod)).collect()
}

fn item(of: &Value, of_mod: &str) -> Option<Item> {
    let id = of["number"].as_i64().and_then(|n| i32::try_from(n).ok()).filter(|n| *n > BAR)?;
    let title = of["title"].as_str().map(label);
    let says = match of["kind"].as_str() {
        Some("separator") => return Some(Item { id, says: Says::from([("type", Said::Text("separator".into()))]), items: Vec::new() }),
        // (A menu of the bar has no kind.)
        None | Some("submenu") => return Some(Item { id, says: menu_says(title), items: items(&of["items"], of_mod) }),
        Some(_) => {
            let mut says = Says::new();
            says.extend(title.map(|title| ("label", Said::Text(title))));
            if of["isEnabled"] == false {
                says.insert("enabled", Said::Is(false));
            }
            if let Some(is_checked) = of["isChecked"].as_bool() {
                says.insert("toggle-type", Said::Text("checkmark".into()));
                says.insert("toggle-state", Said::Number(is_checked.into()));
            }
            if let Some(shortcut) = of["shortcut"].as_str() {
                says.insert("shortcut", Said::Strokes(strokes(shortcut, of_mod)));
            }
            says
        }
    };
    Some(Item { id, says, items: Vec::new() })
}

fn menu_says(title: Option<String>) -> Says {
    let mut says = Says::from([("children-display", Said::Text("submenu".into()))]);
    says.extend(title.map(|title| ("label", Said::Text(title))));
    says
}

/// In a label one `_` stands before the letter that chooses the item, and two are one that is shown.
fn label(title: &str) -> String {
    title.replace('_', "__")
}

/// `Shift+Mod+K` in the interface's words: `Shift`, `Super`, `K`.
fn strokes(shortcut: &str, of_mod: &str) -> Vec<Vec<String>> {
    let keys = |stroke: &str| {
        let (modifiers, key) = match stroke.strip_suffix("++") {
            Some(modifiers) => (modifiers, "+"),
            None => stroke.rsplit_once('+').filter(|(_, key)| !key.is_empty()).unwrap_or(("", stroke)),
        };
        let named = |modifier| match modifier {
            "Mod" => of_mod,
            "Ctrl" => "Control",
            "Meta" => "Super",
            other => other,
        };
        // (As Qt writes these two, so that whoever reads Qt's menus reads ours.)
        let key = match key {
            "+" => "plus",
            "-" => "minus",
            other => other,
        };
        let mut keys: Vec<String> = modifiers.split('+').filter(|m| !m.is_empty()).map(named).chain([key]).map(str::to_string).collect();
        // (Mod and Ctrl are one key where the app takes everyone else's.)
        keys.dedup();
        keys
    };
    shortcut.split_whitespace().map(keys).collect()
}

/// What whoever reads the menus is to be told as they are published again.
#[derive(Debug, Default, PartialEq)]
pub struct Changed {
    /// The items that say something else: each its number, what it says now that it did not, and the names of
    /// what it says no more.
    pub says: Vec<(i32, Says, Vec<&'static str>)>,
    /// The menus with other items in them, or in another order.
    pub items: Vec<i32>,
}

impl Changed {
    /// From `old` to `new`, in the menus of which `is_told` is true: nothing is said of a menu that nobody
    /// looks at.
    pub fn between(old: &Item, new: &Item, is_told: &impl Fn(i32) -> bool) -> Changed {
        let mut changed = Changed::default();
        changed.read(old, new, is_told);
        changed
    }

    fn read(&mut self, old: &Item, new: &Item, is_told: &impl Fn(i32) -> bool) {
        let is_same_list = old.items.iter().map(|item| item.id).eq(new.items.iter().map(|item| item.id));
        if is_told(new.id) && !is_same_list {
            self.items.push(new.id);
        }
        for item in &new.items {
            let Some(before) = old.items.iter().find(|before| before.id == item.id) else { continue };
            // (A list that is read anew comes with what its items say.)
            if is_told(new.id) && is_same_list && before.says != item.says {
                let now = item.says.iter().filter(|(name, said)| before.says.get(*name) != Some(*said));
                let gone = before.says.keys().filter(|name| !item.says.contains_key(*name));
                self.says.push((item.id, now.map(|(name, said)| (*name, said.clone())).collect(), gone.copied().collect()));
            }
            self.read(before, item, is_told);
        }
    }
}
