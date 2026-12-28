//! `rouge-menus`: the one program of the desktop that talks to the apps' menus (T741). The design is
//! kit/docs/proposals/app-commands-on-the-desktop.md.
//!
//! The shell starts it, writes lines of JSON to its standard input and reads such lines from its
//! standard output. It ends when its input ends, and when the bus does.
//!
//! In:
//! - `{"own":true,"registered":[…]}`: take the registrar's name (registrar.rs). `registered` is what
//!   a program before this one said last. Qt and Electron take the menus out of their windows once
//!   the name is there, so the shell asks for it only when it shows them.
//! - `{"front":{"window":12,"client":{…},"menus":{"service":"…","path":"…"}}}`: the window in front, as
//!   the compositor's feed has it, or `null`.
//! - `{"window":12,"open":5}` and `"close":5`: the person opened or closed that menu; `"all":true`: the
//!   whole menu is wanted, for the launcher; `"press":5`: the person chose that item, and the
//!   compositor has said that the app has the keyboard. Of a window that is not in front: nothing.
//!
//! Out:
//! - `{"protocol":1}` first.
//! - `{"registrar":"owned"}`, or `"taken"`: another program has the name.
//! - `{"registered":[…]}`: each time it changes, for the shell to keep.
//! - `{"window":12,"state":"ready","items":[…]}`: its top menus, again at each change; with
//!   `"menu":5`, the items of that open menu; with `"all":true`, everything. The state is `none` for
//!   a window with no menu to show, and `silent` for an app that did not answer in time.
//!
//! A press is sent once and never again. What an app says is shown to the person and never written to
//! a log, errors included.
mod menu;
mod reader;
mod registrar;
mod whose;

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;
use std::time::Duration;

use futures_lite::StreamExt;
use kit_artwork::process::Process;
use kit_system::{input, lines};
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio::time::{Instant, timeout, timeout_at};
use zbus::fdo::{RequestNameFlags, RequestNameReply};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

use reader::{Address, Ask, Menu};
use registrar::{Entries, Registrar, Said, Waiting};
use whose::Client;

/// The lines' form.
const PROTOCOL: u32 = 1;
/// Changes of what is registered that come together are told once.
const GATHER: Duration = Duration::from_millis(50);
/// The different lines of the log: an app can change what is wrong as often as it likes.
const REASONS: usize = 100;
/// How long an app has to answer, and the bus.
const ANSWER: Duration = Duration::from_secs(1);
const BUS: &str = "org.freedesktop.DBus";

type GroupOf = fn(i32) -> Option<String>;

/// What the program waits for. (Nothing that hears the bus ever waits for this queue to be read: the
/// library reads nothing more from the bus meanwhile, the answers to us included.)
enum Heard {
    Line(Json),
    /// Some program called the registrar.
    Called,
    /// A connection has gone from the bus.
    Gone(String),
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
    let (tx, mut heard) = unbounded_channel();
    let waiting = Waiting::default();
    let conn = match timeout(ANSWER * 3, connect(tx.clone(), waiting.clone())).await {
        Ok(Ok(conn)) => conn,
        Ok(Err(why)) => return failed(&why.to_string()),
        Err(_) => return failed("it does not answer"),
    };
    lines::send(&json!({ "protocol": PROTOCOL }));
    input::spawn(
        move |line| serde_json::from_slice(&line).map_or(true, |line| tx.send(Heard::Line(line)).is_ok()),
        || std::process::exit(0),
    );
    let mut desk = Desk { conn, group_of, entries: Entries::default(), front: None, due: None, reasons: BTreeSet::new() };
    loop {
        if desk.due.is_some_and(|due| due <= Instant::now()) {
            desk.registered().await;
        }
        let next = match desk.due {
            Some(due) => timeout_at(due, heard.recv()).await,
            None => Ok(heard.recv().await),
        };
        let Ok(next) = next else { continue };
        let Some(next) = next else { return ExitCode::FAILURE };
        match next {
            Heard::Line(line) => desk.line(&line).await,
            Heard::Called => {
                for (name, said) in waiting.take() {
                    desk.said(&name, said).await;
                }
            }
            Heard::Gone(name) => {
                if desk.entries.gone(&name) {
                    desk.changed();
                }
                // (The window may still be there: its menu is not.)
                if desk.front.as_ref().and_then(|front| front.menu.as_ref()).is_some_and(|menu| menu.address.name == name) {
                    desk.find().await;
                }
            }
            Heard::BusEnded => return failed("it ended"),
        }
    }
}

