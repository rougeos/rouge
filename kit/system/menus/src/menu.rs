//! What an app says of a menu (`GetLayout`), made safe to show: within limits, and cleaned. Whatever
//! cannot be read is left out; nothing an app sends ends the reading of the rest.
//!
//! Each value is read by the type it should have, and what is not used is passed over where it is.
//! Opened as the bus library's own values, an array of bytes takes sixty times the memory it was sent in,
//! and an app can put a picture in an answer whether it is asked for one or not.
use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;

use kit_system::clean;
use serde_json::{Value as Json, json};
use zbus::export::serde::Deserialize;
use zbus::export::serde::de::{DeserializeSeed, Deserializer, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};
use zbus::message::Body;
use zbus::zvariant::{Signature, Type, Value};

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
    let (_revision, menu): (u32, Menu) = reply.deserialize().ok()?;
    Some(menu.0)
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

/// The whole answer: an item, whose own number is the one that was asked for.
struct Menu(Vec<Json>);

impl Type for Menu {
    const SIGNATURE: &'static Signature = <(i32, HashMap<&str, Value<'_>>, Vec<Value<'_>>)>::SIGNATURE;
}

/// An item's type inside a variant.
const ITEM: &str = "(ia{sv}av)";

impl<'de> Deserialize<'de> for Menu {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Menu, D::Error> {
        let root = Item { left: &mut { ITEMS }, depth: 0 }.deserialize(from)?;
        Ok(Menu(match root.map(|mut root| root["items"].take()) {
            Some(Json::Array(items)) => items,
            _ => Vec::new(),
        }))
    }
}

/// One item, `depth` menus deep; `None` for one that is hidden. `left`: how many more are read.
struct Item<'r> {
    left: &'r mut usize,
    depth: usize,
}

impl<'de> DeserializeSeed<'de> for Item<'_> {
    type Value = Option<Json>;

    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<Self::Value, D::Error> {
        from.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for Item<'_> {
    type Value = Option<Json>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a menu item")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut of: A) -> Result<Self::Value, A::Error> {
        let short = || A::Error::custom("an item with a part missing");
        if self.depth > 0 {
            *self.left = self.left.saturating_sub(1);
        }
        let id: i32 = of.next_element()?.ok_or_else(short)?;
        let says: Says<'_> = of.next_element()?.ok_or_else(short)?;
        let is_line = says.kind == Some("separator");
        let is_hidden = says.is_visible == Some(false);
        // (What is in one that is not shown is passed over.)
        let depth = 1 + if is_hidden || is_line { DEPTH } else { self.depth };
        let inside = of.next_element_seed(Items { left: self.left, depth })?.ok_or_else(short)?;
        if is_hidden {
            return Ok(None);
        }
        if is_line {
            return Ok(Some(json!({ "id": id, "isSeparator": true })));
        }
        let mut told = json!({ "id": id, "title": title(says.label.unwrap_or_default()) });
        if says.is_enabled == Some(false) {
            told["isDisabled"] = true.into();
        }
        if let Some(kind @ ("checkmark" | "radio")) = says.toggle_type {
            told["mark"] = kind.into();
            told["isMarked"] = (says.toggle_state == Some(1)).into();
        }
        if let Some(keys) = says.shortcut.and_then(shortcut) {
            told["shortcut"] = keys.into();
        }
        if says.children_display == Some("submenu") || inside.has_any {
            told["isMenu"] = true.into();
            if depth <= DEPTH && inside.has_any {
                told["items"] = inside.items.into();
            }
        }
        Ok(Some(told))
    }
}

/// The items of a menu.
struct Items<'r> {
    left: &'r mut usize,
    depth: usize,
}

struct Inside {
    items: Vec<Json>,
    /// There is something in it, read or not.
    has_any: bool,
}

impl<'de> DeserializeSeed<'de> for Items<'_> {
    type Value = Inside;

    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<Inside, D::Error> {
        from.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for Items<'_> {
    type Value = Inside;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a menu's items")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut of: A) -> Result<Inside, A::Error> {
        let mut inside = Inside { items: Vec::new(), has_any: false };
        while self.depth <= DEPTH && *self.left > 0 {
            let item = Of(ITEM, Item { left: &mut *self.left, depth: self.depth });
            let Some(item) = of.next_element_seed(item)? else { return Ok(inside) };
            inside.has_any = true;
            inside.items.extend(item.flatten());
        }
        while of.next_element::<IgnoredAny>()?.is_some() {
            inside.has_any = true;
        }
        Ok(inside)
    }
}

