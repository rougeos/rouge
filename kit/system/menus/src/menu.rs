//! What an app says of a menu (`GetLayout`), made safe to show: within limits, and cleaned. Whatever
//! cannot be read is left out; nothing an app sends ends the reading of the rest.
use std::collections::HashMap;

use kit_system::clean;
use serde_json::{Value as Json, json};
use zbus::message::Body;
use zbus::zvariant::Value;

/// The items read of one reply, and how deep menus go in menus.
const ITEMS: usize = 2000;
pub const DEPTH: usize = 5;
const TITLE: usize = 255;
/// The longest reply that is looked at.
const REPLY: usize = 1 << 20;
/// The keys of a shortcut, and the letters of a key's name.
const KEYS: usize = 8;
const KEY: usize = 32;

/// What is asked of each item: no pictures.
pub const PROPERTIES: [&str; 8] = ["type", "label", "enabled", "visible", "shortcut", "toggle-type", "toggle-state", "children-display"];

/// The items of the menu that the reply is of, or `None` if it is no such reply, or too long.
pub fn items(reply: &Body) -> Option<Vec<Json>> {
    if reply.len() > REPLY {
        return None;
    }
    type Menu<'a> = (i32, HashMap<String, Value<'a>>, Vec<Value<'a>>);
    let (_revision, (_, _, children)): (u32, Menu<'_>) = reply.deserialize().ok()?;
    Some(Reading { left: ITEMS }.items(&children, 1))
}

/// The menus among these that have no items yet: some apps fill one only as it opens.
pub fn unfilled(items: &[Json], ids: &mut Vec<i32>) {
    for item in items {
        match item["items"].as_array() {
            Some(items) => unfilled(items, ids),
            None if item["isMenu"] == true => ids.extend(item["id"].as_i64().and_then(|id| i32::try_from(id).ok())),
            None => {}
        }
    }
}

struct Reading {
    left: usize,
}

impl Reading {
    fn items(&mut self, children: &[Value<'_>], depth: usize) -> Vec<Json> {
        let mut items = Vec::new();
        for child in children {
            let Some(left) = self.left.checked_sub(1) else { break };
            self.left = left;
            items.extend(self.item(child, depth));
        }
        items
    }

    /// One item; `None` for one that is hidden or cannot be read.
    fn item(&mut self, child: &Value<'_>, depth: usize) -> Option<Json> {
        let Value::Structure(item) = bare(child) else { return None };
        let [Value::I32(id), Value::Dict(says), Value::Array(children)] = item.fields() else { return None };
        let get = |name: &str| says.iter().find(|(key, _)| matches!(key, Value::Str(key) if key.as_str() == name)).map(|(_, value)| bare(value));
        let word = |name: &str| get(name).and_then(|value| if let Value::Str(word) = value { Some(word.as_str()) } else { None });
        let is_no = |name: &str| matches!(get(name), Some(Value::Bool(false)));
        if is_no("visible") {
            return None;
        }
        if word("type") == Some("separator") {
            return Some(json!({ "id": id, "isSeparator": true }));
        }
        let mut told = json!({ "id": id, "title": title(word("label").unwrap_or_default()) });
        if is_no("enabled") {
            told["isDisabled"] = true.into();
        }
        if let Some(kind @ ("checkmark" | "radio")) = word("toggle-type") {
            told["mark"] = kind.into();
            told["isMarked"] = matches!(get("toggle-state"), Some(Value::I32(1))).into();
        }
        if let Some(keys) = get("shortcut").and_then(shortcut) {
            told["shortcut"] = keys.into();
        }
        if word("children-display") == Some("submenu") || !children.is_empty() {
            told["isMenu"] = true.into();
            if depth < DEPTH && !children.is_empty() {
                told["items"] = self.items(children.inner(), depth + 1).into();
            }
        }
        Some(told)
    }
}

/// The value in the variants around it.
fn bare<'a, 'v>(value: &'a Value<'v>) -> &'a Value<'v> {
    match value {
        Value::Value(inner) => bare(inner),
        value => value,
    }
}

/// A label without its mnemonic: `_` stands before the letter, and `__` is one `_`.
fn title(label: &str) -> String {
    let mut plain = String::with_capacity(label.len());
    let mut letters = label.chars();
    while let Some(letter) = letters.next() {
        plain.extend(if letter == '_' { letters.next() } else { Some(letter) });
    }
    clean(&plain, TITLE).unwrap_or_default()
}

/// The keys of the first of an item's shortcuts, the letter last: `["Control", "Shift", "S"]`.
fn shortcut(all: &Value<'_>) -> Option<Vec<String>> {
    let Value::Array(all) = all else { return None };
    let Value::Array(keys) = bare(all.inner().first()?) else { return None };
    let keys = keys.inner().iter().map(|key| if let Value::Str(key) = bare(key) { clean(key.as_str(), KEY) } else { None });
    let keys: Vec<String> = keys.take(KEYS + 1).collect::<Option<_>>()?;
    (!keys.is_empty() && keys.len() <= KEYS).then_some(keys)
}

#[cfg(test)]
mod tests {
    use zbus::message::Message;
    use zbus::zvariant::StructureBuilder;

    use super::*;

    type Says = HashMap<String, Value<'static>>;

    fn item(id: i32, says: &[(&str, Value<'static>)], children: Vec<Value<'static>>) -> Value<'static> {
        let says: Says = says.iter().map(|(name, value)| (name.to_string(), value.try_clone().unwrap())).collect();
        Value::from(StructureBuilder::new().add_field(id).add_field(says).add_field(children).build().unwrap())
    }

    fn label(text: &str) -> (&'static str, Value<'static>) {
        ("label", Value::from(text.to_string()))
    }

    fn read(children: Vec<Value<'static>>) -> Option<Vec<Json>> {
        let body = (1u32, (0i32, Says::new(), children));
        items(&Message::method_call("/a", "B").unwrap().build(&body).unwrap().body())
    }

    #[test]
    fn an_item_says_what_is_shown_of_it() {
        let save = item(
            5,
            &[label("_Save __all"), ("enabled", false.into()), ("shortcut", Value::from(vec![vec!["Control".to_string(), "S".to_string()]])), ("icon-name", "x".into())],
            vec![],
        );
        let wrap = item(6, &[label("Wrap"), ("toggle-type", "checkmark".into()), ("toggle-state", 1i32.into())], vec![]);
        let line = item(7, &[("type", "separator".into()), label("not shown")], vec![]);
        let hidden = item(8, &[label("Hidden"), ("visible", false.into())], vec![]);
        let recent = item(9, &[label("Recent"), ("children-display", "submenu".into())], vec![]);
        let file = item(1, &[label("_File"), ("children-display", "submenu".into())], vec![save, wrap, line, hidden, recent]);
        let got = read(vec![file]).unwrap();
        assert_eq!(
            got,
            [json!({ "id": 1, "title": "File", "isMenu": true, "items": [
                { "id": 5, "title": "Save _all", "isDisabled": true, "shortcut": ["Control", "S"] },
                { "id": 6, "title": "Wrap", "mark": "checkmark", "isMarked": true },
                { "id": 7, "isSeparator": true },
                { "id": 9, "title": "Recent", "isMenu": true },
            ] })]
        );
        let mut ids = Vec::new();
        unfilled(&got, &mut ids);
        assert_eq!(ids, [9]);
    }

    #[test]
    fn what_an_app_says_has_limits() {
        let many = (0..2500).map(|id| item(id, &[label("x")], vec![])).collect();
        assert_eq!(read(many).unwrap().len(), ITEMS);
        // In all, not in each menu.
        let menus = (0..3).map(|m| item(m, &[label("m")], (0..900).map(|id| item(id, &[label("x")], vec![])).collect())).collect();
        let count = |menus: &[Json]| menus.iter().map(|m| 1 + m["items"].as_array().map_or(0, Vec::len)).sum::<usize>();
        assert_eq!(count(&read(menus).unwrap()), ITEMS);
        let deep = (0..20).fold(vec![], |inner, id| vec![item(id, &[label("d")], inner)]);
        let (mut menus, mut depth) = (read(deep).unwrap(), 0);
        while let Some(first) = menus.first().cloned() {
            depth += 1;
            menus = first["items"].as_array().cloned().unwrap_or_default();
        }
        assert_eq!(depth, DEPTH);
        assert!(read(vec![item(1, &[label(&"x".repeat(REPLY))], vec![])]).is_none(), "a reply too long");
        let long = read(vec![item(1, &[label(&"é".repeat(400))], vec![])]).unwrap();
        assert_eq!(long[0]["title"].as_str().unwrap().chars().count(), TITLE);
    }

    #[test]
    fn a_title_cannot_break_the_line_it_is_on() {
        for (label, shown) in [
            ("a\nb\tc", "a b c"),
            ("\u{202e}gnp.exe", "gnp.exe"),
            ("\u{1b}[31mred", "[31mred"),
            ("_", ""),
            ("Undo_", "Undo"),
            ("___x", "_x"),
            ("파일", "파일"),
            ("  \u{200f} ", ""),
        ] {
            assert_eq!(title(label), shown, "{label:?}");
        }
    }

    #[test]
    fn what_is_no_menu_item_is_left_out() {
        let good = || item(3, &[label("Good")], vec![]);
        let odd = vec![
            Value::from(5i32),
            Value::from("text"),
            Value::from(StructureBuilder::new().add_field(1u32).add_field(Says::new()).add_field(Vec::<Value<'static>>::new()).build().unwrap()),
            good(),
        ];
        assert_eq!(read(odd).unwrap(), [json!({ "id": 3, "title": "Good" })]);
        // A property of another type is as one not said.
        let odd = item(4, &[("label", 7i32.into()), ("enabled", "no".into()), ("toggle-type", "other".into()), ("shortcut", "S".into())], vec![]);
        assert_eq!(read(vec![odd]).unwrap(), [json!({ "id": 4, "title": "" })]);
        for keys in [vec![], vec![vec![]], vec![vec!["\n".to_string()]], vec![vec!["a".to_string(); KEYS + 1]]] {
            assert_eq!(shortcut(&Value::from(keys)), None);
        }
        let reply = |body: &str| items(&Message::method_call("/a", "B").unwrap().build(&body).unwrap().body());
        assert_eq!(reply("words"), None);
    }
}
