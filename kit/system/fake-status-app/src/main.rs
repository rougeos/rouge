//! `kit-system-fake-status-app`: a stand-in app with status icons, for the checks only.
//!
//! On the bus at DBUS_SESSION_BUS_ADDRESS (a private bus the check starts) it prints `is :1.42 PID` as
//! it is ready, and answers `Get` for its icons on every connection it has. Each app is a process of
//! its own, so that a check can stop one (SIGSTOP). Its input is a line of JSON a change, and `set`
//! is printed after each:
//! - `{"icon":"/a","says":{"Title":"A","IconPixmap":{"pictures":[[32,32,[255,1,2,3]]]}}}`: an icon there,
//!   and its properties. A text, a number (`i`) or yes and no is itself; a picture is its width, its
//!   height, one pixel (alpha first) and, if another number of bytes is to be sent, that; `{"bytes":N}`
//!   is one array of N bytes, and `{"path":"/menu"}` where an object is. `"says":null` takes the icon away.
//! - `{"menuAt":"/menu","menu":[…]}`: a menu there, on every connection it has; the rest of the line is what
//!   kit-system-fake-menus takes, which prints each call that comes for it.
//! - `{"connect":2}`: opens so many connections more, and prints `is` for each. `"from":N` in the others
//!   is the connection that does it, 0 the first.
//! - `{"register":"/a"}`: to the watcher, with that text; `"times":N` as often, one after the other.
//!   Prints `done`, or `refused` with the error's name, or `silent` after 3 s. `{"host":"a.b"}` is as
//!   a host. With `"at":":1.5"` it is asked of that connection, whatever name it has.
//! - `{"take":"a.b"}`: a name of the bus; prints `taken` or `not taken`. `{"release":"a.b"}` gives it
//!   back. `{"close":true}`: closes that connection.
//! - `{"signal":"NewTitle","icon":"/a"}`: says it, `"times":N` times without a pause, to `"to"` alone if
//!   that is there.
//! - `{"titles":N,"icon":"/a"}`: N titles, a millisecond apart, each said.
//! - `{"ask":"RegisteredStatusNotifierItems"}`: prints `told` and the watcher's answer, or `refused`; of all
//!   its properties with `"ask":"*"`; of a number in an interface's place with `"ask":"#"`; its description with
//!   `"ask":"Introspect"`.
//! - `{"listen":true}`: prints `heard` and the name of every signal that is said at the watcher's path.
//! - `{"churn":N}`: N times a new connection registers `/a` and goes; prints `churned` and how many were taken.
//! - `{"crowd":N}`: N connections more, that register four icons each all at once; prints `crowding` as all of
//!   that is sent, and waits for no answer.
//! - `{"late":true}`: a read is answered by what is there as it comes, but not before `{"late":false}`.
//! - `{"slow":1800}`: each read is answered so many milliseconds later, one after the other.
//! - `{"error":"a.b.C"}`: every read is answered with that error; `null` ends it.
//! - It prints `token /a TEXT` for each token that it is given for an icon.
//! - `{"hold":true}`: answers no read from now on. `{"sayReads":true}`: prints `read /a Title` for each.
use std::collections::HashMap;
use std::io::BufRead;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_lite::StreamExt;
use kit_system_fake_menus::Menu;
use serde_json::{Map, Value as Json, json};
use tokio::sync::Notify;
use zbus::message::{Message, Type};
use zbus::zvariant::{ObjectPath, OwnedValue, Value};
use zbus::{Connection, MessageStream};

const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const WATCHER_PATH: &str = "/StatusNotifierWatcher";
const ICON: &str = "org.kde.StatusNotifierItem";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

#[derive(Default)]
struct State {
    icons: HashMap<String, Map<String, Json>>,
    menus: HashMap<String, Menu>,
    is_held: bool,
    is_late: bool,
    slow: u64,
    /// Told as reads are answered again.
    answers: Arc<Notify>,
    is_saying_reads: bool,
    error: Option<String>,
}

type Shared = Arc<Mutex<State>>;

fn number(of: &Json) -> usize {
    of.as_u64().unwrap() as usize
}

fn value(of: &Json) -> Value<'static> {
    if let Some(pictures) = of["pictures"].as_array() {
        let picture = |sent: &Json| {
            let (width, height) = (sent[0].as_i64().unwrap() as i32, sent[1].as_i64().unwrap() as i32);
            let pixel: Vec<u8> = sent[2].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
            let bytes = sent[3].as_u64().map_or((width * height * 4) as usize, |bytes| bytes as usize);
            (width, height, pixel.into_iter().cycle().take(bytes).collect::<Vec<u8>>())
        };
        return Value::from(pictures.iter().map(picture).collect::<Vec<_>>());
    }
    if let Some(path) = of["path"].as_str() {
        return Value::from(ObjectPath::try_from(path.to_string()).unwrap());
    }
    match of {
        Json::Bool(is) => Value::from(*is),
        Json::Number(n) => Value::from(n.as_i64().unwrap() as i32),
        Json::String(text) => Value::from(text.clone()),
        other => Value::from(vec![7u8; number(&other["bytes"])]),
    }
}

