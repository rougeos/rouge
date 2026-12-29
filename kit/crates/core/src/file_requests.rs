//! Another app's Open and Save dialogs, for the app of ours that shows them (Files; T935,
//! desktop/portal/docs/file-dialogs.md, sections 4 to 6). The desktop's portal service sends each request on
//! the session bus (crates/backend-rune/src/bus/dialogs.rs), and the app's code shows the dialog
//! (packages/apps/README.md, "Dialogs for other apps"). Here is what stands between the two:
//!
//! - what a request may hold ([`read`]);
//! - the requests that wait, each answered once ([`FileRequests`]);
//! - what the person chose, looked at once more and held open until it is sent ([`choice`]).
//!
//! A request ends here, at once and without the app's code: when the service closes it, when the service
//! goes away, and when the app ends. What the app's code says of it afterwards goes nowhere.
//!
//! No text of a request is ever logged: it comes from an app that may be in a sandbox.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;

#[cfg(target_os = "linux")]
pub mod choice;

/// Of a request's message, before anything of it is decoded.
pub const MAX_BODY_BYTES: usize = 512 * 1024;
/// The items of one answer.
pub const MAX_ITEMS: usize = 1000;
/// Requests at one moment. The service sends half as many; the rest is for one that ended and left its own.
const MAX_REQUESTS: usize = 128;
/// Questions about the requests that no one has answered. The service has one, and a last one for each request
/// whose time is up.
const MAX_QUESTIONS: usize = 128;
const MAX_ID: usize = 255;
const MAX_NAME: usize = 255;
const MAX_PATH: usize = 4095;
const MAX_TEXT: usize = 256;
const MAX_FILTERS: usize = 256;
const MAX_FILTER_ENTRIES: usize = 2048;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Open,
    Save,
    SaveSeveral,
}

/// What the asking app may do with the files or folders it is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Access {
    /// Reading and saving.
    Save,
    Read,
}

impl Access {
    pub fn from_word(word: &str) -> Option<Access> {
        match word {
            "save" => Some(Access::Save),
            "read" => Some(Access::Read),
            _ => None,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Access::Save => "save",
            Access::Read => "read",
        }
    }
}

/// One request, as the app's code is given it (packages/apps/src/serveFileRequests.ts). Paths and the names to
/// save are bytes: a Linux name need not be text.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileRequest {
    pub id: String,
    pub kind: Kind,
    pub app_id: Option<String>,
    /// The name of the installed app of that id, found here and never sent.
    pub app_name: Option<String>,
    pub parent: Option<String>,
    pub is_modal: bool,
    pub title: Option<String>,
    pub accept_label: Option<String>,
    pub folder: Option<Vec<u8>>,
    pub picks_folders: bool,
    pub allows_several: bool,
    /// The person has the choice, which begins with this.
    pub access: Option<Access>,
    pub filters: Vec<Filter>,
    pub filter: Option<u32>,
    pub name: Option<String>,
    pub file: Option<Vec<u8>>,
    pub names: Vec<Vec<u8>>,
    /// The keys of its message that this side does not know, for the log.
    #[serde(skip)]
    pub passed_over: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Filter {
    pub name: String,
    pub kinds: Vec<String>,
    pub patterns: Vec<String>,
}

/// A value of a request's table, as the bus had it.
#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    Text(String),
    Bytes(Vec<u8>),
    Flag(bool),
    Number(u32),
    /// A name, then patterns (0) and MIME types (1).
    Filters(Vec<(String, Vec<(u32, String)>)>),
    Names(Vec<Vec<u8>>),
    Other,
}

/// Why a request is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotTaken {
    /// A kind or a wish that this side does not know, or the app does not serve.
    NotSupported,
    /// It breaks a rule: which one, for the log.
    Broken(&'static str),
}

/// The request in a message of the service's. What is only a hint is left out when it is wrong. What the
/// dialog cannot do without is not.
///
/// A key that is not known, or not with this kind, is passed over: whoever adds one sees to it that an answer is
/// right without it. What an answer is wrong without comes as a kind or a value of `picks`, and those are refused.
pub fn read(id: String, kind: &str, fields: Vec<(String, Field)>) -> Result<FileRequest, NotTaken> {
    use NotTaken::{Broken, NotSupported};
    if id.is_empty() || id.len() > MAX_ID {
        return Err(Broken("its id is empty or too long"));
    }
    let kind = match kind {
        "open" => Kind::Open,
        "save" => Kind::Save,
        "saveSeveral" => Kind::SaveSeveral,
        _ => return Err(NotSupported),
    };
    let mut request = FileRequest {
        id,
        kind,
        app_id: None,
        app_name: None,
        parent: None,
        is_modal: true,
        title: None,
        accept_label: None,
        folder: None,
        picks_folders: false,
        allows_several: false,
        access: None,
        filters: Vec::new(),
        filter: None,
        name: None,
        file: None,
        names: Vec::new(),
        passed_over: Vec::new(),
    };
    let text = |text: String, most: usize| (!text.is_empty() && text.len() <= most).then_some(text);
    for (key, field) in fields {
        match (key.as_str(), field, kind) {
            ("app", Field::Text(id), _) => request.app_id = text(id, MAX_ID),
            ("parent", Field::Text(handle), _) => request.parent = text(handle, MAX_TEXT),
            ("modal", Field::Flag(is), _) => request.is_modal = is,
            ("title", Field::Text(title), _) => request.title = text(title, MAX_TEXT),
            ("accept", Field::Text(label), _) => request.accept_label = text(label, MAX_TEXT),
            ("folder", Field::Bytes(path), Kind::Open | Kind::Save) => request.folder = hint(path),
            ("picks", Field::Text(what), Kind::Open) => match what.as_str() {
                "files" => request.picks_folders = false,
                "folders" => request.picks_folders = true,
                _ => return Err(NotSupported),
            },
            ("several", Field::Flag(is), Kind::Open) => request.allows_several = is,
            // Without a word that is known, the answer says nothing of it, which is reading only.
            ("access", Field::Text(word), Kind::Open) => match Access::from_word(&word) {
                Some(access) => request.access = Some(access),
                None => request.passed_over.push(key.clone()),
            },
            ("filters", Field::Filters(filters), Kind::Open | Kind::Save) => request.filters = read_filters(filters)?,
            ("filter", Field::Number(at), Kind::Open | Kind::Save) => request.filter = Some(at),
            ("name", Field::Text(name), Kind::Save) => request.name = Some(name).filter(|name| is_name(name.as_bytes())),
            ("file", Field::Bytes(path), Kind::Save) => request.file = hint(path),
            ("names", Field::Names(names), Kind::SaveSeveral) => request.names = names.into_iter().map(without_end).collect(),
            ("app" | "parent" | "modal" | "title" | "accept", ..)
            | ("folder" | "filters" | "filter", _, Kind::Open | Kind::Save)
            | ("picks" | "several" | "access", _, Kind::Open)
            | ("name" | "file", _, Kind::Save)
            | ("names", _, Kind::SaveSeveral) => return Err(Broken("a value of another type")),
            _ => request.passed_over.push(key.clone()),
        }
    }
    let filters = request.filters.len();
    request.filter = request.filter.filter(|at| (*at as usize) < filters);
    if kind == Kind::SaveSeveral {
        let mut names: Vec<&Vec<u8>> = request.names.iter().collect();
        names.sort_unstable();
        names.dedup();
        if !(1..=MAX_ITEMS).contains(&request.names.len()) || names.len() != request.names.len() || !names.iter().all(|name| is_name(name)) {
            return Err(Broken("its names to save"));
        }
    }
    Ok(request)
}

