//! "Show in Files" (T1041; docs/proposals/show-in-files.md). An app asks Files, on the session bus
//! (crates/backend-rune/src/bus/show.rs), to show one measured item; Files' code answers whether it
//! did (packages/apps/src/serveShowRequests.ts). Here is what stands between:
//!
//! - what a request may hold ([`read`]) and the answers there are ([`Answer`]);
//! - the rule that the folder is in Home ([`check_home`]), before any of the app's code hears of it;
//! - the one request at a time and its bounds in time ([`ShowRequests`]): whether the window may
//!   still come forward is decided here, not by a timer of the app's.
//!
//! No path, name or identity of a request is ever logged or put in an answer: it may come from any
//! program of the person's.

use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::file_requests::{Tell, is_name};
use crate::launch::WaitingToken;
use crate::opens::Within;
use crate::stuck::Stuck;

/// Of a call's body, before anything of it is decoded.
pub const MAX_BODY_BYTES: usize = 64 * 1024;
/// The folder from Home, in bytes.
pub const MAX_FOLDER_BYTES: usize = 4095;
/// An identity (`identifyEntries`), in bytes. Ours are at most 149 (fs/identity.rs).
pub const MAX_IDENTITY_BYTES: usize = 256;
/// From a request's arrival until the app's code has it.
pub const START_WITHIN: Duration = Duration::from_secs(10);
/// From then until that code answers.
pub const ANSWER_WITHIN: Duration = Duration::from_secs(5);
/// How long the one who asks waits, all told.
pub const ASK_WITHIN: Duration = Duration::from_secs(20);
/// For the folder to be looked at against Home. Past it, nothing is proved.
pub const HOME_WITHIN: Duration = Duration::from_secs(2);

/// One measured item, as it was asked for. Bytes throughout: a Linux name need not be text.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShowRequest {
    /// From Home; empty for Home itself.
    pub folder: Vec<u8>,
    pub name: Vec<u8>,
    pub folder_identity: Vec<u8>,
    pub item_identity: Vec<u8>,
}

/// The request that these fields are, or the rule they break.
pub fn read(folder: Vec<u8>, name: Vec<u8>, folder_identity: Vec<u8>, item_identity: Vec<u8>) -> Result<ShowRequest, &'static str> {
    if folder.len() > MAX_FOLDER_BYTES || (!folder.is_empty() && !folder.split(|b| *b == b'/').all(is_name)) {
        return Err("its folder is not a path from Home");
    }
    if !is_name(&name) {
        return Err("its name is not one entry's name");
    }
    if [&folder_identity, &item_identity].iter().any(|identity| identity.is_empty() || identity.len() > MAX_IDENTITY_BYTES) {
        return Err("an identity is missing or too long");
    }
    Ok(ShowRequest { folder, name, folder_identity, item_identity })
}

/// What became of a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// A frame with the item selected and in view was presented.
    Shown,
    /// The folder leads out of Home.
    NotInHome,
    /// The caller may not ask: it is in a sandbox, or cannot be told.
    NotAllowed,
    /// Another request is under way.
    Busy,
    /// This Files does not know the request.
    NotSupported,
    /// The folder or the item is gone, or is another one now.
    Changed,
    /// Nothing proves which item is there, or the folder could not be read.
    NoProof,
    /// Not known: Files may still show it.
    NoAnswer,
}

impl Answer {
    /// The words for it, on the bus and for the package: a kind and its reason, or none.
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Answer::Shown => ("shown", ""),
            Answer::NotInHome => ("refused", "notInHome"),
            Answer::NotAllowed => ("refused", "notAllowed"),
            Answer::Busy => ("refused", "busy"),
            Answer::NotSupported => ("refused", "notSupported"),
            Answer::Changed => ("changed", ""),
            Answer::NoProof => ("unconfirmed", "noProof"),
            Answer::NoAnswer => ("unconfirmed", "noAnswer"),
        }
    }

    /// What words of another process say. Anything unknown says nothing: never `shown`.
    pub fn from_words(kind: &str, reason: &str) -> Answer {
        const ALL: [Answer; 7] = [Answer::Shown, Answer::NotInHome, Answer::NotAllowed, Answer::Busy, Answer::NotSupported, Answer::Changed, Answer::NoProof];
        ALL.into_iter().find(|answer| answer.words() == (kind, reason)).unwrap_or(Answer::NoAnswer)
    }
}

