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

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;

#[cfg(target_os = "linux")]
pub mod choice;

/// Of a request's message, before anything of it is decoded.
pub const MAX_BODY_BYTES: usize = 512 * 1024;
/// The items of one answer.
pub const MAX_ITEMS: usize = 1000;
/// Requests at one moment. The service sends half as many; the rest is for one that ended and left its own.
const MAX_REQUESTS: usize = 32;
/// Questions about the requests that no one has answered. The service has one at a time.
const MAX_QUESTIONS: usize = 4;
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
    pub filters: Vec<Filter>,
    pub filter: Option<u32>,
    pub name: Option<String>,
    pub file: Option<Vec<u8>>,
    pub names: Vec<Vec<u8>>,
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
    /// A kind, a key or a wish that this side does not know, or the app does not serve.
    NotSupported,
    /// It breaks a rule: which one, for the log.
    Broken(&'static str),
}

/// The request in a message of the service's. What is only a hint is left out when it is wrong. What the
/// dialog cannot do without is not.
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
        filters: Vec::new(),
        filter: None,
        name: None,
        file: None,
        names: Vec::new(),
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
            ("filters", Field::Filters(filters), Kind::Open | Kind::Save) => request.filters = read_filters(filters)?,
            ("filter", Field::Number(at), Kind::Open | Kind::Save) => request.filter = Some(at),
            ("name", Field::Text(name), Kind::Save) => request.name = Some(name).filter(|name| is_name(name.as_bytes())),
            ("file", Field::Bytes(path), Kind::Save) => request.file = hint(path),
            ("names", Field::Names(names), Kind::SaveSeveral) => request.names = names.into_iter().map(without_end).collect(),
            ("app" | "parent" | "modal" | "title" | "accept" | "folder" | "picks" | "several" | "filters" | "filter" | "name" | "file" | "names", _, _) => {
                return Err(Broken("a value of another type, or that does not go with its kind"));
            }
            _ => return Err(NotSupported),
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
fn is_name(name: &[u8]) -> bool {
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
                _ => return Err(word.clone()),
            } = true;
        }
        Ok(serves)
    }

    /// Whether the app can show `request`, which loses its wish for several items where only one can be
    /// chosen: an answer with one is right for it.
    fn fit(self, request: &mut FileRequest) -> bool {
        let (one, several) = if request.picks_folders { (self.open_folders, self.open_several_folders) } else { (self.open_files, self.open_several_files) };
        let is_served = match request.kind {
            Kind::Open => one || several,
            Kind::Save => self.save,
            Kind::SaveSeveral => self.save_several,
        };
        request.allows_several &= several;
        is_served && (self.filters || request.filters.is_empty())
    }
}

/// How a request ended, for its caller.
#[derive(Debug)]
pub enum Answer {
    /// With the place of the filter in use.
    Chosen(Choice, Option<u32>),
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
    /// With the choice of that attempt, and the filter in use.
    Chosen { attempt: u32, filter: Option<u32> },
    Canceled,
    Failed,
}

/// The requests of the app's code and whether the person has each one's dialog, or none when nobody can say.
pub type Listed = Vec<(String, bool)>;
type Reply<T> = Box<dyn FnOnce(T) + Send>;
/// Gives an event to the app's code, as JSON, without waiting for it.
pub type Tell = Arc<dyn Fn(String) + Send + Sync>;

#[derive(Serialize)]
#[serde(tag = "event", rename_all = "camelCase")]
enum Event<'a> {
    Request { request: &'a FileRequest },
    Ended { id: &'a str },
    /// To be answered with the requests that the app's code has ([`FileRequests::list`]).
    Alive { question: u32 },
}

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
    /// The code of the app's that has it, and hears of its end.
    given_to: Option<Tell>,
    reply: Reply<Answer>,
    /// Of the last choice that was begun or let go.
    attempt: u32,
    held: Option<Choice>,
}

