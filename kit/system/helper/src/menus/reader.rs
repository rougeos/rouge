//! One menu: a task of its own, so that an app that does not answer holds up nothing else. It ends as its
//! `Menu` does, and what is open then is closed in the app.
use std::collections::BTreeSet;
use std::future::pending;
use std::sync::Arc;
use std::time::Duration;

use futures_lite::StreamExt;
use futures_lite::future::or;
use serde_json::{Value as Json, json};
use tokio::sync::{Notify, watch};
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep, sleep_until, timeout, timeout_at};
use zbus::message::{Flags, Message, Type};
use zbus::zvariant::Value;
use zbus::{Connection, MatchRule, MessageStream};

use super::{ANSWER, PAUSES, menu};

const MENU: &str = "com.canonical.dbusmenu";
/// The signals that wait to be heard.
const WAITING: usize = 16;
/// The menus that the shell can have open or have closed again before the app has answered.
const OPEN: usize = 64;
/// Changes that come together are read once.
const GATHER: Duration = Duration::from_millis(50);
/// Between two readings of a menu that is read whole ([`Begins::Open`]): each is a line of up to some hundred KB,
/// for a program that draws in the thread that takes it.
const BETWEEN: Duration = Duration::from_millis(250);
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

/// What the menu is, whose own number is 0.
#[derive(Clone, Copy, PartialEq)]
pub enum Begins {
    /// A bar: its menus are read, and each one's items as the person opens it.
    Closed,
    /// Itself a menu that the person has opened, and has open for as long as the [`Menu`] is kept: the app is told
    /// so, and it is read with all that is in it.
    Open,
}

/// Where the lines go: each once, as soon as it is another.
pub type Tell = Arc<dyn Fn(&Json) + Send + Sync>;

pub enum Ask {
    Open(i32),
    Close(i32),
    All,
}

/// A menu that is wanted open, and the how manieth it is: opened again it is another one.
#[derive(Clone, Copy, PartialEq)]
struct Open {
    id: i32,
    nth: u64,
}

/// What the person has open, as the shell said last. It is no queue: an app that is slow cannot make
/// a close get lost, and is not asked for what is closed again.
#[derive(Default)]
struct Wants {
    open: Vec<Open>,
    count: u64,
}

/// A task that ends with its owner.
pub struct Task(pub JoinHandle<()>);

impl Drop for Task {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// A menu being read.
pub struct Menu {
    pub app: App,
    of: Json,
    tell: Tell,
    /// The reader ends as this goes.
    wants: watch::Sender<Wants>,
    all: Option<Task>,
}

impl Menu {
    /// `address` is certain to be the app's own. Each line told of it has what is in `of`.
    pub fn read(conn: Connection, address: Address, begins: Begins, of: Json, tell: Tell) -> Menu {
        let app = App { conn, address };
        let (wants, wanted) = watch::channel(Wants::default());
        let reader = Reader {
            app: app.clone(),
            begins,
            of: of.clone(),
            tell: tell.clone(),
            wants: wanted,
            is_open: false,
            top: String::new(),
            read_at: Instant::now(),
            seen: Vec::new(),
        };
        tokio::spawn(reader.run());
        Menu { app, of, tell, wants, all: None }
    }

    pub fn ask(&mut self, ask: Ask) {
        match ask {
            Ask::Open(id) => self.wants.send_modify(|wants| {
                wants.open.retain(|open| open.id != id);
                if wants.open.len() >= OPEN {
                    wants.open.remove(0);
                }
                wants.count += 1;
                wants.open.push(Open { id, nth: wants.count });
            }),
            Ask::Close(id) => self.wants.send_modify(|wants| wants.open.retain(|open| open.id != id)),
            // (Beside the reader: what the person opens does not wait for it. One at a time.)
            Ask::All if self.all.as_ref().is_some_and(|all| !all.0.is_finished()) => {}
            Ask::All => {
                let (app, of, tell) = (self.app.clone(), self.of.clone(), self.tell.clone());
                self.all = Some(Task(tokio::spawn(async move {
                    let items = app.all().await;
                    tell(&line(&of, json!({ "all": true }), items));
                })));
            }
        }
    }
}

/// Why there is nothing to show.
#[derive(Debug, PartialEq)]
enum Nothing {
    /// The app did not answer in time.
    Silent,
    /// It has no such menu, or what it said cannot be read.
    None,
}

type Items = Result<Vec<Json>, Nothing>;

/// The calls to an app's menu.
#[derive(Clone)]
pub struct App {
    conn: Connection,
    pub address: Address,
}

impl App {
    /// Tells the app of something the person did, once: whether it may have been sent. No answer is
    /// wanted.
    pub async fn event(&self, id: i32, what: &str) -> bool {
        let message = || -> zbus::Result<Message> {
            let call = Message::method_call(self.address.path.as_str(), "Event")?.destination(self.address.name.as_str())?.interface(MENU)?;
            call.with_flags(Flags::NoReplyExpected)?.build(&(id, what, Value::from(0i32), 0u32))
        };
        let Ok(message) = message() else { return false };
        // (Out of time it may be on its way.)
        !matches!(timeout(ANSWER, self.conn.send(&message)).await, Ok(Err(_)))
    }

