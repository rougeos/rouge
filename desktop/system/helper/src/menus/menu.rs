//! What an app says of a menu (`GetLayout`), made safe to show: within limits, and cleaned. Whatever
//! cannot be read is left out; nothing an app sends ends the reading of the rest.
//!
//! Each value is read by the type it should have, and what is not used is passed over where it is.
//! Opened as the bus library's own values, an array of bytes takes sixty times the memory it was sent in,
//! and an app can put a picture in an answer whether it is asked for one or not.
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::marker::PhantomData;

use crate::clean;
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
pub const REPLY: usize = 1 << 20;
/// The longest that the items may be as they are told: JSON writes a quote as two letters.
const LINE: usize = 1 << 20;
/// The keys of a shortcut, and the letters of a key's name.
const KEYS: usize = 8;
const KEY: usize = 32;

/// The titles of a bar, and how long they may be together as they are told: they are all on show at once, and the
/// program that draws them takes each line in the thread that draws. Real apps have some ten, of a few hundred
/// bytes together.
const TITLES: usize = 64;
const BAR_LINE: usize = 32 << 10;

/// A bar's items within those limits: the first of them.
pub fn bar(mut items: Vec<Json>) -> Vec<Json> {
    let mut length = 2;
    let fits = items.iter().take(TITLES).take_while(|item| {
        length += item.to_string().len() + 1;
        length <= BAR_LINE
    });
    let fits = fits.count();
    items.truncate(fits);
    items
}

/// What is asked of each item: no pictures.
pub const PROPERTIES: [&str; 8] = ["type", "label", "enabled", "visible", "shortcut", "toggle-type", "toggle-state", "children-display"];

/// The items of the menu `id`, which is itself `depth` menus deep (0 for the bar), or `None` if the
/// reply is no such one, of another menu, or too long, as it came or as it is told. `levels`: so many
/// were asked for, and an app that says more of them has said it for nothing.
pub fn items(reply: &Body, id: i32, depth: usize, levels: usize) -> Option<Vec<Json>> {
    if reply.len() > REPLY {
        return None;
    }
    let (_revision, menu): (u32, Menu) = reply.deserialize().ok()?;
    let mut items = (menu.id == id).then_some(menu.items)?;
    // (They were read as if they were in the bar.)
    items.iter_mut().for_each(|item| end_at(item, DEPTH.saturating_sub(depth + 1), levels.saturating_sub(1)));
    (serde_json::to_string(&items).ok()?.len() <= LINE).then_some(items)
}

/// Menus go so many levels down from this item. One that would go on is shown, and cannot be chosen. Below the levels that
/// were `asked` for, a menu is one whose items are not known yet.
fn end_at(item: &mut Json, levels: usize, asked: usize) {
    let Some(item) = item.as_object_mut() else { return };
    if levels == 0 && item.remove("isMenu").is_some() {
        item.remove("items");
        item.insert("isDisabled".into(), true.into());
    }
    if asked == 0 {
        item.remove("items");
    }
    if let Some(Json::Array(items)) = item.get_mut("items") {
        items.iter_mut().for_each(|item| end_at(item, levels - 1, asked - 1));
    }
}

/// The menus among these items.
pub fn menus(items: &[Json]) -> Vec<i32> {
    items.iter().filter(|item| item["isMenu"] == true).filter_map(|item| i32::try_from(item["id"].as_i64()?).ok()).collect()
}

/// The menus in these, however deep, each with how many menus deep it is. `depth`: of the menu that these are in.
pub fn inside(items: &[Json], depth: usize) -> Vec<(i32, usize)> {
    let mut all: Vec<_> = menus(items).into_iter().map(|id| (id, depth + 1)).collect();
    all.extend(items.iter().filter_map(|item| item["items"].as_array()).flat_map(|items| inside(items, depth + 1)));
    all
}

/// The menus in these that have no items yet, however deep: some apps fill one only as it opens.
pub fn unfilled(items: &[Json]) -> Vec<i32> {
    let mut ids = Vec::new();
    for item in items {
        match item["items"].as_array() {
            Some(items) => ids.extend(unfilled(items)),
            None => ids.extend(menus(std::slice::from_ref(item))),
        }
    }
    ids
}

/// The whole answer: an item, whose own number is the one that was asked for, and what is in it.
struct Menu {
    id: i32,
    items: Vec<Json>,
}

impl Type for Menu {
    const SIGNATURE: &'static Signature = <(i32, HashMap<&str, Value<'_>>, Vec<Value<'_>>)>::SIGNATURE;
}

/// An item's type inside a variant.
const ITEM: &str = "(ia{sv}av)";

