//! The question card, as this program has it: the questions that wait for the person, and the socket on
//! which the desktop's program takes them (`com.rougeos.LinkQuestions`; docs/app-links.md, "Between the
//! portal and the desktop"). The card is drawn there, as the desktop's other questions are.
//!
//! - **One question is shown at a time**: the first of those that wait. An answer names its number,
//!   which is never used twice, and an app of its list by id.
//! - **A question whose request ends is gone** (`Card::ask`'s future is dropped), also before the desktop
//!   has drawn it.
//! - **With nobody to ask there is no answer**: no desktop's program that follows, a locked screen, a
//!   program that has gone.
//! - **The screen is unlocked only where the desktop says so now**: each asking is a new one.
//! - Only the person's own programs outside a sandbox are let in (`rouge-peer`).
use std::collections::{HashMap, VecDeque};
use std::future::{Future, poll_fn};
use std::os::fd::AsFd;
use std::pin::{Pin, pin};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::Poll;
use std::time::{Duration, SystemTime};

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{Semaphore, oneshot, watch};
use tokio::time::timeout;

use rouge_portal::wire;

use super::app::{Card, Question, Reply};
use crate::say;

/// Where the desktop's program asks, under the runtime folder.
pub const SOCKET: &str = "rouge-portal/links";
const INTERFACE: &str = "com.rougeos.LinkQuestions";
/// One follows. The others are being read, or answered.
const CONNECTIONS: usize = 8;
const LONGEST_CALL: usize = 4096;
/// The longest activation token that is taken, as the compositor takes one.
const LONGEST_TOKEN: usize = 256;
/// For a call to arrive, and for an answer to be read.
const PATIENCE: Duration = Duration::from_secs(10);
/// When the system has no descriptor left.
const PAUSE: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refusal {
    NotAllowed,
    BadRequest,
    /// That question is not the one that is shown.
    Gone,
    MethodNotFound,
}

struct Waiting {
    number: String,
    question: Question,
    /// The token of the press in the browser, for the compositor to see that the person asked. A secret.
    press: String,
    answer: oneshot::Sender<Option<Reply>>,
}

#[derive(Default)]
struct State {
    /// The number of the desktop's program that follows; 0 for none.
    follower: u64,
    followers: u64,
    waiting: VecDeque<Waiting>,
    /// The last asking about the screen, and those that wait for its answer.
    checks: u64,
    checking: HashMap<u64, oneshot::Sender<bool>>,
    /// What the desktop last said of the screen.
    is_locked: Option<bool>,
    questions: u64,
}

pub struct Desk {
    state: Mutex<State>,
    /// Told of each change of what a follower is told.
    changed: watch::Sender<u64>,
    /// Another in each run, so that no number of an earlier one is met again.
    run: u128,
}

impl Default for Desk {
    fn default() -> Self {
        let run = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|since| since.as_nanos()).unwrap_or_default();
        Self { state: Mutex::default(), changed: watch::Sender::default(), run }
    }
}

/// Takes a question, or an asking about the screen, out again when whoever waited is gone.
struct Withdraw<'a> {
    desk: &'a Desk,
    number: Option<String>,
    check: Option<u64>,
}

impl Drop for Withdraw<'_> {
    fn drop(&mut self) {
        let mut state = self.desk.held();
        if let Some(check) = self.check {
            state.checking.remove(&check);
        }
        let before = state.waiting.len();
        if let Some(number) = &self.number {
            state.waiting.retain(|waiting| waiting.number != *number);
        }
        let is_changed = state.waiting.len() != before;
        drop(state);
        if is_changed {
            self.desk.tell();
        }
    }
}