/// What a variant holds, if it is of this type; one of another type is passed over.
struct Of<S>(&'static str, S);

impl<'de, S: DeserializeSeed<'de>> DeserializeSeed<'de> for Of<S> {
    type Value = Option<S::Value>;

    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<Self::Value, D::Error> {
        from.deserialize_seq(self)
    }
}

impl<'de, S: DeserializeSeed<'de>> Visitor<'de> for Of<S> {
    type Value = Option<S::Value>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a variant")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut of: A) -> Result<Self::Value, A::Error> {
        if of.next_element::<&str>()? == Some(self.0) {
            return of.next_element_seed(self.1);
        }
        of.next_element::<IgnoredAny>()?;
        Ok(None)
    }
}

/// What an item says of itself, of `PROPERTIES`.
#[derive(Default)]
struct Says<'a> {
    kind: Option<&'a str>,
    label: Option<&'a str>,
    is_enabled: Option<bool>,
    is_visible: Option<bool>,
    shortcut: Option<Vec<&'a str>>,
    toggle_type: Option<&'a str>,
    toggle_state: Option<i32>,
    children_display: Option<&'a str>,
}

impl<'de> Deserialize<'de> for Says<'de> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        from.deserialize_map(SaysVisitor)
    }
}

struct SaysVisitor;

impl<'de> Visitor<'de> for SaysVisitor {
    type Value = Says<'de>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an item's properties")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut of: A) -> Result<Says<'de>, A::Error> {
        let mut says = Says::default();
        let word = || Of("s", PhantomData::<&'de str>);
        let is = || Of("b", PhantomData::<bool>);
        while let Some(name) = of.next_key::<&str>()? {
            match name {
                "type" => says.kind = of.next_value_seed(word())?,
                "label" => says.label = of.next_value_seed(word())?,
                "enabled" => says.is_enabled = of.next_value_seed(is())?,
                "visible" => says.is_visible = of.next_value_seed(is())?,
                "shortcut" => says.shortcut = of.next_value_seed(Of("aas", First(First(PhantomData::<&'de str>, KEYS + 1), 1)))?.and_then(|all| all.into_iter().next()),
                "toggle-type" => says.toggle_type = of.next_value_seed(word())?,
                "toggle-state" => says.toggle_state = of.next_value_seed(Of("i", PhantomData::<i32>))?,
                "children-display" => says.children_display = of.next_value_seed(word())?,
                _ => {
                    of.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(says)
    }
}

/// The first so many of an array; the others are passed over.
#[derive(Clone, Copy)]
struct First<S>(S, usize);

impl<'de, S: DeserializeSeed<'de> + Copy> DeserializeSeed<'de> for First<S> {
    type Value = Vec<S::Value>;

    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<Self::Value, D::Error> {
        from.deserialize_seq(self)
    }
}

impl<'de, S: DeserializeSeed<'de> + Copy> Visitor<'de> for First<S> {
    type Value = Vec<S::Value>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an array")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut of: A) -> Result<Self::Value, A::Error> {
        let mut first = Vec::new();
        while first.len() < self.1 {
            let Some(one) = of.next_element_seed(self.0)? else { return Ok(first) };
            first.push(one);
        }
        while of.next_element::<IgnoredAny>()?.is_some() {}
        Ok(first)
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

/// The keys of a shortcut, the letter last: `["Control", "Shift", "S"]`.
fn shortcut(keys: Vec<&str>) -> Option<Vec<String>> {
    let keys: Vec<String> = keys.into_iter().map(|key| clean(key, KEY)).collect::<Option<_>>()?;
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
        let deep = (0..12).fold(vec![], |inner, id| vec![item(id, &[label("d")], inner)]);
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
            let item = item(5, &[("shortcut", Value::from(keys))], vec![]);
            assert_eq!(read(vec![item]).unwrap(), [json!({ "id": 5, "title": "" })]);
        }
        let two = vec![vec!["Control".to_string(), "A".to_string()], vec!["F1".to_string()]];
        assert_eq!(read(vec![item(6, &[("shortcut", Value::from(two))], vec![])]).unwrap(), [json!({ "id": 6, "title": "", "shortcut": ["Control", "A"] })]);
        // What was not asked for is passed over, whatever it is, and what comes after it is read.
        let picture = item(7, &[("icon-data", Value::from(vec![7u8; 5000])), label("After"), ("x", Value::from(vec![vec![(1u8, "a", 2u64)]]))], vec![]);
        assert_eq!(read(vec![picture, good()]).unwrap(), [json!({ "id": 7, "title": "After" }), json!({ "id": 3, "title": "Good" })]);
        let reply = |body: &str| items(&Message::method_call("/a", "B").unwrap().build(&body).unwrap().body());
        assert_eq!(reply("words"), None);
    }
}
