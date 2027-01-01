//! A stand-in for the menu that an app has on the bus (`com.canonical.dbusmenu`), for the checks only: of an app
//! with a window (bin/kit-system-fake-menu-app.rs) or with an icon. It prints a line for each call it gets
//! (`GetLayout 0 1`, `AboutToShow 5`, `Event 5 clicked`), and is told what it is by lines of JSON ([`Menu::take`]):
//! - `{"menu":[{"id":1,"label":"File","children":[…]},…]}`: its menu; a property of an item is named
//!   as on the bus, and `[7,900000]` is so many bytes. `"isLazy":true` on one: its children are there once `AboutToShow` came for it.
//!   `"isUnsaid":true`: that it is a menu is said by its children alone.
//!   `"isSaid":true` beside `menu`: it says `LayoutUpdated` after it.
//! - `{"slow":300}`: each answer about its menu comes so many milliseconds late. `{"fails":2}`: so many
//!   `GetLayout` are refused. `{"root":7}`: each is answered as the menu 7's. `{"late":[1,300]}`: the next one of the menu 1
//!   is so many milliseconds late, and `"lateToShow"` is the same for the next `AboutToShow`. `{"isWhole":true}`: each has all
//!   there is, however few levels were asked for.
//! - `{"atOpened":[…]}`: its menu is this one from the next `Event … opened` on, and it does not say so.
//! - `{"bigSignal":N}`: says `ItemsPropertiesUpdated` once, with a text of N bytes.
//! - `{"signals":N}`: says `LayoutUpdated` N times, with nothing changed; `"isPaced":true`: one each millisecond or two.
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use serde_json::Value as Json;
use zbus::Connection;
use zbus::message::Message;
use zbus::zvariant::{OwnedValue, StructureBuilder, Value};

#[derive(Default)]
struct State {
    menu: Vec<Json>,
    shown: HashSet<i64>,
    slow: u64,
    fails: u64,
    root: Option<i32>,
    late: Option<(i64, u64)>,
    late_to_show: Option<(i64, u64)>,
    is_whole: bool,
    at_opened: Option<Vec<Json>>,
}

/// The object. Each clone is the same menu, at another path or on another connection.
#[derive(Clone, Default)]
pub struct Menu(Arc<Mutex<State>>);

impl Menu {
    /// What a line of the check's says of it. Its changes are said on `conn`, of the one at `path`.
    pub async fn take(&self, line: &Json, conn: &Connection, path: &str) -> zbus::Result<()> {
        let mut signals = line["signals"].as_u64().unwrap_or(0);
        {
            let mut state = self.0.lock().unwrap();
            if let Some(menu) = line["menu"].as_array() {
                (state.menu, state.shown) = (menu.clone(), HashSet::new());
                signals += u64::from(line["isSaid"] == true);
            }
            if let Some(slow) = line["slow"].as_u64() {
                state.slow = slow;
            }
            if let Some(fails) = line["fails"].as_u64() {
                state.fails = fails;
            }
            if let Some(root) = line.get("root") {
                state.root = root.as_i64().map(|root| root as i32);
            }
            let pair = |of: &Json| of.as_array().and_then(|of| of[0].as_i64().zip(of[1].as_u64()));
            state.late = pair(&line["late"]).or(state.late);
            state.late_to_show = pair(&line["lateToShow"]).or(state.late_to_show);
            if let Some(is_whole) = line["isWhole"].as_bool() {
                state.is_whole = is_whole;
            }
            if let Some(menu) = line["atOpened"].as_array() {
                state.at_opened = Some(menu.clone());
            }
        }
        if let Some(long) = line["bigSignal"].as_u64() {
            conn.emit_signal(None::<&str>, path, "com.canonical.dbusmenu", "ItemsPropertiesUpdated", &("x".repeat(long as usize),)).await?;
        }
        for _ in 0..signals {
            conn.emit_signal(None::<&str>, path, "com.canonical.dbusmenu", "LayoutUpdated", &(1u32, 0i32)).await?;
            if line["isPaced"] == true {
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            }
        }
        Ok(())
    }

    /// Answers a call that is for it: for a program that answers those of its connection itself.
    pub async fn answer(&self, conn: &Connection, call: &Message) -> zbus::Result<()> {
        let (header, body) = (call.header(), call.body());
        match header.member().map(|member| member.as_str()) {
            Some("GetLayout") => {
                let (parent, depth, names) = body.deserialize()?;
                match self.get_layout(parent, depth, names).await {
                    Ok(layout) => conn.reply(&header, &layout).await,
                    Err(_) => conn.reply_error(&header, "org.freedesktop.DBus.Error.InvalidArgs", &"no such item").await,
                }
            }
            Some("AboutToShow") => conn.reply(&header, &self.about_to_show(body.deserialize()?).await).await,
            Some("Event") => {
                let (id, what, data, time): (i32, &str, Value<'_>, u32) = body.deserialize()?;
                self.event(id, what, data, time);
                Ok(())
            }
            _ => conn.reply_error(&header, "org.freedesktop.DBus.Error.UnknownMethod", &"not here").await,
        }
    }

    async fn wait(&self) {
        let slow = self.0.lock().unwrap().slow;
        if slow > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(slow)).await;
        }
    }
}

