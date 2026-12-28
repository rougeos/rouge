//! `rouge-menus`: the one program of the desktop that talks to the apps' menus (T741). The design is
//! kit/docs/proposals/app-commands-on-the-desktop.md.
//!
//! The shell starts it, writes lines of JSON to its standard input and reads such lines from its
//! standard output. It ends when its input ends, and when the bus does.
//!
//! In:
//! - `{"registered":{"name":":1.42","menus":[{"window":1,"path":"/menu/1"}]}}`: what a program before
//!   this one said last of that connection. Then
//! - `{"own":true}`: take the registrar's name (registrar.rs). Qt and Electron take the menus out of
//!   their windows once the name is there, so the shell asks for it only when it shows them.
//! - `{"front":{"window":12,"isOnly":true,"client":{…},"menus":{"service":"…","path":"…"}}}`: the window in
//!   front, as the compositor's feed has it, or `null`.
//! - `{"window":12,"binding":3,"open":5}` and `"close":5`: the person opened or closed that menu;
//!   `"all":true`: the whole menu is wanted, for the launcher; `"press":5`: the person chose that item,
//!   and the compositor has said that the app has the keyboard. Of a window that is not in front, or
//!   another binding than its present one: nothing is done.
//!
//! Out:
//! - `{"protocol":1}` first.
//! - `{"registrar":"owned"}`, or `"taken"`: another program has the name.
//! - `{"registered":{…}}`, as above: the menus of that connection now, for the shell to keep; none when
//!   it has gone.
//! - `{"window":12,"binding":3,"state":"ready","items":[…]}`: its top menus, again at each change; with
//!   `"menu":5`, the items of that open menu; with `"all":true`, everything. The state is `none` for
//!   a window with no menu to show, and `silent` for an app that did not answer in time.
//! - `{"window":12,"binding":3,"press":5,"state":"refused"}`: that press was not sent.
//!
//! A `binding` is a number for one window and one menu that were brought together, never used again:
//! an item's number means nothing in another menu, also if the window is the same.
//!
//! A press is sent once and never again. What an app says is shown to the person and never written to
//! a log, errors included.
//!
//! Nothing here waits for the bus but a press that is sent: whoever holds a name is asked for in a
//! task, and each menu has a reader of its own (reader.rs). So no app holds up another's.
mod menu;
mod reader;
mod registrar;
mod whose;

use std::collections::BTreeSet;
use std::future::Future;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use futures_lite::StreamExt;
use kit_system::{input, lines};
use serde_json::{Value as Json, json};
use tokio::sync::Semaphore;
use tokio::sync::mpsc::{Receiver, Sender, channel};
use tokio::time::error::Elapsed;
use tokio::time::{Instant, sleep, timeout, timeout_at};
use zbus::fdo::{RequestNameFlags, RequestNameReply};
use zbus::message::{Message, Type};
use zbus::{Connection, MatchRule, MessageStream};

use reader::{Address, Ask, Menu, Task};
use registrar::{Call, Entries, Then};
use whose::{Client, GroupOf, Who};

/// The lines' form.
const PROTOCOL: u32 = 1;
/// Changes of what is registered, or of who has a name, that come together change the menu in front
/// once, and are told once.
const GATHER: Duration = Duration::from_millis(50);
const TELL: Duration = Duration::from_secs(1);
/// The different lines of the log: an app can change what is wrong as often as it likes.
const REASONS: usize = 100;
/// How long an app has to answer, and the bus.
const ANSWER: Duration = Duration::from_secs(1);
/// What did not work is tried again after each of these, and then no more.
const PAUSES: [Duration; 4] = [Duration::from_secs(1), Duration::from_secs(2), Duration::from_secs(4), Duration::from_secs(8)];
/// What waits to be heard, and the answers that wait to be sent.
const WAITING: usize = 64;
const ANSWERS: usize = 1024;
/// The connections that the bus is asked about at once.
const ASKED: usize = 8;
const BUS: &str = "org.freedesktop.DBus";