/// Whether the folder of `request` lies in Home, its links followed, as for an app that opens only
/// there (`kit.opensWithin`, crate::opens::Within). One that cannot be read is let through: the
/// app's look at it finds it gone or unproven. Read off the calling thread, within [`HOME_WITHIN`].
pub fn check_home(home: &Within, request: &ShowRequest, stuck: &Stuck) -> Result<(), Answer> {
    let (home, folder) = (home.clone(), request.folder.clone());
    match stuck.run("kit-show-home", HOME_WITHIN, move || home.holds(&folder)) {
        Ok(Some(true)) => Ok(()),
        Ok(Some(false)) => Err(Answer::NotInHome),
        // Home itself cannot be read, or not in time.
        Ok(None) | Err(_) => Err(Answer::NoProof),
    }
}

/// The press of a request, asked for at the moment a window is brought forward with it: its token,
/// and none once the request has ended or the token no longer counts. A window comes forward for a
/// request only with that request's own token, while it lives.
pub type Press = Box<dyn FnOnce() -> Option<String> + Send>;

/// How often a request that waits looks whether its caller is still there.
const LOOK_FOR_CALLER_EVERY: Duration = Duration::from_millis(250);
/// How long a caller whose request ended with no answer from the app is refused (`busy`) the place,
/// unless another caller had it since.
const BUSY_AFTER_NO_ANSWER: Duration = Duration::from_secs(5);

/// What a caller is answered with. `None`: the app quits, and its code never had the request, so
/// that the next process may.
pub type Reply = Box<dyn FnOnce(Option<Answer>) + Send>;

#[derive(Serialize)]
#[serde(tag = "event", rename_all = "camelCase")]
enum Event {
    /// There is one, to be taken: it may have ended by the time this is heard.
    Request { id: u32 },
    /// Of a request that was taken: its time is over, or the app quits.
    Ended { id: u32 },
}

fn say(tell: &Tell, event: &Event) {
    tell(serde_json::to_string(event).expect("an event has no key that is not text"));
}

struct Pending {
    id: u32,
    request: ShowRequest,
    /// The press of the one who asked, as long as the compositor counts it.
    token: Option<WaitingToken>,
    /// Who asked, as the rate knows it (the caller's control group).
    caller: String,
    /// The asker's own deadline, when it said one: no time of ours goes past it.
    by: Option<Instant>,
    /// Where the events of the server that took it go.
    tell: Option<Tell>,
    reply: Reply,
    /// The folder is in Home: the app's code may have it.
    is_checked: bool,
    is_taken: bool,
    until: Instant,
}

#[derive(Default)]
struct Book {
    /// The app's code that serves requests: its number, and where its events go.
    server: Option<(u32, Tell)>,
    now: Option<Pending>,
    /// Set once the app ends: whether the person closed or quit it.
    quit_by_person: Option<bool>,
    /// The last caller whose request ended with no answer from the app, and when.
    unanswered: Option<(String, Instant)>,
    /// The last number given to a server or a request.
    last: u32,
}

impl Book {
    fn number(&mut self) -> u32 {
        self.last += 1;
        self.last
    }

    /// The request `id` while its time is not over. The clock decides, whatever thread is late.
    fn live(&mut self, id: u32) -> Option<&mut Pending> {
        self.now.as_mut().filter(|now| now.id == id && Instant::now() < now.until)
    }

    /// Tells the server of the request that waits for it.
    fn offer(&self) {
        if let (Some((_, tell)), Some(now)) = (&self.server, &self.now)
            && now.is_checked
            && !now.is_taken
        {
            say(tell, &Event::Request { id: now.id });
        }
    }

    /// Takes the request out, the server that took it told of the end.
    fn end(&mut self) -> Option<Pending> {
        let ended = self.now.take()?;
        if let Some(tell) = &ended.tell {
            say(tell, &Event::Ended { id: ended.id });
        }
        Some(ended)
    }

    /// Ends the request with nothing from the app: its caller waits before it has the place again.
    fn give_up(&mut self) -> Option<Pending> {
        let ended = self.end()?;
        self.unanswered = Some((ended.caller.clone(), Instant::now()));
        Some(ended)
    }
}

/// The requests of a process: one at a time, each answered once.
pub struct ShowRequests {
    book: Mutex<Book>,
    changed: Condvar,
    start_within: Duration,
    answer_within: Duration,
}

