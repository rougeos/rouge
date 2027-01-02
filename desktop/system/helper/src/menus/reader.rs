//! One menu: a task of its own, so that an app that does not answer holds up nothing else. It ends as its
//! `Menu` does, and what is open then is closed in the app.
use std::collections::BTreeSet;
use std::hash::{BuildHasher, RandomState};
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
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
/// The signals that wait to be heard: one says as much as many, and it can be long and bring files.
const WAITING: usize = 1;
/// A bar's titles that change without end: after so many changes, each within `STEADY` of the one before, the
/// rest between two readings doubles with each, up to `BETWEEN` times two to the `SLOWEST`.
const FREE: u32 = 8;
const STEADY: Duration = Duration::from_secs(10);
const SLOWEST: u32 = 4;
/// The menus that the shell can have open or have closed again before the app has answered.
const OPEN: usize = 64;
/// Changes that come together are read once.
const GATHER: Duration = Duration::from_millis(50);
/// From the end of one reading of a menu to the next one of it. It can be a long line, also of the titles alone, for a program
/// that draws in the thread that takes it.
const BETWEEN: Duration = Duration::from_millis(250);
/// The signals heard in a second. Past them the app is not listened to for a second, then read once.
const SIGNALS: u32 = 20;
/// Of the whole menu: how long reading it may take. Of that and of a menu that is open: the menus an app is asked to fill.
const ALL: Duration = Duration::from_secs(3);
const FILLED: usize = 64;
/// So long a menu that was read waits for the menus in it to be filled, and is told with them. After that it is told as it was
/// read, and again once they are filled.
const AT_ONCE: Duration = Duration::from_millis(50);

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
    /// The whole menu, by this number: the answer has it.
    All(u64),
    /// These menus in it came empty: the app is told that each opens, once for as long as the [`Menu`] is kept, and
    /// the reader reads anew after it. It alone tells what is in the menu.
    Fill(Vec<i32>),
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
    begins: Begins,
    is_open: Arc<AtomicBool>,
    all: Option<Task>,
    changed: Arc<Notify>,
    filled: BTreeSet<i32>,
    fill: Option<Task>,
    reader: JoinHandle<()>,
}

impl Menu {
    /// `address` is certain to be the app's own. Each line told of it has what is in `of`.
    pub fn read(conn: Connection, address: Address, begins: Begins, of: Json, tell: Tell) -> Menu {
        let app = App { conn, address };
        let (wants, wanted) = watch::channel(Wants::default());
        let (is_open, changed) = (Arc::new(AtomicBool::new(false)), Arc::new(Notify::new()));
        let reader = Reader {
            app: app.clone(),
            begins,
            of: of.clone(),
            tell: tell.clone(),
            wants: wanted,
            is_open: is_open.clone(),
            // (Now, then as the app has changed something.)
            top: Told { due: Some(Instant::now()), ..Told::new() },
            pauses: PAUSES.iter(),
            rest: BETWEEN,
            changes: 0,
            changed_at: Instant::now(),
            seen: Vec::new(),
            hash: RandomState::new(),
        };
        let reader = tokio::spawn(reader.run(changed.clone()));
        Menu { app, of, tell, wants, begins, is_open, all: None, changed, filled: BTreeSet::new(), fill: None, reader }
    }

    /// What is open is closed in the app, and the task ends with that.
    pub fn end(self) -> Task {
        Task(self.reader)
    }