fn read_filters(filters: Vec<(String, Vec<(u32, String)>)>) -> Result<Vec<Filter>, NotTaken> {
    let entries: usize = filters.iter().map(|(_, entries)| entries.len()).sum();
    if filters.len() > MAX_FILTERS || entries > MAX_FILTER_ENTRIES {
        return Err(NotTaken::Broken("too many filters"));
    }
    let read = |(name, entries): (String, Vec<(u32, String)>)| {
        let mut filter = Filter { name: if name.len() <= MAX_TEXT { name } else { String::new() }, kinds: Vec::new(), patterns: Vec::new() };
        for (what, entry) in entries {
            match what {
                _ if entry.len() > MAX_NAME => return Err(NotTaken::Broken("a filter's entry is too long")),
                0 => filter.patterns.push(entry),
                1 => filter.kinds.push(entry),
                _ => return Err(NotTaken::NotSupported),
            }
        }
        Ok(filter)
    };
    filters.into_iter().map(read).collect()
}

/// The bytes without the zero byte that ends them on the bus.
fn without_end(mut bytes: Vec<u8>) -> Vec<u8> {
    if bytes.last() == Some(&0) {
        bytes.pop();
    }
    bytes
}

/// A whole path to begin at, or none.
fn hint(path: Vec<u8>) -> Option<Vec<u8>> {
    Some(without_end(path)).filter(|path| path.first() == Some(&b'/') && path.len() <= MAX_PATH && !path.contains(&0))
}

/// Whether it can be one name in a folder.
pub(crate) fn is_name(name: &[u8]) -> bool {
    !matches!(name, b"" | b"." | b"..") && name.len() <= MAX_NAME && !name.contains(&b'/') && !name.contains(&0)
}

/// What the app's code can show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Serves {
    open_files: bool,
    open_several_files: bool,
    open_folders: bool,
    open_several_folders: bool,
    save: bool,
    save_several: bool,
    filters: bool,
    access: bool,
}

impl Serves {
    /// From the package's words; the error is one it does not have.
    pub fn from_words(words: &[String]) -> Result<Serves, String> {
        let mut serves = Serves::default();
        for word in words {
            *match word.as_str() {
                "openFiles" => &mut serves.open_files,
                "openSeveralFiles" => &mut serves.open_several_files,
                "openFolders" => &mut serves.open_folders,
                "openSeveralFolders" => &mut serves.open_several_folders,
                "save" => &mut serves.save,
                "saveSeveral" => &mut serves.save_several,
                "filters" => &mut serves.filters,
                "access" => &mut serves.access,
                _ => return Err(word.clone()),
            } = true;
        }
        Ok(serves)
    }

    /// Whether the app can show `request`.
    fn fit(self, request: &FileRequest) -> bool {
        let is_served = match request.kind {
            Kind::Open if request.picks_folders => self.open_folders || self.open_several_folders,
            Kind::Open => self.open_files || self.open_several_files,
            Kind::Save => self.save,
            Kind::SaveSeveral => self.save_several,
        };
        is_served && (self.filters || request.filters.is_empty())
    }

    /// Whether several items can be chosen. Where only one can, an answer with one is right for a request for
    /// several.
    fn several(self, request: &FileRequest) -> bool {
        request.allows_several && if request.picks_folders { self.open_several_folders } else { self.open_several_files }
    }

    /// What goes to the service for `request` when the app's code `said` this of the choice. Code that does not
    /// draw it left it as it was, and can only make it less. An error says what is wrong with what it said.
    fn access(self, request: &FileRequest, said: Option<Access>) -> (Option<Access>, Result<(), &'static str>) {
        match (request.access, said) {
            (None, None) => (None, Ok(())),
            (None, Some(_)) => (None, Err("the request had no choice between reading only and saving: what was said of it was left out")),
            (Some(_), Some(Access::Read)) => (Some(Access::Read), Ok(())),
            (Some(own), _) if !self.access => (Some(own), Ok(())),
            (Some(_), Some(said)) => (Some(said), Ok(())),
            (Some(_), None) => (Some(Access::Read), Err("it does not say whether the app may save: the app can only read")),
        }
    }
}

/// How a request ended, for its caller.
#[derive(Debug)]
pub enum Answer {
    /// With the place of the filter in use, and what the app may do.
    Chosen(Choice, Option<u32>, Option<Access>),
    Canceled,
    NotSupported,
    /// The app is quitting and its code never had the request: the next process gets it.
    Ending,
    Failed,
}

/// What the person chose: its folder, open, and the items in it.
#[derive(Debug)]
pub struct Choice {
    #[cfg(unix)]
    pub folder: std::os::fd::OwnedFd,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Empty: the folder itself.
    pub name: Vec<u8>,
    pub there: There,
    pub device: u64,
    pub inode: u64,
}

/// What is at a chosen name. The numbers are those of the bus message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum There {
    Nothing = 0,
    /// The item that its device and its inode name.
    Item = 1,
    /// An item on a file system whose numbers name nothing for long.
    Unnumbered = 2,
}

/// What the app's code says of a request that it is done with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    /// With the choice of that attempt, the filter in use, and what the person left the choice of access at.
    Chosen { attempt: u32, filter: Option<u32>, access: Option<Access> },
    Canceled,
    Failed,
}

/// Where a request's dialog stands. The numbers are those of the bus message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    /// Not on the screen yet.
    ToCome = 0,
    /// The person has it.
    Open = 1,
    /// It is over, and what the person chose is being handed over.
    Over = 2,
}

/// The requests that the app has.
pub type Listed = Vec<(String, Dialog)>;
type Reply<T> = Box<dyn FnOnce(T) + Send>;
/// Gives an event to the app's code, as JSON, without waiting for it.
pub type Tell = Arc<dyn Fn(String) + Send + Sync>;

#[derive(Serialize)]
#[serde(tag = "event", rename_all = "camelCase")]
enum Event<'a> {
    /// There is one, to be taken ([`FileRequests::take`]): it may have ended by the time this is heard.
    Request { id: &'a str },
    /// Of a request that was taken.
    Ended { id: &'a str },
    /// To be answered with the requests that the app's code has ([`FileRequests::list`]).
    Alive { question: u32 },
}

/// Code of the app's that serves requests, or did and still has some.
struct Server {
    number: u32,
    serves: Serves,
    tell: Tell,
}

fn say(tell: &Tell, event: &Event<'_>) {
    tell(serde_json::to_string(event).expect("an event has no key that is not text"));
}

struct Asked {
    request: FileRequest,
    /// The asking app's name was looked for: the app's code can have the request.
    is_named: bool,
    offered_to: Option<Arc<Server>>,
    /// That code has begun with it, and hears of its end.
    is_taken: bool,
    /// As that code last said.
    dialog: Dialog,
    /// The person confirmed something in it.
    is_confirmed: bool,
    reply: Reply<Answer>,
    /// Of the last choice that was begun or let go.
    attempt: u32,
    held: Option<Choice>,
}

struct Question {
    number: u32,
    /// The servers that have not answered it. None: it was not asked yet.
    waits_for: Option<Vec<u32>>,
    said: Vec<(String, bool)>,
    reply: Reply<Result<Listed, Answer>>,
}

#[derive(Default)]
struct Book {
    server: Option<Arc<Server>>,
    is_quitting: bool,
    asked: Vec<Asked>,
    questions: Vec<Question>,
    /// The last number given to a server, a question or an attempt.
    last: u32,
}

/// What is done once the book is let go: a reply is sent on the bus, and a folder's closing may wait for its
/// disk.
#[derive(Default)]
struct Afterwards {
    replies: Vec<(Reply<Answer>, Answer)>,
    #[allow(clippy::type_complexity, reason = "a reply and what it is given, as `replies`")]
    lists: Vec<(Reply<Result<Listed, Answer>>, Result<Listed, Answer>)>,
    closed: Vec<Choice>,
}

impl Afterwards {
    fn end(&mut self, asked: Asked, answer: Answer) {
        self.closed.extend(asked.held);
        self.replies.push((asked.reply, answer));
    }

    fn run(self) {
        self.replies.into_iter().for_each(|(reply, answer)| reply(answer));
        self.lists.into_iter().for_each(|(reply, list)| reply(list));
    }
}

/// The requests of a process. Each is answered once, whoever ends it.
///
/// Events are given to the app's code with the book held, so that it hears them in the order they came about: a
/// request before its end. Nothing else is done under it.
#[derive(Default)]
pub struct FileRequests(Mutex<Book>);

/// This process's.
pub fn requests() -> &'static FileRequests {
    static REQUESTS: std::sync::OnceLock<FileRequests> = std::sync::OnceLock::new();
    REQUESTS.get_or_init(FileRequests::default)
}