/// What the program waits for.
enum Heard {
    Line(Json),
    /// Some program called the registrar.
    Call(Call),
    /// The bus says whose that connection is; none if it could not.
    Who(String, Option<Who>),
    /// A name has gone from the bus, or is another connection's now.
    Moved { name: String, is_gone: bool },
    /// The menu that was looked for, for that binding.
    Found(u64, Result<Address, &'static str>),
    /// Whether the registrar's name is ours; none if the bus did not say.
    Owned(Option<bool>),
    BusEnded,
}

/// `group_of`: a process's control group, which the checks stand in for.
pub fn run(group_of: GroupOf) -> ExitCode {
    kit_system::give_large_pieces_back();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .thread_keep_alive(Duration::from_millis(1))
        .build()
        .expect("a runtime of one thread");
    runtime.block_on(serve(group_of))
}

async fn serve(group_of: GroupOf) -> ExitCode {
    let (tx, mut heard) = channel(WAITING);
    let (answers, to_send) = channel(ANSWERS);
    let conn = match timeout(ANSWER * 3, connect(tx.clone(), answers.clone(), to_send)).await {
        Ok(Ok(conn)) => conn,
        Ok(Err(why)) => return failed(&why.to_string()),
        Err(_) => return failed("it does not answer"),
    };
    lines::send(&json!({ "protocol": PROTOCOL }));
    let lines_to = tx.clone();
    input::spawn(
        move |line| serde_json::from_slice(&line).map_or(true, |line| lines_to.blocking_send(Heard::Line(line)).is_ok()),
        || std::process::exit(0),
    );
    let mut desk = Desk {
        conn,
        group_of,
        tx,
        answers,
        asks: Arc::new(Semaphore::new(ASKED)),
        entries: Entries::default(),
        front: None,
        bindings: 0,
        changed: BTreeSet::new(),
        told: BTreeSet::new(),
        look_at: None,
        tell_at: None,
        reasons: BTreeSet::new(),
    };
    loop {
        let now = Instant::now();
        if desk.look_at.is_some_and(|at| at <= now) {
            desk.look_at = None;
            desk.choose();
        }
        if desk.tell_at.is_some_and(|at| at <= now) {
            desk.tell_registered();
        }
        let next = match [desk.look_at, desk.tell_at].into_iter().flatten().min() {
            Some(at) => timeout_at(at, heard.recv()).await,
            None => Ok(heard.recv().await),
        };
        let Ok(next) = next else { continue };
        let Some(next) = next else { return ExitCode::FAILURE };
        match next {
            Heard::Line(line) => desk.line(&line).await,
            Heard::Call(call) => {
                let then = desk.entries.call(call);
                desk.follow(then);
            }
            Heard::Who(name, who) => {
                let mut then = desk.entries.known(&name, who);
                // (One that the shell kept may have gone meanwhile.)
                if desk.told.contains(&name) && !desk.entries.has_menus(&name) {
                    then.changed = Some(name);
                }
                desk.follow(then);
            }
            Heard::Moved { name, is_gone } => desk.moved(&name, is_gone),
            Heard::Found(binding, found) => desk.found(binding, found),
            Heard::Owned(is_owned) => desk.owned(is_owned),
            Heard::BusEnded => return failed("it ended"),
        }
    }
}

fn failed(why: &str) -> ExitCode {
    eprintln!("rouge-menus: no session bus: {why}");
    ExitCode::FAILURE
}

/// The one connection, which serves the registrar and has no name yet.
async fn connect(tx: Sender<Heard>, answers: Sender<Message>, mut to_send: Receiver<Message>) -> zbus::Result<Connection> {
    let conn = zbus::connection::Builder::session()?.build().await?;
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
    let mut names = MessageStream::for_match_rule(rule.build(), &conn, None).await?;
    // (One at a time: a call can be as long as the bus allows, and is read whole before it is refused.)
    let mut calls = MessageStream::for_match_rule(MatchRule::builder().msg_type(Type::MethodCall).build(), &conn, Some(1)).await?;
    let sender = conn.clone();
    tokio::spawn(async move {
        while let Some(answer) = to_send.recv().await {
            let _ = sender.send(&answer).await;
        }
    });
    let calls_to = tx.clone();
    tokio::spawn(async move {
        while let Some(Ok(call)) = calls.next().await {
            match Call::read(call) {
                Ok(call) => _ = calls_to.send(Heard::Call(call)).await,
                Err(answer) => answer.into_iter().for_each(|answer| _ = answers.try_send(answer)),
            }
        }
    });
    tokio::spawn(async move {
        while let Some(Ok(signal)) = names.next().await {
            if let Ok((name, old, new)) = signal.body().deserialize::<(String, String, String)>()
                // (A connection that comes is news to nobody. A name may have been waited for.)
                && !(old.is_empty() && name.starts_with(':'))
            {
                let _ = tx.send(Heard::Moved { name, is_gone: new.is_empty() }).await;
            }
        }
        let _ = tx.send(Heard::BusEnded).await;
    });
    Ok(conn)
}

/// The window in front.
struct Front {
    window: u64,
    client: Option<Client>,
    /// The address the app gave the compositor.
    given: Option<(String, String)>,
    /// It is its program's only main window.
    is_only: bool,
    binding: u64,
    /// Where its menu is said to be: a name on the bus and a path.
    chosen: Option<(String, String)>,
    /// While it is looked up whether that is its own.
    looking: Option<Task>,
    menu: Option<Menu>,
}

impl Front {
    fn read(told: &Json) -> Option<Front> {
        let word = |name: &str| told["menus"][name].as_str().map(str::to_string);
        Some(Front {
            window: told["window"].as_u64()?,
            client: Client::read(&told["client"]),
            given: word("service").zip(word("path")),
            is_only: told["isOnly"] == true,
            binding: 0,
            chosen: None,
            looking: None,
            menu: None,
        })
    }

