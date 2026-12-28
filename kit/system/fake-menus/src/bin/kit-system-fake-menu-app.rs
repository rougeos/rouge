//! `kit-system-fake-menu-app`: a stand-in app with a menu on the bus, for the checks only.
//!
//! On the bus at DBUS_SESSION_BUS_ADDRESS (a private bus the check starts) it answers
//! `com.canonical.dbusmenu` at `/menu/1` and `/menu/2`. It prints `is :1.42 PID` as it is ready, a
//! line for each call it gets (`GetLayout 0 1`, `AboutToShow 5`, `Event 5 clicked`), and `set` after each
//! line of JSON on its standard input:
//! - `{"menu":[{"id":1,"label":"File","children":[…]},…]}`: its menu; a property of an item is named
//!   as on the bus, and `[7,900000]` is so many bytes. `"isLazy":true` on one: its children are there once `AboutToShow` came for it.
//!   `"isSaid":true` beside `menu`: it says `LayoutUpdated` after it.
//! - `{"signals":N}`: says `LayoutUpdated` N times, with nothing changed; `"isPaced":true`: one each millisecond or two.
//! - `{"take":"a.b"}`: takes that name, from who has it if they allow it, as it does itself; prints `took` or `refused`.
//! - `{"register":[1,"/menu/1"]}` and `{"unregister":1}`: to the registrar; prints `done` or `refused`.
//!   `"connections":N` beside it: from N connections more.
//! - `{"registers":N}`: registers its window 1 N times, at one path and the other, and waits for no answer; `isPaced` as above.
//! - `{"ask":"GetMenus"}` or `"GetMenuForWindow"`: prints `told` or `refused`.
use std::collections::{HashMap, HashSet};
use std::io::BufRead;
use std::sync::{Arc, Mutex};

use serde_json::Value as Json;
use zbus::Connection;
use zbus::fdo::RequestNameFlags;
use zbus::zvariant::{ObjectPath, OwnedValue, StructureBuilder, Value};

const REGISTRAR: &str = "com.canonical.AppMenu.Registrar";
const REGISTRAR_PATH: &str = "/com/canonical/AppMenu/Registrar";

#[derive(Default)]
struct State {
    menu: Vec<Json>,
    shown: HashSet<i64>,
}

struct Menu(Arc<Mutex<State>>);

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
        let mut says: Says = item.as_object().unwrap().iter().filter(|(name, _)| !["id", "children", "isLazy"].contains(&name.as_str())).map(|(name, of)| (name.clone(), value(of))).collect();
        let mut inner = Vec::new();
        if let Some(items) = item["children"].as_array() {
            says.insert("children-display".into(), Value::from("submenu".to_string()));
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
    fn get_layout(&self, parent: i32, depth: i32, _names: Vec<String>) -> zbus::fdo::Result<Layout> {
        println!("GetLayout {parent} {depth}");
        let state = self.0.lock().unwrap();
        let none = || zbus::fdo::Error::InvalidArgs("no such item".into());
        let items = if parent == 0 { &state.menu } else { find(&state.menu, parent.into()).and_then(|item| item["children"].as_array()).ok_or_else(none)? };
        let is_empty = parent != 0 && find(&state.menu, parent.into()).is_some_and(|item| item["isLazy"] == true) && !state.shown.contains(&parent.into());
        let items = if is_empty { Vec::new() } else { children(items, &state.shown, depth) };
        Ok((1, (parent, HashMap::new(), items.into_iter().map(|item| OwnedValue::try_from(item).unwrap()).collect())))
    }

    fn about_to_show(&self, id: i32) -> bool {
        println!("AboutToShow {id}");
        self.0.lock().unwrap().shown.insert(id.into())
    }

    fn event(&self, id: i32, what: &str, _data: Value<'_>, _time: u32) {
        println!("Event {id} {what}");
    }
}

async fn register(conn: &Connection, line: &Json) {
    let window = |of: &Json| of.as_u64().unwrap() as u32;
    let reply = if let Some(path) = line["register"][1].as_str() {
        let path = ObjectPath::try_from(path).unwrap();
        conn.call_method(Some(REGISTRAR), REGISTRAR_PATH, Some(REGISTRAR), "RegisterWindow", &(window(&line["register"][0]), path)).await
    } else {
        conn.call_method(Some(REGISTRAR), REGISTRAR_PATH, Some(REGISTRAR), "UnregisterWindow", &(window(&line["unregister"]),)).await
    };
    println!("{}", if reply.is_ok() { "done" } else { "refused" });
}

async fn run() -> zbus::Result<()> {
    let state = Arc::new(Mutex::new(State::default()));
    let conn = zbus::connection::Builder::session()?.serve_at("/menu/1", Menu(state.clone()))?.serve_at("/menu/2", Menu(state.clone()))?.build().await?;
    println!("is {} {}", conn.unique_name().unwrap(), std::process::id());
    let (tx, mut lines) = tokio::sync::mpsc::unbounded_channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            let _ = tx.send(serde_json::from_str::<Json>(&line).expect("a line of JSON"));
        }
    });
    let mut more = Vec::new();
    while let Some(line) = lines.recv().await {
        let mut signals = line["signals"].as_u64().unwrap_or(0);
        if let Some(menu) = line["menu"].as_array() {
            *state.lock().unwrap() = State { menu: menu.clone(), shown: HashSet::new() };
            signals += u64::from(line["isSaid"] == true);
        }
        for _ in 0..signals {
            conn.emit_signal(None::<&str>, "/menu/1", "com.canonical.dbusmenu", "LayoutUpdated", &(1u32, 0i32)).await?;
            if line["isPaced"] == true {
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            }
        }
        if let Some(name) = line["take"].as_str() {
            let flags = RequestNameFlags::ReplaceExisting | RequestNameFlags::AllowReplacement | RequestNameFlags::DoNotQueue;
            println!("{}", if conn.request_name_with_flags(name, flags).await.is_ok() { "took" } else { "refused" });
        }
        if line.get("register").is_some() || line.get("unregister").is_some() {
            if let Some(count) = line["connections"].as_u64() {
                for _ in 0..count {
                    let one = Connection::session().await?;
                    register(&one, &line).await;
                    more.push(one);
                }
            } else {
                register(&conn, &line).await;
            }
        }
        for i in 0..line["registers"].as_u64().unwrap_or(0) {
            let path = ObjectPath::try_from(if i % 2 == 0 { "/menu/1" } else { "/menu/2" }).unwrap();
            let call = zbus::Message::method_call(REGISTRAR_PATH, "RegisterWindow")?.destination(REGISTRAR)?.interface(REGISTRAR)?;
            conn.send(&call.with_flags(zbus::message::Flags::NoReplyExpected)?.build(&(1u32, path))?).await?;
            if line["isPaced"] == true {
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            }
        }
        if let Some(method) = line["ask"].as_str() {
            let reply = match method {
                "GetMenus" => conn.call_method(Some(REGISTRAR), REGISTRAR_PATH, Some(REGISTRAR), method, &()).await,
                _ => conn.call_method(Some(REGISTRAR), REGISTRAR_PATH, Some(REGISTRAR), method, &(1u32,)).await,
            };
            println!("{}", if reply.is_ok() { "told" } else { "refused" });
        }
        println!("set");
    }
    Ok(())
}

fn main() {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(run()).unwrap();
}
