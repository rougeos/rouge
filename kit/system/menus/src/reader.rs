//! The menu of the window in front: a task of its own, so that an app that does not answer holds up
//! nothing else. It ends with the window's being in front.
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use futures_lite::{StreamExt, future};
use kit_system::lines;
use serde_json::{Value as Json, json};
use tokio::sync::Notify;
use tokio::sync::mpsc::{Receiver, Sender, channel};
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep, timeout};
use zbus::message::{Flags, Message, Type};
use zbus::zvariant::Value;
use zbus::{Connection, MatchRule, MessageStream};

use crate::{ANSWER, menu};

const MENU: &str = "com.canonical.dbusmenu";
/// What the shell may ask before an answer.
const ASKS: usize = 16;
/// Changes that come together are read once.
const GATHER: Duration = Duration::from_millis(50);
/// The signals heard in a second. Past them the app is not listened to for a second, then read once.
const SIGNALS: u32 = 20;
/// Of the whole menu: how long reading it may take, and the menus an app is asked to fill.
const ALL: Duration = Duration::from_secs(3);
const FILLED: usize = 64;

/// A menu on the bus: a connection's own name, and an object there.
#[derive(Clone, Debug, PartialEq)]
pub struct Address {
    pub name: String,
    pub path: String,
}

impl Address {
    /// Tells the app of something the person did, once. No answer is wanted.
    pub async fn event(&self, conn: &Connection, id: i32, what: &str) {
        let message = || -> zbus::Result<Message> {
            let call = Message::method_call(self.path.as_str(), "Event")?.destination(self.name.as_str())?.interface(MENU)?;
            call.with_flags(Flags::NoReplyExpected)?.build(&(id, what, Value::from(0i32), 0u32))
        };
        if let Ok(message) = message() {
            let _ = timeout(ANSWER, conn.send(&message)).await;
        }
    }
}

pub enum Ask {
    Open(i32),
    Close(i32),
    All,
}

/// A task that ends with its owner.
struct Task(JoinHandle<()>);

impl Drop for Task {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// A menu being read.
pub struct Menu {
    pub address: Address,
    asks: Sender<Ask>,
    _task: Task,
}

impl Menu {
    /// `address` is certain to be the window's own.
    pub fn read(conn: Connection, window: u64, address: Address) -> Menu {
        let (asks, heard) = channel(ASKS);
        let reader = Reader { conn, window, address: address.clone(), top: String::new(), open: Vec::new() };
        Menu { address, asks, _task: Task(tokio::spawn(reader.run(heard))) }
    }

    /// (With so many waiting, the app does not answer, and the shell hears so of the first.)
    pub fn ask(&self, ask: Ask) {
        let _ = self.asks.try_send(ask);
    }
}

/// Why there is nothing to show.
enum Nothing {
    /// The app did not answer in time.
    Silent,
    /// It has no such menu, or what it said cannot be read.
    None,
}

struct Reader {
    conn: Connection,
    window: u64,
    address: Address,
    /// What was told last of the top menus, and of each menu that is open.
    top: String,
    open: Vec<(i32, String)>,
}

impl Reader {
    async fn run(mut self, mut asks: Receiver<Ask>) {
        let changed = Arc::new(Notify::new());
        // (Before the first reading, so that no change is missed.)
        let _signals = match timeout(ANSWER, signals(&self.conn, &self.address)).await {
            Ok(Ok(first)) => Some(Task(tokio::spawn(listen(self.conn.clone(), self.address.clone(), first, changed.clone())))),
            _ => None,
        };
        self.read_top().await;
        loop {
            let change = async {
                changed.notified().await;
                None
            };
            match future::or(async { Some(asks.recv().await) }, change).await {
                Some(None) => return,
                Some(Some(Ask::Open(id))) => self.open(id).await,
                Some(Some(Ask::Close(id))) => {
                    self.open.retain(|(open, _)| *open != id);
                    self.address.event(&self.conn, id, "closed").await;
                }
                Some(Some(Ask::All)) => {
                    let all = self.all().await;
                    self.tell(json!({ "all": true }), all);
                }
                None => {
                    sleep(GATHER).await;
                    self.read_top().await;
                    // (`AboutToShow` is not asked again: an app may answer it with a change.)
                    for i in 0..self.open.len() {
                        self.read_open(i).await;
                    }
                }
            }
        }
    }