type Says = HashMap<String, Value<'static>>;

/// A property's value, as its JSON says.
fn value(of: &Json) -> Value<'static> {
    match of {
        Json::Bool(is) => Value::from(*is),
        Json::Number(n) => Value::from(n.as_i64().unwrap_or(0) as i32),
        Json::Array(keys) => {
            if keys.first().is_some_and(Json::is_u64) {
                // `[byte, count]`: a picture.
                return Value::from(vec![keys[0].as_u64().unwrap() as u8; keys[1].as_u64().unwrap() as usize]);
            }
            let words = |keys: &Json| keys.as_array().into_iter().flatten().filter_map(|k| k.as_str().map(str::to_string)).collect::<Vec<_>>();
            Value::from(keys.iter().map(words).collect::<Vec<_>>())
        }
        other => Value::from(other.as_str().unwrap_or_default().to_string()),
    }
}

fn children(items: &[Json], shown: &HashSet<i64>, depth: i32) -> Vec<Value<'static>> {
    if depth == 0 {
        return Vec::new();
    }
    let one = |item: &Json| {
        let mut says: Says = item.as_object().unwrap().iter().filter(|(name, _)| !["id", "children", "isLazy", "isUnsaid"].contains(&name.as_str())).map(|(name, of)| (name.clone(), value(of))).collect();
        let mut inner = Vec::new();
        if let Some(items) = item["children"].as_array() {
            if item["isUnsaid"] != true {
                says.insert("children-display".into(), Value::from("submenu".to_string()));
            }
            if item["isLazy"] != true || shown.contains(&item["id"].as_i64().unwrap()) {
                inner = children(items, shown, depth - 1);
            }
        }
        Value::from(StructureBuilder::new().add_field(item["id"].as_i64().unwrap() as i32).add_field(says).add_field(inner).build().unwrap())
    };
    items.iter().map(one).collect()
}

fn find(items: &[Json], id: i64) -> Option<&Json> {
    items.iter().find_map(|item| if item["id"] == id { Some(item) } else { find(item["children"].as_array()?, id) })
}

type Layout = (u32, (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>));

#[zbus::interface(name = "com.canonical.dbusmenu")]
impl Menu {
    async fn get_layout(&self, parent: i32, depth: i32, _names: Vec<String>) -> zbus::fdo::Result<Layout> {
        println!("GetLayout {parent} {depth}");
        self.wait().await;
        let late = self.0.lock().unwrap().late.take_if(|late| late.0 == i64::from(parent));
        if let Some((_, late)) = late {
            tokio::time::sleep(std::time::Duration::from_millis(late)).await;
        }
        let mut state = self.0.lock().unwrap();
        let none = || zbus::fdo::Error::InvalidArgs("no such item".into());
        if state.fails > 0 {
            state.fails -= 1;
            return Err(none());
        }
        let items = if parent == 0 { &state.menu } else { find(&state.menu, parent.into()).and_then(|item| item["children"].as_array()).ok_or_else(none)? };
        let is_empty = parent != 0 && find(&state.menu, parent.into()).is_some_and(|item| item["isLazy"] == true) && !state.shown.contains(&parent.into());
        let items = if is_empty { Vec::new() } else { children(items, &state.shown, if state.is_whole { -1 } else { depth }) };
        Ok((1, (state.root.unwrap_or(parent), HashMap::new(), items.into_iter().map(|item| OwnedValue::try_from(item).unwrap()).collect())))
    }

    async fn about_to_show(&self, id: i32) -> bool {
        println!("AboutToShow {id}");
        self.wait().await;
        let late = self.0.lock().unwrap().late_to_show.take_if(|late| late.0 == i64::from(id));
        if let Some((_, late)) = late {
            tokio::time::sleep(std::time::Duration::from_millis(late)).await;
        }
        self.0.lock().unwrap().shown.insert(id.into())
    }

    fn event(&self, id: i32, what: &str, _data: Value<'_>, _time: u32) {
        println!("Event {id} {what}");
        let mut state = self.0.lock().unwrap();
        if what == "opened"
            && let Some(menu) = state.at_opened.take()
        {
            state.menu = menu;
        }
    }
}