impl Desk {
    fn held(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tell(&self) {
        self.changed.send_modify(|change| *change = change.wrapping_add(1));
    }

    /// The question's number, and where its answer comes; none where nobody can be asked.
    fn add(&self, question: Question, press: String) -> Option<(String, oneshot::Receiver<Option<Reply>>)> {
        let mut state = self.held();
        if state.follower == 0 || state.is_locked == Some(true) {
            return None;
        }
        state.questions = state.questions.wrapping_add(1);
        let number = format!("weblink-{:x}-{}", self.run, state.questions);
        let (answer, answered) = oneshot::channel();
        state.waiting.push_back(Waiting { number: number.clone(), question, press, answer });
        drop(state);
        self.tell();
        Some((number, answered))
    }

    /// The person's answer to the question that is shown: the app with this id, or with none a no.
    fn answer(&self, number: &str, app: Option<&str>, token: Option<String>) -> Result<(), Refusal> {
        let mut state = self.held();
        let shown = state.waiting.front().filter(|waiting| waiting.number == number).ok_or(Refusal::Gone)?;
        let reply = match app {
            Some(app) => {
                let index = shown.question.apps.iter().position(|named| named.id == app && named.can_open).ok_or(Refusal::BadRequest)?;
                let token = token.filter(|token| !token.is_empty() && token.len() <= LONGEST_TOKEN && !token.contains('\0'));
                Some(Reply { index, token })
            }
            None => None,
        };
        if let Some(waiting) = state.waiting.pop_front() {
            let _ = waiting.answer.send(reply);
        }
        drop(state);
        self.tell();
        Ok(())
    }

    /// What the desktop says of the screen, and to which asking. A lock ends every question.
    fn screen(&self, is_locked: bool, check: Option<u64>) {
        let mut state = self.held();
        state.is_locked = Some(is_locked);
        // A lock answers every asking that waits, with no. An open screen answers those up to `check`.
        let answered: Vec<u64> = state.checking.keys().copied().filter(|asked| is_locked || check.is_some_and(|check| *asked <= check)).collect();
        for asked in answered {
            if let Some(waiting) = state.checking.remove(&asked) {
                let _ = waiting.send(!is_locked);
            }
        }
        let ended = if is_locked { std::mem::take(&mut state.waiting) } else { VecDeque::new() };
        drop(state);
        if !ended.is_empty() {
            for waiting in ended {
                let _ = waiting.answer.send(None);
            }
            self.tell();
        }
    }

    /// A desktop's program follows: it takes the place of one before.
    fn follow(&self) -> (u64, watch::Receiver<u64>) {
        let mut state = self.held();
        state.followers = state.followers.wrapping_add(1);
        state.follower = state.followers;
        state.is_locked = None;
        let follower = state.follower;
        drop(state);
        let changes = self.changed.subscribe();
        self.tell();
        (follower, changes)
    }

    /// That one has gone: with no other, nothing that waits gets an answer.
    fn left(&self, follower: u64) {
        let mut state = self.held();
        if state.follower != follower {
            return;
        }
        (state.follower, state.is_locked) = (0, None);
        state.checking.clear();
        let ended = std::mem::take(&mut state.waiting);
        drop(state);
        for waiting in ended {
            let _ = waiting.answer.send(None);
        }
    }

    /// What `follower` is told now; none once another has taken its place.
    fn told(&self, follower: u64) -> Option<Value> {
        let state = self.held();
        if state.follower != follower {
            return None;
        }
        let question = state.waiting.front().map(|waiting| {
            let Question { browser, scheme, apps, is_kept } = &waiting.question;
            let apps: Vec<Value> = apps.iter().map(|app| json!({"id": app.id, "name": app.name, "source": app.source, "can_open": app.can_open})).collect();
            json!({"number": waiting.number, "browser": browser, "scheme": scheme, "token": waiting.press, "apps": apps, "kept": is_kept})
        });
        // The last asking that still waits.
        let check = state.checking.keys().max();
        Some(json!({"parameters": {"question": question, "check": check}, "continues": true}))
    }
}

impl Card for Desk {
    async fn ask(&self, question: Question, press: String) -> Option<Reply> {
        let (number, answered) = self.add(question, press)?;
        let _withdraw = Withdraw { desk: self, number: Some(number), check: None };
        answered.await.ok().flatten()
    }