impl<'de> Deserialize<'de> for Menu {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Menu, D::Error> {
        let root = Item { read: &mut Read { left: ITEMS, ids: HashSet::from([0]) }, depth: 0 }.deserialize(from)?;
        let mut root = root.ok_or_else(|| D::Error::custom("a menu that is not shown"))?;
        let id = root["id"].as_i64().and_then(|id| i32::try_from(id).ok()).unwrap_or(-1);
        let items = match root["items"].take() {
            Json::Array(items) => items,
            _ => Vec::new(),
        };
        Ok(Menu { id, items })
    }
}

/// What was read of a reply: how many more items are, and the numbers that are taken. 0 is the top's.
struct Read {
    left: usize,
    ids: HashSet<i32>,
}

/// One item, `depth` menus deep; `None` for one that is hidden, or whose number is taken: it could not be told from
/// the other as it is opened or chosen.
struct Item<'r> {
    read: &'r mut Read,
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
            self.read.left = self.read.left.saturating_sub(1);
        }
        let id: i32 = of.next_element()?.ok_or_else(short)?;
        let says: Says<'_> = of.next_element()?.ok_or_else(short)?;
        let is_line = says.kind == Some("separator");
        let is_taken = !self.read.ids.insert(id) && self.depth > 0;
        let is_hidden = is_taken || says.is_visible == Some(false);
        // (What is in one that is not shown is passed over.)
        let depth = 1 + if is_hidden || is_line { DEPTH } else { self.depth };
        let inside = of.next_element_seed(Items { read: self.read, depth })?.ok_or_else(short)?;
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
            // (Any other number, or none: the app does not say which.)
            if let Some(state @ (0 | 1)) = says.toggle_state {
                told["isMarked"] = (state == 1).into();
            }
        }
        if let Some(keys) = says.shortcut.and_then(shortcut) {
            told["shortcut"] = keys.into();
        }
        if says.children_display == Some("submenu") || inside.has_any {
            told["isMenu"] = true.into();
            if !inside.items.is_empty() {
                told["items"] = inside.items.into();
            }
        }
        Ok(Some(told))
    }
}

/// The items of a menu.
struct Items<'r> {
    read: &'r mut Read,
    depth: usize,
}

struct Inside {
    items: Vec<Json>,
    /// There is something in it that is shown, or that was not read.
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
        while self.depth <= DEPTH && self.read.left > 0 {
            let item = Of(ITEM, Item { read: &mut *self.read, depth: self.depth });
            let Some(item) = of.next_element_seed(item)? else { return Ok(inside) };
            inside.items.extend(item.flatten());
            inside.has_any = !inside.items.is_empty();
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
        items(&Message::method_call("/a", "B").unwrap().build(&body).unwrap().body(), 0, 0, DEPTH)
    }

    /// The numbers down the first of each menu, and the last of them.
    fn down(items: &[Json]) -> (Vec<i64>, Json) {
        let (mut ids, mut item) = (Vec::new(), &items[0]);
        loop {
            ids.push(item["id"].as_i64().unwrap());
            match item["items"].get(0) {
                Some(inner) => item = inner,
                None => return (ids, item.clone()),
            }
        }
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
        assert_eq!((menus(&got), unfilled(&got)), (vec![1], vec![9]));
    }

    #[test]
    fn what_an_app_says_has_limits() {
        let many = (1..=2500).map(|id| item(id, &[label("x")], vec![])).collect();
        assert_eq!(read(many).unwrap().len(), ITEMS);
        // In all, not in each menu.
        let menus = (1..=3).map(|m| item(m, &[label("m")], (0..900).map(|id| item(m * 1000 + id, &[label("x")], vec![])).collect())).collect();
        let count = |menus: &[Json]| menus.iter().map(|m| 1 + m["items"].as_array().map_or(0, Vec::len)).sum::<usize>();
        assert_eq!(count(&read(menus).unwrap()), ITEMS);
        // Below the last level nothing says that it is a menu, and it cannot be chosen.
        let deep = |levels: i32| (1..=levels).fold(vec![], |inner, id| vec![item(id, &[label("d")], inner)]);
        let end = json!({ "id": 8, "title": "d", "isDisabled": true });
        assert_eq!(down(&read(deep(12)).unwrap()), (vec![12, 11, 10, 9, 8], end));
        assert_eq!(down(&read(deep(DEPTH as i32)).unwrap()).1, json!({ "id": 1, "title": "d" }));
        // The same from a menu that is open, by how deep that one is.
        let of = |depth| {
            let reply = Message::method_call("/a", "B").unwrap().build(&(1u32, (90i32, Says::new(), deep(9)))).unwrap();
            down(&items(&reply.body(), 90, depth, DEPTH).unwrap())
        };
        assert_eq!(of(3), (vec![9, 8], json!({ "id": 8, "title": "d", "isDisabled": true })));
        assert_eq!(of(4), (vec![9], json!({ "id": 9, "title": "d", "isDisabled": true })));
        // An app that says more levels than it was asked for: the last menu's items are not known yet.
        let reply = Message::method_call("/a", "B").unwrap().build(&(1u32, (0i32, Says::new(), deep(9)))).unwrap();
        let asked = |levels| down(&items(&reply.body(), 0, 0, levels).unwrap());
        assert_eq!(asked(1), (vec![9], json!({ "id": 9, "title": "d", "isMenu": true })));
        assert_eq!(asked(2), (vec![9, 8], json!({ "id": 8, "title": "d", "isMenu": true })));
        assert_eq!(asked(DEPTH).1, json!({ "id": 5, "title": "d", "isDisabled": true }));
        assert!(read(vec![item(1, &[label(&"x".repeat(REPLY))], vec![])]).is_none(), "a reply too long");
        // (Each of these is under the longest reply, and twice as long as it is told.)
        let quotes = |count: i32| read((1..=count).map(|id| item(id, &[label(&"\"".repeat(TITLE))], vec![])).collect());
        assert!(quotes(1500).is_some());
        assert!(quotes(ITEMS as i32).is_none(), "a line too long");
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
        let reply = |body: &str| items(&Message::method_call("/a", "B").unwrap().build(&body).unwrap().body(), 0, 0, DEPTH);
        assert_eq!(reply("words"), None);
    }