/// This process's.
pub fn requests() -> &'static ShowRequests {
    static REQUESTS: std::sync::OnceLock<Arc<ShowRequests>> = std::sync::OnceLock::new();
    REQUESTS.get_or_init(|| Arc::new(ShowRequests::new(START_WITHIN, ANSWER_WITHIN)))
}

impl ShowRequests {
    pub fn new(start_within: Duration, answer_within: Duration) -> ShowRequests {
        ShowRequests { book: Mutex::default(), changed: Condvar::new(), start_within, answer_within }
    }

    fn book(&self) -> MutexGuard<'_, Book> {
        // Each change leaves it whole.
        self.book.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Notes a request as it comes, from `caller`, which waits no longer than until `by`. The app's
    /// code hears of it only after [`Self::checked`], and [`Self::wait`] must be called for it.
    /// None: it was answered at once, and nothing changed.
    pub fn begin(&self, request: ShowRequest, token: Option<String>, caller: String, by: Option<Instant>, reply: Reply) -> Option<u32> {
        let mut book = self.book();
        let now = Instant::now();
        // One whose time is over holds no place, whatever thread is late.
        let expired = if book.now.as_ref().is_some_and(|old| now >= old.until) { book.give_up() } else { None };
        let is_held_off = book.unanswered.as_ref().is_some_and(|(last, at)| *last == caller && now < *at + BUSY_AFTER_NO_ANSWER);
        let refusal = match book.quit_by_person {
            Some(is_by_person) => Some(is_by_person.then_some(Answer::NoAnswer)),
            None if book.now.is_some() || is_held_off => Some(Some(Answer::Busy)),
            None if by.is_some_and(|by| by <= now) => Some(Some(Answer::NoAnswer)),
            None => None,
        };
        let taken = match refusal {
            Some(refusal) => Err((refusal, reply)),
            None => {
                let id = book.number();
                let token = token.map(|t| WaitingToken::new(t, now));
                let until = not_past(now + self.start_within, by);
                book.unanswered = None;
                book.now = Some(Pending { id, request, token, caller, by, tell: None, reply, is_checked: false, is_taken: false, until });
                Ok(id)
            }
        };
        drop(book);
        if let Some(expired) = expired {
            self.changed.notify_all();
            (expired.reply)(Some(Answer::NoAnswer));
        }
        match taken {
            Ok(id) => Some(id),
            Err((refusal, reply)) => {
                reply(refusal);
                None
            }
        }
    }

    /// The folder was looked at: the request goes on to the app's code, or ends with why not.
    pub fn checked(&self, id: u32, found: Result<(), Answer>) {
        match found {
            Ok(()) => {
                let mut book = self.book();
                if let Some(now) = book.live(id) {
                    now.is_checked = true;
                    book.offer();
                }
            }
            Err(answer) => {
                if answer == Answer::NoProof {
                    let mut book = self.book();
                    if let Some(caller) = book.live(id).map(|now| now.caller.clone()) {
                        book.unanswered = Some((caller, Instant::now()));
                    }
                }
                self.finish(id, answer);
            }
        }
    }

    /// Returns once the request `id` is over, ending it when its time is, or when `is_there` says
    /// that its caller has gone.
    pub fn wait(&self, id: u32, is_there: impl Fn() -> bool) {
        let mut is_gone = false;
        let mut book = self.book();
        while let Some(until) = book.now.as_ref().filter(|now| now.id == id).map(|now| now.until) {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() || is_gone {
                let ended = book.give_up();
                drop(book);
                if let Some(ended) = ended {
                    (ended.reply)(Some(Answer::NoAnswer));
                }
                return;
            }
            drop(self.changed.wait_timeout(book, left.min(LOOK_FOR_CALLER_EVERY)).unwrap_or_else(PoisonError::into_inner));
            // Asked with the book free: the bus may take a moment.
            is_gone = !is_there();
            book = self.book();
        }
    }

    /// The app's code serves requests from now on; the number is to stop with. None when it does
    /// already.
    pub fn serve(&self, tell: Tell) -> Option<u32> {
        let mut book = self.book();
        if book.server.is_some() {
            return None;
        }
        let number = book.number();
        book.server = Some((number, tell));
        book.offer();
        Some(number)
    }

