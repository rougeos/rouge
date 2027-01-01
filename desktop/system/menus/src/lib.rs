//! `rouge-menus`: the one program of the desktop that talks to the apps' menus (T741). The design is
//! kit/docs/proposals/app-commands-on-the-desktop.md.
//!
//! The shell starts it, writes lines of JSON to its standard input and reads such lines from its
//! standard output. It ends when its input ends, and when the bus does. A menu that is open as its input ends is closed
//! in its app first, if that is quick.
//!
//! **Declared menus.** A sandboxed app with no menu of its own to show may have them in a file (declared.rs, package.rs;
//! kit/docs/proposals/declared-menus.md, whose section 4 says who wins). They are told as an app's are, under a binding
//! of their own, and give way to the app's own at its first reading that has a menu, never while one of theirs is open.
//! `rouge-menus check FILE [--entry DESKTOP_ENTRY]` says which rules a packager's file breaks, and starts nothing.
//!
//! In:
//! - `{"registered":{"name":":1.42","menus":[{"window":1,"path":"/menu/1"}]}}`: what a program before
//!   this one said last of that connection. All of them before
//! - `{"own":true}`: take the registrar's name (registrar.rs). Qt and Electron take the menus out of
//!   their windows once the name is there, so the shell asks for it only when it shows them. Our own apps'
//!   menus are read without it.
//! - `{"front":{"window":12,"isOnly":true,"client":{…},"menus":{"service":"…","path":"…"}}}`: the window in
//!   front, as the compositor's feed has it, or `null`. With `"isDialog":true` or `"noKeys":["bracketleft"]` the
//!   shortcuts of declared rows, all or those of these keys, are gray.
//! - `{"window":12,"binding":3,"open":5}` and `"close":5`: the person opened or closed that menu;
//!   `"all":7`: the whole menu is wanted, for the launcher, by a number that the answer has: only the last
//!   one asked for is answered; `"press":5`: the person chose that item, and the compositor has said that the app
//!   has the keyboard. Of a window that is not in front, or another binding than its present one: nothing is done.
//!
//! Out:
//! - `{"family":"menus","protocol":1}` first, as the desktop's helper says it.
//! - `{"registrar":"owned"}`, or `"taken"`: another program has the name.
//! - `{"registered":{…}}`, as above: the menus of that connection now, for the shell to keep; none when
//!   it has gone.
//! - `{"window":12,"binding":3,"state":"ready","items":[…]}`: its top menus, again at each change; with
//!   `"menu":5`, the items of that open menu; with `"all":7`, everything. The state is `none` for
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
//! task, and each menu has a reader of its own (`kit_system::menus`). So no app holds up another's.
//!
//! **Two connections.** The menus are read and pressed on one that has the name [`READER`], which no app in a
//! sandbox can take and which our own apps answer alone. It answers nobody. The registrar has another, since a
//! socket is read in order: whatever calls it without end holds up no menu here.
mod declared;
mod instead;
mod package;
mod registrar;
mod whose;
mod wire;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_lite::StreamExt;
use futures_lite::future::or;
use kit_system::menus::{ANSWER, Address, Ask, Begins, Menu, PAUSES, Task, Tell};
use kit_system::{input, lines};
use rustix::process::{Resource, Rlimit, setrlimit};
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::{Sender, channel};
use tokio::sync::{Notify, watch};
use tokio::time::{Instant, sleep, timeout, timeout_at};
use zbus::fdo::{RequestNameFlags, RequestNameReply};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

use instead::{Gray, Instead};
use package::Declared;
use registrar::{Kept, Registered, Registrar};
use whose::{Client, GroupOf, Who};

/// The lines' form.
const PROTOCOL: u32 = 1;
/// Changes of what is registered, or of who has a name, that come together change the menu in front
/// once, and are told once.
const GATHER: Duration = Duration::from_millis(50);
const TELL: Duration = Duration::from_secs(1);
/// The different lines of the log: an app can change what is wrong as often as it likes.
const REASONS: usize = 100;
/// What waits to be heard.
const WAITING: usize = 64;
/// How long it may take to end once its input has.
const LEAVE: Duration = Duration::from_millis(200);
/// The most memory of its own that it may have: past it the program ends, and the shell starts it again. All that
/// tests/menus.py has it read, up to each limit of a menu, passes with a fifth of it.
const MOST_MEMORY: u64 = 64 << 20;
/// The desktop's name for our own apps: whoever has it may read and press their menus.
const READER: &str = "com.rougeos.Menus";
const BUS: &str = "org.freedesktop.DBus";
const BUS_PATH: &str = "/org/freedesktop/DBus";