fn failed(why: &str) -> ExitCode {
    eprintln!("rouge-menus: no session bus: {why}");
    ExitCode::FAILURE
}

/// The one connection, which serves the registrar and has no name yet.
async fn connect(tx: UnboundedSender<Heard>, waiting: Waiting) -> zbus::Result<Connection> {
    let registrar = Registrar { waiting, tx: tx.clone() };
    let conn = zbus::connection::Builder::session()?.serve_at(registrar::PATH, registrar)?.build().await?;
    let gone = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?.arg(2, "")?;
    let mut gone = MessageStream::for_match_rule(gone.build(), &conn, None).await?;
    tokio::spawn(async move {
        while let Some(Ok(signal)) = gone.next().await {
            if let Ok((name, _, _)) = signal.body().deserialize::<(String, String, String)>()
                && name.starts_with(':')
            {
                let _ = tx.send(Heard::Gone(name));
            }
        }
        let _ = tx.send(Heard::BusEnded);
    });
    Ok(conn)
}

/// The window in front.
struct Front {
    window: u64,
    client: Option<Client>,
    /// The address the app gave the compositor.
    given: Option<(String, String)>,
    menu: Option<Menu>,
    /// The shell has been told that it has none.
    is_told_none: bool,
}

impl Front {
    fn read(told: &Json) -> Option<Front> {
        let word = |name: &str| told["menus"][name].as_str().map(str::to_string);
        Some(Front { window: told["window"].as_u64()?, client: Client::read(&told["client"]), given: word("service").zip(word("path")), menu: None, is_told_none: false })
    }

    fn is_same(&self, other: &Front) -> bool {
        self.window == other.window && self.client == other.client && self.given == other.given
    }
}

struct Desk {
    conn: Connection,
    group_of: GroupOf,
    entries: Entries,
    front: Option<Front>,
    /// What is registered changed, and is told then.
    due: Option<Instant>,
    /// Said in the log, each once.
    reasons: BTreeSet<String>,
}

impl Desk {
    async fn line(&mut self, line: &Json) {
        if let Some(told) = line.get("front") {
            let front = Front::read(told);
            if let (Some(new), Some(old)) = (&front, &self.front)
                && new.is_same(old)
            {
                return;
            }
            // (The one before ends here, with whatever it waited for.)
            self.front = front;
            self.find().await;
            return;
        }
        if line["own"] == true {
            return self.own(&line["registered"]).await;
        }
        let Some(front) = self.front.as_ref().filter(|front| line["window"] == front.window) else { return };
        let Some(menu) = &front.menu else { return };
        let id = |name: &str| line[name].as_i64().and_then(|id| i32::try_from(id).ok());
        if let Some(id) = id("press") {
            menu.address.event(&self.conn, id, "clicked").await;
        } else if let Some(id) = id("open") {
            menu.ask(Ask::Open(id));
        } else if let Some(id) = id("close") {
            menu.ask(Ask::Close(id));
        } else if line["all"] == true {
            menu.ask(Ask::All);
        }
    }