    /// It does not any more. A request it has goes on; one it has not waits for the next.
    pub fn stop(&self, number: u32) {
        self.book().server.take_if(|(own, _)| *own == number);
    }

    /// The server `number` begins with the request `id`. None when it ended meanwhile.
    pub fn take(&self, number: u32, id: u32) -> Option<ShowRequest> {
        let mut book = self.book();
        let tell = book.server.as_ref().filter(|(own, _)| *own == number)?.1.clone();
        let now = book.live(id).filter(|now| now.is_checked && !now.is_taken)?;
        now.is_taken = true;
        now.tell = Some(tell);
        now.until = not_past(Instant::now() + self.answer_within, now.by);
        let request = now.request.clone();
        self.changed.notify_all();
        Some(request)
    }

    /// Whether the request `id` is still the app's to act on: not once it has ended, or its time is
    /// over.
    pub fn is_waited_for(&self, id: u32) -> bool {
        self.book().live(id).is_some_and(|now| now.is_taken)
    }

    /// The press of the request `id`, once, while it is the app's to act on.
    pub fn press(&self, id: u32) -> Option<String> {
        let mut book = self.book();
        let token = book.live(id).filter(|now| now.is_taken)?.token.take()?;
        token.take(Instant::now())
    }

    /// The app's code is done with the request `id`. One that has ended is left as it ended.
    pub fn answer(&self, id: u32, answer: Answer) {
        if self.book().live(id).is_some_and(|now| now.is_taken) {
            self.finish(id, answer);
        }
    }

    fn finish(&self, id: u32, answer: Answer) {
        let mut book = self.book();
        if book.live(id).is_none() {
            return;
        }
        let ended = book.now.take();
        drop(book);
        self.changed.notify_all();
        if let Some(ended) = ended {
            (ended.reply)(Some(answer));
        }
    }

    /// The app ends, or its name's connection did. `is_by_person`: the person closed or quit it,
    /// and nothing is to start it again for a request that waits.
    pub fn quit(&self, is_by_person: bool) {
        let mut book = self.book();
        book.quit_by_person = Some(is_by_person);
        let ended = book.end();
        drop(book);
        self.changed.notify_all();
        if let Some(ended) = ended {
            // What its code has had is not to be done again by the next process.
            (ended.reply)((ended.is_taken || is_by_person).then_some(Answer::NoAnswer));
        }
    }

    /// Whether the person has closed or quit the app.
    pub fn is_quit_by_person(&self) -> bool {
        self.book().quit_by_person == Some(true)
    }
}