    fn is_same(&self, other: &Front) -> bool {
        self.window == other.window && self.client == other.client && self.given == other.given
    }

    /// Nothing is read or pressed there any more.
    fn let_go(&mut self) {
        (self.looking, self.menu) = (None, None);
    }

    fn line(&self) -> Json {
        json!({ "window": self.window, "binding": self.binding })
    }
}

struct Desk {
    conn: Connection,
    group_of: GroupOf,
    tx: Sender<Heard>,
    answers: Sender<Message>,
    asks: Arc<Semaphore>,
    entries: Entries,
    front: Option<Front>,
    /// The last binding's number.
    bindings: u64,
    /// The connections whose menus changed since the shell was told, and those that it was told have some.
    changed: BTreeSet<String>,
    told: BTreeSet<String>,
    /// When the menu in front is chosen again, and when the shell is told of `changed`.
    look_at: Option<Instant>,
    tell_at: Option<Instant>,
    /// Said in the log, each once.
    reasons: BTreeSet<String>,
}

impl Desk {
    async fn line(&mut self, line: &Json) {
        if let Some(told) = line.get("front") {
            let new = Front::read(told);
            if let (Some(new), Some(old)) = (&new, &mut self.front)
                && new.is_same(old)
            {
                old.is_only = new.is_only;
                return self.choose();
            }
            // (The one before ends here, with whatever it waited for.)
            self.front = new;
            return self.bind();
        }
        if let Some(kept) = line.get("registered") {
            let name = kept["name"].as_str().unwrap_or_default();
            for call in kept["menus"].as_array().into_iter().flatten().filter_map(|of| Call::kept(name, of)) {
                // (Told again if it is no more so.)
                self.told.insert(name.to_string());
                let then = self.entries.call(call);
                self.follow(then);
            }
            return;
        }
        if line["own"] == true {
            let (conn, tx) = (self.conn.clone(), self.tx.clone());
            tokio::spawn(async move { tx.send(Heard::Owned(own(&conn).await)).await });
            return;
        }
        let id = |name: &str| line[name].as_i64().and_then(|id| i32::try_from(id).ok());
        let front = self.front.as_mut().filter(|front| line["window"] == front.window && line["binding"] == front.binding);
        let menu = front.and_then(|front| front.menu.as_mut());
        if let Some(id) = id("press") {
            let is_sent = match menu {
                Some(menu) => menu.app.event(id, "clicked").await,
                None => false,
            };
            if !is_sent {
                lines::send(&json!({ "window": line["window"], "binding": line["binding"], "press": id, "state": "refused" }));
            }
        } else if let Some(menu) = menu {
            if let Some(id) = id("open") {
                menu.ask(Ask::Open(id));
            } else if let Some(id) = id("close") {
                menu.ask(Ask::Close(id));
            } else if line["all"] == true {
                menu.ask(Ask::All);
            }
        }
    }