    /// An app that does not know the call has its menus filled.
    async fn about_to_show(&self, id: i32, until: Instant) -> Result<(), Nothing> {
        match self.call("AboutToShow", &(id,), until).await {
            Err(Nothing::Silent) => Err(Nothing::Silent),
            _ => Ok(()),
        }
    }

    /// The items of the menu `id`, itself `depth` menus deep, and of `levels` under it.
    async fn layout(&self, id: i32, depth: usize, levels: usize, until: Instant) -> Items {
        let reply = self.call("GetLayout", &(id, levels as i32, menu::PROPERTIES.as_slice()), until).await?;
        menu::items(&reply.body(), id, depth).ok_or(Nothing::None)
    }

    /// An answer comes within `ANSWER`, and before `until`.
    async fn call<B: zbus::export::serde::Serialize + zbus::zvariant::DynamicType>(&self, method: &str, body: &B, until: Instant) -> Result<Message, Nothing> {
        let call = self.conn.call_method(Some(self.address.name.as_str()), self.address.path.as_str(), Some(MENU), method, body);
        match timeout_at(until.min(Instant::now() + ANSWER), call).await {
            Ok(answer) => answer.map_err(|_| Nothing::None),
            Err(_) => Err(Nothing::Silent),
        }
    }

    /// Everything. Some apps fill a menu only as it opens, or bring it up to date then: so each of the
    /// bar's is said to open, and then those in it that are still empty. The last second is for
    /// reading what was filled; of an app that takes too long there is what it gave by then.
    async fn all(&self) -> Items {
        let until = Instant::now() + ALL;
        let mut asked = BTreeSet::new();
        let mut items = self.layout(0, 0, menu::DEPTH, until).await?;
        for round in 0..menu::DEPTH {
            let mut ids = if round == 0 { menu::menus(&items) } else { menu::unfilled(&items) };
            ids.retain(|id| asked.len() < FILLED && asked.insert(*id));
            if ids.is_empty() {
                break;
            }
            let mut is_slow = false;
            for id in ids {
                is_slow = is_slow || self.about_to_show(id, until - ANSWER).await.is_err();
            }
            match self.layout(0, 0, menu::DEPTH, until).await {
                Ok(more) => items = more,
                Err(_) => break,
            }
            if is_slow {
                break;
            }
        }
        Ok(items)
    }
}

/// A menu that was opened.
struct Seen {
    open: Open,
    /// The app knows of it, and it is read again at a change.
    is_open: bool,
    told: String,
}

struct Reader {
    app: App,
    begins: Begins,
    of: Json,
    tell: Tell,
    wants: watch::Receiver<Wants>,
    /// The app knows that its top is open ([`Begins::Open`]).
    is_open: bool,
    /// What was told last of the top menus, and when they were read.
    top: String,
    read_at: Instant,
    seen: Vec<Seen>,
}

/// What the reader has waited for.
enum Next {
    Wants,
    /// The app says that it changed something.
    Change,
    /// That is read now.
    Read,
    Again,
}

impl Reader {
    async fn run(mut self) {
        let changed = Arc::new(Notify::new());
        tokio::spawn(listen(self.app.clone(), changed.clone(), self.wants.clone()));
        // (Heard before it is read, so that no change is missed.)
        or(over(self.wants.clone()), async { _ = timeout(ANSWER, changed.notified()).await }).await;
        let mut pauses = PAUSES.iter();
        // An app may be on the bus before its menu is: when it is asked again.
        let mut again = None;
        // The app has changed something, which is read then.
        let mut due = None;
        let mut is_read = self.read_anew().await;
        while !is_over(&self.wants) {
            let wanted = self.wants.borrow_and_update().open.clone();
            // (The innermost first.)
            while let Some(i) = self.seen.iter().rposition(|seen| !wanted.contains(&seen.open)) {
                let gone = self.seen.remove(i);
                if gone.is_open {
                    self.app.event(gone.open.id, "closed").await;
                }
            }
            if let Some(open) = wanted.iter().find(|open| !self.seen.iter().any(|seen| seen.open == **open)) {
                self.open(*open).await;
                continue;
            }
            if is_read {
                (pauses, again) = (PAUSES.iter(), None);
            } else if again.is_none() {
                again = pauses.next().map(|pause| Instant::now() + *pause);
            }
            let is_due = async {
                match again {
                    Some(at) => sleep_until(at).await,
                    None => pending().await,
                }
                Next::Again
            };
            let change = async {
                match due {
                    Some(at) => {
                        sleep_until(at).await;
                        Next::Read
                    }
                    None => {
                        changed.notified().await;
                        Next::Change
                    }
                }
            };
            let mut wants = self.wants.clone();
            let asked = async {
                let _ = wants.changed().await;
                Next::Wants
            };
            let next = or(asked, or(change, is_due)).await;
            match next {
                Next::Wants => {}
                Next::Change => {
                    let between = if self.begins == Begins::Open { BETWEEN } else { Duration::ZERO };
                    due = Some((Instant::now() + GATHER).max(self.read_at + between));
                }
                // (It stays due if the person opened or closed one meanwhile.)
                Next::Read => {
                    if let Some(is) = self.read_again().await {
                        (is_read, due) = (is, None);
                    }
                }
                Next::Again => {
                    again = None;
                    is_read = self.read_anew().await;
                }
            }
        }
        for seen in self.seen.iter().rev().filter(|seen| seen.is_open) {
            self.app.event(seen.open.id, "closed").await;
        }
        if self.is_open {
            self.app.event(0, "closed").await;
        }
    }