impl FileRequests {
    fn book(&self) -> MutexGuard<'_, Book> {
        // Each change leaves it whole.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `change` with the book held, and what it left to do once it is not.
    fn with<T>(&self, change: impl FnOnce(&mut Book, &mut Afterwards) -> T) -> T {
        let mut afterwards = Afterwards::default();
        let result = change(&mut self.book(), &mut afterwards);
        afterwards.run();
        result
    }

    /// Notes a request as it comes off the bus, so that a close right behind it finds it. The app's code has
    /// it once [`Self::named`] was called too. False when it was refused, and answered so.
    pub fn begin(&self, request: FileRequest, reply: Reply<Answer>) -> bool {
        self.with(|book, after| {
            let refusal = if book.is_quitting {
                Answer::Ending
            } else if book.asked.len() >= MAX_REQUESTS || book.asked.iter().any(|a| a.request.id == request.id) {
                Answer::Failed
            } else {
                let new = Asked { request, is_named: false, offered_to: None, is_taken: false, dialog: Dialog::ToCome, is_confirmed: false, reply, attempt: 0, held: None };
                book.asked.push(new);
                return true;
            };
            after.replies.push((reply, refusal));
            false
        })
    }

    /// The name of the app that asks was looked for.
    pub fn named(&self, id: &str, name: Option<String>) {
        self.with(|book, after| {
            if let Some(asked) = book.find(id) {
                asked.request.app_name = name;
                asked.is_named = true;
            }
            book.give(after);
        });
    }

    /// The service has no use for the request any more. One that is not known is no mistake.
    pub fn close(&self, id: &str) {
        self.with(|book, after| book.end(after, |asked| asked.request.id == id, |_| Answer::Failed));
    }

    /// The service has gone: nobody waits for any request.
    pub fn service_gone(&self) {
        self.with(|book, after| {
            book.end(after, |_| true, |_| Answer::Failed);
            after.lists.extend(book.questions.drain(..).map(|question| (question.reply, Err(Answer::Failed))));
        });
    }

    /// The app ends. A request that its code has begun with is not to be shown again: the person quit the app.
    pub fn quit(&self) {
        self.with(|book, after| {
            book.is_quitting = true;
            book.end(after, |_| true, |asked| if asked.is_taken { Answer::Failed } else { Answer::Ending });
            after.lists.extend(book.questions.drain(..).map(|question| (question.reply, Err(Answer::Ending))));
        });
    }

    /// Asks which requests the app has: all of its code that serves them or still has some, and there is no
    /// answer before there is such code.
    pub fn ask(&self, reply: Reply<Result<Listed, Answer>>) {
        self.with(|book, after| {
            let refusal = if book.is_quitting { Some(Answer::Ending) } else { (book.questions.len() >= MAX_QUESTIONS).then_some(Answer::Failed) };
            if let Some(refusal) = refusal {
                after.lists.push((reply, Err(refusal)));
                return;
            }
            let number = book.number();
            book.questions.push(Question { number, waits_for: None, said: Vec::new(), reply });
            book.give(after);
        });
    }

    /// The app's code serves requests from now on, with `tell` for its events; the number is to stop with. None
    /// when it does already.
    pub fn serve(&self, serves: Serves, tell: Tell) -> Option<u32> {
        self.with(|book, after| {
            if book.server.is_some() {
                return None;
            }
            let number = book.number();
            book.server = Some(Arc::new(Server { number, serves, tell }));
            book.give(after);
            Some(number)
        })
    }

    /// It does not any more. What it has not begun with waits for the next that does, and the rest goes on.
    pub fn stop(&self, number: u32) {
        self.with(|book, _| {
            if book.server.take_if(|server| server.number == number).is_some() {
                book.asked.iter_mut().filter(|asked| !asked.is_taken).for_each(|asked| asked.offered_to = None);
            }
        });
    }

    /// The code `server` begins with the request `id`, which is given as JSON. None when it ended meanwhile, or
    /// is not that code's any more.
    pub fn take(&self, server: u32, id: &str) -> Option<String> {
        let mut book = self.book();
        let asked = book.find(id).filter(|asked| !asked.is_taken)?;
        let serves = asked.offered_to.as_ref().filter(|to| to.number == server)?.serves;
        asked.is_taken = true;
        asked.request.allows_several = serves.several(&asked.request);
        // The request keeps its own word, for an answer of code that does not know there is one.
        let given = FileRequest { access: asked.request.access.filter(|_| serves.access), ..asked.request.clone() };
        Some(serde_json::to_string(&given).expect("a request has no key that is not text"))
    }

    /// The code `server` answers the question `number`: the requests it has, and whether the person has each
    /// one's dialog. None: it could not say, and its requests stand as it last said.
    pub fn list(&self, number: u32, server: u32, said: Option<Vec<(String, bool)>>) {
        self.with(|book, after| {
            let Some(at) = book.questions.iter().position(|question| question.number == number) else { return };
            let question = &mut book.questions[at];
            let Some(waits_for) = &mut question.waits_for else { return };
            let Some(own) = waits_for.iter().position(|number| *number == server) else { return };
            waits_for.swap_remove(own);
            let is_answered = waits_for.is_empty();
            question.said.extend(said.unwrap_or_else(|| {
                let own = book.asked.iter().filter(|asked| asked.is_taken && asked.offered_to.as_ref().is_some_and(|to| to.number == server));
                own.map(|asked| (asked.request.id.clone(), asked.dialog == Dialog::Open)).collect()
            }));
            if is_answered {
                let Question { said, reply, .. } = book.questions.remove(at);
                after.lists.push((reply, Ok(book.listed(said))));
            }
        });
    }