    /// Where the registrar's change leads.
    fn follow(&mut self, then: Then) {
        // (With so many waiting the bus itself is held up, and a caller waits for none of them.)
        then.answers.into_iter().for_each(|answer| _ = self.answers.try_send(answer));
        if let Some(name) = then.ask {
            let (conn, group_of, tx, asks) = (self.conn.clone(), self.group_of, self.tx.clone(), self.asks.clone());
            tokio::spawn(async move {
                let ask = || async {
                    let _one = asks.acquire().await;
                    timeout(ANSWER, Who::behind(&conn, &name, group_of)).await
                };
                // (Qt 5 registers once: a bus that is slow is no reason to refuse it.)
                let who = until_said(ask).await.and_then(Result::ok);
                let _ = tx.send(Heard::Who(name, who)).await;
            });
        }
        if let Some(name) = then.changed {
            self.registered(name);
        }
    }

    /// The menus of that connection are others than before.
    fn registered(&mut self, name: String) {
        if let Some(front) = self.front.as_mut().filter(|front| front.given.is_none()) {
            let is_taken_back = front.chosen.take_if(|(n, path)| *n == name && !self.entries.has(n, path)).is_some();
            let is_its = front.client.as_ref().zip(self.entries.who(&name)).is_some_and(|(client, who)| client.is(who));
            if is_taken_back || is_its {
                self.look_at.get_or_insert_with(|| Instant::now() + GATHER);
            }
            // (At once: a press that comes now is for what is no more.)
            if is_taken_back {
                self.ends();
            }
        }
        self.changed.insert(name);
        self.tell_at.get_or_insert_with(|| Instant::now() + TELL);
    }

    fn tell_registered(&mut self) {
        self.tell_at = None;
        for name in std::mem::take(&mut self.changed) {
            let has_menus = self.entries.has_menus(&name);
            let was_told = self.told.remove(&name);
            // (One that came and went meanwhile was never told of.)
            if has_menus || was_told {
                lines::send(&self.entries.told(&name));
            }
            if has_menus {
                self.told.insert(name);
            }
        }
    }

    fn moved(&mut self, name: &str, is_gone: bool) {
        if is_gone && self.entries.gone(name) {
            self.registered(name.to_string());
        }
        if let Some(front) = self.front.as_mut().filter(|front| front.given.as_ref().is_some_and(|(given, _)| given == name)) {
            // Whoever has the name now is looked up anew.
            if !is_gone {
                front.chosen = None;
                self.look_at.get_or_insert_with(|| Instant::now() + GATHER);
            }
            self.ends();
        }
    }

    /// The menu in front is no more, and its window may still be there. (An app that ends is nothing for
    /// the log.)
    fn ends(&mut self) {
        let Some(front) = self.front.as_mut().filter(|front| front.menu.is_some() || front.looking.is_some()) else { return };
        self.bindings += 1;
        front.binding = self.bindings;
        front.let_go();
        self.nothing(None);
    }

    fn owned(&mut self, is_owned: Option<bool>) {
        match is_owned {
            Some(true) => {}
            Some(false) => eprintln!("rouge-menus: another program is the registrar of menus"),
            None => eprintln!("rouge-menus: the bus did not say who is the registrar of menus"),
        }
        lines::send(&json!({ "registrar": if is_owned == Some(true) { "owned" } else { "taken" } }));
        // (An app may have refused us before we had the name.)
        if is_owned == Some(true) {
            self.bind();
        }
    }

    /// Where the front window's menu is said to be; or why it has none, `None` for an app that names
    /// no menu.
    fn choice(&self, front: &Front) -> Result<(String, String), Option<&'static str>> {
        let Some(client) = &front.client else { return Err(front.given.as_ref().map(|_| "nothing says who it is")) };
        if let Some(given) = &front.given {
            return Ok(given.clone());
        }
        match self.entries.of(|who| client.is(who))[..] {
            [] => Err(None),
            // A registered menu is a program's and says nothing of the window it is for.
            [_] if !front.is_only => Err(Some("it has several windows and gave one menu for all")),
            [(name, path)] => Ok((name.to_string(), path.to_string())),
            _ => Err(Some("it registered several menus")),
        }
    }