/// Answers the reads of one connection until it is closed.
async fn answer(conn: Connection, state: Shared) {
    let mut heard = MessageStream::from(&conn);
    while let Some(Ok(message)) = heard.next().await {
        if message.message_type() != Type::MethodCall {
            continue;
        }
        let header = message.header();
        let path = header.path().map(ToString::to_string).unwrap_or_default();
        let menu = state.lock().unwrap().menus.get(&path).cloned();
        if let Some(menu) = menu {
            // (Beside the reads: one that is slow holds up no other call.)
            let (conn, call) = (conn.clone(), message.clone());
            tokio::spawn(async move { menu.answer(&conn, &call).await.expect("a call as the menus have them") });
            continue;
        }
        if header.member().is_some_and(|name| name == "ProvideXdgActivationToken") {
            // (In a task, as what a menu prints: so the two are printed as they came.)
            let token = message.body().deserialize::<(String,)>().expect("a token").0;
            tokio::spawn(async move { println!("token {path} {token}") });
            continue;
        }
        let name = message.body().deserialize::<(String, String)>().map(|(_, name)| name).unwrap_or_default();
        let (found, error) = {
            let state = state.lock().unwrap();
            if state.is_saying_reads {
                println!("read {path} {name}");
            }
            if state.is_held {
                continue;
            }
            (state.icons.get(&path).map(|says| says.get(&name).map(value)), state.error.clone())
        };
        // (Waited for from before it is looked at, so that `false` is seen however soon `true` follows.)
        let answers = state.lock().unwrap().answers.clone();
        let answered = answers.notified();
        let is_late = state.lock().unwrap().is_late;
        if is_late {
            answered.await;
        }
        let slow = state.lock().unwrap().slow;
        tokio::time::sleep(Duration::from_millis(slow)).await;
        if let Some(error) = error {
            let _ = conn.reply_error(&header, error.as_str(), &"as it was told to").await;
            continue;
        }
        let answered = match found {
            Some(Some(value)) => conn.reply(&header, &value).await,
            Some(None) => conn.reply_error(&header, "org.freedesktop.DBus.Error.UnknownProperty", &"not said").await,
            None => conn.reply_error(&header, "org.freedesktop.DBus.Error.UnknownObject", &"no such icon").await,
        };
        if answered.is_err() {
            return;
        }
    }
}

/// A call of the watcher's: its answer, or what is printed for none.
async fn call<B: zbus::export::serde::Serialize + zbus::zvariant::DynamicType>(conn: &Connection, interface: &str, method: &str, body: &B) -> Result<Message, String> {
    call_at(conn, WATCHER, interface, method, body).await
}

async fn call_at<B: zbus::export::serde::Serialize + zbus::zvariant::DynamicType>(conn: &Connection, at: &str, interface: &str, method: &str, body: &B) -> Result<Message, String> {
    let call = conn.call_method(Some(at), WATCHER_PATH, Some(interface), method, body);
    match tokio::time::timeout(Duration::from_secs(3), call).await {
        Ok(Ok(reply)) => Ok(reply),
        Ok(Err(zbus::Error::MethodError(name, ..))) => Err(format!("refused {}", name.as_str())),
        Ok(Err(error)) => Err(format!("failed {error}")),
        Err(_) => Err("silent".into()),
    }
}

async fn ask(conn: &Connection, what: &str) -> Result<Json, String> {
    let plain = |value: &OwnedValue| match &**value {
        Value::Bool(is) => json!(is),
        Value::I32(n) => json!(n),
        Value::Array(all) => all.iter().map(|one| if let Value::Str(text) = one { json!(text.as_str()) } else { Json::Null }).collect(),
        _ => Json::Null,
    };
    Ok(match what {
        "*" => {
            let all: HashMap<String, OwnedValue> = call(conn, PROPERTIES, "GetAll", &(WATCHER,)).await?.body().deserialize().unwrap();
            all.iter().map(|(name, value)| (name.clone(), plain(value))).collect::<Map<_, _>>().into()
        }
        "#" => call(conn, PROPERTIES, "GetAll", &(7i32,)).await.map(|_| Json::Null)?,
        "Introspect" => call(conn, "org.freedesktop.DBus.Introspectable", what, &()).await?.body().deserialize::<String>().unwrap().into(),
        name => plain(&call(conn, PROPERTIES, "Get", &(WATCHER, name)).await?.body().deserialize().unwrap()),
    })
}

struct App {
    state: Shared,
    connections: Vec<Connection>,
}

impl App {
    async fn connect(&mut self) -> zbus::Result<()> {
        let conn = Connection::session().await?;
        println!("is {} {}", conn.unique_name().unwrap(), std::process::id());
        tokio::spawn(answer(conn.clone(), self.state.clone()));
        self.connections.push(conn);
        Ok(())
    }