    /// The app's code is done with a request. An error says what is wrong with its answer, and the request
    /// failed. Of one that ended before, nothing is said.
    pub fn settle(&self, id: &str, settled: Settled) -> Result<(), &'static str> {
        self.with(|book, after| {
            let Some(at) = book.asked.iter().position(|asked| asked.request.id == id && asked.is_taken) else { return Ok(()) };
            let mut asked = book.asked.remove(at);
            let (answer, said) = match settled {
                Settled::Canceled => (Answer::Canceled, Ok(())),
                Settled::Failed => (Answer::Failed, Ok(())),
                Settled::Chosen { attempt, filter, access } => match asked.held.take_if(|_| asked.attempt == attempt) {
                    None => (Answer::Failed, Err("its choice is not the one that is held for it: the request failed")),
                    Some(choice) => {
                        let filters = asked.request.filters.len();
                        let known = filter.filter(|at| (*at as usize) < filters);
                        let said = if known == filter { Ok(()) } else { Err("the filter in use is not one of the request's: it was left out") };
                        let serves = asked.offered_to.as_ref().map_or_else(Serves::default, |server| server.serves);
                        let (access, said_of_access) = serves.access(&asked.request, access);
                        (Answer::Chosen(choice, known, access), said.and(said_of_access))
                    }
                },
            };
            after.end(asked, answer);
            said
        })
    }

    /// A new attempt at a choice for a request that the app's code has: what the last one holds is let go.
    /// None when the request has ended.
    pub fn attempt(&self, id: &str) -> Option<u32> {
        self.with(|book, after| {
            let attempt = book.let_go(id, after)?;
            book.find(id)?.is_confirmed = true;
            Some(attempt)
        })
    }

    /// Lets go of what is held for a request, and of the attempt under way.
    pub fn release(&self, id: &str) {
        self.with(|book, after| _ = book.let_go(id, after));
    }

    /// Holds the choice that `attempt` came to. False when it is not wanted any more: the request ended, or
    /// a later attempt began.
    pub fn hold(&self, id: &str, attempt: u32, choice: Choice) -> bool {
        self.with(|book, after| match book.find(id).filter(|asked| asked.attempt == attempt) {
            Some(asked) => {
                after.closed.extend(asked.held.replace(choice));
                true
            }
            None => {
                after.closed.push(choice);
                false
            }
        })
    }

    /// Whether `attempt` is still the last one of its request.
    pub fn is_wanted(&self, id: &str, attempt: u32) -> bool {
        self.book().find(id).is_some_and(|asked| asked.attempt == attempt)
    }
}

impl Book {
    fn number(&mut self) -> u32 {
        self.last = self.last.wrapping_add(1);
        self.last
    }

    fn find(&mut self, id: &str) -> Option<&mut Asked> {
        self.asked.iter_mut().find(|asked| asked.request.id == id)
    }

    /// The number of a new attempt, with nothing held. No two requests share one: an id can come again, and a
    /// late look for the first is not the second's.
    fn let_go(&mut self, id: &str, after: &mut Afterwards) -> Option<u32> {
        let attempt = self.number();
        let asked = self.find(id).filter(|asked| asked.is_taken)?;
        asked.attempt = attempt;
        after.closed.extend(asked.held.take());
        Some(attempt)
    }

    /// Every request there is, but one that its code has begun with and does not name any more; and what else
    /// the code `said` it has, which ended here.
    fn listed(&mut self, mut said: Vec<(String, bool)>) -> Listed {
        let mut listed = Listed::new();
        for asked in &mut self.asked {
            let mut is_open = None;
            said.retain(|(id, is)| {
                let is_own = *id == asked.request.id;
                if is_own {
                    is_open = Some(is_open.unwrap_or(false) || *is);
                }
                !is_own
            });
            asked.dialog = match (is_open, asked.dialog) {
                (Some(true), _) => Dialog::Open,
                (Some(false), Dialog::Open) => Dialog::Over,
                (Some(false), Dialog::ToCome) if asked.is_confirmed => Dialog::Over,
                (_, dialog) => dialog,
            };
            if is_open.is_some() || !asked.is_taken {
                listed.push((asked.request.id.clone(), asked.dialog));
            }
        }
        listed.extend(said.into_iter().map(|(id, is_open)| (id, if is_open { Dialog::Open } else { Dialog::Over })));
        listed
    }

    /// Ends the requests that `is_ended` picks, each with its answer. The app's code is told of those it has.
    fn end(&mut self, after: &mut Afterwards, is_ended: impl Fn(&Asked) -> bool, answer: impl Fn(&Asked) -> Answer) {
        let (ended, rest) = std::mem::take(&mut self.asked).into_iter().partition(is_ended);
        self.asked = rest;
        for asked in ended {
            if let Some(server) = asked.offered_to.as_ref().filter(|_| asked.is_taken) {
                say(&server.tell, &Event::Ended { id: &asked.request.id });
            }
            let answer = answer(&asked);
            after.end(asked, answer);
        }
    }

    /// Offers the app's code what waits for it, when it serves requests: those it can show, then the questions,
    /// so that it has every request it is asked about. Code that serves no more is asked too while it has some.
    fn give(&mut self, after: &mut Afterwards) {
        if let Some(server) = &self.server {
            let mut at = 0;
            while let Some(asked) = self.asked.get_mut(at) {
                if asked.is_named && asked.offered_to.is_none() {
                    if !server.serves.fit(&asked.request) {
                        after.end(self.asked.remove(at), Answer::NotSupported);
                        continue;
                    }
                    asked.offered_to = Some(Arc::clone(server));
                    say(&server.tell, &Event::Request { id: &asked.request.id });
                }
                at += 1;
            }
        }
        let mut servers: Vec<&Arc<Server>> = self.server.iter().chain(self.asked.iter().filter_map(|asked| asked.offered_to.as_ref())).collect();
        servers.sort_unstable_by_key(|server| server.number);
        servers.dedup_by_key(|server| server.number);
        if servers.is_empty() {
            return;
        }
        for question in self.questions.iter_mut().filter(|question| question.waits_for.is_none()) {
            question.waits_for = Some(servers.iter().map(|server| server.number).collect());
            servers.iter().for_each(|server| say(&server.tell, &Event::Alive { question: question.number }));
        }
    }
}

/// Jobs that are each done on a thread of their own, one at a time for each key: however fast they come, a key
/// has one thread, and only the newest job waits for it.
pub struct Newest<J>(Mutex<HashMap<String, Option<J>>>);

impl<J> Default for Newest<J> {
    fn default() -> Newest<J> {
        Newest(Mutex::default())
    }
}