struct Question {
    number: u32,
    is_asked: bool,
    reply: Reply<Option<Listed>>,
}

#[derive(Default)]
struct Book {
    server: Option<Server>,
    is_quitting: bool,
    asked: Vec<Asked>,
    questions: Vec<Question>,
    /// The last number given to a server or a question.
    last: u32,
}

/// What is done once the book is let go: a reply is sent on the bus, and a folder's closing may wait for its
/// disk.
#[derive(Default)]
struct Afterwards {
    replies: Vec<(Reply<Answer>, Answer)>,
    lists: Vec<(Reply<Option<Listed>>, Option<Listed>)>,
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
    /// it once [`Self::named`] was called too.
    pub fn begin(&self, request: FileRequest, reply: Reply<Answer>) {
        self.with(|book, after| {
            let refusal = if book.is_quitting {
                Answer::Ending
            } else if book.asked.len() >= MAX_REQUESTS || book.asked.iter().any(|a| a.request.id == request.id) {
                Answer::Failed
            } else {
                book.asked.push(Asked { request, is_named: false, given_to: None, reply, attempt: 0, held: None });
                return;
            };
            after.replies.push((reply, refusal));
        });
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
            after.lists.extend(book.questions.drain(..).map(|question| (question.reply, None)));
        });
    }

    /// The app ends. One whose request its code has is not to be shown again: the person quit the app.
    pub fn quit(&self) {
        self.with(|book, after| {
            book.is_quitting = true;
            book.end(after, |_| true, |asked| if asked.given_to.is_some() { Answer::Failed } else { Answer::Ending });
            after.lists.extend(book.questions.drain(..).map(|question| (question.reply, None)));
        });
    }

    /// Asks the app's code which requests it has, once it serves them. No list: nobody can say.
    pub fn ask(&self, reply: Reply<Option<Listed>>) {
        self.with(|book, after| {
            if book.is_quitting || book.questions.len() >= MAX_QUESTIONS {
                after.lists.push((reply, None));
                return;
            }
            let number = book.number();
            book.questions.push(Question { number, is_asked: false, reply });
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
            book.server = Some(Server { number, serves, tell });
            book.give(after);
            Some(number)
        })
    }

    /// It does not any more. New requests wait for the next that does; those it has go on.
    pub fn stop(&self, number: u32) {
        self.with(|book, _| {
            if book.server.as_ref().is_some_and(|server| server.number == number) {
                book.server = None;
            }
        });
    }

    /// The app's code answers the question `number`.
    pub fn list(&self, number: u32, list: Listed) {
        self.with(|book, after| {
            if let Some(at) = book.questions.iter().position(|question| question.number == number) {
                after.lists.push((book.questions.remove(at).reply, Some(list)));
            }
        });
    }

    /// The app's code is done with a request. An error says what is wrong with its answer, and the request
    /// failed. Of one that ended before, nothing is said.
    pub fn settle(&self, id: &str, settled: Settled) -> Result<(), &'static str> {
        self.with(|book, after| {
            let Some(at) = book.asked.iter().position(|asked| asked.request.id == id && asked.given_to.is_some()) else { return Ok(()) };
            let mut asked = book.asked.remove(at);
            let (answer, said) = match settled {
                Settled::Canceled => (Answer::Canceled, Ok(())),
                Settled::Failed => (Answer::Failed, Ok(())),
                Settled::Chosen { attempt, filter } => match asked.held.take_if(|_| asked.attempt == attempt) {
                    None => (Answer::Failed, Err("its choice is not the one that is held for it: the request failed")),
                    Some(choice) => {
                        let filters = asked.request.filters.len();
                        let known = filter.filter(|at| (*at as usize) < filters);
                        let said = if known == filter { Ok(()) } else { Err("the filter in use is not one of the request's: it was left out") };
                        (Answer::Chosen(choice, known), said)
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
            let asked = book.find(id).filter(|asked| asked.given_to.is_some())?;
            asked.attempt = asked.attempt.wrapping_add(1);
            after.closed.extend(asked.held.take());
            Some(asked.attempt)
        })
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

    /// Ends the requests that `is_ended` picks, each with its answer. The app's code is told of those it has.
    fn end(&mut self, after: &mut Afterwards, is_ended: impl Fn(&Asked) -> bool, answer: impl Fn(&Asked) -> Answer) {
        let (ended, rest) = std::mem::take(&mut self.asked).into_iter().partition(is_ended);
        self.asked = rest;
        for asked in ended {
            if let Some(tell) = &asked.given_to {
                say(tell, &Event::Ended { id: &asked.request.id });
            }
            let answer = answer(&asked);
            after.end(asked, answer);
        }
    }

    /// Gives the app's code what waits for it, when it serves requests: those it can show, then the questions,
    /// so that it has every request it is asked about.
    fn give(&mut self, after: &mut Afterwards) {
        let Some(server) = &self.server else { return };
        let mut at = 0;
        while let Some(asked) = self.asked.get_mut(at) {
            if asked.is_named && asked.given_to.is_none() {
                if !server.serves.fit(&mut asked.request) {
                    after.end(self.asked.remove(at), Answer::NotSupported);
                    continue;
                }
                asked.given_to = Some(Arc::clone(&server.tell));
                say(&server.tell, &Event::Request { request: &asked.request });
            }
            at += 1;
        }
        for question in self.questions.iter_mut().filter(|question| !question.is_asked) {
            question.is_asked = true;
            say(&server.tell, &Event::Alive { question: question.number });
        }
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
        assert!(is_broken("saveSeveral", &[]) && is_broken("open", &[("name", text("a"))]) && is_broken("open", &[("several", text("yes"))]));
        assert!(matches!(read(String::new(), "open", Vec::new()), Err(NotTaken::Broken(_))));
    }

    #[test]
    fn what_is_not_known_is_not_supported() {
        for (kind, with) in [("print", vec![]), ("open", vec![("choices", Field::Other)]), ("open", vec![("picks", text("devices"))]), ("open", vec![("filters", Field::Filters(vec![("a".into(), vec![(2, "a".into())])]))])] {
            assert_eq!(asked(kind, &with), Err(NotTaken::NotSupported), "{kind}");
        }
    }

    /// The requests of a test, with what the app's code and the callers were told.
    struct Scene {
        requests: FileRequests,
        events: Receiver<String>,
        tell: std::sync::mpsc::Sender<String>,
    }

    impl Scene {
        fn new() -> Scene {
            let (tell, events) = channel();
            Scene { requests: FileRequests::default(), events, tell }
        }

        fn serve(&self, words: &[&str]) -> Option<u32> {
            let words: Vec<String> = words.iter().map(ToString::to_string).collect();
            let tell = self.tell.clone();
            self.requests.serve(Serves::from_words(&words).expect("known words"), Arc::new(move |event| tell.send(event).expect("a scene")))
        }

        fn begin(&self, id: &str, kind: &str, with: &[(&str, Field)]) -> Receiver<Answer> {
            let (tx, rx) = channel();
            self.requests.begin(read(id.into(), kind, fields(with)).expect("a request"), Box::new(move |answer| _ = tx.send(answer)));
            rx
        }

        /// One that the app's code has, once there is some.
        fn given(&self, id: &str) -> Receiver<Answer> {
            let answer = self.begin(id, "open", &[("filters", filters(2, 1, "*"))]);
            self.requests.named(id, None);
            answer
        }

        fn ask(&self) -> Receiver<Option<Listed>> {
            let (tx, rx) = channel();
            self.requests.ask(Box::new(move |list| _ = tx.send(list)));
            rx
        }

        /// The events since the last look: what each is, and of which request or question.
        fn heard(&self) -> Vec<String> {
            let read = |event: String| {
                let event: serde_json::Value = serde_json::from_str(&event).expect("JSON");
                let of = event.get("id").or_else(|| event.pointer("/request/id")).and_then(|id| id.as_str()).unwrap_or("");
                format!("{} {of}", event["event"].as_str().expect("its name")).trim_end().to_string()
            };
            self.events.try_iter().map(read).collect()
        }
    }

    const ALL: [&str; 7] = ["openFiles", "openSeveralFiles", "openFolders", "openSeveralFolders", "save", "saveSeveral", "filters"];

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
        let event: serde_json::Value = serde_json::from_str(&scene.events.recv().expect("an event")).expect("JSON");
        let request = &event["request"];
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
        assert!(refused(&ALL[..2], "open", &[folders.clone()]) && !refused(&ALL[2..3], "open", &[folders]));
        assert!(refused(&["save"], "open", &[]) && refused(&["openFiles"], "save", &[]) && refused(&["save"], "saveSeveral", &[names]));
        assert!(refused(&ALL[..6], "open", &[filtered.clone()]) && !refused(&ALL, "open", &[filtered]));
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
            let event = scene.events.recv().expect("an event");
            assert!(event.contains(&format!("\"allowsSeveral\":{is_several}")), "{words:?}: {event}");
        }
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
        assert!(scene.requests.settle("2", Settled::Chosen { attempt: second, filter: None }).is_err());
        assert!(matches!(other.try_recv(), Ok(Answer::Failed)));
        assert!(scene.requests.settle("1", Settled::Chosen { attempt: second, filter: Some(2) }).is_err());
        assert!(matches!(one.try_recv(), Ok(Answer::Chosen(_, None))));
        let third = scene.given("3");
        let attempt = scene.requests.attempt("3").expect("an attempt");
        assert!(scene.requests.hold("3", attempt, choice()));
        scene.requests.attempt("3");
        assert!(scene.requests.settle("3", Settled::Chosen { attempt, filter: None }).is_err());
        assert!(matches!(third.try_recv(), Ok(Answer::Failed)));
        let fourth = scene.given("4");
        let attempt = scene.requests.attempt("4").expect("an attempt");
        assert!(scene.requests.hold("4", attempt, choice()));
        assert_eq!(scene.requests.settle("4", Settled::Chosen { attempt, filter: Some(1) }), Ok(()));
        assert!(matches!(fourth.try_recv(), Ok(Answer::Chosen(_, Some(1)))));
    }

    /// Whether the folder of a choice is closed: the other end of a pipe says so.
    fn watched() -> (Choice, std::fs::File) {
        use std::os::fd::FromRawFd;
        let mut ends = [0; 2];
        // SAFETY: the call fills two descriptors, which are then owned here alone.
        let (read, write) = unsafe {
            assert_eq!(libc::pipe(ends.as_mut_ptr()), 0);
            libc::fcntl(ends[1], libc::F_SETFL, libc::O_NONBLOCK);
            (std::fs::File::from_raw_fd(ends[0]), std::fs::File::from_raw_fd(ends[1]))
        };
        (Choice { folder: read.into(), items: Vec::new() }, write)
    }

    fn is_closed(mut end: &std::fs::File) -> bool {
        use std::io::Write;
        // Rust's programs ignore SIGPIPE: the write says EPIPE.
        end.write(b"a").is_err()
    }

    #[test]
    fn a_folder_is_held_open_no_longer_than_its_choice_stands() {
        let scene = Scene::new();
        scene.serve(&ALL);
        for (id, end) in [("1", 0), ("2", 1), ("3", 2), ("4", 3), ("5", 4)] {
            let _answer = scene.given(id);
            let (choice, folder) = watched();
            let attempt = scene.requests.attempt(id).expect("an attempt");
            assert!(scene.requests.hold(id, attempt, choice) && !is_closed(&folder));
            match end {
                0 => _ = scene.requests.attempt(id),
                1 => scene.requests.close(id),
                2 => scene.requests.settle(id, Settled::Canceled).expect("a right answer"),
                3 => assert!(scene.requests.settle(id, Settled::Chosen { attempt: attempt + 1, filter: None }).is_err()),
                _ => scene.requests.service_gone(),
            }
            assert!(is_closed(&folder), "{end}");
        }
        let (choice, folder) = watched();
        assert!(!scene.requests.hold("1", 1, choice) && is_closed(&folder));
    }

    #[test]
    fn the_code_says_which_requests_it_has() {
        let scene = Scene::new();
        let number = scene.serve(&ALL).expect("served");
        let list = scene.ask();
        assert_eq!(scene.heard(), ["alive"]);
        // Another question's number answers nothing.
        scene.requests.list(number, vec![]);
        assert!(list.try_recv().is_err());
        scene.requests.list(number + 1, vec![("1".into(), true)]);
        scene.requests.list(number + 1, vec![]);
        assert_eq!(list.try_recv(), Ok(Some(vec![("1".into(), true)])));
        let waiting: Vec<_> = (0..=MAX_QUESTIONS).map(|_| scene.ask()).collect();
        assert_eq!(waiting.iter().filter(|list| list.try_recv() == Ok(None)).count(), 1);
    }

    #[test]
    fn an_app_that_quits_gives_back_what_its_code_never_had() {
        let scene = Scene::new();
        scene.serve(&ALL);
        let (shown, unnamed, list) = (scene.given("1"), scene.begin("2", "open", &[]), scene.ask());
        scene.requests.quit();
        assert!(matches!(shown.try_recv(), Ok(Answer::Failed)) && matches!(unnamed.try_recv(), Ok(Answer::Ending)));
        assert_eq!(list.try_recv(), Ok(None));
        let late = scene.begin("3", "open", &[]);
        assert!(matches!(late.try_recv(), Ok(Answer::Ending)) && scene.ask().try_recv() == Ok(None));
    }

    #[test]
    fn a_service_that_goes_ends_its_requests() {
        let scene = Scene::new();
        scene.serve(&ALL);
        let (shown, unnamed, list) = (scene.given("1"), scene.begin("2", "open", &[]), scene.ask());
        scene.requests.service_gone();
        assert!(matches!(shown.try_recv(), Ok(Answer::Failed)) && matches!(unnamed.try_recv(), Ok(Answer::Failed)) && list.try_recv() == Ok(None));
        assert_eq!(scene.heard(), ["request 1", "alive", "ended 1"]);
        let next = scene.given("1");
        assert!(next.try_recv().is_err() && scene.heard() == ["request 1"]);
    }

    #[test]
    fn requests_that_would_be_too_many_or_take_anothers_id_fail() {
        let scene = Scene::new();
        let first: Vec<_> = (0..MAX_REQUESTS).map(|n| scene.begin(&n.to_string(), "open", &[])).collect();
        assert!(matches!(scene.begin("more", "open", &[]).try_recv(), Ok(Answer::Failed)));
        scene.requests.close("0");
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
        let _waits = scene.given("2");
        assert_eq!(scene.heard(), ["request 1"]);
        scene.requests.settle("1", Settled::Canceled).expect("a right answer");
        assert!(matches!(shown.try_recv(), Ok(Answer::Canceled)));
        // The first code still hears of the end of what it has, also once there is another.
        let (kept, last) = (scene.given("3"), scene.serve(&ALL));
        assert!(last.is_some() && kept.try_recv().is_err());
        assert_eq!(scene.heard(), ["request 2", "request 3"]);
        let (tell, others) = channel();
        scene.requests.stop(last.expect("served"));
        scene.requests.close("2");
        scene.requests.serve(Serves::default(), Arc::new(move |event| tell.send(event).expect("a scene")));
        scene.requests.close("3");
        assert_eq!(scene.heard(), ["ended 2", "ended 3"]);
        assert!(others.try_recv().is_err());
    }
}