    async fn is_unlocked(&self) -> bool {
        let (check, answered) = {
            let mut state = self.held();
            if state.follower == 0 {
                return false;
            }
            state.checks = state.checks.wrapping_add(1);
            let check = state.checks;
            let (answer, answered) = oneshot::channel();
            state.checking.insert(check, answer);
            (check, answered)
        };
        let _withdraw = Withdraw { desk: self, number: None, check: Some(check) };
        self.tell();
        answered.await.unwrap_or(false)
    }
}

/// The socket in the runtime folder, and whoever calls on it. Without it no app's link is opened.
pub fn listen_in(folder: &std::path::Path, desk: Arc<Desk>) {
    let socket = folder.join(SOCKET);
    if let Some(parent) = socket.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    // What is there is of an earlier run.
    let _ = std::fs::remove_file(&socket);
    match UnixListener::bind(&socket) {
        Ok(listener) => drop(tokio::spawn(listen(listener, desk))),
        Err(error) => say(format_args!("the desktop cannot ask about apps' links: {error}")),
    }
}

async fn listen(listener: UnixListener, desk: Arc<Desk>) {
    let places = Arc::new(Semaphore::new(CONNECTIONS));
    let mut refused = 0_u64;
    loop {
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            // The caller went, or the system is short of something for a moment.
            Err(error) if error.raw_os_error().is_some() => {
                tokio::time::sleep(PAUSE).await;
                continue;
            }
            Err(error) => return say(format_args!("the desktop cannot ask about apps' links any more: {error}")),
        };
        // Before anything of the caller's is read.
        let caller = rouge_peer::caller(stream.as_fd());
        if !is_let_in(&caller) {
            // The first, then one in a hundred, as our other services say it.
            if refused.is_multiple_of(100) {
                let who = caller.map_or_else(|refused| refused.to_string(), |caller| format!("caller refused: {}, uid {}", caller.class(), caller.uid()));
                say(format_args!("{who} ({refused} before)"));
            }
            refused = refused.saturating_add(1);
            let _ = stream.try_write(&[refusal(Refusal::NotAllowed), vec![0]].concat());
            continue;
        }
        let Ok(place) = places.clone().try_acquire_owned() else { continue };
        let desk = desk.clone();
        tokio::spawn(async move {
            serve(&stream, &desk).await;
            drop(place);
        });
    }
}

/// The person's own programs outside a sandbox.
#[cfg(not(feature = "any-caller"))]
fn is_let_in(caller: &Result<rouge_peer::Caller, rouge_peer::Refused>) -> bool {
    caller.as_ref().is_ok_and(|caller| caller.is_user_unsandboxed() && caller.uid() == rustix::process::getuid().as_raw())
}

/// For checks on machines whose programs are in no login session. The system's build is without it.
#[cfg(feature = "any-caller")]
fn is_let_in(_: &Result<rouge_peer::Caller, rouge_peer::Refused>) -> bool {
    true
}