    /// The top alone: whether it could be read. It ends as the `Menu` goes: the app is told at once then that it is
    /// closed, and not after it was opened again.
    async fn read_anew(&mut self) -> bool {
        let wants = self.wants.clone();
        let gone = async {
            over(wants).await;
            false
        };
        or(gone, self.read_top(Instant::now() + ANSWER)).await
    }

    /// The top menus and those that are open, within the time of one answer: whether the top could be
    /// read. None if the person opened or closed one meanwhile, which goes first.
    async fn read_again(&mut self) -> Option<bool> {
        let mut wants = self.wants.clone();
        let asked = async {
            let _ = wants.changed().await;
            None
        };
        let read = async {
            let until = Instant::now() + ANSWER;
            let is_read = self.read_top(until).await;
            // (`AboutToShow` is not asked again: an app may answer it with a change.)
            let mut depth = 0;
            for i in 0..self.seen.len() {
                if self.seen[i].is_open {
                    depth += 1;
                    let items = self.app.layout(self.seen[i].open.id, depth, 1, until).await;
                    self.tell_open(i, items);
                }
            }
            Some(is_read)
        };
        or(asked, read).await
    }

    /// Whether it could be read.
    async fn read_top(&mut self, until: Instant) -> bool {
        let items = match self.begins {
            Begins::Closed => self.app.layout(0, 0, 1, until).await,
            Begins::Open => self.read_open(until).await,
        };
        self.read_at = Instant::now();
        let is_read = items.is_ok();
        let told = line(&self.of, json!({}), items);
        tell_new(&self.wants, &self.tell, &mut self.top, &told);
        is_read
    }

    /// The top as a menu that is open: opened at first, as `open` does it, and again if it could not be read.
    async fn read_open(&mut self, until: Instant) -> Items {
        if !self.is_open {
            self.app.about_to_show(0, until).await?;
            self.is_open = true;
            self.app.event(0, "opened").await;
        }
        let items = self.app.layout(0, 0, menu::DEPTH, until).await;
        if items.is_err() {
            self.app.event(0, "closed").await;
            // (Afterwards: this can end at any wait, as the person asks for something else, and the app is told then.)
            self.is_open = false;
        }
        items
    }