    /// Takes the registrar's name for as long as this runs: nobody can take it over.
    async fn own(&mut self, registered: &Json) {
        let mut kept: BTreeMap<&str, Said> = BTreeMap::new();
        for entry in registered.as_array().into_iter().flatten() {
            let window = entry["window"].as_u64().and_then(|n| u32::try_from(n).ok());
            if let (Some(name), Some(window), Some(path)) = (entry["name"].as_str(), window, entry["path"].as_str())
                && registrar::is_path(path)
            {
                kept.entry(name).or_default().insert(window, Some(path.to_string()));
            }
        }
        for (name, said) in kept {
            self.said(name, said).await;
        }
        let got = timeout(ANSWER, self.conn.request_name_with_flags(registrar::NAME, RequestNameFlags::DoNotQueue.into())).await;
        let is_owned = matches!(got, Ok(Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner)));
        if !is_owned {
            eprintln!("rouge-menus: another program is the registrar of menus");
        }
        lines::send(&json!({ "registrar": if is_owned { "owned" } else { "taken" } }));
        self.registered().await;
    }

    /// A connection's words of its windows.
    async fn said(&mut self, name: &str, said: Said) {
        if !self.entries.has(name) {
            if said.values().all(Option::is_none) {
                return;
            }
            // (Gone already: nothing is kept. If it goes after this answer, `Gone` comes after it.)
            let Ok(Ok(process)) = timeout(ANSWER, Process::behind(&self.conn, name)).await else { return };
            if !self.entries.has_room(&process) {
                return;
            }
            self.entries.add(name, process);
        }
        if self.entries.said(name, said) {
            self.changed();
        }
    }

    /// What is registered changed, and is told soon.
    fn changed(&mut self) {
        self.due.get_or_insert_with(|| Instant::now() + GATHER);
    }

    /// What is registered: the shell keeps it, and the window in front may have a menu now.
    async fn registered(&mut self) {
        self.due = None;
        lines::send(&json!({ "registered": self.entries.told() }));
        if self.front.as_ref().is_some_and(|front| front.given.is_none()) {
            self.find().await;
        }
    }

    /// Finds the menu of the window in front, and has it read.
    async fn find(&mut self) {
        let Some(front) = &self.front else { return };
        let found = self.address(front).await;
        let who = front.client.as_ref().map(ToString::to_string).unwrap_or_default();
        let Some(front) = &mut self.front else { return };
        match found {
            Ok(address) => {
                if front.menu.as_ref().is_none_or(|menu| menu.address != address) {
                    front.menu = Some(Menu::read(self.conn.clone(), front.window, address));
                    front.is_told_none = false;
                }
            }
            Err(why) => {
                front.menu = None;
                if !std::mem::replace(&mut front.is_told_none, true) {
                    lines::send(&json!({ "window": front.window, "state": "none" }));
                }
                let Some(why) = why else { return };
                let reason = format!("{who}: {why}: no menu");
                if self.reasons.len() < REASONS && !self.reasons.contains(&reason) {
                    eprintln!("rouge-menus: {reason}");
                    self.reasons.insert(reason);
                }
            }
        }
    }

    /// The address of a window's menu, once it is certain that it is its own (whose.rs), or why there
    /// is none: `None` for an app that names no menu.
    async fn address(&self, front: &Front) -> Result<Address, Option<&'static str>> {
        let Some(client) = &front.client else { return Err(front.given.as_ref().map(|_| "nothing says who it is")) };
        if let Some((service, path)) = &front.given {
            let name = if service.starts_with(':') { Some(service.clone()) } else { self.owner(service).await };
            let name = name.ok_or("nobody has the name it gives")?;
            let process = timeout(ANSWER, Process::behind(&self.conn, &name)).await;
            let Ok(Ok(process)) = process else { return Err(Some("the connection it gives is not there")) };
            if !client.is(&process, self.group_of) {
                return Err(Some("the menu it names is another program's"));
            }
            return Ok(Address { name, path: path.clone() });
        }
        match self.entries.of(|process| client.is(process, self.group_of))[..] {
            [] => Err(None),
            [(name, path)] => Ok(Address { name: name.to_string(), path: path.to_string() }),
            // (A number is the app's own count of its windows, and says nothing of which one it is.)
            _ => Err(Some("it registered several menus")),
        }
    }

    /// Who has a name on the bus now, by the connection's own name, which is never given again.
    async fn owner(&self, service: &str) -> Option<String> {
        let body = (service,);
        let ask = self.conn.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetNameOwner", &body);
        let reply = timeout(ANSWER, ask).await.ok()?.ok()?;
        reply.body().deserialize::<String>().ok().filter(|name| name.starts_with(':'))
    }
}