impl<J: Send + 'static> Newest<J> {
    fn waiting(&self) -> MutexGuard<'_, HashMap<String, Option<J>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Has `job` done by `run` once the one before it is. Gives back a job that is not going to be: the one that
    /// waited, or `job` itself where no thread can be had.
    pub fn give(&'static self, key: String, job: J, run: impl Fn(&str, J) + Send + 'static) -> Option<J> {
        let mut waiting = self.waiting();
        if let Some(next) = waiting.get_mut(&key) {
            return next.replace(job);
        }
        waiting.insert(key.clone(), Some(job));
        let own = key.clone();
        let thread = std::thread::Builder::new().name("kit-pin-wait".into()).spawn(move || {
            loop {
                let mut waiting = self.waiting();
                let Some(job) = waiting.get_mut(&own).and_then(Option::take) else {
                    waiting.remove(&own);
                    return;
                };
                drop(waiting);
                run(&own, job);
            }
        });
        // It waits for the map, which is held here.
        if thread.is_ok() { None } else { waiting.remove(&key).flatten() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{Receiver, channel};

    fn text(text: &str) -> Field {
        Field::Text(text.into())
    }

    fn fields(fields: &[(&str, Field)]) -> Vec<(String, Field)> {
        fields.iter().map(|(key, field)| ((*key).into(), field.clone())).collect()
    }

    fn asked(kind: &str, with: &[(&str, Field)]) -> Result<FileRequest, NotTaken> {
        read("1".into(), kind, fields(with))
    }

    fn filters(count: usize, entries: usize, entry: &str) -> Field {
        Field::Filters(vec![("Filter".into(), vec![(0, entry.into()); entries]); count])
    }

    #[test]
    fn a_request_is_read_with_what_goes_with_its_kind() {
        let open = asked(
            "open",
            &[
                ("app", text("org.example.App")),
                ("parent", text("wayland:abc")),
                ("modal", Field::Flag(false)),
                ("title", text("Attach")),
                ("accept", text("Add")),
                ("folder", Field::Bytes(b"/home/\xff\0".to_vec())),
                ("picks", text("files")),
                ("several", Field::Flag(true)),
                ("filters", Field::Filters(vec![("Images".into(), vec![(1, "image/*".into()), (0, "*.png".into())])])),
                ("filter", Field::Number(0)),
            ],
        )
        .expect("a request");
        assert_eq!((open.kind, open.app_id.as_deref(), open.parent.as_deref(), open.is_modal), (Kind::Open, Some("org.example.App"), Some("wayland:abc"), false));
        assert_eq!((open.title.as_deref(), open.accept_label.as_deref(), open.folder.as_deref()), (Some("Attach"), Some("Add"), Some(&b"/home/\xff"[..])));
        assert_eq!((open.picks_folders, open.allows_several, open.filter), (false, true, Some(0)));
        assert_eq!(open.filters, [Filter { name: "Images".into(), kinds: vec!["image/*".into()], patterns: vec!["*.png".into()] }]);
        let save = asked("save", &[("name", text("a.txt")), ("file", Field::Bytes(b"/a/b".to_vec()))]).expect("a request");
        assert_eq!((save.is_modal, save.name.as_deref(), save.file.as_deref()), (true, Some("a.txt"), Some(&b"/a/b"[..])));
        let several = asked("saveSeveral", &[("names", Field::Names(vec![b"a\0".to_vec(), b"\xff".to_vec()]))]).expect("a request");
        assert_eq!(several.names, [b"a".to_vec(), b"\xff".to_vec()]);
    }

    #[test]
    fn a_wrong_hint_is_left_out() {
        for path in [&b""[..], b"\0", b"a", b"/a\0b", b"/a\0\0", &[b"/".as_slice(), &[b'a'; 4095]].concat()] {
            let request = asked("save", &[("folder", Field::Bytes(path.to_vec())), ("file", Field::Bytes(path.to_vec()))]).expect("a request");
            assert_eq!((request.folder, request.file), (None, None), "{path:?}");
        }
        for name in ["", ".", "..", "a/b", "a\0", &"a".repeat(256)] {
            assert_eq!(asked("save", &[("name", text(name))]).expect("a request").name, None, "{name}");
        }
        assert_eq!(asked("open", &[("filters", filters(2, 1, "*")), ("filter", Field::Number(2))]).expect("a request").filter, None);
    }

    #[test]
    fn a_request_that_breaks_a_rule_is_not_taken() {
        let is_broken = |kind: &str, with: &[(&str, Field)]| matches!(asked(kind, with), Err(NotTaken::Broken(_)));
        assert!(is_broken("open", &[("filters", filters(257, 0, ""))]) && !is_broken("open", &[("filters", filters(256, 8, "*"))]));
        assert!(is_broken("open", &[("filters", filters(1, 2049, "*"))]) && is_broken("save", &[("filters", filters(1, 1, &"a".repeat(256)))]));
        for names in [vec![], vec![b"a".to_vec(), b"a\0".to_vec()], vec![b"a/b".to_vec()], (0..1001).map(|n| n.to_string().into_bytes()).collect()] {
            assert!(is_broken("saveSeveral", &[("names", Field::Names(names))]));
        }
        assert!(is_broken("saveSeveral", &[]) && is_broken("open", &[("several", text("yes"))]) && is_broken("open", &[("access", Field::Flag(true))]));
        assert!(matches!(read(String::new(), "open", Vec::new()), Err(NotTaken::Broken(_))));
    }

    #[test]
    fn what_is_not_known_is_not_supported() {
        for (kind, with) in [("print", vec![]), ("open", vec![("picks", text("devices"))]), ("open", vec![("filters", Field::Filters(vec![("a".into(), vec![(2, "a".into())])]))])] {
            assert_eq!(asked(kind, &with), Err(NotTaken::NotSupported), "{kind}");
        }
    }

    #[test]
    fn a_key_that_is_not_known_is_passed_over() {
        let request = asked("open", &[("choices", Field::Other), ("title", text("Attach")), ("name", text("a")), ("access", text("all"))]).expect("a request");
        assert_eq!(request.passed_over, ["choices", "name", "access"]);
        assert_eq!((request.title.as_deref(), request.name, request.access), (Some("Attach"), None, None));
        // Of any type, where it does not go with the kind.
        for (kind, key) in [("save", "access"), ("save", "picks"), ("saveSeveral", "folder")] {
            let request = asked(kind, &[(key, Field::Other), ("names", Field::Names(vec![b"a".to_vec()]))]).expect("a request");
            assert!(request.passed_over.contains(&key.to_string()), "{kind} {key}");
        }
        assert!(asked("open", &[("access", text("save"))]).expect("a request").passed_over.is_empty());
    }

    /// The requests of a test, with what the app's code and the callers were told.
    struct Scene {
        requests: FileRequests,
        /// The last code that served.
        server: std::cell::Cell<u32>,
        events: Receiver<String>,
        tell: std::sync::mpsc::Sender<String>,
    }

    impl Scene {
        fn new() -> Scene {
            let (tell, events) = channel();
            Scene { requests: FileRequests::default(), server: Default::default(), events, tell }
        }

        fn serve(&self, words: &[&str]) -> Option<u32> {
            let words: Vec<String> = words.iter().map(ToString::to_string).collect();
            let tell = self.tell.clone();
            let number = self.requests.serve(Serves::from_words(&words).expect("known words"), Arc::new(move |event| tell.send(event).expect("a scene")))?;
            self.server.set(number);
            Some(number)
        }

        fn take(&self, id: &str) -> Option<serde_json::Value> {
            self.requests.take(self.server.get(), id).map(|json| serde_json::from_str(&json).expect("JSON"))
        }

        fn begin(&self, id: &str, kind: &str, with: &[(&str, Field)]) -> Receiver<Answer> {
            let (tx, rx) = channel();
            self.requests.begin(read(id.into(), kind, fields(with)).expect("a request"), Box::new(move |answer| _ = tx.send(answer)));
            rx
        }

        /// One that the app's code can take.
        fn offered(&self, id: &str) -> Receiver<Answer> {
            let answer = self.begin(id, "open", &[("filters", filters(2, 1, "*"))]);
            self.requests.named(id, None);
            answer
        }

        /// One that the app's code has begun with.
        fn given(&self, id: &str) -> Receiver<Answer> {
            let answer = self.offered(id);
            self.take(id).expect("a request");
            answer
        }

        fn ask(&self) -> Receiver<Result<Listed, Answer>> {
            let (tx, rx) = channel();
            self.requests.ask(Box::new(move |list| _ = tx.send(list)));
            rx
        }

        /// The code `server` answers the oldest question.
        fn say(&self, server: u32, said: Option<&[(&str, bool)]>) {
            let number = self.requests.book().questions[0].number;
            self.requests.list(number, server, said.map(|said| said.iter().map(|(id, is_open)| (id.to_string(), *is_open)).collect()));
        }

        /// What the service hears when the last code to serve says this.
        fn listed(&self, said: Option<&[(&str, bool)]>) -> Vec<(String, Dialog)> {
            let list = self.ask();
            self.say(self.server.get(), said);
            list.try_recv().expect("an answer").expect("a list")
        }

        /// The events since the last look: what each is, and of which request or question.
        fn heard(&self) -> Vec<String> {
            let read = |event: String| {
                let event: serde_json::Value = serde_json::from_str(&event).expect("JSON");
                let of = event.get("id").and_then(|id| id.as_str()).unwrap_or("");
                format!("{} {of}", event["event"].as_str().expect("its name")).trim_end().to_string()
            };
            self.events.try_iter().map(read).collect()
        }
    }

    const ALL: [&str; 8] = ["openFiles", "openSeveralFiles", "openFolders", "openSeveralFolders", "save", "saveSeveral", "filters", "access"];

    fn choice() -> Choice {
        Choice { folder: std::fs::File::open("/").expect("the root").into(), items: Vec::new() }
    }

    #[test]
    fn a_request_waits_for_its_apps_name_and_for_the_code_that_serves_it() {
        let scene = Scene::new();
        let answers = [scene.begin("1", "open", &[]), scene.begin("2", "save", &[])];
        scene.requests.named("1", Some("Example".into()));
        let list = scene.ask();
        assert!(scene.heard().is_empty());
        assert!(scene.serve(&ALL).is_some() && scene.serve(&ALL).is_none());
        assert_eq!(scene.heard(), ["request 1", "alive"]);
        scene.requests.named("2", None);
        assert_eq!(scene.heard(), ["request 2"]);
        assert!(answers.iter().all(|answer| answer.try_recv().is_err()) && list.try_recv().is_err());
    }

    #[test]
    fn the_app_is_given_its_name_and_the_bytes_of_a_path() {
        let scene = Scene::new();
        scene.serve(&ALL);
        let _answer = scene.begin("1", "open", &[("app", text("org.example.App")), ("folder", Field::Bytes(b"/\xff".to_vec()))]);
        scene.requests.named("1", Some("Example".into()));
        let request = scene.take("1").expect("a request");
        assert_eq!((&request["kind"], &request["appId"], &request["appName"], &request["folder"]), (&"open".into(), &"org.example.App".into(), &"Example".into(), &serde_json::json!([47, 255])));
        assert_eq!((&request["isModal"], &request["picksFolders"], &request["title"]), (&true.into(), &false.into(), &serde_json::Value::Null));
    }

    #[test]
    fn what_the_code_does_not_serve_is_refused_before_it() {
        let folders = ("picks", text("folders"));
        let filtered = ("filters", filters(1, 1, "*"));
        let refused = |words: &[&str], kind: &str, with: &[(&str, Field)]| {
            let scene = Scene::new();
            scene.serve(words);
            let answer = scene.begin("1", kind, with);
            scene.requests.named("1", None);
            let is_refused = matches!(answer.try_recv(), Ok(Answer::NotSupported));
            assert_eq!(is_refused, scene.heard().is_empty());
            is_refused
        };
        let names = ("names", Field::Names(vec![b"a".to_vec()]));
        assert!(refused(&ALL[..2], "open", std::slice::from_ref(&folders)) && !refused(&ALL[2..3], "open", &[folders]));
        assert!(refused(&["save"], "open", &[]) && refused(&["openFiles"], "save", &[]) && refused(&["save"], "saveSeveral", &[names]));
        assert!(refused(&ALL[..6], "open", std::slice::from_ref(&filtered)) && !refused(&ALL, "open", &[filtered]));
        // An empty list is no filter.
        assert!(!refused(&["openFiles"], "open", &[("filters", filters(0, 0, ""))]));
        assert_eq!(Serves::from_words(&["print".into()]), Err("print".into()));
    }

    #[test]
    fn several_items_become_one_where_only_one_can_be_chosen() {
        for (words, is_several) in [(&["openFiles"][..], false), (&["openFiles", "openSeveralFiles"], true), (&["openFiles", "openSeveralFolders"], false)] {
            let scene = Scene::new();
            scene.serve(words);
            let _answer = scene.begin("1", "open", &[("several", Field::Flag(true))]);
            scene.requests.named("1", None);
            assert_eq!(scene.take("1").expect("a request")["allowsSeveral"], is_several, "{words:?}");
        }
    }

    /// What the code is given of the choice, what the service is told once the code `said` this, and whether that was
    /// a fault.
    fn access(words: &[&str], begins: Option<&str>, said: Option<Access>) -> (serde_json::Value, Option<Access>, bool) {
        let scene = Scene::new();
        scene.serve(words);
        let with: Vec<_> = begins.map(|word| ("access", text(word))).into_iter().collect();
        let answer = scene.begin("1", "open", &with);
        scene.requests.named("1", None);
        let given = scene.take("1").expect("a request")["access"].clone();
        let attempt = scene.requests.attempt("1").expect("an attempt");
        assert!(scene.requests.hold("1", attempt, choice()));
        let is_fault = scene.requests.settle("1", Settled::Chosen { attempt, filter: None, access: said }).is_err();
        let Ok(Answer::Chosen(_, None, access)) = answer.try_recv() else { panic!("no choice") };
        (given, access, is_fault)
    }

    #[test]
    fn the_app_may_do_what_the_person_left_the_choice_at() {
        use Access::{Read, Save};
        for (begins, said) in [("save", Save), ("save", Read), ("read", Save), ("read", Read)] {
            assert_eq!(access(&ALL, Some(begins), Some(said)), (begins.into(), Some(said), false));
        }
        // Code that draws the choice and says nothing of it gives no more than reading.
        assert_eq!(access(&ALL, Some("save"), None), ("save".into(), Some(Read), true));
        // There was none.
        assert_eq!(access(&ALL, None, None), (serde_json::Value::Null, None, false));
        assert_eq!(access(&ALL, None, Some(Save)), (serde_json::Value::Null, None, true));
        assert_eq!(access(&ALL, Some("all"), Some(Save)), (serde_json::Value::Null, None, true), "a word that is not known");
    }

    #[test]
    fn code_that_does_not_know_the_choice_answers_as_the_request_asked() {
        for (begins, own) in [("save", Access::Save), ("read", Access::Read)] {
            assert_eq!(access(&["openFiles"], Some(begins), None), (serde_json::Value::Null, Some(own), false));
        }
        // What it says all the same can make it less, and never more.
        for (begins, said) in [("read", Access::Save), ("save", Access::Read)] {
            assert_eq!(access(&["openFiles"], Some(begins), Some(said)), (serde_json::Value::Null, Some(Access::Read), false));
        }
    }

    #[test]
    fn a_request_is_taken_once_by_the_code_it_was_offered_to_while_it_stands() {
        let scene = Scene::new();
        scene.serve(&ALL);
        let closed = scene.offered("1");
        scene.requests.close("1");
        assert!(matches!(closed.try_recv(), Ok(Answer::Failed)));
        // The code comes to it only now. It never had it, so it does not hear of its end.
        assert!(scene.take("1").is_none() && scene.heard() == ["request 1"]);
        let _answers = [scene.offered("2"), scene.begin("3", "open", &[])];
        let server = scene.server.get();
        assert!(scene.requests.take(server + 1, "2").is_none() && scene.take("3").is_none());
        assert!(scene.requests.attempt("2").is_none() && scene.requests.settle("2", Settled::Canceled).is_ok());
        assert!(scene.take("2").is_some() && scene.take("2").is_none());
    }

    #[test]
    fn a_late_look_is_not_for_the_next_request_with_its_id() {
        let scene = Scene::new();
        scene.serve(&ALL);
        let _first = scene.given("1");
        let late = scene.requests.attempt("1").expect("an attempt");
        scene.requests.close("1");
        let _second = scene.given("1");
        let own = scene.requests.attempt("1").expect("an attempt");
        assert!(!scene.requests.is_wanted("1", late) && !scene.requests.hold("1", late, choice()) && scene.requests.is_wanted("1", own));
    }

    #[test]
    fn a_choice_let_go_is_wanted_no_more() {
        let scene = Scene::new();
        scene.serve(&ALL);
        let _answer = scene.given("1");
        let attempt = scene.requests.attempt("1").expect("an attempt");
        scene.requests.release("1");
        assert!(!scene.requests.is_wanted("1", attempt) && !scene.requests.hold("1", attempt, choice()));
    }

    #[test]
    fn a_close_ends_a_request_at_once_wherever_it_stands() {
        let scene = Scene::new();
        let before = scene.begin("1", "open", &[]);
        scene.requests.close("1");
        assert!(matches!(before.try_recv(), Ok(Answer::Failed)));
        // Its name comes late, and the code begins to serve: it never hears of it.
        scene.requests.named("1", None);
        scene.serve(&ALL);
        assert!(scene.heard().is_empty());
        let shown = scene.given("2");
        scene.requests.close("2");
        scene.requests.close("2");
        assert!(matches!(shown.try_recv(), Ok(Answer::Failed)) && shown.try_recv().is_err());
        assert_eq!(scene.heard(), ["request 2", "ended 2"]);
        // What the code says of it goes nowhere, and holds nothing.
        assert!(scene.requests.settle("2", Settled::Canceled).is_ok() && scene.requests.attempt("2").is_none() && !scene.requests.hold("2", 0, choice()));
        // The same id again is another request.
        let again = scene.given("2");
        scene.requests.settle("2", Settled::Canceled).expect("a right answer");
        assert!(matches!(again.try_recv(), Ok(Answer::Canceled)));
    }

    #[test]
    fn a_choice_is_sent_only_from_the_last_attempt_of_its_own_request() {
        let scene = Scene::new();
        scene.serve(&ALL);
        let (one, other) = (scene.given("1"), scene.given("2"));
        let first = scene.requests.attempt("1").expect("an attempt");
        let second = scene.requests.attempt("1").expect("an attempt");
        // The first is overtaken: what it comes to is not held.
        assert!(!scene.requests.is_wanted("1", first) && !scene.requests.hold("1", first, choice()));
        assert!(scene.requests.hold("1", second, choice()));
        // Another request's, a filter past the end, then one that nothing is held for.
        assert!(scene.requests.settle("2", Settled::Chosen { attempt: second, filter: None, access: None }).is_err());
        assert!(matches!(other.try_recv(), Ok(Answer::Failed)));
        assert!(scene.requests.settle("1", Settled::Chosen { attempt: second, filter: Some(2), access: None }).is_err());
        assert!(matches!(one.try_recv(), Ok(Answer::Chosen(_, None, None))));
        let third = scene.given("3");
        let attempt = scene.requests.attempt("3").expect("an attempt");
        assert!(scene.requests.hold("3", attempt, choice()));
        scene.requests.attempt("3");
        assert!(scene.requests.settle("3", Settled::Chosen { attempt, filter: None, access: None }).is_err());
        assert!(matches!(third.try_recv(), Ok(Answer::Failed)));
        let fourth = scene.given("4");
        let attempt = scene.requests.attempt("4").expect("an attempt");
        assert!(scene.requests.hold("4", attempt, choice()));
        assert_eq!(scene.requests.settle("4", Settled::Chosen { attempt, filter: Some(1), access: None }), Ok(()));
        assert!(matches!(fourth.try_recv(), Ok(Answer::Chosen(_, Some(1), None))));
    }

    /// A choice, and whether this process has closed the descriptor of its folder. An end of a pipe stands for
    /// the folder: no two pipes are one file, so a file that another test opens at the same number is told
    /// apart. Whether anyone at all still holds the pipe is not asked: a child that another test starts
    /// meanwhile has a copy of every descriptor for a moment, or for as long as it runs.
    fn watched() -> (Choice, impl Fn() -> bool) {
        use std::os::fd::{AsRawFd, OwnedFd, RawFd};
        fn file_at(number: RawFd) -> Option<(libc::dev_t, libc::ino_t)> {
            // SAFETY: a zeroed `stat` is a value of it, and the call writes that one alone.
            let mut stat: libc::stat = unsafe { std::mem::zeroed() };
            (unsafe { libc::fstat(number, &mut stat) } == 0).then_some((stat.st_dev, stat.st_ino))
        }
        let (end, other) = std::io::pipe().expect("a pipe");
        let folder = OwnedFd::from(end);
        let number = folder.as_raw_fd();
        let made = file_at(number).expect("open");
        let is_closed = move || {
            // Kept, so that the pipe lasts and no other file can be taken for it.
            let _kept = &other;
            file_at(number) != Some(made)
        };
        (Choice { folder, items: Vec::new() }, is_closed)
    }

    #[test]
    fn a_folder_is_held_open_no_longer_than_its_choice_stands() {
        let scene = Scene::new();
        scene.serve(&ALL);
        for (id, end) in [("1", 0), ("2", 1), ("3", 2), ("4", 3), ("5", 4)] {
            let _answer = scene.given(id);
            let (choice, is_closed) = watched();
            let attempt = scene.requests.attempt(id).expect("an attempt");
            assert!(scene.requests.hold(id, attempt, choice) && !is_closed());
            match end {
                0 => _ = scene.requests.attempt(id),
                1 => scene.requests.close(id),
                2 => scene.requests.settle(id, Settled::Canceled).expect("a right answer"),
                3 => assert!(scene.requests.settle(id, Settled::Chosen { attempt: attempt + 1, filter: None, access: None }).is_err()),
                _ => scene.requests.service_gone(),
            }
            assert!(is_closed(), "{end}");
        }
        let (choice, is_closed) = watched();
        assert!(!scene.requests.hold("1", 1, choice) && is_closed());
    }

    fn list(of: &[(&str, Dialog)]) -> Vec<(String, Dialog)> {
        of.iter().map(|(id, dialog)| (id.to_string(), *dialog)).collect()
    }

    #[test]
    fn the_app_says_which_requests_it_has_and_where_their_dialogs_stand() {
        use Dialog::{Open, Over, ToCome};
        let scene = Scene::new();
        scene.serve(&ALL);
        let _answers = [scene.given("1"), scene.given("2"), scene.offered("3"), scene.begin("4", "open", &[])];
        // Those that the code has not begun with are there all the same.
        let of = |one, two| list(&[("1", one), ("2", two), ("3", ToCome), ("4", ToCome)]);
        assert_eq!(scene.listed(Some(&[("1", false), ("2", false)])), of(ToCome, ToCome));
        // The person confirmed something in the second before a question came while they had it.
        scene.requests.attempt("2").expect("an attempt");
        assert_eq!(scene.listed(Some(&[("1", true), ("2", false)])), of(Open, Over));
        assert_eq!(scene.listed(Some(&[("1", false), ("2", true)])), of(Over, Open));
        assert_eq!(scene.listed(Some(&[("2", false), ("1", true)])), of(Open, Over));
        // One that its code lost, and one that ended here.
        assert_eq!(scene.listed(Some(&[("1", true), ("9", false)])), list(&[("1", Open), ("3", ToCome), ("4", ToCome), ("9", Over)]));
    }

    #[test]
    fn code_that_cannot_say_has_its_requests_as_it_last_said() {
        use Dialog::{Open, Over, ToCome};
        let scene = Scene::new();
        scene.serve(&ALL);
        assert!(scene.listed(None).is_empty());
        let _answers = [scene.given("1"), scene.given("2"), scene.given("3")];
        assert_eq!(scene.listed(None), list(&[("1", ToCome), ("2", ToCome), ("3", ToCome)]));
        scene.listed(Some(&[("1", true), ("2", true), ("3", false)]));
        scene.listed(Some(&[("1", true), ("2", false), ("3", false)]));
        for _ in 0..2 {
            assert_eq!(scene.listed(None), list(&[("1", Open), ("2", Over), ("3", ToCome)]));
        }
    }

    #[test]
    fn all_code_that_has_a_request_is_asked() {
        use Dialog::{Open, ToCome};
        let scene = Scene::new();
        let first = scene.serve(&ALL).expect("served");
        let _answers = [scene.given("1"), scene.offered("2")];
        scene.requests.stop(first);
        scene.heard();
        // Nobody serves, and the first still has one. What it did not begin with waits.
        assert_eq!(scene.listed(Some(&[("1", true)])), list(&[("1", Open), ("2", ToCome)]));
        assert_eq!(scene.heard(), ["alive"]);
        let second = scene.serve(&ALL).expect("served");
        assert!(scene.requests.take(first, "2").is_none() && scene.take("2").is_some());
        let asked = scene.ask();
        assert_eq!(scene.heard(), ["request 2", "alive", "alive"]);
        scene.say(second, Some(&[("2", true)]));
        // Twice, or another's number, answers for nobody else.
        scene.say(second, Some(&[]));
        scene.say(second + 100, Some(&[]));
        assert!(asked.try_recv().is_err());
        scene.say(first, None);
        assert_eq!(asked.try_recv().expect("an answer").expect("a list"), list(&[("1", Open), ("2", Open)]));
        // Once it has none, it is not asked.
        scene.requests.close("1");
        scene.heard();
        let _asked = scene.ask();
        assert_eq!(scene.heard(), ["alive"]);
    }

    #[test]
    fn no_more_than_so_many_questions_wait() {
        let scene = Scene::new();
        let waiting: Vec<_> = (0..=MAX_QUESTIONS).map(|_| scene.ask()).collect();
        assert_eq!(waiting.iter().filter(|list| matches!(list.try_recv(), Ok(Err(Answer::Failed)))).count(), 1);
    }

    #[test]
    fn an_app_that_quits_gives_back_what_its_code_never_had() {
        let scene = Scene::new();
        scene.serve(&ALL);
        let (shown, offered, unnamed, list) = (scene.given("1"), scene.offered("2"), scene.begin("3", "open", &[]), scene.ask());
        scene.requests.quit();
        assert!(matches!(shown.try_recv(), Ok(Answer::Failed)));
        assert!(matches!(offered.try_recv(), Ok(Answer::Ending)) && matches!(unnamed.try_recv(), Ok(Answer::Ending)));
        // The next app is asked instead, so that no request is taken for lost.
        assert!(matches!(list.try_recv(), Ok(Err(Answer::Ending))));
        assert!(scene.take("2").is_none());
        let late = scene.begin("4", "open", &[]);
        assert!(matches!(late.try_recv(), Ok(Answer::Ending)) && matches!(scene.ask().try_recv(), Ok(Err(Answer::Ending))));
    }

    #[test]
    fn a_service_that_goes_ends_its_requests() {
        let scene = Scene::new();
        scene.serve(&ALL);
        let (shown, unnamed, list) = (scene.given("1"), scene.begin("2", "open", &[]), scene.ask());
        scene.requests.service_gone();
        assert!(matches!(shown.try_recv(), Ok(Answer::Failed)) && matches!(unnamed.try_recv(), Ok(Answer::Failed)) && matches!(list.try_recv(), Ok(Err(Answer::Failed))));
        assert_eq!(scene.heard(), ["request 1", "alive", "ended 1"]);
        let next = scene.given("1");
        assert!(next.try_recv().is_err() && scene.heard() == ["request 1"]);
    }

    #[test]
    fn requests_that_would_be_too_many_or_take_anothers_id_fail() {
        let scene = Scene::new();
        let first: Vec<_> = (0..MAX_REQUESTS).map(|n| scene.begin(&n.to_string(), "open", &[])).collect();
        assert!(matches!(scene.begin("more", "open", &[]).try_recv(), Ok(Answer::Failed)));
        let refused = |id: &str| !scene.requests.begin(read(id.into(), "open", Vec::new()).expect("a request"), Box::new(|_| ()));
        assert!(refused("more"));
        scene.requests.close("0");
        assert!(refused("1"));
        assert!(matches!(scene.begin("1", "open", &[]).try_recv(), Ok(Answer::Failed)));
        assert!(first[1].try_recv().is_err() && scene.begin("more", "open", &[]).try_recv().is_err());
    }

    #[test]
    fn code_that_stops_serving_leaves_new_requests_to_the_next() {
        let scene = Scene::new();
        let number = scene.serve(&ALL).expect("served");
        let shown = scene.given("1");
        scene.requests.stop(number + 1);
        assert!(scene.serve(&ALL).is_none());
        scene.requests.stop(number);
        let _waits = scene.offered("2");
        assert_eq!(scene.heard(), ["request 1"]);
        scene.requests.settle("1", Settled::Canceled).expect("a right answer");
        assert!(matches!(shown.try_recv(), Ok(Answer::Canceled)));
        // The first code still hears of the end of what it has, also once there is another.
        let (kept, last) = (scene.offered("3"), scene.serve(&ALL));
        assert!(last.is_some() && kept.try_recv().is_err());
        assert_eq!(scene.heard(), ["request 2", "request 3"]);
        assert!(scene.take("2").is_some() && scene.take("3").is_some());
        let (tell, others) = channel();
        scene.requests.stop(last.expect("served"));
        scene.requests.close("2");
        scene.requests.serve(Serves::default(), Arc::new(move |event| tell.send(event).expect("a scene")));
        scene.requests.close("3");
        assert_eq!(scene.heard(), ["ended 2", "ended 3"]);
        assert!(others.try_recv().is_err());
    }

    #[test]
    fn of_the_jobs_with_one_key_only_the_newest_waits_for_the_one_under_way() {
        use std::sync::LazyLock;
        static JOBS: LazyLock<Newest<(u32, Receiver<()>)>> = LazyLock::new(Newest::default);
        let (tell, done) = channel();
        let give = |key: &str, job: u32| {
            let (end, until) = channel();
            let tell = tell.clone();
            let left = JOBS.give(key.into(), (job, until), move |_, (job, until)| {
                tell.send((job, "begun")).expect("a test");
                _ = until.recv();
                tell.send((job, "done")).expect("a test");
            });
            (end, left.map(|(job, _)| job))
        };
        let (first, none) = give("a", 1);
        assert_eq!((none, done.recv()), (None, Ok((1, "begun"))));
        let (_second, none) = give("a", 2);
        let (third, overtaken) = give("a", 3);
        assert_eq!((none, overtaken), (None, Some(2)));
        // Another key's does not wait.
        let (other, _) = give("b", 4);
        assert_eq!(done.recv(), Ok((4, "begun")));
        drop((first, other));
        let mut rest: Vec<_> = (0..3).map(|_| done.recv().expect("it goes on")).collect();
        rest.retain(|(job, _)| *job != 4);
        assert_eq!(rest, [(1, "done"), (3, "begun")]);
        drop(third);
        assert_eq!(done.recv(), Ok((3, "done")));
        // Its thread has gone, and the next has one again.
        while !JOBS.waiting().is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        drop(give("a", 5).0);
        assert_eq!((done.recv(), done.recv()), (Ok((5, "begun")), Ok((5, "done"))));
    }
}