/// `until`, or the asker's own deadline when that comes first.
fn not_past(until: Instant, by: Option<Instant>) -> Instant {
    by.map_or(until, |by| until.min(by))
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    fn request() -> ShowRequest {
        read(b"a/b".to_vec(), b"c".to_vec(), vec![1], vec![2]).unwrap()
    }

    fn reply() -> (Reply, mpsc::Receiver<Option<Answer>>) {
        let (tx, rx) = mpsc::channel();
        (Box::new(move |answer| tx.send(answer).unwrap()), rx)
    }

    fn tell() -> (Tell, mpsc::Receiver<String>) {
        let (tx, rx) = mpsc::channel();
        (Arc::new(move |event| _ = tx.send(event)), rx)
    }

    fn long() -> ShowRequests {
        ShowRequests::new(Duration::from_secs(60), Duration::from_secs(60))
    }

    #[test]
    fn a_request_is_within_its_bounds() {
        let of = |folder: &[u8], name: &[u8], identity: usize| read(folder.to_vec(), name.to_vec(), vec![1; identity], vec![1]).is_ok();
        assert!(of(b"", b"a", 1) && of(b"a/\xff", b"\xff", MAX_IDENTITY_BYTES) && of(b"a", &[b'n'; 255], 1));
        for folder in [&b"/a"[..], b"a/", b"a//b", b".", b"a/..", b"a\0"] {
            assert!(!of(folder, b"a", 1), "{folder:?}");
        }
        for name in [&b""[..], b".", b"..", b"a/b", b"a\0", &[b'n'; 256]] {
            assert!(!of(b"", name, 1), "{name:?}");
        }
        assert!(!of(&b"a/".repeat(2048)[..4095].iter().copied().chain(*b"a").collect::<Vec<_>>(), b"a", 1));
        assert!(!of(b"", b"a", 0) && !of(b"", b"a", MAX_IDENTITY_BYTES + 1));
    }

    #[test]
    fn unknown_words_are_never_shown() {
        for answer in [Answer::Shown, Answer::Busy, Answer::NotSupported, Answer::Changed, Answer::NoProof, Answer::NoAnswer] {
            let (kind, reason) = answer.words();
            assert_eq!(Answer::from_words(kind, reason), answer);
        }
        for (kind, reason) in [("shown", "later"), ("refused", ""), ("refused", "tired"), ("done", ""), ("", "")] {
            assert_eq!(Answer::from_words(kind, reason), Answer::NoAnswer, "{kind} {reason}");
        }
    }

    #[test]
    fn one_at_a_time_and_each_answered_once() {
        let book = long();
        let (first, answered) = reply();
        let id = book.begin(request(), Some("t".into()), "a".into(), None, first).unwrap();
        let (second, refused) = reply();
        assert_eq!(book.begin(request(), None, "a".into(), None, second), None);
        assert_eq!(refused.try_recv(), Ok(Some(Answer::Busy)));
        let (tell, events) = tell();
        let server = book.serve(tell).unwrap();
        // Not before the folder was looked at.
        assert!(events.try_recv().is_err() && book.take(server, id).is_none());
        book.checked(id, Ok(()));
        assert_eq!(events.try_recv().unwrap(), format!(r#"{{"event":"request","id":{id}}}"#));
        assert!(!book.is_waited_for(id) && book.press(id).is_none(), "not before the code has it");
        assert!(book.take(server, id) == Some(request()));
        assert_eq!(book.press(id), Some("t".into()));
        assert!(book.press(id).is_none() && book.is_waited_for(id), "the press serves once");
        book.answer(id, Answer::Shown);
        book.answer(id, Answer::Changed);
        assert_eq!(answered.try_recv(), Ok(Some(Answer::Shown)));
        assert!(answered.try_recv().is_err() && !book.is_waited_for(id));
    }

    #[test]
    fn a_refused_folder_never_reaches_the_code() {
        let book = long();
        let (tell, events) = tell();
        book.serve(tell).unwrap();
        let (first, answered) = reply();
        let id = book.begin(request(), None, "a".into(), None, first).unwrap();
        book.checked(id, Err(Answer::NotInHome));
        assert_eq!(answered.try_recv(), Ok(Some(Answer::NotInHome)));
        assert!(events.try_recv().is_err());
    }

    #[test]
    fn what_takes_too_long_gets_no_answer_and_no_window() {
        let short = Duration::from_millis(30);
        // No code takes it.
        let book = ShowRequests::new(short, short);
        let (first, answered) = reply();
        let id = book.begin(request(), None, "a".into(), None, first).unwrap();
        book.checked(id, Ok(()));
        book.wait(id, || true);
        assert_eq!(answered.try_recv(), Ok(Some(Answer::NoAnswer)));
        // Code takes it and says nothing: the clock decides, even before anything waits.
        let book = ShowRequests::new(Duration::from_secs(60), short);
        let (tell, events) = tell();
        let server = book.serve(tell).unwrap();
        let (second, answered) = reply();
        let id = book.begin(request(), Some("t".into()), "b".into(), None, second).unwrap();
        book.checked(id, Ok(()));
        book.take(server, id).unwrap();
        std::thread::sleep(short * 2);
        assert!(!book.is_waited_for(id) && book.press(id).is_none(), "late");
        book.answer(id, Answer::Shown);
        assert!(answered.try_recv().is_err());
        book.wait(id, || true);
        assert_eq!(answered.try_recv(), Ok(Some(Answer::NoAnswer)));
        assert_eq!(events.try_iter().last().unwrap(), format!(r#"{{"event":"ended","id":{id}}}"#));
    }

    #[test]
    fn a_quit_gives_back_only_what_no_code_has_had() {
        for (is_taken, expected) in [(false, None), (true, Some(Answer::NoAnswer))] {
            let book = long();
            let (tell, _events) = tell();
            let server = book.serve(tell).unwrap();
            let (first, answered) = reply();
            let id = book.begin(request(), None, "a".into(), None, first).unwrap();
            book.checked(id, Ok(()));
            if is_taken {
                book.take(server, id).unwrap();
            }
            book.quit(false);
            assert_eq!(answered.try_recv(), Ok(expected));
            let (second, answered) = reply();
            assert_eq!(book.begin(request(), None, "a".into(), None, second), None);
            assert_eq!(answered.try_recv(), Ok(None));
        }
    }

    #[test]
    fn the_askers_deadline_only_shortens_and_an_expired_request_holds_no_place() {
        let book = long();
        let (first, answered) = reply();
        assert_eq!(book.begin(request(), None, "a".into(), Some(Instant::now()), first), None);
        assert_eq!(answered.try_recv(), Ok(Some(Answer::NoAnswer)));
        // Its own time is 60 s: the asker's is what counts, and nothing has waited for it.
        let (second, ended) = reply();
        let by = Instant::now() + Duration::from_millis(30);
        book.begin(request(), None, "a".into(), Some(by), second).unwrap();
        std::thread::sleep(Duration::from_millis(60));
        let (third, _) = reply();
        assert!(book.begin(request(), None, "b".into(), None, third).is_some());
        assert_eq!(ended.try_recv(), Ok(Some(Answer::NoAnswer)));
    }

    #[test]
    fn a_caller_that_is_gone_ends_its_request_and_waits_for_the_next() {
        let book = long();
        let (first, answered) = reply();
        let id = book.begin(request(), None, "a".into(), None, first).unwrap();
        book.wait(id, || false);
        assert_eq!(answered.try_recv(), Ok(Some(Answer::NoAnswer)));
        let (again, refused) = reply();
        assert_eq!(book.begin(request(), None, "a".into(), None, again), None);
        assert_eq!(refused.try_recv(), Ok(Some(Answer::Busy)));
        // Another has the place, and answers: the first may ask again.
        let (other, _kept) = reply();
        let id = book.begin(request(), None, "b".into(), None, other).unwrap();
        book.checked(id, Err(Answer::NotInHome));
        let (again, _) = reply();
        assert!(book.begin(request(), None, "a".into(), None, again).is_some());
    }

    #[test]
    fn the_server_that_took_a_request_is_told_of_its_end() {
        let book = ShowRequests::new(Duration::from_secs(60), Duration::from_millis(30));
        let (first_tell, first_events) = tell();
        let server = book.serve(first_tell).unwrap();
        let (first, _answered) = reply();
        let id = book.begin(request(), None, "a".into(), None, first).unwrap();
        book.checked(id, Ok(()));
        book.take(server, id).unwrap();
        book.stop(server);
        let (second_tell, second_events) = tell();
        book.serve(second_tell).unwrap();
        book.wait(id, || true);
        assert_eq!(first_events.try_iter().last().unwrap(), format!(r#"{{"event":"ended","id":{id}}}"#));
        assert!(second_events.try_recv().is_err());
    }

    #[test]
    fn a_person_who_quits_is_answered_with_no_start_again() {
        let book = long();
        let (first, answered) = reply();
        book.begin(request(), None, "a".into(), None, first).unwrap();
        book.quit(true);
        assert_eq!(answered.try_recv(), Ok(Some(Answer::NoAnswer)));
        let (second, answered) = reply();
        assert_eq!(book.begin(request(), None, "a".into(), None, second), None);
        assert_eq!(answered.try_recv(), Ok(Some(Answer::NoAnswer)));
        assert!(book.is_quit_by_person());
    }

    #[cfg(unix)]
    #[test]
    fn the_folder_is_in_home_with_its_links_followed() {
        let root = std::env::temp_dir().join(format!("kit-show-home-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("files/in")).unwrap();
        std::fs::create_dir_all(root.join("outside")).unwrap();
        std::os::unix::fs::symlink(root.join("outside"), root.join("files/out")).unwrap();
        let home = Within::parse("home", Some(&root)).unwrap();
        let of = |folder: &str| check_home(&home, &read(folder.into(), b"a".to_vec(), vec![1], vec![1]).unwrap(), &Stuck::default());
        assert_eq!((of(""), of("in"), of("gone")), (Ok(()), Ok(()), Ok(())));
        assert_eq!(of("out"), Err(Answer::NotInHome));
        let nowhere = Within::parse("home", Some(&root.join("none"))).unwrap();
        assert_eq!(check_home(&nowhere, &read(b"in".to_vec(), b"a".to_vec(), vec![1], vec![1]).unwrap(), &Stuck::default()), Err(Answer::NoProof));
        let _ = std::fs::remove_dir_all(&root);
    }
}