    /// The front window's menu is chosen again, if it is another now.
    fn choose(&mut self) {
        if self.front.as_ref().is_some_and(|front| self.choice(front).ok() != front.chosen) {
            self.bind();
        }
    }

    /// Brings the front window and its menu together, under a new number.
    fn bind(&mut self) {
        let Some(front) = &self.front else { return };
        let choice = self.choice(front);
        self.bindings += 1;
        let (conn, group_of, tx, binding) = (self.conn.clone(), self.group_of, self.tx.clone(), self.bindings);
        let front = self.front.as_mut().expect("it is there");
        front.let_go();
        (front.binding, front.chosen) = (binding, choice.as_ref().ok().cloned());
        match (choice, front.client.clone()) {
            (Ok((service, path)), Some(client)) => {
                front.looking = Some(Task(tokio::spawn(async move {
                    let found = its_own(&conn, group_of, &client, &service, &path).await;
                    let _ = tx.send(Heard::Found(binding, found)).await;
                })));
            }
            (choice, _) => self.nothing(choice.err().flatten()),
        }
    }

    fn found(&mut self, binding: u64, found: Result<Address, &'static str>) {
        let Some(front) = self.front.as_mut().filter(|front| front.binding == binding && front.looking.is_some()) else { return };
        front.looking = None;
        match found {
            Ok(address) => front.menu = Some(Menu::read(self.conn.clone(), address, front.line())),
            Err(why) => self.nothing(Some(why)),
        }
    }

    /// The front window has no menu to show.
    fn nothing(&mut self, why: Option<&str>) {
        let Some(front) = &self.front else { return };
        let mut line = front.line();
        line["state"] = "none".into();
        lines::send(&line);
        let Some(why) = why else { return };
        let who = front.client.as_ref().map(ToString::to_string).unwrap_or_default();
        let reason = format!("{who}: {why}: no menu");
        if self.reasons.len() < REASONS && !self.reasons.contains(&reason) {
            eprintln!("rouge-menus: {reason}");
            self.reasons.insert(reason);
        }
    }
}

/// The menu's address, once it is certain that it is the client's own (whose.rs), or why there is
/// none. The bus is asked again if it does not answer.
async fn its_own(conn: &Connection, group_of: GroupOf, client: &Client, service: &str, path: &str) -> Result<Address, &'static str> {
    let ask = || async {
        // By the connection's own name, which is never given again.
        let name = if service.starts_with(':') { service.to_string() } else { owner(conn, service).await.ok_or("nobody has the name it gives")? };
        let who = Who::behind(conn, &name, group_of).await.map_err(|_| "the connection it gives is not there")?;
        if client.is(&who) { Ok(Address { name, path: path.to_string() }) } else { Err("the menu it names is another program's") }
    };
    until_said(|| timeout(ANSWER, ask())).await.unwrap_or(Err("the bus does not say whose it is"))
}

/// What the bus says, which is asked again after each pause while it does not answer in time.
async fn until_said<T, F: Future<Output = Result<T, Elapsed>>>(ask: impl Fn() -> F) -> Option<T> {
    let mut pauses = PAUSES.iter();
    loop {
        if let Ok(said) = ask().await {
            return Some(said);
        }
        sleep(*pauses.next()?).await;
    }
}

/// Who has a name on the bus now, by the connection's own name.
async fn owner(conn: &Connection, service: &str) -> Option<String> {
    let reply = conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetNameOwner", &(service,)).await.ok()?;
    reply.body().deserialize::<String>().ok().filter(|name| name.starts_with(':'))
}

/// Takes the registrar's name for as long as this runs: nobody can take it over. Whether it is ours;
/// after an answer that did not come the bus is asked who has it, as the name may be ours all the same.
async fn own(conn: &Connection) -> Option<bool> {
    let asked = timeout(ANSWER, conn.request_name_with_flags(registrar::NAME, RequestNameFlags::DoNotQueue.into())).await;
    match asked {
        Ok(Ok(got)) => Some(matches!(got, RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner)),
        // (The library's word for a name that is another's.)
        Ok(Err(zbus::Error::NameTaken)) => Some(false),
        _ => {
            let owner = timeout(ANSWER, owner(conn, registrar::NAME)).await.ok()??;
            Some(conn.unique_name().is_some_and(|name| name.as_str() == owner))
        }
    }
}