    pub fn ask(&mut self, ask: Ask) {
        match ask {
            // (The top is no menu that is opened in it.)
            Ask::Open(0) => {}
            Ask::Open(id) => self.wants.send_modify(|wants| {
                wants.open.retain(|open| open.id != id);
                if wants.open.len() >= OPEN {
                    wants.open.remove(0);
                }
                wants.count += 1;
                wants.open.push(Open { id, nth: wants.count });
            }),
            Ask::Close(id) => self.wants.send_modify(|wants| wants.open.retain(|open| open.id != id)),
            // (An app that is told that its menu opens is asked nothing before.)
            Ask::All(_) if self.begins == Begins::Open && !self.is_open.load(Relaxed) => {}
            // (Beside the reader: what the person opens does not wait for it. One at a time: whoever asks again wants
            // the menu as it is now, and the reading before ends unanswered.)
            Ask::All(n) => {
                let (app, of, tell) = (self.app.clone(), self.of.clone(), self.tell.clone());
                self.all = Some(Task(tokio::spawn(async move {
                    let items = app.all().await;
                    tell(&line(&of, json!({ "all": n }), items));
                })));
            }
            // (One after the other, as they were asked for.)
            Ask::Fill(mut ids) => {
                ids.retain(|id| self.filled.len() < FILLED && self.filled.insert(*id));
                if ids.is_empty() {
                    return;
                }
                let (app, changed, before) = (self.app.clone(), self.changed.clone(), self.fill.take());
                self.fill = Some(Task(tokio::spawn(async move {
                    if let Some(mut before) = before {
                        _ = (&mut before.0).await;
                    }
                    let until = Instant::now() + ALL;
                    for id in ids {
                        if app.about_to_show(id, until).await.is_err() {
                            break;
                        }
                    }
                    changed.notify_one();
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

    /// The items of the menu `id`, itself `depth` menus deep, with all that is in them: a menu in it opens at once,
    /// and the app is not told that it does.
    async fn whole(&self, id: i32, depth: usize, until: Instant) -> Items {
        // (One level more than is shown: an app may say that an item is a menu by what is in it alone.)
        self.layout(id, depth, menu::DEPTH.saturating_sub(depth) + 1, until).await
    }

    /// The items of the menu `id`, itself `depth` menus deep, and of `levels` under it.
    async fn layout(&self, id: i32, depth: usize, levels: usize, until: Instant) -> Items {
        let reply = self.call("GetLayout", &(id, levels as i32, menu::PROPERTIES.as_slice()), until).await?;
        menu::items(&reply.body(), id, depth, levels).ok_or(Nothing::None)
    }

    /// An answer comes within `ANSWER`, and before `until`.
    async fn call<B: zbus::export::serde::Serialize + zbus::zvariant::DynamicType>(&self, method: &str, body: &B, until: Instant) -> Result<Message, Nothing> {
        let call = self.conn.call_method(Some(self.address.name.as_str()), self.address.path.as_str(), Some(MENU), method, body);
        match timeout_at(until.min(Instant::now() + ANSWER), call).await {
            // (One that is longer than is looked at is as one that cannot be read.)
            Ok(answer) => answer.ok().filter(|answer| answer.body().len() <= menu::REPLY).ok_or(Nothing::None),
            Err(_) => Err(Nothing::Silent),
        }
    }

    /// Everything. Some apps fill a menu only as it opens, or bring it up to date then: so each of the
    /// bar's is said to open, and then those in it that are still empty. The last second is for
    /// reading what was filled; of an app that takes too long there is what it gave by then.
    async fn all(&self) -> Items {
        let until = Instant::now() + ALL;
        let items = self.whole(0, 0, until).await?;
        let first = menu::menus(&items);
        Ok(self.fill(0, 0, items, first, &mut BTreeSet::new(), until).await)
    }

    /// The `items` of the menu `id`, itself `depth` menus deep, once the menus in it are filled: `first`, and then those that
    /// are still empty. `asked` are those that the app was asked for and that stayed empty: they are not asked for again. At
    /// most `FILLED` in one reading; an app that changes its menus pays for the next one itself. `until` includes the time to
    /// read them again.
    ///
    /// Here alone an app is asked to show menus that the person did not open (`AboutToShow`): the launcher finds what is in
    /// them, and in a menu that is open their rows are there before the person gets to them. It is told of none that it is
    /// open: `Event` is for what the person did.
    async fn fill(&self, id: i32, depth: usize, mut items: Vec<Json>, first: Vec<i32>, asked: &mut BTreeSet<i32>, until: Instant) -> Vec<Json> {
        asked.retain(|id| first.contains(id));
        let mut ids = first;
        for _ in depth..menu::DEPTH {
            // (With no time left to ask, nothing new comes of another reading.)
            if Instant::now() >= until - ANSWER {
                break;
            }
            let (before, mut is_slow) = (asked.len(), false);
            for id in ids {
                // (One that is left out, or given up while the app has not answered, is asked for the next time.)
                if is_slow || asked.len() >= FILLED {
                    break;
                }
                if !asked.contains(&id) {
                    is_slow = self.about_to_show(id, until - ANSWER).await.is_err();
                    asked.insert(id);
                }
            }
            if asked.len() == before {
                break;
            }
            match self.whole(id, depth, until).await {
                Ok(more) => items = more,
                Err(_) => break,
            }
            if is_slow {
                break;
            }
            ids = menu::unfilled(&items);
        }
        let empty = menu::unfilled(&items);
        asked.retain(|id| empty.contains(id));
        items
    }
}

/// What was told last of a menu.
struct Told {
    /// The line, by its hash: an app can make it a MB long, and many can be open.
    line: Option<u64>,
    /// The menus that are in it, each with how many menus deep it is.
    menus: Vec<(i32, usize)>,
    /// When it was read, and when it is read again.
    at: Instant,
    due: Option<Instant>,
}

impl Told {
    fn new() -> Told {
        Told { line: None, menus: Vec::new(), at: Instant::now(), due: None }
    }

    /// Read again from `at` on, and so long after it was read last, unless it is due as it is.
    fn again(&mut self, at: Instant, rest: Duration) {
        self.due.get_or_insert(at.max(self.at + rest));
    }

    fn is_due(&self) -> bool {
        self.due.is_some_and(|due| due <= Instant::now())
    }

    fn set_read(&mut self) {
        (self.at, self.due) = (Instant::now(), None);
    }
}

/// A menu that was opened.
struct Seen {
    open: Open,
    /// The app knows of it, and it is read again at a change.
    is_open: bool,
    told: Told,
    /// The menus in it that stayed empty as the app was asked for them.
    empty: BTreeSet<i32>,
}

struct Reader {
    app: App,
    begins: Begins,
    of: Json,
    tell: Tell,
    wants: watch::Receiver<Wants>,
    /// The app knows that its top is open ([`Begins::Open`]).
    is_open: Arc<AtomicBool>,
    top: Told,
    /// The next pauses of a top that cannot be read, and how long the top rests between two readings. A change waits for
    /// that too: an app may answer each opening with one.
    pauses: std::slice::Iter<'static, Duration>,
    rest: Duration,
    /// How often in a row a bar's titles have been others, and when they were last.
    changes: u32,
    changed_at: Instant,
    seen: Vec<Seen>,
    /// (Another for each menu: no app can find two lines with the same hash.)
    hash: RandomState,
}

/// What the reader has waited for.
enum Next {
    Wants,
    /// The app says that it changed something.
    Change,
    Read,
}

// `opened` and `closed` are sent to their end, whatever the person does meanwhile: what is noted of a menu is what was
// given to the connection. So they are in no `unless`.
impl Reader {
    async fn run(mut self, changed: Arc<Notify>) {
        tokio::spawn(listen(self.app.clone(), changed.clone(), self.wants.clone()));
        // (Heard before it is read, so that no change is missed.)
        or(over(self.wants.clone()), async { _ = timeout(ANSWER, changed.notified()).await }).await;
        while !is_over(&self.wants) {
            let wanted = self.wants.borrow_and_update().open.clone();
            // (The innermost first.)
            while let Some(i) = self.seen.iter().rposition(|seen| !wanted.contains(&seen.open)) {
                let gone = self.seen.remove(i);
                if gone.is_open {
                    self.app.event(gone.open.id, "closed").await;
                }
            }
            // (None before the top was read: there is nothing to open.)
            let new = wanted.iter().find(|open| self.top.line.is_some() && !self.seen.iter().any(|seen| seen.open == **open));
            if let Some(open) = new {
                self.open(*open).await;
                continue;
            }
            let due = self.seen.iter().map(|seen| seen.told.due).chain([self.top.due]).flatten().min();
            let read = async {
                match due {
                    Some(due) => sleep_until(due).await,
                    None => std::future::pending().await,
                }
                Next::Read
            };
            let change = async {
                changed.notified().await;
                Next::Change
            };
            let mut wants = self.wants.clone();
            let asked = async {
                let _ = wants.changed().await;
                Next::Wants
            };
            match or(asked, or(read, change)).await {
                Next::Wants => {}
                Next::Change => self.top.again(Instant::now() + GATHER, self.rest),
                // (What was not read stays due: what the person asks for goes first.)
                Next::Read => _ = self.read().await,
            }
        }
        for seen in self.seen.iter().rev().filter(|seen| seen.is_open) {
            self.app.event(seen.open.id, "closed").await;
        }
        // (A bar that was read is closed too: the app then says no more of what changes in it.)
        if self.is_open.load(Relaxed) || self.begins == Begins::Closed && self.top.line.is_some() {
            self.app.event(0, "closed").await;
        }
    }

    /// What is due, within the time of one answer: the top, and after it those that are open, each at its own time. None if
    /// the person opened or closed one meanwhile, or the `Menu` went.
    async fn read(&mut self) -> Option<()> {
        let mut until = Instant::now() + ANSWER;
        if self.top.is_due() {
            let mut items = self.read_top(until).await?;
            if self.begins == Begins::Closed {
                items = items.map(menu::bar);
            }
            self.top.set_read();
            let items_are_ready = items.is_ok();
            if items.is_ok() {
                self.pauses = PAUSES.iter();
                self.rest = BETWEEN;
            } else {
                // (An app may be on the bus before its menu is.)
                self.top.due = self.pauses.next().map(|pause| self.top.at + *pause);
                self.rest = PAUSES[PAUSES.len() - 1];
            }
            for seen in self.seen.iter_mut().filter(|seen| seen.is_open) {
                seen.told.again(self.top.at, BETWEEN);
            }
            self.top.menus = menu::inside(items.as_deref().unwrap_or_default(), 0);
            let told = line(&self.of, json!({}), items);
            let last = self.top.line;
            self.top.line = self.tell_new(last, &told);
            if self.begins == Begins::Closed && last.is_some() && self.top.line != last {
                self.changes = if self.changed_at.elapsed() < STEADY { self.changes.saturating_add(1) } else { 0 };
                self.changed_at = Instant::now();
            }
            if self.begins == Begins::Closed && items_are_ready && self.changed_at.elapsed() < STEADY {
                self.rest = BETWEEN * (1 << self.changes.saturating_sub(FREE).min(SLOWEST));
            }
        }
        // (`AboutToShow` is not asked again for the same menu: an app may answer it with a change.)
        for i in 0..self.seen.len() {
            if self.seen[i].told.is_due() {
                let id = self.seen[i].open.id;
                let (depth, items) = match self.depth(id) {
                    Some(depth) => (depth, unless(asked(&self.wants), self.app.whole(id, depth, until)).await?),
                    None => (0, Err(Nothing::None)),
                };
                if let Ok(items) = items {
                    self.tell_filled(i, items, depth).await;
                    // (The next one does not pay for the time that this one took to be filled.)
                    until = Instant::now() + ANSWER;
                } else {
                    self.tell_open(i, items, depth);
                }
            }
        }
        Some(())
    }

    /// One that is itself open is opened at first, as `open` does it, and again if it could not be read.
    async fn read_top(&mut self, until: Instant) -> Option<Items> {
        if self.begins == Begins::Closed {
            return unless(asked(&self.wants), self.app.layout(0, 0, 1, until)).await;
        }
        if !self.is_open.load(Relaxed) {
            if let Err(why) = unless(asked(&self.wants), self.app.about_to_show(0, until)).await? {
                return Some(Err(why));
            }
            let is_open = self.app.event(0, "opened").await;
            self.is_open.store(is_open, Relaxed);
            if !is_open {
                return Some(Err(Nothing::None));
            }
        }
        let items = unless(asked(&self.wants), self.app.whole(0, 0, until)).await?;
        if items.is_err() {
            let is_closed = self.app.event(0, "closed").await;
            self.is_open.store(!is_closed, Relaxed);
        }
        Some(items)
    }

    /// How many menus deep this one is, if it is in what was read. It can be in several menus that are open, each read at
    /// another time, and the app may have moved it: the last word counts. One that is too deep is no menu there (menu.rs).
    fn depth(&self, id: i32) -> Option<usize> {
        let told = std::iter::once(&self.top).chain(self.seen.iter().map(|seen| &seen.told));
        let copies = told.filter_map(|told| Some((told.at, told.menus.iter().find(|menu| menu.0 == id)?.1)));
        copies.max_by_key(|copy| copy.0).map(|copy| copy.1)
    }

    /// Within the time of one answer, whatever it takes, unless the person closes it before.
    async fn open(&mut self, open: Open) {
        let depth = self.depth(open.id);
        self.seen.push(Seen { open, is_open: false, told: Told::new(), empty: BTreeSet::new() });
        let i = self.seen.len() - 1;
        let Some(depth) = depth else { return self.tell_open(i, Err(Nothing::None), 0) };
        let until = Instant::now() + ANSWER;
        let wants = self.wants.clone();
        let closed = || {
            let mut wants = wants.clone();
            async move { _ = wants.wait_for(|wants| !wants.open.contains(&open)).await }
        };
        let items = match unless(closed(), self.app.about_to_show(open.id, until)).await {
            None => return,
            Some(Err(why)) => Err(why),
            Some(Ok(())) => {
                // Before it is read: an app may tell of changes only while it knows that it is open.
                self.seen[i].is_open = self.app.event(open.id, "opened").await;
                match unless(closed(), self.app.whole(open.id, depth, until)).await {
                    None => return,
                    Some(_) if !self.seen[i].is_open => Err(Nothing::None),
                    Some(items) => items,
                }
            }
        };
        // One that cannot be shown is not open.
        if items.is_err() && self.seen[i].is_open {
            self.seen[i].is_open = !self.app.event(open.id, "closed").await;
        }
        match items {
            Ok(items) => self.tell_filled(i, items, depth).await,
            Err(_) => self.tell_open(i, items, depth),
        }
    }

    /// Tells what is in an open menu, with the menus in it filled. Where that takes longer than `AT_ONCE` it is told as it was
    /// read, though a part may be filled by then, and once more at the end. It gives way to all that the person asks, and goes
    /// on after that, with the next reading.
    async fn tell_filled(&mut self, i: usize, items: Vec<Json>, depth: usize) {
        let first = menu::unfilled(&items);
        let mut empty = std::mem::take(&mut self.seen[i].empty);
        if first.is_empty() {
            return self.tell_open(i, Ok(items), depth);
        }
        let (app, open) = (self.app.clone(), self.seen[i].open);
        let filled = {
            let mut filling = pin!(app.fill(open.id, depth, items.clone(), first, &mut empty, Instant::now() + ANSWER * 2));
            match unless(asked(&self.wants), timeout(AT_ONCE, &mut filling)).await {
                Some(Ok(filled)) => Some(filled),
                // (It is closed as soon as this returns.)
                None if !self.wants.borrow().open.contains(&open) => return,
                _ => {
                    self.tell_open(i, Ok(items), depth);
                    unless(asked(&self.wants), filling).await
                }
            }
        };
        self.seen[i].empty = empty;
        match filled {
            Some(filled) => self.tell_open(i, Ok(filled), depth),
            None => self.seen[i].told.again(Instant::now(), BETWEEN),
        }
    }

    fn tell_open(&mut self, i: usize, items: Items, depth: usize) {
        let seen = &mut self.seen[i];
        seen.told.set_read();
        seen.told.menus = menu::inside(items.as_deref().unwrap_or_default(), depth);
        let (last, told) = (seen.told.line, line(&self.of, json!({ "menu": seen.open.id }), items));
        self.seen[i].told.line = self.tell_new(last, &told);
    }

    /// Tells this line if it is another than the last one, and returns which one was told last.
    fn tell_new(&self, last: Option<u64>, told: &Json) -> Option<u64> {
        let new = Some(self.hash.hash_one(told));
        if new == last || is_over(&self.wants) {
            return last;
        }
        (self.tell)(told);
        new
    }
}

/// `work`, and none if `end` comes first: it is given up then.
async fn unless<T>(end: impl Future<Output = ()>, work: impl Future<Output = T>) -> Option<T> {
    let ended = async {
        end.await;
        None
    };
    or(ended, async { Some(work.await) }).await
}

/// Until the person opens or closes one, or the `Menu` goes, since the reader looked last.
fn asked(wants: &watch::Receiver<Wants>) -> impl Future<Output = ()> + use<> {
    let mut wants = wants.clone();
    async move { _ = wants.changed().await }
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
        // (Never given up halfway: the bus would keep a subscription that nobody knows of. It waits for the bus alone,
        // and no app can hold it up.)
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
            // (Tried for as long as the menu is there: nothing else says that it changed.)
            Err(_) => after(&mut pauses),
        };
        or(sleep(pause), over(wants.clone())).await;
        if is_over(&wants) {
            return;
        }
    }
}

/// The next pause, and the last one again and again.
fn after(pauses: &mut std::slice::Iter<'_, Duration>) -> Duration {
    *pauses.next().unwrap_or(&PAUSES[PAUSES.len() - 1])
}

/// Until the app says too much.
async fn hear(mut signals: MessageStream, changed: &Notify) {
    let (mut since, mut count) = (Instant::now(), 0);
    while let Some(Ok(signal)) = signals.next().await {
        // (One that is longer than an answer may be says too much by itself.)
        if signal.body().len() > menu::REPLY {
            return;
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_that_cannot_be_heard_is_tried_for_as_long_as_it_is_open() {
        let mut pauses = PAUSES.iter();
        let seconds: Vec<u64> = (0..7).map(|_| after(&mut pauses).as_secs()).collect();
        assert_eq!(seconds, [1, 2, 4, 8, 8, 8, 8]);
    }
}