    async fn read_top(&mut self) {
        let items = self.layout(0, 1).await;
        let told = self.line(json!({}), items);
        tell_new(&mut self.top, &told);
    }

    async fn open(&mut self, id: i32) {
        self.open.retain(|(open, _)| *open != id);
        if self.open.len() < menu::DEPTH {
            self.open.push((id, String::new()));
            if let Err(Nothing::Silent) = self.about_to_show(id).await {
                return self.tell(json!({ "menu": id }), Err(Nothing::Silent));
            }
            self.read_open(self.open.len() - 1).await;
            self.address.event(&self.conn, id, "opened").await;
        }
    }

    async fn read_open(&mut self, i: usize) {
        let id = self.open[i].0;
        let items = self.layout(id, 1).await;
        let told = self.line(json!({ "menu": id }), items);
        tell_new(&mut self.open[i].1, &told);
    }

    /// Everything. Some apps fill a menu only as it opens, so each is said to open first, and those
    /// in it that are still empty after it.
    async fn all(&self) -> Result<Vec<Json>, Nothing> {
        let start = Instant::now();
        let mut asked = BTreeSet::new();
        let mut items = self.layout(0, 1).await?;
        for _ in 0..menu::DEPTH {
            let mut ids = Vec::new();
            menu::unfilled(&items, &mut ids);
            ids.retain(|id| asked.len() < FILLED && asked.insert(*id));
            if ids.is_empty() {
                break;
            }
            for id in ids {
                if start.elapsed() > ALL {
                    return Ok(items);
                }
                self.about_to_show(id).await?;
            }
            items = self.layout(0, menu::DEPTH as i32).await?;
        }
        Ok(items)
    }

    /// An app that does not know the call has its menus filled.
    async fn about_to_show(&self, id: i32) -> Result<(), Nothing> {
        match self.call("AboutToShow", &(id,)).await {
            Err(Nothing::Silent) => Err(Nothing::Silent),
            _ => Ok(()),
        }
    }

    async fn layout(&self, id: i32, depth: i32) -> Result<Vec<Json>, Nothing> {
        let reply = self.call("GetLayout", &(id, depth, menu::PROPERTIES.as_slice())).await?;
        menu::items(&reply.body()).ok_or(Nothing::None)
    }

    async fn call<B: zbus::export::serde::Serialize + zbus::zvariant::DynamicType>(&self, method: &str, body: &B) -> Result<Message, Nothing> {
        let call = self.conn.call_method(Some(self.address.name.as_str()), self.address.path.as_str(), Some(MENU), method, body);
        match timeout(ANSWER, call).await {
            Ok(answer) => answer.map_err(|_| Nothing::None),
            Err(_) => Err(Nothing::Silent),
        }
    }

    fn line(&self, mut of: Json, items: Result<Vec<Json>, Nothing>) -> Json {
        of["window"] = self.window.into();
        of["state"] = match &items {
            Ok(_) => "ready",
            Err(Nothing::Silent) => "silent",
            Err(Nothing::None) => "none",
        }
        .into();
        if let Ok(items) = items {
            of["items"] = items.into();
        }
        of
    }

    fn tell(&self, of: Json, items: Result<Vec<Json>, Nothing>) {
        lines::send(&self.line(of, items));
    }
}

fn tell_new(last: &mut String, told: &Json) {
    let line = told.to_string();
    if line != *last {
        lines::send(told);
        *last = line;
    }
}

/// The menu's own signals: from its connection and its object only, since any sandbox can send one.
async fn signals(conn: &Connection, address: &Address) -> zbus::Result<MessageStream> {
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(address.name.as_str())?.path(address.path.as_str())?.interface(MENU)?;
    MessageStream::for_match_rule(rule.build(), conn, Some(ASKS)).await
}

/// Says that something changed, however many signals say so.
async fn listen(conn: Connection, address: Address, first: MessageStream, changed: Arc<Notify>) {
    let mut heard = first;
    loop {
        let (mut since, mut count) = (Instant::now(), 0);
        while let Some(Ok(_)) = heard.next().await {
            changed.notify_one();
            if since.elapsed() > Duration::from_secs(1) {
                (since, count) = (Instant::now(), 0);
            }
            count += 1;
            if count > SIGNALS {
                break;
            }
        }
        drop(heard);
        sleep(Duration::from_secs(1)).await;
        let Ok(again) = signals(&conn, &address).await else { return };
        heard = again;
        changed.notify_one();
    }
}