/// What the program waits for.
enum Heard {
    Line(Json),
    /// The menus of some connection are others than before.
    Registered,
    /// The name that is watched has gone from the bus, or is another connection's now.
    Moved(String, bool),
    /// The menu that was looked for, for that binding.
    Found(u64, Result<Address, &'static str>),
    /// Whether the registrar's name is ours; none if the bus did not say.
    Owned(Option<bool>),
    InputEnded,
    BusEnded,
}

pub use package::IMAGE_FOLDER;

/// What the bus said last of the name that is watched: it takes no place in the queue of the shell's lines,
/// however often the name comes and goes.
#[derive(Default)]
struct Moved {
    said: Mutex<Option<(String, bool)>>,
    changed: Notify,
}

/// Hears of this one name for as long as anyone holds a receiver of `is_on`, which is true once it is heard.
/// The bus itself passes over what it says of every other name.
async fn watch_name(conn: Connection, name: String, is_on: watch::Sender<bool>, moved: Arc<Moved>) {
    let rule = || {
        let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
        zbus::Result::Ok(rule.arg(0, name.as_str())?.build())
    };
    let mut pauses = PAUSES.iter();
    // (Never given up halfway: the bus would keep a subscription that nobody knows of.)
    let mut heard = loop {
        let heard = match rule() {
            Ok(rule) => MessageStream::for_match_rule(rule, &conn, None).await,
            Err(why) => Err(why),
        };
        is_on.send_replace(true);
        match heard {
            Ok(heard) => break heard,
            Err(_) => {
                let Some(pause) = pauses.next() else { return };
                sleep(*pause).await;
            }
        }
        if is_on.is_closed() {
            return;
        }
    };
    let over = || async {
        is_on.closed().await;
        None
    };
    while let Some(Ok(signal)) = or(over(), heard.next()).await {
        if let Ok((_, _, new)) = signal.body().deserialize::<(String, String, String)>() {
            *moved.said.lock().expect("no holder panics") = Some((name.clone(), new.is_empty()));
            moved.changed.notify_one();
        }
    }
}

/// `group_of`: a process's control group, and `image`: the image's folder of declared menus (IMAGE_FOLDER), which the
/// checks stand in for.
pub fn run(group_of: GroupOf, image: PathBuf) -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !args.is_empty() {
        return check(&args);
    }
    kit_system::give_large_pieces_back();
    if let Err(why) = setrlimit(Resource::Data, Rlimit { current: Some(MOST_MEMORY), maximum: Some(MOST_MEMORY) }) {
        eprintln!("rouge-menus: no limit of its own memory: {why}");
        return ExitCode::FAILURE;
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .thread_keep_alive(Duration::from_millis(1))
        .build()
        .expect("a runtime of one thread");
    runtime.block_on(serve(group_of, image))
}

/// `check FILE [--entry DESKTOP_ENTRY]`: a line for each rule that the file breaks, and 1 for any. Reads those files
/// and nothing else.
fn check(args: &[std::ffi::OsString]) -> ExitCode {
    let (file, entry) = match args {
        [verb, file] if verb == "check" => (file, None),
        [verb, file, option, entry] if verb == "check" && option == "--entry" => (file, Some(entry)),
        _ => {
            eprintln!("usage: rouge-menus check FILE [--entry DESKTOP_ENTRY]");
            return ExitCode::FAILURE;
        }
    };
    // (Its kind and size before it is read.)
    let read = |path: &Path, most: u64, too_large: &str| -> Result<Vec<u8>, String> {
        let is = std::fs::metadata(path).map_err(|why| why.to_string())?;
        if !is.is_file() {
            return Err("it is not a plain file".into());
        }
        if is.len() > most {
            return Err(too_large.into());
        }
        std::fs::read(path).map_err(|why| why.to_string())
    };
    let said = |path: &std::ffi::OsString, why: &str| println!("{}: {why}", Path::new(path).display());
    let of = |path: &std::ffi::OsString, most, too_large| read(Path::new(path), most, too_large).map_err(|why| said(path, &why));
    let Ok(bytes) = of(file, declared::MOST_BYTES, declared::TOO_LARGE) else { return ExitCode::FAILURE };
    let entry = match entry {
        Some(path) => {
            let Ok(bytes) = of(path, declared::MOST_ENTRY_BYTES, declared::ENTRY_TOO_LARGE) else { return ExitCode::FAILURE };
            let Some(entry) = declared::Entry::read(&bytes) else {
                said(path, declared::ENTRY_UNREADABLE);
                return ExitCode::FAILURE;
            };
            Some(entry)
        }
        None => None,
    };
    match declared::check(&bytes, entry.as_ref(), true) {
        Ok(_) => ExitCode::SUCCESS,
        Err(broken) => {
            broken.iter().for_each(|broken| println!("{broken}"));
            ExitCode::FAILURE
        }
    }
}

async fn serve(group_of: GroupOf, image: PathBuf) -> ExitCode {
    let (tx, mut heard) = channel(WAITING);
    let moved = Arc::new(Moved::default());
    let conn = match timeout(ANSWER * 3, connect(tx.clone())).await {
        Ok(Ok(conn)) => conn,
        Ok(Err(why)) => return failed(&why.to_string()),
        Err(_) => return failed("it does not answer"),
    };
    if own(&conn, &conn, READER).await != Some(true) {
        let ours = conn.clone();
        tokio::spawn(async move {
            if take(&ours, &ours, READER).await != Some(true) {
                eprintln!("rouge-menus: another program has the name {READER}: no menus of our own apps");
            }
        });
    }
    lines::send(&json!({ "family": "menus", "protocol": PROTOCOL }));
    let (lines_to, ends) = (tx.clone(), tx.clone());
    input::spawn(
        move |line| serde_json::from_slice(&line).map_or(true, |line| lines_to.blocking_send(Heard::Line(line)).is_ok()),
        move || {
            let _ = ends.try_send(Heard::InputEnded);
            std::thread::sleep(LEAVE);
            std::process::exit(0)
        },
    );
    let registered = Arc::new(Registered::default());
    let mut desk = Desk {
        conn,
        group_of,
        image,
        languages: declared::languages(|name| std::env::var(name).ok()),
        tx,
        moved: moved.clone(),
        registered: registered.clone(),
        registrar: None,
        kept: Vec::new(),
        front: None,
        bindings: 0,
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
        // (The registrar first: a press that comes with its change is for what is no more.)
        let changed = async {
            registered.changed.notified().await;
            Some(Heard::Registered)
        };
        let moves = async {
            moved.changed.notified().await;
            let said = moved.said.lock().expect("no holder panics").take();
            said.map(|(name, is_gone)| Heard::Moved(name, is_gone))
        };
        // (The shell's lines before what an app can make the bus say again and again.)
        let next = or(changed, or(heard.recv(), moves));
        let next = match [desk.look_at, desk.tell_at].into_iter().flatten().min() {
            Some(at) => timeout_at(at, next).await,
            None => Ok(next.await),
        };
        let Ok(next) = next else { continue };
        // (Nothing: a move that was taken with the one before. The queue cannot end: the desk holds its sender.)
        let Some(next) = next else { continue };
        match next {
            Heard::Line(line) => desk.line(&line).await,
            Heard::Registered => desk.registered(),
            Heard::Moved(name, is_gone) => desk.moved(&name, is_gone),
            Heard::Found(binding, found) => desk.found(binding, found),
            Heard::Owned(is_owned) => desk.owned(is_owned),
            Heard::InputEnded => {
                if let Some(menu) = desk.front.take().and_then(|front| front.menu) {
                    let mut reader = menu.end();
                    _ = (&mut reader.0).await;
                }
                return ExitCode::SUCCESS;
            }
            Heard::BusEnded => return failed("it ended"),
        }
    }
}

fn failed(why: &str) -> ExitCode {
    eprintln!("rouge-menus: no session bus: {why}");
    ExitCode::FAILURE
}

/// The connection on which the menus are read. Whoever calls it is refused, whoever it is and whatever it
/// asks: a sandbox's rights may let an app call it.
async fn connect(tx: Sender<Heard>) -> zbus::Result<Connection> {
    let conn = wire::session()?.build().await?;
    // (One at a time: a call can be long, and bring open files with it.)
    let mut calls = MessageStream::for_match_rule(MatchRule::builder().msg_type(Type::MethodCall).build(), &conn, Some(1)).await?;
    let sender = conn.clone();
    tokio::spawn(async move {
        while let Some(Ok(call)) = calls.next().await {
            if let Some(refusal) = registrar::refusal(&call) {
                let _ = sender.send(&refusal).await;
            }
        }
        let _ = tx.send(Heard::BusEnded).await;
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
    /// What grays its declared rows.
    gray: Gray,
    binding: u64,
    /// Where its menu is said to be: a name on the bus and a path.
    chosen: Option<(String, String)>,
    /// While it is looked up whether that is its own.
    looking: Option<Task>,
    menu: Option<Menu>,
    /// Held while the name it gave is watched; true once it is.
    watch: Option<watch::Receiver<bool>>,
    /// What the app has declared, and that being shown, until its own menu takes over.
    declared: Option<Arc<Declared>>,
    instead: Option<Instead>,
}

impl Front {
    fn read(told: &Json) -> Option<Front> {
        let word = |name: &str| told["menus"][name].as_str().map(str::to_string);
        Some(Front {
            window: told["window"].as_u64()?,
            client: Client::read(&told["client"]),
            given: word("service").zip(word("path")),
            is_only: told["isOnly"] == true,
            gray: Gray::read(told),
            binding: 0,
            chosen: None,
            looking: None,
            menu: None,
            watch: None,
            declared: None,
            instead: None,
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

    /// The declared menus, while they are what is shown.
    fn shown(&self) -> Option<&Instead> {
        self.instead.as_ref().filter(|instead| !instead.is_over())
    }
}

struct Desk {
    conn: Connection,
    group_of: GroupOf,
    /// The image's folder of declared menus.
    image: PathBuf,
    /// The person's, best first.
    languages: Vec<String>,
    tx: Sender<Heard>,
    moved: Arc<Moved>,
    registered: Arc<Registered>,
    /// Once the shell has asked for it.
    registrar: Option<Task>,
    /// What the shell kept, for the registrar as it starts.
    kept: Vec<Kept>,
    front: Option<Front>,
    /// The last binding's number.
    bindings: u64,
    /// The connections that the shell was told have menus.
    told: BTreeSet<String>,
    /// When the menu in front is chosen again, and when the shell is told what is registered.
    look_at: Option<Instant>,
    tell_at: Option<Instant>,
    /// Said in the log, each once.
    reasons: BTreeSet<String>,
}

impl Desk {
    async fn line(&mut self, line: &Json) {
        if let Some(told) = line.get("front") {
            let mut new = Front::read(told);
            if let (Some(new), Some(old)) = (&new, &mut self.front)
                && new.is_same(old)
            {
                old.is_only = new.is_only;
                old.gray = Gray::read(told);
                return self.choose();
            }
            // (The one before ends here, with whatever it waited for. What the same window declared stays, so that
            // a menu of it that is open stays too.)
            if let Some(new) = &mut new {
                match self.front.take().filter(|old| old.window == new.window && old.client == new.client) {
                    Some(old) => (new.declared, new.instead) = (old.declared, old.instead),
                    None => new.declared = self.declared_by(new.client.as_ref()),
                }
            }
            self.front = new;
            return self.bind();
        }
        if let Some(kept) = line.get("registered") {
            // (Told again if it is no more so.)
            if let Some(kept) = Kept::read(kept) {
                self.told.insert(kept.name.clone());
                self.kept.push(kept);
            }
            return;
        }
        if line["own"] == true {
            if self.registrar.is_none() {
                let registrar = Registrar::new(self.registered.clone(), self.conn.clone(), self.group_of);
                self.registrar = Some(Task(tokio::spawn(registrar.run(std::mem::take(&mut self.kept), self.tx.clone()))));
            }
            return;
        }
        let id = |name: &str| line[name].as_i64().and_then(|id| i32::try_from(id).ok());
        let front = self.front.as_mut().filter(|front| line["window"] == front.window);
        // What is asked of a declared menu goes to no app.
        let shown = front.as_ref().and_then(|front| Some((front.shown()?, &front.gray)));
        if let Some((instead, gray)) = shown.filter(|(instead, _)| line["binding"] == instead.binding) {
            return instead.line(line, gray);
        }
        let front = front.filter(|front| line["binding"] == front.binding && front.shown().is_none());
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
            } else if let Some(n) = line["all"].as_u64() {
                // (A number since T741's launcher: one that says `true` is not heard, so both land together.)
                menu.ask(Ask::All(n));
            }
        }
    }

    /// The menus of some connection are others than before.
    fn registered(&mut self) {
        self.tell_at.get_or_insert_with(|| Instant::now() + TELL);
        let Some(front) = self.front.as_mut().filter(|front| front.given.is_none()) else { return };
        self.look_at.get_or_insert_with(|| Instant::now() + GATHER);
        // (At once: a press that comes now is for what is no more.)
        if front.chosen.take_if(|(name, path)| !self.registered.entries().has(name, path)).is_some() {
            let is_sought = self.front.as_ref().is_some_and(|front| self.choice(front).is_ok());
            self.ends(is_sought);
        }
    }

    fn tell_registered(&mut self) {
        self.tell_at = None;
        let mut entries = self.registered.entries();
        for name in entries.take_changed() {
            let has_menus = entries.has_menus(&name);
            let was_told = self.told.remove(&name);
            // (One that came and went meanwhile was never told of.)
            if has_menus || was_told {
                lines::send(&entries.told(&name));
            }
            if has_menus {
                self.told.insert(name);
            }
        }
    }

    fn moved(&mut self, name: &str, is_gone: bool) {
        if let Some(front) = self.front.as_mut().filter(|front| front.given.as_ref().is_some_and(|(given, _)| given == name)) {
            // Whoever has the name now is looked up anew.
            if !is_gone {
                front.chosen = None;
                self.look_at.get_or_insert_with(|| Instant::now() + GATHER);
            }
            self.ends(!is_gone);
        }
    }

    /// The menu in front is no more, and its window may still be there. (An app that ends is nothing for
    /// the log.) `is_sought`: another is looked for in a moment.
    fn ends(&mut self, is_sought: bool) {
        let Some(front) = self.front.as_mut().filter(|front| front.menu.is_some() || front.looking.is_some()) else { return };
        front.let_go();
        // (Where there are declared menus, what is shown stays until that reading says what comes: the bus may tell of
        // a new name after the compositor has, when the menu under it is already looked for.)
        if is_sought && front.instead.is_some() {
            return;
        }
        // (What is declared and shown stays as it is.)
        if self.show_declared(false) {
            return;
        }
        self.bindings += 1;
        if let Some(front) = self.front.as_mut() {
            front.binding = self.bindings;
        }
        self.nothing(None);
    }

    /// What the app of that client has declared, read now.
    fn declared_by(&mut self, client: Option<&Client>) -> Option<Arc<Declared>> {
        let Some(Client::Sandbox { app, instance }) = client else { return None };
        if !kit_artwork::process::is_app_id(app) {
            return None;
        }
        let files = kit_artwork::process::app_files(app, instance);
        match package::find(app, files.as_deref(), &self.image) {
            Ok(declared) => declared.map(Arc::new),
            Err((file, rule)) => {
                self.say_once(format!("{app}: {file}: {rule}: left out"));
                None
            }
        }
    }

    /// The declared menus of the window in front are what is shown, under their own number: told if they were not
    /// shown. False if it has none. `is_later`: the app's own of before are shown, and stay until the new reading of
    /// its own says that it has no menu.
    fn show_declared(&mut self, is_later: bool) -> bool {
        let Some(front) = self.front.as_mut() else { return false };
        let Some(declared) = &front.declared else { return false };
        if let Some(instead) = front.shown() {
            if !is_later {
                instead.tell_untold();
            }
        } else {
            let rows = declared.menus.rows(&self.languages, declared.entry.as_ref());
            if rows.is_empty() {
                return false;
            }
            self.bindings += 1;
            let instead = Instead::new(front.window, self.bindings, rows);
            instead.tell_top(is_later);
            (front.binding, front.instead) = (self.bindings, Some(instead));
        }
        true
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
        match self.registered.entries().of(|who| client.is(who))[..] {
            [] => Err(None),
            // A registered menu is a program's and says nothing of the window it is for.
            [_] if !front.is_only => Err(Some("it has several windows and gave one menu for all")),
            [(name, path)] => Ok((name.to_string(), path.to_string())),
            _ => Err(Some("it registered several menus")),
        }
    }

    /// The front window's menu is chosen again, if it is another now, or if the app's own are shown and nothing reads them.
    fn choose(&mut self) {
        let is_unread = |front: &Front| front.menu.is_none() && front.looking.is_none() && front.instead.as_ref().is_some_and(Instead::is_own_shown);
        if self.front.as_ref().is_some_and(|front| self.choice(front).ok() != front.chosen || is_unread(front)) {
            self.bind();
        }
    }

    /// Brings the front window and its menu together, under a new number.
    fn bind(&mut self) {
        let Some(front) = &self.front else { return };
        let choice = self.choice(front);
        // (The declared menus first: a binding is never lower than one told before.)
        let is_own_shown = front.instead.as_ref().is_some_and(Instead::is_own_shown);
        let is_declared = self.show_declared(is_own_shown && choice.is_ok());
        self.bindings += 1;
        let (conn, group_of, tx, binding) = (self.conn.clone(), self.group_of, self.tx.clone(), self.bindings);
        let front = self.front.as_mut().expect("it is there");
        front.let_go();
        (front.binding, front.chosen) = (binding, choice.as_ref().ok().cloned());
        if let Some(instead) = &front.instead {
            instead.expects(binding);
        }
        if front.watch.is_none()
            && let Some((name, _)) = &front.given
        {
            let (is_on, on) = watch::channel(false);
            tokio::spawn(watch_name(conn.clone(), name.clone(), is_on, self.moved.clone()));
            front.watch = Some(on);
        }
        match (choice, front.client.clone()) {
            (Ok((service, path)), Some(client)) => {
                let watched = front.watch.clone();
                front.looking = Some(Task(tokio::spawn(async move {
                    // (Heard before it is looked up, so that no move is missed.)
                    if let Some(mut on) = watched {
                        _ = timeout(ANSWER, on.wait_for(|is_on| *is_on)).await;
                    }
                    let found = its_own(&conn, group_of, &client, &service, &path).await;
                    let _ = tx.send(Heard::Found(binding, found)).await;
                })));
            }
            (choice, _) if !is_declared => self.nothing(choice.err().flatten()),
            _ => {}
        }
    }

    fn found(&mut self, binding: u64, found: Result<Address, &'static str>) {
        let Some(front) = self.front.as_mut().filter(|front| front.binding == binding && front.looking.is_some()) else { return };
        front.looking = None;
        match found {
            Ok(address) => {
                let tell: Tell = match front.shown() {
                    Some(instead) => instead.teller(),
                    None => Arc::new(lines::send),
                };
                front.menu = Some(Menu::read(self.conn.clone(), address, Begins::Closed, front.line(), tell));
            }
            Err(why) => {
                if !self.show_declared(false) {
                    self.nothing(Some(why));
                }
            }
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
        self.say_once(format!("{who}: {why}: no menu"));
    }

    /// In the log, each line once.
    fn say_once(&mut self, reason: String) {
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
    until_said(|| async { timeout(ANSWER, ask()).await.ok() }).await.unwrap_or(Err("the bus does not say whose it is"))
}

/// What the bus says, which is asked again after each pause while there is no answer.
async fn until_said<T, F: Future<Output = Option<T>>>(ask: impl Fn() -> F) -> Option<T> {
    let mut pauses = PAUSES.iter();
    loop {
        if let Some(said) = ask().await {
            return Some(said);
        }
        sleep(*pauses.next()?).await;
    }
}

/// Who has a name on the bus now, by the connection's own name.
async fn owner(conn: &Connection, service: &str) -> Option<String> {
    let reply = conn.call_method(Some(BUS), BUS_PATH, Some(BUS), "GetNameOwner", &(service,)).await.ok()?;
    reply.body().deserialize::<String>().ok().filter(|name| name.starts_with(':'))
}

/// Takes a name for as long as this runs: nobody can take it over. Whether it is `conn`'s; after an answer that
/// did not come the bus is asked, by `asks`, who has it, as it may be ours all the same. None: nobody, or it is not known.
async fn own(conn: &Connection, asks: &Connection, name: &str) -> Option<bool> {
    let how = (name, RequestNameFlags::DoNotQueue as u32);
    match timeout(ANSWER, conn.call_method(Some(BUS), BUS_PATH, Some(BUS), "RequestName", &how)).await {
        Ok(Ok(got)) => got.body().deserialize().ok().map(|got| matches!(got, RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner)),
        _ => {
            let owner = timeout(ANSWER, owner(asks, name)).await.ok()??;
            Some(conn.unique_name().is_some_and(|name| name.as_str() == owner))
        }
    }
}

/// The same, tried again as long as nobody has it.
async fn take(conn: &Connection, asks: &Connection, name: &str) -> Option<bool> {
    until_said(|| own(conn, asks, name)).await
}