    #[test]
    fn a_number_is_one_items() {
        let menu = |id: i32, inside: Vec<Value<'static>>| item(id, &[label(&format!("Menu {id}"))], inside);
        let plain = |id: i32, text: &str| item(id, &[label(text)], vec![]);
        let read = read(vec![
            menu(1, vec![plain(2, "Two"), menu(1, vec![plain(3, "Three")]), plain(0, "Top")]),
            plain(2, "Again"),
            menu(0, vec![plain(4, "Four")]),
            plain(3, "Free"),
        ]);
        assert_eq!(read.unwrap(), [json!({ "id": 1, "title": "Menu 1", "isMenu": true, "items": [{ "id": 2, "title": "Two" }] }), json!({ "id": 3, "title": "Free" })]);
        // Nor is the menu that was asked for in itself.
        let body = (1u32, (5i32, Says::new(), vec![plain(5, "Five"), plain(6, "Six")]));
        let reply = Message::method_call("/a", "B").unwrap().build(&body).unwrap();
        assert_eq!(items(&reply.body(), 5, 1, DEPTH), Some(vec![json!({ "id": 6, "title": "Six" })]));
    }

    #[test]
    fn each_menu_is_so_many_menus_deep() {
        let menu = |id: i32, inside: Vec<Value<'static>>| item(id, &[label("Menu"), ("children-display", "submenu".into())], inside);
        let read = read(vec![menu(1, vec![menu(2, vec![menu(3, vec![])]), item(4, &[label("Plain")], vec![])]), menu(5, vec![])]).unwrap();
        assert_eq!(inside(&read, 0), [(1, 1), (5, 1), (2, 2), (3, 3)]);
        assert_eq!(inside(&read, 2)[0], (1, 3));
    }

    #[test]
    fn an_answer_of_another_menu_is_none() {
        let body = (1u32, (5i32, Says::new(), vec![item(6, &[label("Six")], vec![])]));
        let reply = Message::method_call("/a", "B").unwrap().build(&body).unwrap();
        assert_eq!(items(&reply.body(), 5, 1, DEPTH), Some(vec![json!({ "id": 6, "title": "Six" })]));
        assert_eq!(items(&reply.body(), 0, 0, DEPTH), None);
    }

    #[test]
    fn a_menu_of_nothing_that_is_shown_is_none() {
        let hidden = || vec![item(2, &[label("Hidden"), ("visible", false.into())], vec![])];
        let submenu = || ("children-display", Value::from("submenu"));
        assert_eq!(read(vec![item(1, &[label("Plain")], hidden())]).unwrap(), [json!({ "id": 1, "title": "Plain" })]);
        assert_eq!(read(vec![item(1, &[label("Menu"), submenu()], hidden())]).unwrap(), [json!({ "id": 1, "title": "Menu", "isMenu": true })]);
    }

    #[test]
    fn a_mark_is_on_or_off_only_if_the_app_says_so() {
        let marked = |state: &[(&str, Value<'static>)]| {
            let says: Vec<_> = [label("Bold"), ("toggle-type", "checkmark".into())].into_iter().chain(state.iter().map(|(n, v)| (*n, v.try_clone().unwrap()))).collect();
            read(vec![item(1, &says, vec![])]).unwrap()[0]["isMarked"].clone()
        };
        for (state, is) in [(1, json!(true)), (0, json!(false)), (-1, Json::Null), (2, Json::Null)] {
            assert_eq!(marked(&[("toggle-state", Value::from(state))]), is, "{state}");
        }
        assert_eq!(marked(&[]), Json::Null);
    }
}