fn refusal(refusal: Refusal) -> Vec<u8> {
    let interface = if refusal == Refusal::MethodNotFound { "org.varlink.service" } else { INTERFACE };
    format!(r#"{{"error":"{interface}.{refusal:?}","parameters":{{}}}}"#).into_bytes()
}

async fn answer(stream: &UnixStream, message: &[u8]) -> bool {
    matches!(timeout(PATIENCE, wire::write(stream, message)).await, Ok(Ok(())))
}

#[derive(Deserialize)]
struct Call {
    method: String,
    #[serde(default)]
    parameters: Parameters,
}

#[derive(Deserialize, Default)]
struct Parameters {
    number: Option<String>,
    app: Option<String>,
    token: Option<String>,
    locked: Option<bool>,
    check: Option<u64>,
}

/// Every call but `Watch`.
fn done(desk: &Desk, method: &str, parameters: Parameters) -> Result<(), Refusal> {
    match method.strip_prefix("com.rougeos.LinkQuestions.") {
        Some("Answer") => match (&parameters.number, &parameters.app) {
            (Some(number), Some(app)) => desk.answer(number, Some(app), parameters.token),
            _ => Err(Refusal::BadRequest),
        },
        Some("Close") => parameters.number.as_deref().ok_or(Refusal::BadRequest).and_then(|number| desk.answer(number, None, None)),
        Some("Screen") => parameters.locked.map(|is_locked| desk.screen(is_locked, parameters.check)).ok_or(Refusal::BadRequest),
        _ => Err(Refusal::MethodNotFound),
    }
}

async fn serve(stream: &UnixStream, desk: &Desk) {
    let Ok(Ok(call)) = timeout(PATIENCE, wire::read(stream, LONGEST_CALL)).await else { return };
    let Ok(Call { method, parameters }) = serde_json::from_slice::<Call>(&call) else {
        answer(stream, &refusal(Refusal::BadRequest)).await;
        return;
    };
    if method == "com.rougeos.LinkQuestions.Watch" {
        return follow(stream, desk).await;
    }
    let done = done(desk, &method, parameters);
    let message = match done {
        Ok(()) => br#"{"parameters":{}}"#.to_vec(),
        Err(why) => refusal(why),
    };
    answer(stream, &message).await;
}

/// Tells the question that is shown, at once and at each change, until the caller goes or another follows.
async fn follow(stream: &UnixStream, desk: &Desk) {
    let (follower, mut changes) = desk.follow();
    let mut over = pin!(wire::is_over(stream));
    let mut said = Vec::new();
    while let Some(told) = desk.told(follower) {
        let message = told.to_string().into_bytes();
        if message != said && !answer(stream, &message).await {
            break;
        }
        said = message;
        let mut changed = pin!(changes.changed());
        let is_over = poll_fn(|context| {
            if Pin::new(&mut over).poll(context).is_ready() {
                return Poll::Ready(true);
            }
            changed.as_mut().poll(context).map(|changed| changed.is_err())
        });
        if is_over.await {
            break;
        }
    }
    desk.left(follower);
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::pin::pin;
    use std::task::Poll;

    use super::*;
    use crate::links::app::Named;

    /// What a follower is told: the same words that the desktop's check reads (test/link-question.json).
    const EXAMPLE: &str = include_str!("../../test/link-question.json");

    fn question() -> Question {
        let named = |id: &str, name: Option<&str>, can_open| Named { id: id.into(), name: name.map(String::from), source: "flathub".into(), can_open };
        Question { browser: "org.example.Browser".into(), scheme: "example".into(), apps: vec![named("org.example.Chat", Some("Chat"), true), named("org.example.Other", None, false)], is_kept: true }
    }

    fn desk() -> (Desk, u64) {
        let desk = Desk { run: 0xabc, ..Desk::default() };
        let (follower, _) = desk.follow();
        (desk, follower)
    }

    /// One turn of a future: what it has, if it has ended.
    async fn turn<F: Future>(future: std::pin::Pin<&mut F>) -> Option<F::Output> {
        let mut future = Some(future);
        poll_fn(|context| Poll::Ready(match future.take().expect("once").poll(context) {
            Poll::Ready(value) => Some(value),
            Poll::Pending => None,
        }))
        .await
    }

    fn run(test: impl Future<Output = ()>) {
        tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime").block_on(test);
    }

    fn shown(desk: &Desk, follower: u64) -> Option<String> {
        desk.told(follower)?["parameters"]["question"]["number"].as_str().map(String::from)
    }

    #[test]
    fn what_a_follower_is_told_and_what_it_calls() {
        run(async {
            let example: Value = serde_json::from_str(EXAMPLE).expect("JSON");
            let (desk, follower) = desk();
            assert_eq!(desk.told(follower), Some(json!({"parameters": {"question": null, "check": null}, "continues": true})));
            let (mut first, mut second) = (pin!(desk.ask(question(), "press-token".into())), pin!(desk.ask(question(), "press-token".into())));
            assert!(turn(first.as_mut()).await.is_none() && turn(second.as_mut()).await.is_none());
            assert_eq!(desk.told(follower), Some(example["told"].clone()));
            let mut screen = pin!(desk.is_unlocked());
            assert!(turn(screen.as_mut()).await.is_none());
            // The calls of the example, as the desktop's check makes them.
            for call in example["calls"].as_array().expect("the calls") {
                let Call { method, parameters } = serde_json::from_value(call.clone()).expect("a call");
                assert_eq!(done(&desk, &method, parameters), Ok(()), "{call}");
            }
            assert_eq!(turn(first.as_mut()).await, Some(Some(Reply { index: 0, token: Some("answer-token".into()) })));
            assert_eq!(turn(second.as_mut()).await, Some(None));
            assert_eq!(turn(screen.as_mut()).await, Some(true));
        });
    }

    #[test]
    fn an_answer_is_for_the_question_that_is_shown_and_for_an_app_of_its_list() {
        run(async {
            let (desk, follower) = desk();
            let (mut first, mut second) = (pin!(desk.ask(question(), "a".into())), pin!(desk.ask(question(), "b".into())));
            assert!(turn(first.as_mut()).await.is_none() && turn(second.as_mut()).await.is_none());
            let number = shown(&desk, follower).expect("the first");
            let waiting = desk.held().waiting[1].number.clone();
            assert_ne!(number, waiting);
            assert_eq!(desk.answer(&waiting, Some("org.example.Chat"), None), Err(Refusal::Gone), "a second question waits");
            assert_eq!(desk.answer("weblink-0-1", Some("org.example.Chat"), None), Err(Refusal::Gone), "a number of an earlier run");
            for not in ["org.example.Other", "org.example.Stranger", ""] {
                assert_eq!(desk.answer(&number, Some(not), None), Err(Refusal::BadRequest), "{not}");
            }
            assert_eq!(desk.answer(&number, Some("org.example.Chat"), Some("t".into())), Ok(()));
            assert_eq!(turn(first.as_mut()).await, Some(Some(Reply { index: 0, token: Some("t".into()) })));
            assert_eq!(shown(&desk, follower), Some(waiting.clone()), "then the second");
            assert_eq!(desk.answer(&number, Some("org.example.Chat"), None), Err(Refusal::Gone), "the first one's answer is not for it");
            assert!(turn(second.as_mut()).await.is_none());
            assert_eq!(desk.answer(&waiting, None, None), Ok(()));
            assert_eq!(turn(second.as_mut()).await, Some(None), "a no");
            assert_eq!(desk.answer(&waiting, Some("org.example.Chat"), None), Err(Refusal::Gone), "once");
        });
    }

    #[test]
    fn a_token_that_is_none_is_left_out() {
        run(async {
            for bad in [String::new(), "t".repeat(257), "a\0b".into()] {
                let (desk, follower) = desk();
                let mut ask = pin!(desk.ask(question(), "a".into()));
                assert!(turn(ask.as_mut()).await.is_none());
                let number = shown(&desk, follower).expect("shown");
                desk.answer(&number, Some("org.example.Chat"), Some(bad.clone())).expect("taken");
                assert_eq!(turn(ask.as_mut()).await, Some(Some(Reply { index: 0, token: None })), "{bad:?}");
            }
        });
    }

    #[test]
    fn a_request_that_ends_takes_its_question_away() {
        run(async {
            let (desk, follower) = desk();
            let mut first = Box::pin(desk.ask(question(), "a".into()));
            assert!(turn(first.as_mut()).await.is_none());
            let number = shown(&desk, follower).expect("shown");
            let mut second = pin!(desk.ask(question(), "b".into()));
            assert!(turn(second.as_mut()).await.is_none());
            drop(first);
            assert_ne!(shown(&desk, follower).expect("the second"), number);
            assert_eq!(desk.answer(&number, Some("org.example.Chat"), None), Err(Refusal::Gone));
        });
    }

    #[test]
    fn with_nobody_to_ask_there_is_no_answer() {
        run(async {
            let nobody = Desk::default();
            assert_eq!(nobody.ask(question(), "a".into()).await, None);
            assert!(!nobody.is_unlocked().await);
            // A follower that goes, and one that another takes the place of.
            let (desk, follower) = desk();
            let mut ask = pin!(desk.ask(question(), "a".into()));
            assert!(turn(ask.as_mut()).await.is_none());
            let (second, _) = desk.follow();
            assert!(desk.told(follower).is_none(), "the one before is told no more");
            desk.left(follower);
            assert!(turn(ask.as_mut()).await.is_none(), "and its going ends nothing");
            desk.left(second);
            assert_eq!(turn(ask.as_mut()).await, Some(None));
        });
    }

    #[test]
    fn a_lock_ends_every_question_and_none_is_asked_behind_it() {
        run(async {
            let (desk, follower) = desk();
            let (mut first, mut second) = (pin!(desk.ask(question(), "a".into())), pin!(desk.ask(question(), "b".into())));
            assert!(turn(first.as_mut()).await.is_none() && turn(second.as_mut()).await.is_none());
            desk.screen(false, None);
            assert!(turn(first.as_mut()).await.is_none());
            desk.screen(true, None);
            assert_eq!((turn(first.as_mut()).await, turn(second.as_mut()).await), (Some(None), Some(None)));
            assert!(shown(&desk, follower).is_none());
            assert_eq!(desk.ask(question(), "c".into()).await, None);
        });
    }

    #[test]
    fn the_screen_is_unlocked_only_where_the_desktop_says_so_to_this_asking() {
        run(async {
            let (desk, follower) = desk();
            let check = |desk: &Desk| desk.told(follower).expect("following")["parameters"]["check"].as_u64();
            // What it said before is no answer.
            desk.screen(false, None);
            let mut asked = pin!(desk.is_unlocked());
            assert!(turn(asked.as_mut()).await.is_none());
            let number = check(&desk).expect("asked");
            desk.screen(false, Some(number.wrapping_sub(1)));
            assert!(turn(asked.as_mut()).await.is_none(), "an answer to an earlier one");
            desk.screen(false, Some(number));
            assert_eq!(turn(asked.as_mut()).await, Some(true));
            assert_eq!(check(&desk), None);
            let mut asked = pin!(desk.is_unlocked());
            assert!(turn(asked.as_mut()).await.is_none());
            desk.screen(true, check(&desk));
            assert_eq!(turn(asked.as_mut()).await, Some(false));
            // One that is given up is not asked any more.
            let mut asked = Box::pin(desk.is_unlocked());
            assert!(turn(asked.as_mut()).await.is_none());
            drop(asked);
            assert_eq!(check(&desk), None);
            let mut asked = pin!(desk.is_unlocked());
            assert!(turn(asked.as_mut()).await.is_none());
            desk.left(follower);
            assert_eq!(turn(asked.as_mut()).await, Some(false), "the desktop went");
            // A lock is a no to every asking that waits, also where it names none of them.
            let (second, _) = desk.follow();
            let (mut one, mut two) = (pin!(desk.is_unlocked()), pin!(desk.is_unlocked()));
            assert!(turn(one.as_mut()).await.is_none() && turn(two.as_mut()).await.is_none());
            desk.screen(true, None);
            assert_eq!((turn(one.as_mut()).await, turn(two.as_mut()).await), (Some(false), Some(false)));
            desk.left(second);
        });
    }

    /// One call on a socket of the program's, and its first answer.
    #[cfg(feature = "any-caller")]
    async fn call(socket: &std::path::Path, message: &str) -> (UnixStream, Value) {
        let stream = UnixStream::connect(socket).await.expect("the socket");
        wire::write(&stream, message.as_bytes()).await.expect("written");
        let answer = wire::read(&stream, 65536).await.expect("an answer");
        (stream, serde_json::from_slice(&answer).expect("JSON"))
    }

    #[test]
    #[cfg(feature = "any-caller")]
    fn the_calls_on_the_socket() {
        run(async {
            let folder = std::env::temp_dir().join(format!("rouge-portal-desk-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&folder);
            let desk = Arc::new(Desk::default());
            listen_in(&folder, desk.clone());
            let socket = folder.join(SOCKET);
            let (watching, told) = call(&socket, r#"{"method":"com.rougeos.LinkQuestions.Watch","more":true}"#).await;
            assert_eq!(told["parameters"]["question"], Value::Null);
            let asking = tokio::spawn({
                let desk = desk.clone();
                async move { desk.ask(question(), "press-token".into()).await }
            });
            let told: Value = serde_json::from_slice(&wire::read(&watching, 65536).await.expect("told")).expect("JSON");
            let number = told["parameters"]["question"]["number"].as_str().expect("a number").to_owned();
            let error = |answer: &Value| answer["error"].as_str().unwrap_or_default().to_owned();
            for (message, expected) in [
                (r#"{"method":"com.rougeos.LinkQuestions.Answer","parameters":{"number":"weblink-0-9","app":"org.example.Chat"}}"#.to_owned(), "com.rougeos.LinkQuestions.Gone"),
                (format!(r#"{{"method":"com.rougeos.LinkQuestions.Answer","parameters":{{"number":"{number}"}}}}"#), "com.rougeos.LinkQuestions.BadRequest"),
                (r#"{"method":"com.rougeos.LinkQuestions.Close"}"#.to_owned(), "com.rougeos.LinkQuestions.BadRequest"),
                (r#"{"method":"com.rougeos.LinkQuestions.Screen"}"#.to_owned(), "com.rougeos.LinkQuestions.BadRequest"),
                (r#"{"method":"com.rougeos.LinkQuestions.Give"}"#.to_owned(), "org.varlink.service.MethodNotFound"),
                ("no".to_owned(), "com.rougeos.LinkQuestions.BadRequest"),
            ] {
                assert_eq!(error(&call(&socket, &message).await.1), expected, "{message}");
            }
            let answered = format!(r#"{{"method":"com.rougeos.LinkQuestions.Answer","parameters":{{"number":"{number}","app":"org.example.Chat","token":"t"}}}}"#);
            assert_eq!(call(&socket, &answered).await.1, json!({"parameters": {}}));
            assert_eq!(asking.await.expect("ended"), Some(Reply { index: 0, token: Some("t".into()) }));
            drop(watching);
            std::fs::remove_dir_all(folder).expect("removed");
        });
    }
}