    async fn say(&self, conn: &Connection, line: &Json, signal: &str) -> zbus::Result<()> {
        conn.emit_signal(line["to"].as_str(), line["icon"].as_str().unwrap(), ICON, signal, &()).await
    }

    async fn line(&mut self, line: &Json) -> zbus::Result<()> {
        for _ in 0..line["connect"].as_u64().unwrap_or(0) {
            self.connect().await?;
        }
        let from = line["from"].as_u64().unwrap_or(0) as usize;
        let conn = self.connections[from].clone();
        if let Some(path) = line["menuAt"].as_str() {
            let menu = self.state.lock().unwrap().menus.entry(path.into()).or_default().clone();
            return menu.take(line, &conn, path).await;
        }
        let times = line["times"].as_u64().unwrap_or(1);
        if let Some(is) = line["hold"].as_bool() {
            self.state.lock().unwrap().is_held = is;
        }
        if let Some(is) = line["late"].as_bool() {
            let mut state = self.state.lock().unwrap();
            state.is_late = is;
            if !is {
                state.answers.notify_waiters();
            }
        }
        if let Some(slow) = line["slow"].as_u64() {
            self.state.lock().unwrap().slow = slow;
        }
        if let Some(error) = line.get("error") {
            self.state.lock().unwrap().error = error.as_str().map(Into::into);
        }
        if let Some(is) = line["sayReads"].as_bool() {
            self.state.lock().unwrap().is_saying_reads = is;
        }
        if let (Some(path), Some(says)) = (line["icon"].as_str(), line.get("says")) {
            let icons = &mut self.state.lock().unwrap().icons;
            match says.as_object() {
                Some(says) => icons.insert(path.into(), says.clone()),
                None => icons.remove(path),
            };
        }
        if let Some(name) = line["take"].as_str() {
            println!("{}", if conn.request_name(name).await.is_ok() { "taken" } else { "not taken" });
        }
        if let Some(name) = line["release"].as_str() {
            conn.release_name(name).await?;
        }
        for (key, method) in [("register", "RegisterStatusNotifierItem"), ("host", "RegisterStatusNotifierHost")] {
            if let Some(text) = line[key].as_str() {
                for _ in 0..times {
                    let at = line["at"].as_str().unwrap_or(WATCHER);
                    println!("{}", call_at(&conn, at, WATCHER, method, &(text,)).await.map_or_else(|why| why, |_| "done".into()));
                }
            }
        }
        if let Some(signal) = line["signal"].as_str() {
            for _ in 0..times {
                self.say(&conn, line, signal).await?;
            }
        }
        for n in 0..line["titles"].as_u64().unwrap_or(0) {
            self.state.lock().unwrap().icons.get_mut(line["icon"].as_str().unwrap()).unwrap().insert("Title".into(), format!("Title {n}").into());
            self.say(&conn, line, "NewTitle").await?;
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        if let Some(what) = line["ask"].as_str() {
            println!("{}", ask(&conn, what).await.map_or_else(|why| why, |told| format!("told {told}")));
        }
        if line["listen"] == true {
            let rule = zbus::MatchRule::builder().msg_type(Type::Signal).path(WATCHER_PATH)?.build();
            let mut heard = MessageStream::for_match_rule(rule, &conn, None).await?;
            tokio::spawn(async move {
                while let Some(Ok(signal)) = heard.next().await {
                    println!("heard {}", signal.header().member().unwrap());
                }
            });
        }
        if let Some(count) = line["churn"].as_u64() {
            let mut taken = 0;
            for _ in 0..count {
                let one = Connection::session().await?;
                tokio::spawn(answer(one.clone(), self.state.clone()));
                taken += u64::from(call(&one, WATCHER, "RegisterStatusNotifierItem", &("/a",)).await.is_ok());
                tokio::time::sleep(Duration::from_millis(20)).await;
                one.close().await?;
            }
            println!("churned {taken}");
        }
        if let Some(count) = line["crowd"].as_u64() {
            let first = self.connections.len();
            for _ in 0..count {
                self.connect().await?;
            }
            for one in &self.connections[first..] {
                for path in ["/a", "/b", "/c", "/d"] {
                    let call = Message::method_call(WATCHER_PATH, "RegisterStatusNotifierItem")?.destination(WATCHER)?.interface(WATCHER)?;
                    one.send(&call.build(&(path,))?).await?;
                }
            }
            println!("crowding");
        }
        if line["close"] == true {
            self.connections.remove(from).close().await?;
        }
        Ok(())
    }
}

async fn run() -> zbus::Result<()> {
    let (tx, mut lines) = tokio::sync::mpsc::unbounded_channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            let _ = tx.send(serde_json::from_str::<Json>(&line).expect("a line of JSON"));
        }
    });
    let mut app = App { state: Shared::default(), connections: Vec::new() };
    app.connect().await?;
    while let Some(line) = lines.recv().await {
        app.line(&line).await?;
        println!("set");
    }
    Ok(())
}

fn main() {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(run()).unwrap();
}
