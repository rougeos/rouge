//! A menu the system shows instead of the interface drawing it (docs/protocol.md, "A menu shown
//! by the system"): what the interface asks for, as data. Whether the system shows menus at all
//! is the backend's to say ([`crate::protocol::Request::SystemMenus`]).

use serde_json::Value;

/// One menu to open.
#[derive(Clone, Debug, PartialEq)]
pub struct SystemMenu {
    pub place: MenuPlace,
    pub entries: Vec<MenuEntry>,
    /// A select's chosen value: the menu opens with that item over the element, not below it.
    pub selected: Option<String>,
}

/// Where a menu opens.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuPlace {
    /// Below the element with this key, at its start, and at least as wide.
    Element(String),
    /// With its top start corner at this point, in window points.
    Point(f32, f32),
}

/// One line of a menu.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuEntry {
    Item(MenuItem),
    Submenu { label: String, is_disabled: bool, entries: Vec<MenuEntry> },
    Separator,
    /// The label of the items after it, which cannot be chosen.
    Group(String),
}

/// An item that can be chosen.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuItem {
    /// What the interface is told when it is chosen; two items may have the same.
    pub value: String,
    pub label: String,
    /// Shown beside the label, in the notation of the interface ("Mod+Shift+N").
    pub shortcut: Option<String>,
    pub is_disabled: bool,
    pub is_checked: bool,
}

impl SystemMenu {
    pub fn decode(v: &Value) -> Result<SystemMenu, String> {
        let place = match (v.get("anchor").and_then(Value::as_str), v.get("at").and_then(Value::as_array).map(Vec::as_slice)) {
            (Some(key), None) => MenuPlace::Element(key.to_string()),
            (None, Some([x, y])) => match (x.as_f64(), y.as_f64()) {
                (Some(x), Some(y)) => MenuPlace::Point(x as f32, y as f32),
                _ => return Err("system-menu: `at` must be two numbers".into()),
            },
            _ => return Err("system-menu: one of `anchor` (an element's key) and `at` ([x, y]) says where it opens".into()),
        };
        Ok(SystemMenu { place, entries: entries(v)?, selected: v.get("selected").and_then(Value::as_str).map(str::to_string) })
    }
}

fn entries(v: &Value) -> Result<Vec<MenuEntry>, String> {
    let list = v.get("entries").and_then(Value::as_array).ok_or("system-menu: `entries` must be a list")?;
    list.iter().map(entry).collect()
}

fn entry(v: &Value) -> Result<MenuEntry, String> {
    let is = |name: &str| v.get(name).and_then(Value::as_bool).unwrap_or(false);
    if is("separator") {
        return Ok(MenuEntry::Separator);
    }
    if let Some(label) = v.get("group").and_then(Value::as_str) {
        return Ok(MenuEntry::Group(label.to_string()));
    }
    let label = v.get("label").and_then(Value::as_str).ok_or("system-menu: an entry is a separator, a group or has a `label`")?.to_string();
    if v.get("entries").is_some() {
        return Ok(MenuEntry::Submenu { label, is_disabled: is("isDisabled"), entries: entries(v)? });
    }
    Ok(MenuEntry::Item(MenuItem {
        value: v.get("value").and_then(Value::as_str).ok_or("system-menu: an item has a `value`")?.to_string(),
        label,
        shortcut: v.get("shortcut").and_then(Value::as_str).map(str::to_string),
        is_disabled: is("isDisabled"),
        is_checked: is("isChecked"),
    }))
}