    /// Within the time of one answer, whatever it takes, unless the person closes it before.
    async fn open(&mut self, open: Open) {
        let depth = 1 + self.seen.iter().filter(|seen| seen.is_open).count();
        self.seen.push(Seen { open, is_open: false, told: String::new() });
        let i = self.seen.len() - 1;
        if depth >= menu::DEPTH {
            return self.tell_open(i, Err(Nothing::None));
        }
        let mut wants = self.wants.clone();
        let closed = async {
            let _ = wants.wait_for(|wants| !wants.open.contains(&open)).await;
            None
        };
        let (app, is_open) = (&self.app, &mut self.seen[i].is_open);
        let read = async {
            let until = Instant::now() + ANSWER;
            if let Err(why) = app.about_to_show(open.id, until).await {
                return Some(Err(why));
            }
            // Before it is read: an app may tell of changes only while it knows that it is open.
            *is_open = true;
            app.event(open.id, "opened").await;
            Some(app.layout(open.id, depth, 1, until).await)
        };
        let Some(items) = or(closed, read).await else { return };
        // One that cannot be shown is not open.
        if items.is_err() && std::mem::take(&mut self.seen[i].is_open) {
            self.app.event(open.id, "closed").await;
        }
        self.tell_open(i, items);
    }

    fn tell_open(&mut self, i: usize, items: Items) {
        let seen = &mut self.seen[i];
        let told = line(&self.of, json!({ "menu": seen.open.id }), items);
        tell_new(&self.wants, &self.tell, &mut seen.told, &told);
    }
}

fn line(of: &Json, more: Json, items: Items) -> Json {
    let mut line = of.clone();
    for (name, value) in more.as_object().into_iter().flatten() {
        line[name] = value.clone();
    }
    line["state"] = match &items {
        Ok(_) => "ready",
        Err(Nothing::Silent) => "silent",
        Err(Nothing::None) => "none",
    }
    .into();
    if let Ok(items) = items {
        line["items"] = items.into();
    }
    line
}

fn tell_new(wants: &watch::Receiver<Wants>, tell: &Tell, last: &mut String, told: &Json) {
    let line = told.to_string();
    if line != *last && !is_over(wants) {
        tell(told);
        *last = line;
    }
}

fn is_over(wants: &watch::Receiver<Wants>) -> bool {
    wants.has_changed().is_err()
}

/// Until the `Menu` goes.
async fn over(mut wants: watch::Receiver<Wants>) {
    while wants.changed().await.is_ok() {}
}

/// The menu's own signals: from its connection and its object only, since any sandbox can send one.
async fn signals(app: &App) -> zbus::Result<MessageStream> {
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(app.address.name.as_str())?.path(app.address.path.as_str())?.interface(MENU)?;
    MessageStream::for_match_rule(rule.build(), &app.conn, Some(WAITING)).await
}

/// Says that something changed, however many signals say so, and each time it begins to listen.
async fn listen(app: App, changed: Arc<Notify>, wants: watch::Receiver<Wants>) {
    let mut pauses = PAUSES.iter();
    loop {
        // (Never given up halfway: the bus would keep a subscription that nobody knows of.)
        let heard = signals(&app).await;
        if is_over(&wants) {
            return;
        }
        let pause = match heard {
            Ok(heard) => {
                pauses = PAUSES.iter();
                changed.notify_one();
                or(hear(heard, &changed), over(wants.clone())).await;
                Duration::from_secs(1)
            }
            Err(_) => match pauses.next() {
                Some(pause) => *pause,
                None => return,
            },
        };
        or(sleep(pause), over(wants.clone())).await;
        if is_over(&wants) {
            return;
        }
    }
}

/// Until the app says too much.
async fn hear(mut signals: MessageStream, changed: &Notify) {
    let (mut since, mut count) = (Instant::now(), 0);
    while let Some(Ok(_)) = signals.next().await {
        if since.elapsed() > Duration::from_secs(1) {
            (since, count) = (Instant::now(), 0);
        }
        count += 1;
        if count > SIGNALS {
            return;
        }
        changed.notify_one();
    }
}
