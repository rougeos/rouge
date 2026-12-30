//! The desktop's question for an administrator's password (D422; spec 26 section
//! 18.4). A service that needs a yes asks here; the compositor in front puts the
//! question and takes the password; it is checked here, and the asker hears yes or
//! no. An asker gets no right by it: it holds its own back until the yes.
//! com.rougeos.Question.varlink is what an asker says and hears,
//! question-examples.jsonl has every line of both sides.
//!
//! - **One question on the whole computer,** and none beside a change between two
//!   people (between.rs): both stand in one state, under one lock. A change that
//!   begins ends the question.
//! - **An administrator's question ends one that asks whether it is them** (an
//!   app's, reauth.rs): the desktop hears `ended` for that one before the new
//!   `ask`, its caller hears no, and a password on its way counts for neither.
//!   Every other second question is `busy`. A yes on its way to its asker is the
//!   one exception: that question does not give way, and the other waits for it.
//! - **It belongs to the connection that it was put on,** the check's, of a
//!   compositor that has said `people` with version 2 or later. A lower one is
//!   asked nothing, and the asker hears `screen`.
//! - **The asker's thread owns it:** it says `ask` and `ended`, and looks at what
//!   nobody tells it: whether the asker is there, who is in front, a lock. The
//!   connection's thread notes what the compositor says and checks the password.
//!   A lock while a question waits is the compositor's to say (`decline`,
//!   `locked`): the service looks at it before `ask` and at `confirm`, and a
//!   screen that is unlocked again wants the password as before.
//!   Only a change says `ended` for it, before any word of its own.
//! - **The limits and a sleep** hold at every use of the question (`Standing::now`),
//!   whichever thread comes first.
//! - **The yes is made at `confirm`,** once, within 2 s of a right password, after
//!   one more look at all of that and at whether that account is an administrator.
//! - A question that only waits holds up no stop of the service. From a password's
//!   bytes on until their answer, and from a right one until the yes is handed
//!   over, a stop waits (own.rs, `Requests`).
//! - No name that people see stands in a log: a person's, a network's, a device's.
//!   The service's own record of a check has the sign-in name, as at the lock.
//! - A password stands nowhere.

use crate::between::{self, Out, Sessions, State};
use crate::check::{self, Answer};
use crate::own::{self, UnderWay};
use crate::record::{Record, Res};
use crate::tries::{self, Tries};
use crate::turns::hung_up;
use crate::util;
use rouge_peer::screen::{Moment, Written, SEATS, SESSIONS};
use rouge_peer::{Kind, ReadError, Slots};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

const SOCKET: &str = "/run/rouge/accounts-question";
/// The group that may connect (own/rouge-question.conf).
const GROUP: &std::ffi::CStr = c"rouge-question";
/// The version of `people` from which on a compositor can be asked.
pub const VERSION: u64 = 2;
/// Connections of one asker, and of all together.
const PER_ASKER: usize = 4;
const TOTAL: usize = 12;
const MESSAGE_MAX: usize = 4096;
const TIME: Duration = Duration::from_secs(5);
/// How often the question looks at what nobody tells it.
const LOOK: Duration = Duration::from_millis(100);
/// The longest a reply waits for its asker to take it: `ended` comes after it.
const TOLD: Duration = Duration::from_secs(1);

const fn seconds(n: u64) -> Duration {
    Duration::from_secs(n)
}
/// `ask` to `asked`.
const SHOWN: Duration = seconds(2);
/// `asked`, or the last wrong password, to the next one.
const TRY: Duration = seconds(120);
/// `asked` to the end.
const ALL: Duration = seconds(600);
/// `right` to `confirm`.
const CONFIRM: Duration = seconds(2);
/// The end of a question to the next one for the same person; and after this many
/// in a row that they said no to, or that ran out of time or were taken back once
/// they were shown.
const PAUSE: Duration = seconds(5);
const NOES: u32 = 3;
const LONG_PAUSE: Duration = seconds(60);
/// A pause that has been over this long is forgotten, with its count.
const FORGOTTEN: Duration = seconds(3600);

/// The most people, and administrators, that a question names, and the most
/// characters of a name.
const NAMED: usize = 10;
const NAME_MAX: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    Restart,
    ShutDown,
    ForgetNetwork,
    ForgetDevice,
    /// Files shows them their own app data (D534).
    AppData,
    // Whether it is them (D475): their own password, asked for by an app through
    // polkit (reauth.rs). No service on the socket asks for these.
    Reauthenticate,
    Unlock,
    CommandLine,
    SshAgent,
}

/// Who may ask what: a unit and its user, both (os/files/services/users).
/// `app_data` is this service's own, without the socket. Root is none of them.
const ASKERS: [(&str, u32, &[What]); 3] = [
    ("rouge-leave.service", 854, &[What::Restart, What::ShutDown]),
    ("rouge-network.service", 857, &[What::ForgetNetwork]),
    ("rouge-bluetooth.service", 861, &[What::ForgetDevice]),
];

/// How sure the computer is of the name of the app that asks whether it is them.
/// (`catalogue`, the source's signed list, is not looked at yet: so no more is said
/// than that it is the app's own name. The desktop's lines have it already.)
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sure {
    /// The name is the one in the source's signed catalogue. Not said yet.
    #[allow(dead_code)]
    Catalogue,
    /// The app's id is Flatpak's word; a name is what the app calls itself.
    AppSays,
    /// A program outside a sandbox, which nothing names.
    NotKnown,
}

/// The app that asks, as the system knows it: never a word of the caller's.
#[derive(Clone, Debug, PartialEq)]
pub struct App {
    /// Empty for one that nothing names.
    pub id: String,
    pub sure: Sure,
}

fn may_ask(kind: &Kind, uid: u32) -> &'static [What] {
    let Kind::System { unit } = kind else { return &[] };
    ASKERS.iter().find(|(its, user, _)| its == unit && *user == uid).map_or(&[], |(.., what)| what)
}

/// What an asker wants to have asked.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    pub what: What,
    /// The person who called the asker: they have to be in front.
    pub uid: u32,
    /// Restart and shut down: who else is signed in. Forget: who saved it.
    pub people: Option<Vec<u32>>,
    /// The network's or the device's name.
    pub thing: Option<String>,
    /// Whether it is them: who asks. No call on the socket carries it.
    #[serde(skip)]
    pub app: Option<App>,
}

impl Ask {
    /// None: it is not a whole call.
    fn of(message: &[u8]) -> Option<Ask> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Call {
            method: String,
            parameters: Ask,
        }
        let Call { method, parameters: mut ask } = serde_json::from_slice(message).ok()?;
        ask.thing = ask.thing.map(|t| rouge_peer::clean(&t, NAME_MAX));
        let is_fit = match ask.what {
            What::Restart | What::ShutDown => ask.thing.is_none(),
            What::ForgetNetwork | What::ForgetDevice => ask.thing.as_ref().is_some_and(|t| !t.is_empty()),
            What::AppData => ask.thing.is_none() && ask.people.as_ref().is_none_or(Vec::is_empty),
            What::Reauthenticate | What::Unlock | What::CommandLine | What::SshAgent => false,
        };
        (method == "com.rougeos.Question.Ask" && is_fit).then_some(ask)
    }
}

/// How a question ended.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    Answered,
    Declined,
    Withdrawn,
    Locked,
    Sleep,
    Behind,
    Time,
    NotShown,
    Failed,
}

/// An account: its user ID and its sign-in name.
pub type Who = (u32, String);

/// What the asker hears.
#[derive(Debug, PartialEq)]
pub enum Reply {
    /// With the administrator who said it, for this service alone.
    Yes(Who),
    /// It was shown, and ended without a yes.
    Declined(How),
    /// It was never shown: busy, screen, no_administrator or failed.
    NotAsked(&'static str),
    NotAllowed,
    BadRequest,
}

impl Reply {
    fn message(&self) -> String {
        let error = |name: &str, parameters: Value| json!({"error": format!("com.rougeos.Question.{name}"), "parameters": parameters});
        match self {
            Reply::Yes(_) => json!({"parameters": {}}),
            Reply::Declined(how) => error("Declined", json!({"how": how})),
            Reply::NotAsked(reason) => error("NotAsked", json!({"reason": reason})),
            Reply::NotAllowed => error("NotAllowed", json!({})),
            Reply::BadRequest => error("BadRequest", json!({})),
        }
        .to_string()
    }
}

const SCREEN: &str = "screen";
const FAILED: &str = "failed";

// --- what stands --------------------------------------------------------------------

/// How far the question is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Sent,
    Shown,
    /// The password of the administrator at this place was right.
    Right(usize),
    /// And the compositor wants the yes.
    Confirmed(usize),
    Over(How),
}

/// What the desktop hears of a question, from whichever thread. `is_up` is held while
/// a line is written: `ended` is said once, and only after `ask`.
struct Voice {
    number: u64,
    out: Arc<Out>,
    /// It has heard `ask`, and not `ended`.
    is_up: Mutex<bool>,
    /// Set once another question has taken its place: how it ended, and whether it
    /// was shown.
    displaced: OnceLock<(How, bool)>,
}

impl Voice {
    /// `ask`, but for one that is over before it: of that the desktop hears nothing.
    fn asks(&self, sessions: &Sessions, line: &str) {
        let mut is_up = self.is_up.lock().unwrap_or_else(|e| e.into_inner());
        *is_up = standing(&mut sessions.state(), self.number, &self.out).is_some();
        if *is_up {
            // One that is not taken ends the connection, which the next look sees.
            self.out.say(line);
        }
    }

    fn ended(&self, how: How) {
        let mut is_up = self.is_up.lock().unwrap_or_else(|e| e.into_inner());
        if std::mem::take(&mut *is_up) {
            self.out.say(&json!({"say": "ended", "question": self.number, "how": how}).to_string());
        }
    }
}

/// The question that stands.
struct Standing {
    voice: Arc<Voice>,
    /// Before the first look at who is in front.
    begun: Moment,
    world: Arc<dyn World>,
    /// The administrators it names, in the order of the line.
    by: Vec<Who>,
    /// Is the person in front one, so that it is their own password?
    is_own: bool,
    /// Whether it asks if it is them: then no right of theirs is looked at.
    is_them: bool,
    /// Whose count the wrong tries go on: the account's name for its own password,
    /// and else the ID of the account that asks.
    counted: String,
    stage: Stage,
    /// Since when it is at this stage, or since the last wrong password.
    since: Duration,
    /// Since when it is shown.
    shown: Option<Duration>,
    /// A password for it is being checked.
    is_checked: bool,
    /// From a right password on a stop of the service waits.
    _holds: Option<UnderWay<'static>>,
}

impl Standing {
    /// The question as it is now: over, once a limit has passed, the computer has slept,
    /// or its connection is gone or has not its place any more.
    /// `is_deaf`: its connection's thread is checking a password, and reads no line.
    fn now(&mut self, is_connected: bool, is_deaf: bool) -> Stage {
        let moment = self.world.moment();
        let now = moment.since_start;
        let has_passed = |since: Duration, limit| now >= since + limit;
        let how = match self.stage {
            Stage::Over(_) => return self.stage,
            _ if !is_connected || self.voice.out.gone() => Some(How::Failed),
            _ if moment.has_slept_since(&self.begun) => Some(How::Sleep),
            Stage::Sent => (!is_deaf && has_passed(self.since, SHOWN)).then_some(How::NotShown),
            // A password that came in time is in time, however long its check takes.
            Stage::Shown => (!self.is_checked && has_passed(self.since, TRY)).then_some(How::Time),
            Stage::Right(_) => has_passed(self.since, CONFIRM).then_some(How::Time),
            Stage::Confirmed(_) => None,
        };
        let how = how.or_else(|| self.shown.is_some_and(|since| has_passed(since, ALL)).then_some(How::Time));
        self.stage = how.map_or(self.stage, Stage::Over);
        self.stage
    }

    fn goes_to(&mut self, stage: Stage) {
        (self.stage, self.since) = (stage, self.world.moment().since_start);
    }
}

/// When a person may be asked again.
#[derive(Default)]
struct Pause {
    until: Duration,
    noes: u32,
}

/// Whose pause it is: a person's for the administrator's questions, and one for
/// each of their apps that asks whether it is them, so that an app cannot hold up a
/// restart.
type Turn = (u32, Option<String>);

/// The one question, and the pauses after those before it. In memory alone.
#[derive(Default)]
pub struct Asked {
    standing: Option<Standing>,
    pauses: HashMap<Turn, Pause>,
    /// The connection whose thread is checking a password.
    checking: Option<Arc<Out>>,
}

impl Asked {
    fn must_wait(&mut self, turn: &Turn, now: Duration) -> bool {
        let Some(pause) = self.pauses.get_mut(turn) else { return false };
        if now >= pause.until && pause.noes >= NOES {
            pause.noes = 0;
        }
        now < pause.until
    }

    /// The question of `voice`, unless another has its place.
    fn of(&self, voice: &Arc<Voice>) -> Option<&Standing> {
        self.standing.as_ref().filter(|q| Arc::ptr_eq(&q.voice, voice))
    }

    fn was_shown(&self, voice: &Arc<Voice>) -> bool {
        self.of(voice).map_or_else(|| voice.displaced.get().is_some_and(|d| d.1), |q| q.shown.is_some())
    }

    /// How far the question of `voice` is.
    fn stage_of(&self, voice: &Arc<Voice>) -> Stage {
        self.of(voice).map_or_else(|| Stage::Over(voice.displaced.get().map_or(How::Failed, |d| d.0)), |q| q.stage)
    }

    /// The question of `voice` and `turn` is over, and another may be asked once its
    /// pause is.
    fn is_over(&mut self, voice: &Arc<Voice>, turn: Turn, how: How, now: Duration) {
        let was_shown = self.was_shown(voice);
        if self.of(voice).is_some() {
            self.standing = None;
        }
        if how == How::Answered {
            self.pauses.remove(&turn);
            return;
        }
        self.pauses.retain(|_, p| now < p.until + FORGOTTEN);
        let pause = self.pauses.entry(turn).or_default();
        pause.noes += u32::from(how == How::Declined || was_shown && matches!(how, How::Withdrawn | How::Time));
        pause.until = now + if pause.noes >= NOES { LONG_PAUSE } else { PAUSE };
    }
}

/// The question `number`, where it stands on the connection `out`.
fn standing<'a>(state: &'a mut State, number: u64, out: &Arc<Out>) -> Option<&'a mut Standing> {
    let is_connected = state.is_connected(out);
    let is_deaf = state.asked.checking.as_ref().is_some_and(|c| Arc::ptr_eq(c, out));
    let q = state.asked.standing.as_mut().filter(|q| q.voice.number == number && Arc::ptr_eq(&q.voice.out, out))?;
    (!matches!(q.now(is_connected, is_deaf), Stage::Over(_))).then_some(q)
}

/// Whether a yes is on its way to its asker (`Over(Answered)`): how it ends is not
/// known until the asker has taken it.
fn is_on_its_way(state: &State) -> bool {
    state.asked.standing.as_ref().is_some_and(|q| q.stage == Stage::Over(How::Answered))
}

/// Waits for such a yes, as long as its asker may take (polkit: `TIME`).
fn after_the_yes<'a>(state: MutexGuard<'a, State>, news: &Condvar) -> MutexGuard<'a, State> {
    news.wait_timeout_while(state, TIME, |s| is_on_its_way(s)).unwrap_or_else(|e| e.into_inner()).0
}

/// A change between two people has its place: a standing question is over, and the
/// desktop hears that here, before anything of the change. The asker's thread can be
/// busy for longer than a change should wait. (A yes on its way is waited for, and
/// the question's own thread says how it ended.)
pub fn gives_way(state: MutexGuard<'_, State>, news: &Condvar) {
    let mut state = after_the_yes(state, news);
    if is_on_its_way(&state) {
        return;
    }
    let Some(q) = &mut state.asked.standing else { return };
    let how = if let Stage::Over(how) = q.stage { how } else { How::Behind };
    q.stage = Stage::Over(how);
    let voice = q.voice.clone();
    drop(state);
    news.notify_all();
    voice.ended(how);
}

// --- what the compositor says -------------------------------------------------------

/// A word of the compositor's about the question. No answer comes to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Word {
    Asked,
    Confirm,
    Decline(How),
}

impl Word {
    /// With the question's number.
    pub fn of(line: &Value) -> Option<(u64, Word)> {
        let word = match (line["op"].as_str()?, line["why"].as_str()) {
            ("asked", _) => Word::Asked,
            ("confirm", _) => Word::Confirm,
            ("decline", Some("person")) => Word::Decline(How::Declined),
            ("decline", Some("locked")) => Word::Decline(How::Locked),
            ("decline", Some("cannot")) => Word::Decline(How::NotShown),
            _ => return None,
        };
        Some((line["question"].as_u64()?, word))
    }
}

/// One that comes late, or does not fit, is dropped.
pub fn heard(sessions: &Sessions, out: &Arc<Out>, number: u64, word: Word) {
    let mut state = sessions.state();
    let Some(q) = standing(&mut state, number, out) else { return };
    match (word, q.stage) {
        (Word::Asked, Stage::Sent) => {
            q.goes_to(Stage::Shown);
            q.shown = Some(q.since);
        }
        (Word::Confirm, Stage::Right(place)) => q.stage = Stage::Confirmed(place),
        (Word::Decline(how), _) => q.stage = Stage::Over(how),
        _ => return,
    }
    sessions.news.notify_all();
}

/// The password `secret` for the question `number`, of the administrator at `place`
/// in its list: the line of the answer. None: what came was no text. The caller has
/// read the bytes, and wipes them.
pub fn approve(sessions: &Sessions, out: &Arc<Out>, (number, place): (u64, u64), caller: &UnixStream, secret: Option<&[u8]>) -> String {
    let answer = checked(sessions, out, (number, place), caller, secret);
    let mut line = answer.said();
    line["question"] = json!(number);
    line.to_string()
}

fn checked(sessions: &Sessions, out: &Arc<Out>, (number, place): (u64, u64), caller: &UnixStream, secret: Option<&[u8]>) -> Answer {
    const OVER: Answer = Answer::Unavailable("over");
    const REQUEST: Answer = Answer::Unavailable("request");
    let place = usize::try_from(place).unwrap_or(usize::MAX);
    let (world, by, is_own, is_them, counted) = {
        let mut state = sessions.state();
        let Some(q) = standing(&mut state, number, out) else { return OVER };
        // Only one that is shown takes a password.
        let Some(by) = q.by.get(place).filter(|_| q.stage == Stage::Shown) else { return REQUEST };
        q.is_checked = secret.is_some();
        let it = (q.world.clone(), by.clone(), q.is_own, q.is_them, q.counted.clone());
        state.asked.checking = secret.is_some().then(|| out.clone());
        it
    };
    let Some(secret) = secret else { return REQUEST };
    // The count is not told what was typed: it lets a text of a recovery key's form
    // through a wait, and does not count it. Here that is a wrong password.
    let answer = check::counted(world.tries(is_own), &counted, caller, b"", Instant::now() + tries::WAIT, |_, caller, _| {
        if tries::is_recovery_key(secret) {
            Answer::Wrong(0)
        } else if is_them {
            world.check_own(&by, caller, secret)
        } else {
            world.check(&by, caller, secret)
        }
    });
    let mut state = sessions.state();
    state.asked.checking = None;
    // One that took this one's place meanwhile could not be answered until now.
    if let Some(q) = state.asked.standing.as_mut().filter(|q| q.stage == Stage::Sent && Arc::ptr_eq(&q.voice.out, out)) {
        q.since = q.world.moment().since_start;
    }
    let Some(q) = standing(&mut state, number, out) else { return OVER };
    q.is_checked = false;
    match answer {
        Answer::Right => {
            q._holds = Some(own::under_way());
            q.goes_to(Stage::Right(place));
        }
        Answer::Wrong(_) => q.since = q.world.moment().since_start,
        Answer::Unavailable("not_allowed") => return Answer::Unavailable("not_administrator"),
        Answer::Unavailable("memory" | "account" | "image" | "repair") | Answer::Early(_) | Answer::Busy => {}
        Answer::Unavailable(_) => return Answer::Unavailable("error"),
    }
    answer
}

// --- the question -------------------------------------------------------------------

/// What a question asks of the system and of the accounts.
pub trait World: Send + Sync {
    fn moment(&self) -> Moment;
    /// The session in front, and its user.
    fn front(&self) -> Option<(String, u32)>;
    fn is_locked(&self, session: &str) -> Option<bool>;
    /// The folders of the login service's files for each seat and each session.
    fn folders(&self) -> (PathBuf, PathBuf);
    fn accounts(&self) -> Res<Vec<Record>>;
    fn is_administrator(&self, who: &Who) -> bool;
    /// The lock's check for an administrator's password: `not_allowed` where they are
    /// none, before it or after it.
    fn check(&self, by: &Who, caller: &UnixStream, secret: &[u8]) -> Answer;
    /// The lock's check of a person's own password.
    fn check_own(&self, by: &Who, caller: &UnixStream, secret: &[u8]) -> Answer;
    /// The counts of one's own lock, or those of the accounts that ask.
    fn tries(&self, is_own: bool) -> &Tries;
}

pub struct Computer;

impl World for Computer {
    fn moment(&self) -> Moment {
        Moment::now()
    }
    fn front(&self) -> Option<(String, u32)> {
        rouge_peer::session::in_front("seat0")
    }
    fn is_locked(&self, session: &str) -> Option<bool> {
        // Its file does not say it.
        let o = util::run("loginctl", &["show-session", session, "-p", "LockedHint", "--value"], &[], seconds(2)).ok()?;
        match o.stdout.trim() {
            "yes" => Some(true),
            "no" => Some(false),
            _ => None,
        }
    }
    fn folders(&self) -> (PathBuf, PathBuf) {
        (SEATS.into(), SESSIONS.into())
    }
    fn accounts(&self) -> Res<Vec<Record>> {
        own::accounts_to_be()
    }
    fn is_administrator(&self, (uid, name): &Who) -> bool {
        own::is_administrator(*uid, name).unwrap_or(false)
    }
    fn check(&self, by: &Who, caller: &UnixStream, secret: &[u8]) -> Answer {
        own::check_administrator((by.0, &by.1), caller, secret)
    }
    fn check_own(&self, by: &Who, caller: &UnixStream, secret: &[u8]) -> Answer {
        own::check_own(&by.1, caller, secret)
    }
    fn tries(&self, is_own: bool) -> &Tries {
        if is_own { tries::shared() } else { tries::question() }
    }
}

/// A question from `ask` on until its end.
struct Question<'a> {
    sessions: &'a Sessions,
    world: Arc<dyn World>,
    voice: Arc<Voice>,
    what: What,
    session: String,
    uid: u32,
    turn: Turn,
    is_them: bool,
    by: Vec<Who>,
    line: String,
    written: Written,
}

/// Has `ask` put to the person in front, and waits for its end. `is_gone`: whether
/// the asker is. `tell` gives it its reply, before the desktop hears that all is over,
/// and says whether it was there to take it.
pub fn ask(sessions: &Sessions, world: Arc<dyn World>, ask: &Ask, is_gone: &dyn Fn() -> bool, tell: &mut dyn FnMut(Reply) -> bool) {
    match begin(sessions, world, ask, is_gone) {
        Ok(question) => question.run(is_gone, tell),
        Err(reason) => drop(tell(Reply::NotAsked(reason))),
    }
}

/// Whether `session`, `uid`'s, is in front and open. Else how a question ends there.
fn is_there(world: &dyn World, session: &str, uid: u32) -> Result<(), How> {
    if world.front().as_ref().map(|(s, u)| (s.as_str(), *u)) != Some((session, uid)) {
        return Err(How::Behind);
    }
    match world.is_locked(session) {
        Some(false) => Ok(()),
        Some(true) => Err(How::Locked),
        None => Err(How::Failed),
    }
}

/// The same, looked at only where `written` says that it may have changed, or `must_look`.
fn is_still_there(world: &dyn World, written: &Written, session: &str, uid: u32, must_look: bool) -> Result<(), How> {
    let is_written = written.is_written();
    if written.is_lost() {
        return Err(How::Failed);
    }
    if is_written || must_look { is_there(world, session, uid) } else { Ok(()) }
}

/// What the line says of an account. The sign-in name where no other can be shown.
fn named(r: &Record) -> Value {
    let name = rouge_peer::clean(&r.real_name, NAME_MAX);
    json!({"name": if name.is_empty() { &r.user_name } else { &name }, "user": r.user_name})
}

/// An account's ID, as it names its count's file.
fn is_id(id: &str) -> bool {
    id.len() == 36 && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

/// Whether no other question, change or pause stands in the way of one for `turn`.
fn is_free(state: &mut State, turn: &Turn, now: Duration) -> bool {
    // An administrator's question, which `turn` names no app for, takes the place of
    // one that asks whether it is them, unless its yes is on its way.
    let is_taken = state.asked.standing.as_ref().is_some_and(|q| turn.1.is_some() || !q.is_them || q.stage == Stage::Over(How::Answered));
    !(state.is_changing() || is_taken || state.asked.must_wait(turn, now))
}

/// The connection that a question for `uid` can be put on now, by what is known here.
fn where_to_put(state: &mut State, session: &str, turn: &Turn, now: Duration) -> Result<Arc<Out>, &'static str> {
    if !is_free(state, turn, now) {
        return Err("busy");
    }
    state.takes_questions(|s| s.session == session).ok_or(SCREEN)
}

/// The state, for `turn`: an administrator's question waits here for an app's yes
/// that is on its way.
fn state_for<'a>(sessions: &'a Sessions, turn: &Turn) -> MutexGuard<'a, State> {
    let state = sessions.state();
    let is_theirs = turn.1.is_none() && state.asked.standing.as_ref().is_some_and(|q| q.is_them);
    if is_theirs { after_the_yes(state, &sessions.news) } else { state }
}

/// Whether the app `app` of `uid` could be asked about now, by what costs nothing: they
/// are in front, and nothing else is asked or pausing. For a look at anything that
/// costs more (reauth.rs); `begin` looks again.
pub fn could_ask(sessions: &Sessions, world: &dyn World, uid: u32, app: &str) -> bool {
    world.front().is_some_and(|(_, its)| its == uid) && is_free(&mut sessions.state(), &(uid, Some(app.into())), world.moment().since_start)
}

fn begin<'a>(sessions: &'a Sessions, world: Arc<dyn World>, ask: &Ask, is_gone: &dyn Fn() -> bool) -> Result<Question<'a>, &'static str> {
    let failed = |what: &str, e: String| {
        rouge_peer::log!("question: {what}: {e}");
        FAILED
    };
    let uid = ask.uid;
    let (session, _) = world.front().filter(|(_, its)| *its == uid).ok_or(SCREEN)?;
    let begun = world.moment();
    // Any program of theirs can ask again and again: what costs nothing comes first.
    let turn: Turn = (uid, ask.app.as_ref().map(|a| a.id.clone()));
    let is_them = ask.app.is_some();
    where_to_put(&mut state_for(sessions, &turn), &session, &turn, begun.since_start)?;
    // From here on nothing is missed: watched first, looked at then.
    let (seats, all) = world.folders();
    let written = Written::watch(&[(&seats, Some("seat0")), (&all, Some(&session))]).map_err(|e| failed("the login service's files", e.to_string()))?;
    let why = |how| if how == How::Failed { FAILED } else { SCREEN };
    is_there(&*world, &session, uid).map_err(why)?;

    let mut accounts = world.accounts().map_err(|e| failed("the accounts", e))?;
    accounts.sort_by(|a, b| a.user_name.cmp(&b.user_name));
    let own = accounts.iter().find(|r| r.uid == uid).ok_or(SCREEN)?;
    // Whether it is them: their own password alone. Else another's would give an
    // administrator nothing.
    let is_own = is_them || own.admin;
    let administrators: Vec<&Record> = accounts.iter().filter(|r| if is_own { r.uid == uid } else { r.admin }).collect();
    if administrators.is_empty() {
        return Err("no_administrator");
    }
    if !is_id(&own.luks_uuid) {
        return Err(failed("an account's ID", "not one".into()));
    }
    let mut people = ask.people.clone().unwrap_or_default();
    people.sort();
    people.dedup();
    let known: Vec<&Record> = accounts.iter().filter(|r| people.contains(&r.uid)).collect();
    let mut line = json!({"say": "ask", "what": ask.what, "by": administrators.iter().take(NAMED).map(|r| named(r)).collect::<Vec<_>>()});
    if is_own {
        line["by"][0]["own"] = json!(true);
    }
    if let Some(app) = &ask.app {
        line["app"] = json!(app.id);
        line["sure"] = json!(app.sure);
    }
    if !known.is_empty() {
        line["people"] = known.iter().take(NAMED).map(|r| named(r)).collect();
    }
    if let Some(thing) = &ask.thing {
        line["thing"] = json!(thing);
    }
    let counted = if is_own { own.user_name.clone() } else { own.luks_uuid.clone() };
    // Nothing is checked: only whether it could be.
    let wait = match world.tries(is_own).enter(&counted, b"", Instant::now(), &|| false) {
        Err(tries::Refused::Early(seconds)) => seconds,
        _ => 0,
    };
    // Nobody is left out in silence, one without an account neither.
    let more = [("more_people", people.len().saturating_sub(known.len().min(NAMED))), ("more_by", administrators.len().saturating_sub(NAMED))];
    for (field, n) in more.map(|(field, n)| (field, n as u64)).into_iter().chain([("seconds", wait)]).filter(|(_, n)| *n > 0) {
        line[field] = json!(n);
    }
    let by: Vec<Who> = administrators.iter().take(NAMED).map(|r| (r.uid, r.user_name.clone())).collect();

    // All that took a while. Nothing is put on a screen that was locked or left meanwhile.
    if is_gone() {
        return Err(FAILED);
    }
    // A lock is in no file: looked at whatever has been written.
    is_still_there(&*world, &written, &session, uid, true).map_err(why)?;
    let mut state = state_for(sessions, &turn);
    let now = world.moment().since_start;
    let out = where_to_put(&mut state, &session, &turn, now)?;
    let voice = Arc::new(Voice { number: state.next_number(), out, is_up: Mutex::new(false), displaced: OnceLock::new() });
    line["question"] = json!(voice.number);
    let before = state.asked.standing.take().map(|q| {
        let how = if let Stage::Over(how) = q.stage { how } else { How::Behind };
        let _ = q.voice.displaced.set((how, q.shown.is_some()));
        (q, how)
    });
    state.asked.standing = Some(Standing { voice: voice.clone(), begun, world: world.clone(), by: by.clone(), is_own, is_them, counted, stage: Stage::Sent, since: now,
                                           shown: None, is_checked: false, _holds: None });
    drop(state);
    // Said here, so that it comes before the `ask` of this one.
    if let Some((q, how)) = before {
        sessions.news.notify_all();
        q.voice.ended(how);
    }
    Ok(Question { sessions, world, voice, what: ask.what, session, uid, turn, is_them, by, line: line.to_string(), written })
}

impl Question<'_> {
    fn run(self, is_gone: &dyn Fn() -> bool, tell: &mut dyn FnMut(Reply) -> bool) {
        self.voice.asks(self.sessions, &self.line);
        let ended = self.until_over(is_gone);
        let was_shown = self.sessions.state().asked.was_shown(&self.voice);
        let mut how = ended.err().unwrap_or(How::Answered);
        let is_told = match (ended, how) {
            (Ok(place), _) => tell(Reply::Yes(self.by[place].clone())),
            (_, How::Withdrawn) => true,
            (_, How::NotShown) => tell(Reply::NotAsked(SCREEN)),
            (_, How::Declined) => tell(Reply::Declined(how)),
            _ if was_shown => tell(Reply::Declined(how)),
            (_, How::Failed) => tell(Reply::NotAsked(FAILED)),
            _ => tell(Reply::NotAsked(SCREEN)),
        };
        // A yes that nobody took is none.
        if how == How::Answered && !is_told {
            how = How::Withdrawn;
        }
        self.voice.ended(how);
        let app = self.turn.1.as_deref().map(|id| format!(" asked by {}", if id.is_empty() { "a program" } else { id })).unwrap_or_default();
        rouge_peer::log!("question: {:?} for uid {}{app}: {how:?}", self.what, self.uid);
        // Its place is given back only now, so that no `ask` comes before `ended`.
        let now = self.world.moment().since_start;
        self.sessions.state().asked.is_over(&self.voice, self.turn, how, now);
        // One that waited for this yes goes on.
        self.sessions.news.notify_all();
    }

    /// The question as it is, once somebody has said something of it or after `LOOK`.
    fn look(&self) -> Stage {
        let waits = |s: &mut State| !matches!(s.asked.stage_of(&self.voice), Stage::Confirmed(_) | Stage::Over(_));
        let (mut state, _) = self.sessions.news.wait_timeout_while(self.sessions.state(), LOOK, waits).unwrap_or_else(|e| e.into_inner());
        standing(&mut state, self.voice.number, &self.voice.out);
        state.asked.stage_of(&self.voice)
    }

    /// Its end, unless it has ended before: then that one. Ok: the yes, with the place
    /// of the administrator, which nothing takes back from here on.
    fn ends(&self, end: Result<usize, How>) -> Result<usize, How> {
        let mut state = self.sessions.state();
        if let Some(q) = standing(&mut state, self.voice.number, &self.voice.out) {
            q.stage = Stage::Over(end.err().unwrap_or(How::Answered));
            return end;
        }
        match state.asked.stage_of(&self.voice) {
            Stage::Over(how) => Err(how),
            _ => Err(How::Failed),
        }
    }

    /// The last look at whose password it was, before the yes.
    fn may_still_say(&self, place: usize) -> bool {
        let who = &self.by[place];
        if !self.is_them {
            return self.world.is_administrator(who);
        }
        self.world.accounts().is_ok_and(|all| all.iter().any(|r| (r.uid, &r.user_name) == (who.0, &who.1)))
    }

    fn until_over(&self, is_gone: &dyn Fn() -> bool) -> Result<usize, How> {
        loop {
            let confirmed = match self.look() {
                Stage::Over(how) => return Err(how),
                Stage::Confirmed(place) => Some(place),
                _ => None,
            };
            let there = is_still_there(&*self.world, &self.written, &self.session, self.uid, confirmed.is_some());
            return self.ends(match (there, confirmed) {
                _ if is_gone() => Err(How::Withdrawn),
                (Err(how), _) => Err(how),
                (_, Some(place)) if self.may_still_say(place) => Ok(place),
                (_, Some(_)) => Err(How::Failed),
                _ => continue,
            });
        }
    }
}

// --- who asks -----------------------------------------------------------------------

/// Whether the compositor of the account `user` can put one.
pub fn can_be_put(user: &str) -> bool {
    Sessions::shared().state().takes_questions(|s| matches!(&s.who, between::Who::Person(name) if name == user)).is_some()
}

/// The account with this ID is gone, and its count with it.
pub fn forget(id: &str) {
    if is_id(id) {
        tries::question().forget(id);
    }
}

/// `app_data` for the person `uid`, whose program calls on `caller`: the
/// administrator who said yes, and what a stop of the service waits for until the
/// call is answered. Else why the call is `Refused` (com.rougeos.Accounts).
pub fn for_app_data(uid: u32, caller: &UnixStream) -> Result<(Who, UnderWay<'static>), &'static str> {
    // For one that is gone, which no reply reaches.
    let mut end = Err(FAILED);
    let it = Ask { what: What::AppData, uid, people: None, thing: None, app: None };
    let is_gone = || hung_up(caller.as_raw_fd());
    ask(Sessions::shared(), Arc::new(Computer), &it, &is_gone, &mut |reply| takes(&mut end, reply, &is_gone));
    end
}

/// `reply` as `for_app_data` gives it. False for a caller that has gone: nothing is
/// switched then, and the desktop is not to say that it was.
fn takes(end: &mut Result<(Who, UnderWay<'static>), &'static str>, reply: Reply, is_gone: &dyn Fn() -> bool) -> bool {
    *end = match reply {
        Reply::Yes(_) if is_gone() => return false,
        Reply::Yes(by) => Ok((by, own::under_way())),
        Reply::Declined(_) => Err("declined"),
        Reply::NotAsked(reason @ ("busy" | FAILED)) => Err(reason),
        _ => Err("not_allowed"),
    };
    true
}

/// One call of an asker that may ask for `may`: nothing is read of one that may not
/// ask at all.
fn serve_one(s: &mut UnixStream, may: &[What], put: impl FnOnce(&Ask, &dyn Fn() -> bool, &mut dyn FnMut(Reply) -> bool)) {
    let said = if may.is_empty() {
        Err(Reply::NotAllowed)
    } else {
        match rouge_peer::read_message(s, MESSAGE_MAX, TIME) {
            Ok(message) => match Ask::of(&message) {
                Some(ask) if may.contains(&ask.what) => Ok(ask),
                Some(_) => Err(Reply::NotAllowed),
                None => Err(Reply::BadRequest),
            },
            Err(ReadError::TooLong) => Err(Reply::BadRequest),
            // Gone, or not a whole call in all that time.
            Err(_) => return,
        }
    };
    let fd = s.as_raw_fd();
    let mut tell = |reply: Reply| rouge_peer::write_message(s, reply.message().as_bytes(), TOLD).is_ok();
    match said {
        Ok(ask) => put(&ask, &|| hung_up(fd), &mut tell),
        Err(reply) => drop(tell(reply)),
    }
}

/// Make the socket and answer on it, on threads of its own.
pub fn start() -> io::Result<()> {
    // Without the group there is no socket: never one that is open to all.
    let gid = check::gid_of(GROUP).ok_or_else(|| io::Error::other("no group rouge-question"))?;
    let listener = check::listen(SOCKET, check::Open::Group(gid))?;
    std::thread::Builder::new().name("question".into()).spawn(move || loop {
        let e = rouge_peer::serve(&listener, &Slots::new(PER_ASKER, TOTAL), Reply::NotAllowed.message().into_bytes(), |mut s, caller| {
            serve_one(&mut s, may_ask(caller.kind(), caller.uid()), |it, is_gone, tell| ask(Sessions::shared(), Arc::new(Computer), it, is_gone, tell));
        });
        rouge_peer::log!("question: {e}; again in 10 s");
        std::thread::sleep(seconds(10));
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::sample;
    use std::io::{BufRead, BufReader, Write};
    use std::os::fd::{FromRawFd, OwnedFd, RawFd};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::thread::JoinHandle;

    /// Much longer than anything here takes: a wait for it ends with what it waits for.
    const HEARD: Duration = seconds(60);
    const RIGHT: &[u8] = b"right-------";
    const WRONG: &[u8] = b"wrong-------";
    const KEY: &[u8] = b"cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv";
    const EVERY: [What; 5] = [What::Restart, What::ShutDown, What::ForgetNetwork, What::ForgetDevice, What::AppData];
    /// The child in front, and their session.
    const KIM: u32 = 1003;
    const FRONT: &str = "3";

    fn id(n: usize) -> String {
        format!("00000000-0000-4000-8000-{n:012}")
    }

    fn account(uid: u32, name: &str, admin: bool) -> Record {
        let real_name = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
        Record { uid, admin, real_name, luks_uuid: id(uid as usize), ..sample(name) }
    }

    type Clock = Arc<Mutex<(Duration, Duration)>>;

    /// A computer whose clocks only the test moves, so that no limit passes by itself.
    struct Fake {
        dir: PathBuf,
        accounts: Mutex<Vec<Record>>,
        /// Since the start, and how much of that asleep.
        clock: Clock,
        front: Mutex<Option<(String, u32)>>,
        locked: Mutex<Option<bool>>,
        tries: [Tries; 2],
        /// What was checked, and what the check says of anything but `RIGHT`.
        checked: Mutex<Vec<(String, Vec<u8>)>>,
        says: Mutex<Option<Answer>>,
        /// Held by a test while a check is to be under way.
        gate: Mutex<()>,
        begun: AtomicUsize,
        /// The same for the look at the lock, which can take seconds.
        slow_look: Mutex<()>,
        /// The looks that cost something: files, a program, the accounts.
        looks: AtomicUsize,
        /// Happens at the next look at the accounts, which is after that at the screen.
        at_the_accounts: Mutex<Option<fn(&Fake)>>,
        /// Happens at the next look whether somebody is an administrator.
        at_the_last_look: Mutex<Option<fn(&Fake)>>,
        /// The asker has gone, where a test says it so.
        is_gone: AtomicBool,
    }

    /// What a question ends with, and what happens to it.
    type Change = (&'static str, fn(&Fake));

    fn tries_in(dir: &std::path::Path, clock: &Clock) -> Tries {
        let clock = clock.clone();
        Tries::new(dir, Box::new(move || ("boot".into(), clock.lock().unwrap().0.as_millis() as u64)))
    }

    impl Fake {
        fn new(accounts: Vec<Record>) -> Arc<Fake> {
            let dir = crate::store::temp_dir("question");
            for d in ["seats", "sessions"] {
                std::fs::create_dir_all(dir.join(d)).unwrap();
            }
            let clock: Clock = Arc::new(Mutex::new((seconds(5000), seconds(1000))));
            let tries = ["tries-question", "tries"].map(|d| tries_in(&dir.join(d), &clock));
            Arc::new(Fake {
                dir, accounts: Mutex::new(accounts), clock, front: Mutex::new(Some((FRONT.into(), KIM))), locked: Mutex::new(Some(false)), tries,
                checked: Mutex::default(), says: Mutex::default(), gate: Mutex::default(), begun: AtomicUsize::new(0),
                slow_look: Mutex::default(), looks: AtomicUsize::new(0),
                at_the_accounts: Mutex::default(), at_the_last_look: Mutex::default(), is_gone: AtomicBool::new(false),
            })
        }
        fn passes(&self, time: Duration) {
            self.clock.lock().unwrap().0 += time;
        }
        fn sleeps(&self, time: Duration) {
            let mut clock = self.clock.lock().unwrap();
            *clock = (clock.0 + time, clock.1 + time);
        }
        /// As the login service writes one.
        fn writes(&self, file: &str) {
            std::fs::write(self.dir.join(".new"), "x").unwrap();
            std::fs::rename(self.dir.join(".new"), self.dir.join(file)).unwrap();
        }
        fn locks(&self) {
            *self.locked.lock().unwrap() = Some(true);
            self.writes("sessions/3");
        }
        /// The folder is there again at once, as it was.
        fn loses_a_watch(&self) {
            std::fs::remove_dir_all(self.dir.join("sessions")).unwrap();
            std::fs::create_dir(self.dir.join("sessions")).unwrap();
        }
        fn checked(&self) -> Vec<(String, Vec<u8>)> {
            std::mem::take(&mut self.checked.lock().unwrap())
        }
        fn now(&self) -> Duration {
            self.clock.lock().unwrap().0
        }
    }

    impl World for Fake {
        fn moment(&self) -> Moment {
            let (since_start, slept) = *self.clock.lock().unwrap();
            Moment::of(since_start - slept, since_start, since_start - slept)
        }
        fn front(&self) -> Option<(String, u32)> {
            self.front.lock().unwrap().clone()
        }
        fn is_locked(&self, session: &str) -> Option<bool> {
            self.looks.fetch_add(1, Ordering::SeqCst);
            drop(self.slow_look.lock().unwrap());
            assert_eq!(self.front().unwrap().0, session);
            *self.locked.lock().unwrap()
        }
        fn folders(&self) -> (PathBuf, PathBuf) {
            self.looks.fetch_add(1, Ordering::SeqCst);
            (self.dir.join("seats"), self.dir.join("sessions"))
        }
        fn accounts(&self) -> Res<Vec<Record>> {
            self.looks.fetch_add(1, Ordering::SeqCst);
            if let Some(happens) = self.at_the_accounts.lock().unwrap().take() {
                happens(self);
            }
            Ok(self.accounts.lock().unwrap().clone())
        }
        fn is_administrator(&self, who: &Who) -> bool {
            if let Some(happens) = self.at_the_last_look.lock().unwrap().take() {
                happens(self);
            }
            self.accounts.lock().unwrap().iter().any(|r| r.admin && (r.uid, &r.user_name) == (who.0, &who.1))
        }
        fn check_own(&self, by: &Who, _: &UnixStream, secret: &[u8]) -> Answer {
            self.checked.lock().unwrap().push((format!("own:{}", by.1), secret.to_vec()));
            self.begun.fetch_add(1, Ordering::SeqCst);
            drop(self.gate.lock().unwrap());
            if secret == RIGHT { Answer::Right } else { Answer::Wrong(0) }
        }
        fn check(&self, by: &Who, _: &UnixStream, secret: &[u8]) -> Answer {
            self.checked.lock().unwrap().push((by.1.clone(), secret.to_vec()));
            self.begun.fetch_add(1, Ordering::SeqCst);
            drop(self.gate.lock().unwrap());
            match self.says.lock().unwrap().take() {
                Some(answer) => answer,
                None if !self.is_administrator(by) => Answer::Unavailable("not_allowed"),
                None if secret == RIGHT => Answer::Right,
                None => Answer::Wrong(0),
            }
        }
        fn tries(&self, is_own: bool) -> &Tries {
            &self.tries[usize::from(is_own)]
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn until(what: &str, is_so: impl Fn() -> bool) {
        let end = Instant::now() + HEARD;
        while !is_so() {
            assert!(Instant::now() < end, "never: {what}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn pidfd() -> OwnedFd {
        // SAFETY: a system call with two integers; a new descriptor. This process
        // stands for the leader.
        unsafe { OwnedFd::from_raw_fd(libc::syscall(libc::SYS_pidfd_open, std::process::id() as libc::pid_t, 0) as RawFd) }
    }

    /// The compositor's end of a connection, and what the service keeps of a password
    /// once it is over.
    struct Compositor {
        near: UnixStream,
        lines: BufReader<UnixStream>,
        serving: Option<JoinHandle<Vec<u8>>>,
    }

    impl Compositor {
        fn connects(sessions: &Arc<Sessions>, session: &'static str, version: u64) -> Compositor {
            let (near, far) = UnixStream::pair().unwrap();
            near.set_read_timeout(Some(HEARD)).unwrap();
            let theirs = sessions.clone();
            let serving = std::thread::spawn(move || {
                let mut block = check::Block::new().unwrap();
                let lock = |_: &UnixStream, secret: &[u8]| if secret == b"lock" { Answer::Right.said() } else { Answer::Wrong(0).said() };
                check::serve(far, pidfd().as_raw_fd(), &mut block, HEARD, &theirs, (session, "kim"), &lock);
                let (raw, form) = block.parts();
                [&*raw, &*form].concat()
            });
            let lines = BufReader::new(near.try_clone().unwrap());
            let mut c = Compositor { near, lines, serving: Some(serving) };
            assert_eq!(c.hears(), json!({"answer": "ready", "people": 2, "others": true}));
            // The oldest says nothing.
            if version > 0 {
                c.says(&json!({"op": "people", "version": version, "shown": true}), b"");
            }
            // Answered in its turn, so that is heard, and it has its place.
            c.hears_nothing_more();
            c
        }
        fn hears(&mut self) -> Value {
            let mut line = String::new();
            self.lines.read_line(&mut line).unwrap();
            assert!(line.len() <= 8192 && line.ends_with('\n'), "{line:?}");
            serde_json::from_str(&line).unwrap()
        }
        fn says(&self, line: &Value, bytes: &[u8]) {
            (&self.near).write_all(&[format!("{line}\n").as_bytes(), bytes].concat()).unwrap();
        }
        fn approves(&mut self, number: &Value, by: u64, secret: &[u8]) -> Value {
            self.says(&json!({"op": "approve", "question": number, "by": by, "length": secret.len()}), secret);
            let answer = self.hears();
            assert_eq!(answer["question"], *number, "{answer}");
            answer
        }
        /// Nothing was said to it that was not read: the lock's check still answers.
        fn hears_nothing_more(&mut self) {
            self.says(&json!({"op": "check", "length": 4}), b"lock");
            assert_eq!(self.hears(), json!({"answer": "right"}));
        }
        /// It goes, and nothing of a password is left behind.
        fn goes(mut self) {
            self.near.shutdown(std::net::Shutdown::Both).unwrap();
            assert!(self.serving.take().unwrap().join().unwrap().iter().all(|b| *b == 0), "a password stayed");
        }
    }

    /// A service that asks, on a connection of its own.
    struct Asker(UnixStream);

    impl Asker {
        fn hears(&mut self) -> Value {
            serde_json::from_slice(&rouge_peer::read_message(&mut self.0, MESSAGE_MAX, HEARD).unwrap()).unwrap()
        }
        fn goes(self) {
            self.0.shutdown(std::net::Shutdown::Both).unwrap();
        }
    }

    struct Desk {
        fake: Arc<Fake>,
        sessions: Arc<Sessions>,
    }

    fn family() -> Vec<Record> {
        vec![account(1000, "paul", true), account(1001, "marie", false), account(1002, "anna", true), account(KIM, "kim", false)]
    }

    impl Desk {
        fn of(accounts: Vec<Record>) -> (Desk, Compositor) {
            let desk = Desk { fake: Fake::new(accounts), sessions: Sessions::switched_on() };
            let compositor = Compositor::connects(&desk.sessions, FRONT, 2);
            (desk, compositor)
        }
        fn new() -> (Desk, Compositor) {
            Desk::of(family())
        }
        fn asks(&self, call: &Value) -> Asker {
            let (mut near, mut far) = UnixStream::pair().unwrap();
            let (sessions, fake) = (self.sessions.clone(), self.fake.clone());
            std::thread::spawn(move || serve_one(&mut far, &EVERY, |it, is_gone, tell| ask(&sessions, fake.clone(), it, is_gone, tell)));
            rouge_peer::write_message(&mut near, call.to_string().as_bytes(), HEARD).unwrap();
            Asker(near)
        }
        fn restart(&self) -> Asker {
            self.asks(&call(json!({"what": "restart", "uid": KIM, "people": [1001]})))
        }
        /// A restart is asked for and shown: its number.
        fn shown(&self, c: &mut Compositor) -> (Asker, Value) {
            let asker = self.restart();
            let line = c.hears();
            assert_eq!(line["say"], "ask", "{line}");
            c.says(&json!({"op": "asked", "question": line["question"]}), b"");
            until("shown", || self.stage() == Some(Stage::Shown));
            (asker, line["question"].clone())
        }
        fn stage(&self) -> Option<Stage> {
            self.sessions.state().asked.standing.as_ref().map(|q| q.stage)
        }
        fn is_free(&self) {
            until("over", || self.stage().is_none());
        }
        /// The question is over so, for both.
        fn ends(&self, asker: &mut Asker, c: &mut Compositor, reply: Value, how: &str) {
            assert_eq!(asker.hears(), reply);
            let line = c.hears();
            assert_eq!((&line["say"], &line["how"]), (&json!("ended"), &json!(how)));
            self.is_free();
        }
    }

    fn call(parameters: Value) -> Value {
        json!({"method": "com.rougeos.Question.Ask", "parameters": parameters})
    }
    fn declined(how: &str) -> Value {
        json!({"error": "com.rougeos.Question.Declined", "parameters": {"how": how}})
    }
    fn not_asked(reason: &str) -> Value {
        json!({"error": "com.rougeos.Question.NotAsked", "parameters": {"reason": reason}})
    }

    fn examples() -> Vec<Value> {
        let all = include_str!("../question-examples.jsonl").lines().map(|l| serde_json::from_str::<Value>(l).unwrap());
        all.filter(|e| e["stage"] != "later").collect()
    }

    /// The same, but for the number and for the order of the administrators, who stand
    /// by sign-in name: in the examples they do not.
    fn alike(line: &Value, example: &Value) {
        let plain = |v: &Value| {
            let mut v = v.clone();
            if v.get("question").is_some() {
                v["question"] = json!(1);
            }
            if let Some(by) = v.get_mut("by").and_then(Value::as_array_mut) {
                by.sort_by_key(|w| w["user"].to_string());
            }
            v
        };
        assert_eq!(plain(line), plain(example));
        let users = |v: &Value| v["by"].as_array().map(|by| by.iter().map(|w| w["user"].to_string()).collect::<Vec<_>>());
        assert!(users(line).is_none_or(|by| by.is_sorted()), "{line}");
    }

    #[test]
    fn a_question_is_put_as_its_example_says() {
        let mut seen = 0;
        for e in examples() {
            let Some(want) = e.get("to_compositor").filter(|l| l["say"] == "ask") else { continue };
            let list = |field: &str| want[field].as_array().cloned().unwrap_or_default();
            let mut accounts = vec![];
            let mut add = |who: &Value, admin| {
                let uid = 1100 + accounts.len() as u32;
                accounts.push(Record { real_name: who["name"].as_str().unwrap().into(), ..account(uid, who["user"].as_str().unwrap(), admin) });
                uid
            };
            let mut people: Vec<u32> = list("people").iter().map(|w| add(w, false)).collect();
            // One of those that do not fit has an account, the others have none.
            if let Some(n) = want["more_people"].as_u64() {
                people.push(add(&json!({"name": "Z", "user": "z"}), false));
                people.extend((1..n).map(|i| 9000 + i as u32));
            }
            let by: Vec<u32> = list("by").iter().map(|w| add(w, true)).collect();
            for i in 0..want["more_by"].as_u64().unwrap_or(0) {
                add(&json!({"name": "Z", "user": format!("z-{i}")}), true);
            }
            let uid = if want["by"][0]["own"] == true { by[0] } else { KIM };
            accounts.push(account(KIM, "kim", false));
            let (desk, mut c) = Desk::of(accounts);
            *desk.fake.front.lock().unwrap() = Some((FRONT.into(), uid));
            for _ in 0..want["seconds"].as_u64().map_or(0, |_| 20) {
                // The eighth wait is of 8 hours; half of it is gone.
                desk.fake.passes(seconds(8 * 3600));
                desk.fake.tries[0].enter(&id(KIM as usize), b"", Instant::now(), &|| false).unwrap().finish(tries::Said::Wrong);
            }
            if let Some(left) = want["seconds"].as_u64() {
                desk.fake.passes(seconds(8 * 3600 - left));
            }
            let mut parameters = json!({"what": want["what"], "uid": uid, "people": people});
            if let Some(thing) = want.get("thing") {
                parameters["thing"] = thing.clone();
            }
            let asker = desk.asks(&call(parameters));
            alike(&c.hears(), want);
            asker.goes();
            seen += 1;
        }
        assert_eq!(seen, 9);
    }

    #[test]
    fn every_other_line_is_as_its_example() {
        let mut seen = [0; 4];
        for e in examples() {
            let name = e["name"].as_str().unwrap();
            if let Some(line) = e.get("to_service").filter(|l| !["people", "approve"].contains(&l["op"].as_str().unwrap())) {
                let word = match (line["op"].as_str().unwrap(), line["why"].as_str()) {
                    ("asked", None) => Word::Asked,
                    ("confirm", None) => Word::Confirm,
                    (_, Some("person")) => Word::Decline(How::Declined),
                    (_, Some("locked")) => Word::Decline(How::Locked),
                    (_, Some("cannot")) => Word::Decline(How::NotShown),
                    _ => panic!("{name}"),
                };
                assert_eq!(Word::of(line), Some((8123456789, word)), "{name}");
                assert!(line.to_string().len() < 256);
                seen[0] += 1;
            }
            if let Some(call) = e.get("call") {
                let ask = Ask::of(call.to_string().as_bytes()).unwrap();
                assert_eq!((json!(ask.what), ask.uid), (call["parameters"]["what"].clone(), KIM), "{name}");
                assert_eq!((json!(ask.people), ask.thing.as_deref()), (call["parameters"]["people"].clone(), call["parameters"]["thing"].as_str()), "{name}");
                seen[1] += 1;
            }
            if let Some(want) = e.get("reply") {
                let all = [How::Declined, How::Locked, How::Sleep, How::Behind, How::Time, How::Failed].map(Reply::Declined).into_iter()
                    .chain(["busy", SCREEN, "no_administrator", FAILED].map(Reply::NotAsked))
                    .chain([Reply::Yes((0, "x".into())), Reply::NotAllowed, Reply::BadRequest]);
                let said: Vec<Value> = all.map(|r| serde_json::from_str(&r.message()).unwrap()).collect();
                assert_eq!(said.iter().filter(|r| *r == want).count(), 1, "{name}");
                seen[2] += 1;
            }
            if let Some(want) = e.get("to_compositor").filter(|l| l["say"] == "ended") {
                let all = [How::Answered, How::Declined, How::Withdrawn, How::Locked, How::Sleep, How::Behind, How::Time, How::NotShown, How::Failed];
                assert_eq!(all.iter().filter(|how| json!(how) == want["how"]).count(), 1, "{name}");
                seen[3] += 1;
            }
        }
        assert_eq!(seen, [5, 4, 13, 9]);
    }

    /// One whole conversation, line for line. What no line says, as a clock that goes
    /// on, happens before the first line that follows from it.
    fn plays(desk: &Desk, c: &mut Compositor, name: &str, talk: &[Value]) {
        let fake = &desk.fake;
        let (mut askers, mut number) = (Vec::new(), Value::Null);
        let noes = || desk.sessions.state().asked.pauses.get(&(KIM, None)).map_or(0, |p| p.noes % NOES);
        let before = noes();
        let mut gate = None;
        let mut change = None;
        // The question's number and the change's, as they are here.
        let numbered = |line: &Value, number: &Value, change: Option<u64>| {
            let mut line = line.clone();
            if line.get("question").is_some() {
                line["question"] = number.clone();
            }
            if line.get("change").is_some() {
                line["change"] = json!(change.unwrap());
            }
            line
        };
        for (i, step) in talk.iter().enumerate() {
            if let Some(asker) = step.get("asker") {
                match asker.is_object() {
                    true => askers.push(desk.asks(asker)),
                    false => askers.pop().unwrap().goes(),
                }
            } else if let Some(want) = step.get("to_asker") {
                match (name, want["parameters"]["how"].as_str()) {
                    ("right-and-no-confirm-within-2-seconds", _) => fake.passes(CONFIRM),
                    // While a password is checked only the ten minutes end it.
                    (_, Some("time")) => fake.passes(if gate.is_some() { ALL } else { TRY }),
                    ("not-shown-within-2-seconds", _) => fake.passes(SHOWN),
                    ("the-service-sees-the-lock-first", _) => fake.locks(),
                    (_, Some("behind")) => {
                        // Its answers are heard from this session.
                        let making = desk.sessions.begin(Some(FRONT)).unwrap();
                        assert!(desk.sessions.say(FRONT, &json!({"say": "lock", "change": making.change}).to_string()));
                        change = Some(making);
                    }
                    _ => {}
                }
                assert_eq!(askers.last_mut().unwrap().hears(), *want, "{name}");
            } else if let Some(want) = step.get("to_compositor") {
                if want["answer"] == "ready" {
                    // Its next connection, which hears nothing of the question.
                    desk.is_free();
                    let before = std::mem::replace(c, Compositor::connects(&desk.sessions, FRONT, 2));
                    drop(gate.take());
                    before.goes();
                    break;
                }
                let line = c.hears();
                if want["say"] == "ask" {
                    number = line["question"].clone();
                    alike(&line, want);
                } else {
                    assert_eq!(line, numbered(want, &number, change.as_ref().map(|m| m.change)), "{name}");
                }
                if want["say"] == "ended" {
                    drop(gate.take());
                }
            } else {
                let line = &step["to_service"];
                if !line.is_object() {
                    // The check goes on, and nobody waits for it.
                    c.near.shutdown(std::net::Shutdown::Both).unwrap();
                    continue;
                }
                let next = talk.get(i + 1).unwrap_or(&Value::Null);
                let is_right = next["to_compositor"]["answer"] == "right";
                // Something else comes before the answer: the check is under way.
                let is_long = line["op"] == "approve" && next["to_compositor"]["answer"].is_null();
                let begun = fake.begun.load(Ordering::SeqCst);
                if is_long {
                    gate = Some(fake.gate.lock().unwrap());
                }
                if name == "locked-between-right-and-confirm" && line["op"] == "confirm" {
                    // Its file is not written yet: seen only by the look at the confirm.
                    *fake.locked.lock().unwrap() = Some(true);
                }
                let secret = match line["op"] == "approve" {
                    true if is_right => RIGHT,
                    true => WRONG,
                    false => b"",
                };
                c.says(&numbered(line, &number, change.as_ref().map(|m| m.change)), secret);
                if is_long {
                    until("the check", || fake.begun.load(Ordering::SeqCst) > begun);
                }
                if line["op"] == "asked" {
                    until("shown", || !matches!(desk.stage(), Some(Stage::Sent)));
                }
            }
        }
        c.hears_nothing_more();
        if let Some(making) = change {
            assert_eq!(making.heard.next(Instant::now() + HEARD), Some(crate::between::Word::Locked), "{name}");
        }
        if name == "a-second-question" {
            assert_eq!(noes(), before, "a `busy` is no end of a question");
            askers.remove(0).goes();
            assert_eq!(c.hears()["how"], "withdrawn");
        }
        desk.is_free();
        *fake.locked.lock().unwrap() = Some(false);
    }

    fn theirs(what: What, id: &str, sure: Sure) -> Ask {
        Ask { what, uid: KIM, people: None, thing: None, app: Some(App { id: id.into(), sure }) }
    }

    fn own_examples() -> Vec<Value> {
        include_str!("../reauthentication-examples.jsonl").lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    /// Puts `ask` on a thread of its own: what its caller is told in the end.
    fn puts(desk: &Desk, it: Ask) -> (Arc<AtomicBool>, JoinHandle<Option<Reply>>) {
        let (sessions, fake) = (desk.sessions.clone(), desk.fake.clone());
        let is_gone = Arc::new(AtomicBool::new(false));
        let theirs = is_gone.clone();
        let asking = std::thread::spawn(move || {
            let mut told = None;
            ask(&sessions, fake, &it, &|| theirs.load(Ordering::SeqCst), &mut |reply| {
                told = Some(reply);
                true
            });
            told
        });
        (is_gone, asking)
    }

    #[test]
    fn whether_it_is_them_is_asked_as_its_example_says_and_wants_their_own_password() {
        let mut seen = 0;
        for e in own_examples() {
            let Some(want) = e.get("to_compositor").filter(|l| l["say"] == "ask") else { continue };
            let Ok(sure) = serde_json::from_value::<String>(want["sure"].clone()) else { panic!("{e}") };
            let sure = match sure.as_str() {
                "catalogue" => Sure::Catalogue,
                "app_says" => Sure::AppSays,
                _ => Sure::NotKnown,
            };
            let what = match want["what"].as_str().unwrap() {
                "reauthenticate" => What::Reauthenticate,
                "unlock" => What::Unlock,
                "command_line" => What::CommandLine,
                "ssh_agent" => What::SshAgent,
                // One that only the desktop's test says.
                _ => continue,
            };
            // Paul, who is in front, is an administrator or not: it is their own.
            for is_administrator in [false, true] {
                let user = want["by"][0]["user"].as_str().unwrap();
                let name = want["by"][0]["name"].as_str().unwrap();
                let paul = Record { real_name: name.into(), ..account(KIM, user, is_administrator) };
                let (desk, mut c) = Desk::of(vec![paul, account(1002, "anna", true)]);
                if want.get("seconds").is_some() {
                    for _ in 0..20 {
                        desk.fake.passes(seconds(8 * 3600));
                        desk.fake.tries[1].enter(user, b"", Instant::now(), &|| false).unwrap().finish(tries::Said::Wrong);
                    }
                    desk.fake.passes(seconds(8 * 3600 - want["seconds"].as_u64().unwrap()));
                }
                let (is_gone, asking) = puts(&desk, theirs(what, want["app"].as_str().unwrap(), sure));
                alike(&c.hears(), want);
                is_gone.store(true, Ordering::SeqCst);
                asking.join().unwrap();
            }
            seen += 1;
        }
        assert_eq!(seen, 7);
    }

    /// The question for an app is shown: its number, and the thread that waits.
    fn theirs_shown(desk: &Desk, c: &mut Compositor, id: &str) -> (Value, Arc<AtomicBool>, JoinHandle<Option<Reply>>) {
        let (is_gone, asking) = puts(desk, theirs(What::Unlock, id, Sure::AppSays));
        let line = c.hears();
        assert_eq!(line["say"], "ask", "{line}");
        c.says(&json!({"op": "asked", "question": line["question"]}), b"");
        until("shown", || desk.stage() == Some(Stage::Shown));
        (line["question"].clone(), is_gone, asking)
    }

    /// An app's questions do not follow each other faster than a person can read:
    /// after one that was taken back, the same app, from any process, waits `PAUSE`.
    #[test]
    fn a_question_that_an_app_takes_back_is_not_followed_at_once() {
        let (desk, mut c) = Desk::new();
        let (number, is_gone, asking) = theirs_shown(&desk, &mut c, "org.example.A");
        is_gone.store(true, Ordering::SeqCst);
        assert_eq!(c.hears(), json!({"say": "ended", "question": number, "how": "withdrawn"}));
        asking.join().unwrap();
        desk.is_free();
        let again = || puts(&desk, theirs(What::Unlock, "org.example.A", Sure::AppSays));
        for wait in [Duration::ZERO, PAUSE - Duration::from_millis(1)] {
            desk.fake.passes(wait);
            let (_, asking) = again();
            until("the app is told busy", || asking.is_finished());
            assert_eq!(asking.join().unwrap(), Some(Reply::NotAsked("busy")));
            c.hears_nothing_more();
        }
        desk.fake.passes(Duration::from_millis(1));
        let (is_gone, asking) = again();
        assert_eq!(c.hears()["say"], "ask");
        is_gone.store(true, Ordering::SeqCst);
        asking.join().unwrap();
    }

    #[test]
    fn a_yes_wants_their_own_password_and_every_other_end_is_none() {
        let (desk, mut c) = Desk::new();
        let (number, _, asking) = theirs_shown(&desk, &mut c, "org.example.A");
        assert_eq!(c.approves(&number, 0, WRONG)["answer"], "wrong");
        assert_eq!(c.approves(&number, 0, RIGHT)["answer"], "right");
        // The lock's check of their own, never the one for an administrator.
        assert_eq!(desk.fake.checked(), [("own:kim".to_string(), WRONG.to_vec()), ("own:kim".to_string(), RIGHT.to_vec())]);
        c.says(&json!({"op": "confirm", "question": number}), b"");
        assert_eq!(asking.join().unwrap(), Some(Reply::Yes((KIM, "kim".into()))));
        assert_eq!(c.hears()["how"], "answered");
        desk.is_free();
        // One yes, one question: the next call is asked again.
        type End = (&'static str, fn(&Desk, &Compositor, &Value, &AtomicBool), Option<Reply>);
        let ends: [End; 5] = [
            ("declined", |_, c, n, _| c.says(&json!({"op": "decline", "question": n, "why": "person"}), b""), Some(Reply::Declined(How::Declined))),
            ("locked", |d, _, _, _| d.fake.locks(), Some(Reply::Declined(How::Locked))),
            ("behind", |d, _, _, _| {
                *d.fake.front.lock().unwrap() = Some(("9".into(), 1000));
                d.fake.writes("seats/seat0");
            }, Some(Reply::Declined(How::Behind))),
            ("time", |d, _, _, _| d.fake.passes(TRY), Some(Reply::Declined(How::Time))),
            // The caller is gone, as when polkit takes its call back.
            ("withdrawn", |_, _, _, gone| gone.store(true, Ordering::SeqCst), None),
        ];
        for (i, (how, happens, reply)) in ends.into_iter().enumerate() {
            let (number, is_gone, asking) = theirs_shown(&desk, &mut c, &format!("org.example.B{i}"));
            happens(&desk, &c, &number, &is_gone);
            assert_eq!(asking.join().unwrap(), reply, "{how}");
            assert_eq!(c.hears()["how"], how);
            desk.is_free();
            desk.fake.passes(PAUSE);
            *desk.fake.locked.lock().unwrap() = Some(false);
            *desk.fake.front.lock().unwrap() = Some((FRONT.into(), KIM));
        }
    }

    #[test]
    fn a_person_who_is_not_in_front_is_not_asked_nor_is_anybody_at_a_locked_screen() {
        let (desk, mut c) = Desk::new();
        let not_asked = |desk: &Desk, uid: u32| {
            let it = Ask { uid, ..theirs(What::Unlock, "org.example.A", Sure::AppSays) };
            puts(desk, it).1.join().unwrap()
        };
        // Another person's app, while Kim is in front.
        assert_eq!(not_asked(&desk, 1001), Some(Reply::NotAsked(SCREEN)));
        desk.fake.locks();
        assert_eq!(not_asked(&desk, KIM), Some(Reply::NotAsked(SCREEN)));
        c.hears_nothing_more();
    }

    #[test]
    fn an_apps_noes_are_its_own_and_hold_up_no_restart() {
        let (desk, mut c) = Desk::new();
        for _ in 0..NOES {
            desk.fake.passes(PAUSE);
            let (number, _, asking) = theirs_shown(&desk, &mut c, "org.example.A");
            c.says(&json!({"op": "decline", "question": number, "why": "person"}), b"");
            asking.join().unwrap();
            assert_eq!(c.hears()["how"], "declined");
            desk.is_free();
        }
        desk.fake.passes(PAUSE);
        // A minute for this app.
        assert_eq!(puts(&desk, theirs(What::Unlock, "org.example.A", Sure::AppSays)).1.join().unwrap(), Some(Reply::NotAsked("busy")));
        // Not for another, nor for the administrator's questions.
        let (number, _, asking) = theirs_shown(&desk, &mut c, "org.example.B");
        // One question on the computer: a second app is no at once.
        assert_eq!(puts(&desk, theirs(What::Unlock, "org.example.C", Sure::AppSays)).1.join().unwrap(), Some(Reply::NotAsked("busy")));
        c.says(&json!({"op": "decline", "question": number, "why": "person"}), b"");
        asking.join().unwrap();
        assert_eq!(c.hears()["how"], "declined");
        desk.is_free();
        desk.fake.passes(PAUSE);
        let (_asker, _) = desk.shown(&mut c);
    }

    /// The desktop hears that the app's question is over, then the administrator's,
    /// and nothing said of the first counts for the second.
    #[test]
    fn an_administrators_question_ends_an_apps_and_tells_the_desktop_in_that_order() {
        for is_right in [false, true] {
            let (desk, mut c) = Desk::new();
            let (number, _, asking) = theirs_shown(&desk, &mut c, "org.example.A");
            if is_right {
                assert_eq!(c.approves(&number, 0, RIGHT)["answer"], "right");
            }
            desk.fake.checked();
            let mut asker = desk.restart();
            assert_eq!(c.hears(), json!({"say": "ended", "question": number, "how": "behind"}));
            let line = c.hears();
            assert_eq!((&line["say"], &line["what"]), (&json!("ask"), &json!("restart")), "{line}");
            assert_eq!(asking.join().unwrap(), Some(Reply::Declined(How::Behind)), "the app is told no");
            // What was typed for the first, or said of it, is nothing to the second.
            c.says(&json!({"op": "confirm", "question": number}), b"");
            assert_eq!(c.approves(&number, 0, RIGHT), json!({"answer": "unavailable", "reason": "over", "question": number}));
            assert!(desk.fake.checked().is_empty());
            assert_eq!(desk.stage(), Some(Stage::Sent), "the second stands as it was");
            c.says(&json!({"op": "asked", "question": line["question"]}), b"");
            assert_eq!(c.approves(&line["question"], 0, RIGHT)["answer"], "right");
            c.says(&json!({"op": "confirm", "question": line["question"]}), b"");
            assert_eq!(asker.hears(), json!({"parameters": {}}));
            assert_eq!(c.hears()["how"], "answered");
            desk.is_free();
        }
    }

    /// The connection reads no line while it checks: the administrator's question
    /// waits for it, and the password's answer is that the first is over.
    #[test]
    fn a_password_on_its_way_when_an_administrators_question_comes_counts_for_neither() {
        let (desk, mut c) = Desk::new();
        let (number, _, asking) = theirs_shown(&desk, &mut c, "org.example.A");
        let gate = desk.fake.gate.lock().unwrap();
        let begun = desk.fake.begun.load(Ordering::SeqCst);
        c.says(&json!({"op": "approve", "question": number, "by": 0, "length": RIGHT.len()}), RIGHT);
        until("a check", || desk.fake.begun.load(Ordering::SeqCst) > begun);
        let _asker = desk.restart();
        assert_eq!(c.hears(), json!({"say": "ended", "question": number, "how": "behind"}));
        let line = c.hears();
        assert_eq!(line["what"], "restart", "{line}");
        assert_eq!(asking.join().unwrap(), Some(Reply::Declined(How::Behind)));
        // Longer than a question waits to be shown: a few looks pass meanwhile.
        desk.fake.passes(SHOWN * 3);
        std::thread::sleep(LOOK * 3);
        assert_eq!(desk.stage(), Some(Stage::Sent));
        drop(gate);
        assert_eq!(c.hears(), json!({"answer": "unavailable", "reason": "over", "question": number}));
        c.says(&json!({"op": "asked", "question": line["question"]}), b"");
        until("shown", || desk.stage() == Some(Stage::Shown));
        assert_eq!(desk.fake.checked(), [("own:kim".to_string(), RIGHT.to_vec())], "one check, of the first");
    }

    /// A lock that no file says, while the accounts were read, is seen before `ask`.
    #[test]
    fn a_lock_before_the_ask_is_seen_without_a_word_of_it() {
        let (desk, mut c) = Desk::new();
        *desk.fake.at_the_accounts.lock().unwrap() = Some(|fake| *fake.locked.lock().unwrap() = Some(true));
        let (_, asking) = puts(&desk, theirs(What::Unlock, "org.example.A", Sure::AppSays));
        until("refused at once", || asking.is_finished());
        assert_eq!(asking.join().unwrap(), Some(Reply::NotAsked(SCREEN)));
        c.hears_nothing_more();
    }

    /// While a yes is on its way to its asker, its question does not give way: the
    /// desktop hears that it was answered only once the asker has taken it, and the
    /// administrator's question, or a change between people, waits for that.
    #[test]
    fn a_yes_on_its_way_does_not_give_way_and_is_said_once_it_is_taken() {
        for (is_taken, is_a_change) in [(true, false), (false, false), (true, true)] {
            let (desk, mut c) = Desk::new();
            let (at_polkit, polkit) = std::sync::mpsc::channel::<()>();
            let (sessions, fake) = (desk.sessions.clone(), desk.fake.clone());
            let asking = std::thread::spawn(move || {
                let it = theirs(What::Unlock, "org.example.A", Sure::AppSays);
                ask(&sessions, fake, &it, &|| false, &mut |reply| {
                    if matches!(reply, Reply::Yes(_)) {
                        polkit.recv().unwrap();
                        return is_taken;
                    }
                    true
                });
            });
            let number = c.hears()["question"].clone();
            c.says(&json!({"op": "asked", "question": number}), b"");
            assert_eq!(c.approves(&number, 0, RIGHT)["answer"], "right");
            c.says(&json!({"op": "confirm", "question": number}), b"");
            until("the yes on its way", || desk.stage() == Some(Stage::Over(How::Answered)));
            let sessions = desk.sessions.clone();
            let other = (!is_a_change).then(|| desk.restart());
            let change = is_a_change.then(|| std::thread::spawn(move || gives_way(sessions.state(), &sessions.news)));
            std::thread::sleep(LOOK * 3);
            c.hears_nothing_more();
            assert!(change.as_ref().is_none_or(|c| !c.is_finished()), "the change waits");
            at_polkit.send(()).unwrap();
            let how = if is_taken { "answered" } else { "withdrawn" };
            assert_eq!(c.hears(), json!({"say": "ended", "question": number, "how": how}));
            asking.join().unwrap();
            if let Some(mut asker) = other {
                let line = c.hears();
                assert_eq!((&line["say"], &line["what"]), (&json!("ask"), &json!("restart")), "{line}");
                c.says(&json!({"op": "decline", "question": line["question"], "why": "person"}), b"");
                assert_eq!(asker.hears(), declined("declined"));
                assert_eq!(c.hears()["how"], "declined");
            }
            if let Some(change) = change {
                change.join().unwrap();
            }
            desk.is_free();
        }
    }

    /// A shown question that ran out of time counts as a no, and a pause that is long
    /// over is forgotten.
    #[test]
    fn a_question_that_ran_out_of_time_counts_as_a_no() {
        let (desk, mut c) = Desk::new();
        for _ in 0..NOES {
            desk.fake.passes(PAUSE);
            let (_, _, asking) = theirs_shown(&desk, &mut c, "org.example.A");
            desk.fake.passes(TRY);
            assert_eq!(asking.join().unwrap(), Some(Reply::Declined(How::Time)));
            assert_eq!(c.hears()["how"], "time");
            desk.is_free();
        }
        desk.fake.passes(PAUSE);
        let (_, asking) = puts(&desk, theirs(What::Unlock, "org.example.A", Sure::AppSays));
        until("refused at once", || asking.is_finished());
        assert_eq!(asking.join().unwrap(), Some(Reply::NotAsked("busy")));
        desk.fake.passes(seconds(7200));
        let (number, _, asking) = theirs_shown(&desk, &mut c, "org.example.B");
        c.says(&json!({"op": "decline", "question": number, "why": "person"}), b"");
        asking.join().unwrap();
        assert_eq!(c.hears()["how"], "declined");
        desk.is_free();
        assert_eq!(desk.sessions.state().asked.pauses.len(), 1, "the old one is gone");
    }

    /// One that is not put ends nothing.
    #[test]
    fn an_administrators_question_that_is_not_asked_leaves_the_apps() {
        let (desk, mut c) = Desk::new();
        let (mut asker, n) = desk.shown(&mut c);
        c.says(&json!({"op": "decline", "question": n, "why": "person"}), b"");
        desk.ends(&mut asker, &mut c, declined("declined"), "declined");
        let (number, _, asking) = theirs_shown(&desk, &mut c, "org.example.A");
        // Within the pause after its last.
        assert_eq!(desk.restart().hears(), not_asked("busy"));
        assert_eq!(c.approves(&number, 0, RIGHT)["answer"], "right");
        c.says(&json!({"op": "confirm", "question": number}), b"");
        assert_eq!(asking.join().unwrap(), Some(Reply::Yes((KIM, "kim".into()))));
        assert_eq!(c.hears()["how"], "answered");
    }

    #[test]
    fn no_service_on_the_socket_asks_whether_it_is_them() {
        for what in ["reauthenticate", "unlock", "command_line", "ssh_agent"] {
            assert_eq!(Ask::of(call(json!({"what": what, "uid": KIM})).to_string().as_bytes()), None, "{what}");
        }
    }

    #[test]
    fn every_conversation_goes_as_its_example_and_so_does_the_pause_after_it() {
        let mut seen = 0;
        for e in examples() {
            let Some(talk) = e["talk"].as_array() else { continue };
            let name = e["name"].as_str().unwrap();
            let (desk, mut c) = Desk::new();
            let must_wait = || desk.sessions.state().asked.must_wait(&(KIM, None), desk.fake.now());
            for n in 1..=3 {
                plays(&desk, &mut c, name, talk);
                assert_eq!(must_wait(), name != "yes-after-a-wrong-one", "{name}, just after");
                desk.fake.passes(PAUSE - Duration::from_millis(1));
                assert_eq!(must_wait(), name != "yes-after-a-wrong-one", "{name}, not yet");
                desk.fake.passes(Duration::from_millis(1));
                let is_long = n == 3 && (e["pause"] == true || name == "a-second-question");
                assert_eq!(must_wait(), is_long, "{name}, {n} in a row");
                if is_long {
                    assert_eq!(desk.restart().hears(), not_asked("busy"));
                    desk.fake.passes(LONG_PAUSE - PAUSE);
                    assert!(!must_wait());
                    // The minute sets the three back: after one more it is 5 s again.
                    plays(&desk, &mut c, name, talk);
                    desk.fake.passes(PAUSE);
                    assert!(!must_wait());
                }
            }
            c.goes();
            seen += 1;
        }
        assert_eq!(seen, 15);
    }

    #[test]
    fn only_a_service_of_the_table_may_ask_and_only_for_its_own() {
        let unit = |name: &str| Kind::System { unit: name.into() };
        assert_eq!(may_ask(&unit("rouge-leave.service"), 854), [What::Restart, What::ShutDown]);
        assert_eq!(may_ask(&unit("rouge-network.service"), 857), [What::ForgetNetwork]);
        assert_eq!(may_ask(&unit("rouge-bluetooth.service"), 861), [What::ForgetDevice]);
        // The unit with another's user, the user in another unit, root, and people.
        for (kind, uid) in [(unit("rouge-leave.service"), 857), (unit("rouge-leave.service"), 0), (unit("rouge-network.service"), 854),
                            (unit("rouge-leave@x.service"), 854), (unit("x.service"), 854), (Kind::Root, 0), (Kind::Root, 854),
                            (Kind::User { sandbox: rouge_peer::Sandbox::None }, 854), (Kind::User { sandbox: rouge_peer::Sandbox::None }, KIM)] {
            assert_eq!(may_ask(&kind, uid), [], "{kind:?} {uid}");
        }
        assert!(ASKERS.iter().all(|(.., what)| !what.contains(&What::AppData)), "this service's own");
        let served = |may: &'static [What], call: Option<&[u8]>| {
            let (mut near, mut far) = UnixStream::pair().unwrap();
            if let Some(call) = call {
                rouge_peer::write_message(&mut near, call, HEARD).unwrap();
            }
            let mut is_put = false;
            serve_one(&mut far, may, |_, _, _| is_put = true);
            drop(far);
            (is_put, rouge_peer::read_message(&mut near, MESSAGE_MAX, HEARD).ok().map(|m| String::from_utf8(m).unwrap()))
        };
        let refused = |reply: Reply| (false, Some(reply.message()));
        let restart = call(json!({"what": "restart", "uid": KIM})).to_string();
        // One that may not is told so, whatever it says or if it says nothing.
        assert_eq!(served(&[], None), refused(Reply::NotAllowed));
        assert_eq!(served(&[What::ForgetNetwork], Some(restart.as_bytes())), refused(Reply::NotAllowed));
        assert_eq!(served(&[What::Restart], Some(restart.as_bytes())), (true, None));
        for bad in [&b"{}"[..], b"x", &[b' '; MESSAGE_MAX + 1], restart.replace(".Ask", ".Tell").as_bytes()] {
            assert_eq!(served(&EVERY, Some(bad)), refused(Reply::BadRequest), "{:?}", String::from_utf8_lossy(bad));
        }
    }

    #[test]
    fn a_call_that_does_not_fit_what_it_asks_is_none() {
        let of = |parameters: Value| Ask::of(call(parameters).to_string().as_bytes());
        assert!(of(json!({"what": "restart", "uid": KIM})).is_some());
        // As the interface has it: no list, `null` and an empty one are the same.
        for people in [Value::Null, json!([])] {
            assert!(of(json!({"what": "restart", "uid": KIM, "people": people, "thing": null})).is_some());
            assert!(of(json!({"what": "app_data", "uid": KIM, "people": people})).is_some());
        }
        for bad in [json!({"what": "restart"}), json!({"what": "sleep", "uid": 1}), json!({"what": "restart", "uid": -1}), json!({"what": "restart", "uid": 1, "x": 1}),
                    json!({"what": "restart", "uid": 1, "thing": "x"}), json!({"what": "forget_network", "uid": 1}), json!({"what": "forget_device", "uid": 1, "thing": ""}),
                    json!({"what": "forget_network", "uid": 1, "thing": " \u{202e}\n"}), json!({"what": "app_data", "uid": 1, "people": [1001]}),
                    json!({"what": "app_data", "uid": 1, "thing": "x"})] {
            assert_eq!(of(bad.clone()), None, "{bad}");
        }
        // A name of somebody's: no more than a line of plain text.
        let long = format!("A\u{202e}b\n{}", "\u{1F600}".repeat(100));
        let thing = of(json!({"what": "forget_network", "uid": 1, "thing": long})).unwrap().thing.unwrap();
        assert_eq!((thing.chars().count(), thing.starts_with("Ab \u{1F600}")), (NAME_MAX, true));
    }

    #[test]
    fn a_name_is_shown_as_a_line_of_plain_text_and_nobody_goes_without_one() {
        let mut all = family();
        all[1].real_name = "M\u{202e}arie\n\u{7}!".into();
        all[2].real_name = "\u{2066} ".into();
        all[0].real_name = String::new();
        let (desk, mut c) = Desk::of(all);
        // Named twice, and one without an account: counted, once each.
        let asker = desk.asks(&call(json!({"what": "restart", "uid": KIM, "people": [1001, 1001, 7777, 7777]})));
        let line = c.hears();
        assert_eq!((&line["people"], &line["more_people"]), (&json!([{"name": "Marie  !", "user": "marie"}]), &json!(1)));
        assert_eq!(line["by"], json!([{"name": "anna", "user": "anna"}, {"name": "paul", "user": "paul"}]));
        asker.goes();
        // Two records of one number, as after a fault: no more than are named.
        let (desk, mut c) = Desk::of(family().into_iter().chain([account(1001, "mary", false)]).collect());
        let _asker = desk.restart();
        let line = c.hears();
        assert_eq!((line["people"].as_array().unwrap().len(), line.get("more_people")), (2, None));
    }

    #[test]
    fn the_longest_line_has_its_room() {
        let name = "\u{1F600}".repeat(200);
        let long = |uid, user: String, admin| Record { real_name: name.clone(), ..account(uid, &user, admin) };
        let accounts = (0..40).map(|i| long(1100 + i, format!("{:0>31}", format!("a{i}")).replace('0', "a"), i < 20)).chain([account(KIM, "kim", false)]).collect();
        let (desk, mut c) = Desk::of(accounts);
        desk.fake.tries[0].enter(&id(KIM as usize), b"", Instant::now(), &|| false).unwrap().finish(tries::Said::Wrong);
        let asker = desk.asks(&call(json!({"what": "forget_network", "uid": KIM, "thing": name, "people": (1120..1140).collect::<Vec<u32>>()})));
        // `hears` has the bound.
        let line = c.hears();
        assert_eq!((line["by"].as_array().unwrap().len(), &line["more_by"], line["people"].as_array().unwrap().len(), &line["more_people"]), (10, &json!(10), 10, &json!(10)));
        asker.goes();
    }

    /// What images will really have: a compositor that says version 1, or that says no
    /// `people`. Nobody is asked, not a byte is said to it, and everything else on its
    /// connection is as before.
    #[test]
    fn a_compositor_of_version_1_is_asked_nothing() {
        let desk = Desk { fake: Fake::new(family()), sessions: Sessions::switched_on() };
        // Nor is one that has not connected at all.
        assert_eq!(desk.restart().hears(), not_asked("screen"));
        for version in [0, 1] {
            let mut c = Compositor::connects(&desk.sessions, FRONT, version);
            for _ in 0..5 {
                assert_eq!(desk.restart().hears(), not_asked("screen"));
            }
            assert!(desk.sessions.state().asked.pauses.is_empty() && desk.stage().is_none());
            c.hears_nothing_more();
            c.goes();
        }
        let mut c = Compositor::connects(&desk.sessions, FRONT, 1);
        // The words of a change are its own as ever.
        let making = desk.sessions.begin(Some(FRONT)).unwrap();
        c.says(&json!({"op": "drawn", "change": making.change}), b"");
        assert_eq!(making.heard.next(Instant::now() + HEARD), Some(crate::between::Word::Drawn));
        drop(making);
        c.hears_nothing_more();
        // And those of a question are none that it can say: as any line that is not known.
        let lines = examples();
        let lines = lines.iter().filter_map(|e| e.get("to_service")).filter(|l| l["op"] != "people");
        for (line, version) in lines.flat_map(|l| [(l, 0), (l, 1)]) {
            let mut c = Compositor::connects(&desk.sessions, FRONT, version);
            c.says(line, b"");
            assert_eq!(c.hears(), json!({"answer": "unavailable", "reason": "request"}), "{line}");
            assert_eq!(c.lines.read_line(&mut String::new()).unwrap(), 0, "{line}");
            c.goes();
        }
        assert!(desk.fake.checked().is_empty());
        c.goes();
    }

    #[test]
    fn only_the_person_in_front_with_an_open_screen_is_asked() {
        let (desk, mut c) = Desk::new();
        let front = |f: Option<(&str, u32)>| *desk.fake.front.lock().unwrap() = f.map(|(s, u)| (s.into(), u));
        let locked = |l: Option<bool>| *desk.fake.locked.lock().unwrap() = l;
        // Somebody else, their own session that has no compositor of ours, nobody.
        for f in [Some((FRONT, 1001)), Some(("2", 1001)), Some(("2", KIM)), None] {
            front(f);
            assert_eq!(desk.restart().hears(), not_asked("screen"), "{f:?}");
        }
        front(Some((FRONT, KIM)));
        locked(Some(true));
        assert_eq!(desk.restart().hears(), not_asked("screen"));
        locked(None);
        assert_eq!(desk.restart().hears(), not_asked("failed"));
        locked(Some(false));
        // Without an administrator, and where the accounts cannot be told apart.
        let family = std::mem::take(&mut *desk.fake.accounts.lock().unwrap());
        assert_eq!(desk.restart().hears(), not_asked("screen"), "no account of ours");
        *desk.fake.accounts.lock().unwrap() = family.iter().filter(|r| !r.admin).cloned().collect();
        assert_eq!(desk.restart().hears(), not_asked("no_administrator"));
        *desk.fake.accounts.lock().unwrap() = family.iter().map(|r| Record { luks_uuid: "../x".into(), ..r.clone() }).collect();
        assert_eq!(desk.restart().hears(), not_asked("failed"));
        *desk.fake.accounts.lock().unwrap() = family;
        // None of these was a question.
        c.hears_nothing_more();
        desk.shown(&mut c);
    }

    #[test]
    fn no_question_begins_beside_a_change_and_the_next_only_after_it() {
        let (desk, mut c) = Desk::new();
        let making = desk.sessions.begin(Some("2")).unwrap();
        assert_eq!(desk.restart().hears(), not_asked("busy"));
        drop(making);
        let (_asker, first) = desk.shown(&mut c);
        // Its number and the change's are of one count, so neither is ever another's.
        let making = desk.sessions.begin(Some("2")).unwrap();
        assert!(making.change > first.as_u64().unwrap());
        assert_eq!(c.hears()["how"], "behind");
    }

    /// The asker's thread is held for as long as it likes: the desktop hears that the
    /// question is over before the first word of the change, and hears it once.
    #[test]
    fn a_change_says_that_the_question_is_over_before_its_own_first_word() {
        let (desk, mut c) = Desk::new();
        let (mut asker, n) = desk.shown(&mut c);
        let slow = desk.fake.slow_look.lock().unwrap();
        let looks = desk.fake.looks.load(Ordering::SeqCst);
        desk.fake.writes("sessions/3");
        until("a look", || desk.fake.looks.load(Ordering::SeqCst) > looks);
        let making = desk.sessions.begin(Some("2")).unwrap();
        assert!(desk.sessions.say(FRONT, "{\"say\":\"lock\"}"));
        assert_eq!(c.hears(), json!({"say": "ended", "question": n, "how": "behind"}));
        assert_eq!(c.hears(), json!({"say": "lock"}));
        drop((slow, making));
        assert_eq!(asker.hears(), declined("behind"));
        desk.is_free();
        c.hears_nothing_more();
    }

    #[test]
    fn a_question_that_is_over_before_it_is_put_is_not_heard_of() {
        let (desk, mut c) = Desk::new();
        let it = Ask { what: What::Restart, uid: KIM, people: None, thing: None, app: None };
        let question = begin(&desk.sessions, desk.fake.clone(), &it, &|| false).unwrap();
        drop(desk.sessions.begin(Some("2")));
        let (mut reply, end) = (None, Instant::now() + HEARD);
        question.run(&|| Instant::now() > end, &mut |r| reply.replace(r).is_none());
        assert_eq!(reply, Some(Reply::NotAsked("screen")));
        c.hears_nothing_more();
    }

    /// While the accounts were read: nothing is put on a screen that was locked or left
    /// since, nor for an asker that has gone.
    #[test]
    fn what_changes_until_a_question_is_put_is_seen_before() {
        let changes: [Change; 4] = [
            ("screen", |f| f.locks()),
            ("screen", |f| {
                *f.front.lock().unwrap() = Some((FRONT.into(), 1001));
                f.writes("seats/seat0");
            }),
            ("failed", |f| f.loses_a_watch()),
            ("failed", |f| f.is_gone.store(true, Ordering::SeqCst)),
        ];
        for (reason, change) in changes {
            let (desk, mut c) = Desk::new();
            *desk.fake.at_the_accounts.lock().unwrap() = Some(change);
            let it = Ask { what: What::Restart, uid: KIM, people: None, thing: None, app: None };
            let begun = begin(&desk.sessions, desk.fake.clone(), &it, &|| desk.fake.is_gone.load(Ordering::SeqCst));
            assert_eq!(begun.err(), Some(reason));
            assert!(desk.stage().is_none());
            c.hears_nothing_more();
        }
        // The file is written at other moments too.
        let (desk, mut c) = Desk::new();
        *desk.fake.at_the_accounts.lock().unwrap() = Some(|f| f.writes("sessions/3"));
        desk.shown(&mut c);
    }

    /// Whoever cannot be told of a lock any more does not go on asking.
    #[test]
    fn a_question_ends_where_a_lock_would_not_be_seen() {
        let (desk, mut c) = Desk::new();
        let (mut asker, _) = desk.shown(&mut c);
        desk.fake.loses_a_watch();
        desk.ends(&mut asker, &mut c, declined("failed"), "failed");
    }

    /// A change that begins while the yes is handed over takes nothing back.
    #[test]
    fn a_change_finds_a_question_that_was_answered_as_it_is() {
        let (desk, mut c) = Desk::new();
        let (sessions, fake) = (desk.sessions.clone(), desk.fake.clone());
        let asking = std::thread::spawn(move || {
            let mut stage = None;
            ask(&sessions, fake, &Ask { what: What::Restart, uid: KIM, people: None, thing: None, app: None }, &|| false, &mut |reply| {
                assert!(matches!(reply, Reply::Yes(_)));
                drop(sessions.begin(Some("2")).unwrap());
                stage = sessions.state().asked.standing.as_ref().map(|q| q.stage);
                true
            });
            stage
        });
        let n = c.hears()["question"].clone();
        c.says(&json!({"op": "asked", "question": n}), b"");
        assert_eq!(c.approves(&n, 0, RIGHT)["answer"], "right");
        c.says(&json!({"op": "confirm", "question": n}), b"");
        assert_eq!(asking.join().unwrap(), Some(Stage::Over(How::Answered)));
        assert_eq!(c.hears()["how"], "answered");
        desk.is_free();
        c.hears_nothing_more();
        assert!(desk.sessions.state().asked.pauses.is_empty(), "a yes makes no pause");
    }

    /// Whoever asks again and again, where nothing can be put, costs next to nothing.
    #[test]
    fn what_costs_something_is_looked_at_last() {
        let (desk, mut c) = Desk::new();
        let refused = |reason: &str, what: &str| {
            let before = desk.fake.looks.load(Ordering::SeqCst);
            assert_eq!(desk.restart().hears(), not_asked(reason), "{what}");
            assert_eq!(desk.fake.looks.load(Ordering::SeqCst), before, "{what}");
        };
        *desk.fake.front.lock().unwrap() = Some((FRONT.into(), 1001));
        refused("screen", "somebody else in front");
        *desk.fake.front.lock().unwrap() = Some((FRONT.into(), KIM));
        let making = desk.sessions.begin(Some("2")).unwrap();
        refused("busy", "a change");
        drop(making);
        let (asker, _) = desk.shown(&mut c);
        refused("busy", "one stands");
        asker.goes();
        assert_eq!(c.hears()["how"], "withdrawn");
        desk.is_free();
        refused("busy", "the pause");
        desk.fake.passes(PAUSE);
        let old = Compositor::connects(&desk.sessions, FRONT, 1);
        refused("screen", "a desktop that takes none");
        old.goes();
    }

    /// What changes while the slow looks go on is seen where the question is put.
    #[test]
    fn what_costs_nothing_is_looked_at_again_when_it_is_put() {
        let (desk, mut c) = Desk::new();
        // So many ask, and are held at the look at the lock.
        let held = |n: usize| {
            let (slow, before) = (desk.fake.slow_look.lock().unwrap(), desk.fake.looks.load(Ordering::SeqCst));
            let askers: Vec<_> = (0..n).map(|_| desk.restart()).collect();
            until("their looks", || desk.fake.looks.load(Ordering::SeqCst) == before + 2 * n);
            (slow, askers)
        };
        let (slow, mut askers) = held(1);
        let making = desk.sessions.begin(Some("2")).unwrap();
        drop(slow);
        assert_eq!(askers[0].hears(), not_asked("busy"));
        drop(making);
        // Two at one time: one is put, and stands.
        let (slow, mut askers) = held(2);
        drop(slow);
        let line = c.hears();
        assert_eq!(line["say"], "ask");
        c.hears_nothing_more();
        c.says(&json!({"op": "asked", "question": line["question"]}), b"");
        c.says(&json!({"op": "decline", "question": line["question"], "why": "person"}), b"");
        let replies = [askers[0].hears(), askers[1].hears()];
        assert!(replies.contains(&not_asked("busy")) && replies.contains(&declined("declined")), "{replies:?}");
        assert_eq!(c.hears()["how"], "declined");
        desk.is_free();
        desk.fake.passes(PAUSE);
        let (slow, mut askers) = held(1);
        let old = Compositor::connects(&desk.sessions, FRONT, 1);
        drop(slow);
        assert_eq!(askers[0].hears(), not_asked("screen"));
        old.goes();
    }

    /// The person's own switch: whoever has gone has nothing switched, and the desktop
    /// does not hear that it was answered.
    #[test]
    fn a_yes_for_a_caller_that_has_gone_is_not_taken() {
        for goes in [true, false] {
            let (desk, mut c) = Desk::new();
            let (sessions, fake) = (desk.sessions.clone(), desk.fake.clone());
            let asking = std::thread::spawn(move || {
                let (mut end, is_gone) = (Err(""), || fake.is_gone.load(Ordering::SeqCst));
                let it = Ask { what: What::AppData, uid: KIM, people: None, thing: None, app: None };
                ask(&sessions, fake.clone(), &it, &is_gone, &mut |reply| takes(&mut end, reply, &is_gone));
                end.map(|(who, _)| who)
            });
            let n = c.hears()["question"].clone();
            c.says(&json!({"op": "asked", "question": n}), b"");
            // Place 0 is anna's.
            assert_eq!(c.approves(&n, 0, RIGHT)["answer"], "right");
            // After everything else was looked at, so that only the hand-over can see it.
            *desk.fake.at_the_last_look.lock().unwrap() = goes.then_some(|f| f.is_gone.store(true, Ordering::SeqCst));
            c.says(&json!({"op": "confirm", "question": n}), b"");
            assert_eq!(c.hears(), json!({"say": "ended", "question": n, "how": if goes { "withdrawn" } else { "answered" }}));
            assert_eq!(asking.join().unwrap(), if goes { Err("") } else { Ok((1002, "anna".into())) });
            assert_eq!(desk.sessions.state().asked.pauses.is_empty(), !goes, "it is a no, but for a yes that was taken");
        }
        for (reply, reason) in [(Reply::Declined(How::Time), "declined"), (Reply::NotAsked("busy"), "busy"), (Reply::NotAsked(FAILED), FAILED), (Reply::NotAsked(SCREEN), "not_allowed")] {
            let mut end = Err("");
            assert!(takes(&mut end, reply, &|| false));
            assert_eq!(end.err(), Some(reason));
        }
    }

    #[test]
    fn the_two_minutes_stand_still_while_a_password_is_checked() {
        let begins = || {
            let (desk, mut c) = Desk::new();
            let (asker, n) = desk.shown(&mut c);
            (desk, c, asker, n)
        };
        let sent = |desk: &Desk, c: &Compositor, n: &Value, time: Duration| {
            c.says(&json!({"op": "approve", "question": n, "by": 0, "length": RIGHT.len()}), RIGHT);
            until("checked", || desk.fake.begun.load(Ordering::SeqCst) == 1);
            desk.fake.passes(time);
        };
        let (desk, mut c, mut asker, n) = begins();
        let gate = desk.fake.gate.lock().unwrap();
        sent(&desk, &c, &n, TRY);
        drop(gate);
        assert_eq!(c.hears(), json!({"answer": "right", "question": n}));
        c.says(&json!({"op": "confirm", "question": n}), b"");
        desk.ends(&mut asker, &mut c, json!({"parameters": {}}), "answered");

        // Any answer but right and wrong leaves the two minutes where they were.
        let (desk, mut c, mut asker, n) = begins();
        let gate = desk.fake.gate.lock().unwrap();
        *desk.fake.says.lock().unwrap() = Some(Answer::Busy);
        sent(&desk, &c, &n, TRY);
        drop(gate);
        assert_eq!(c.hears(), json!({"answer": "busy", "question": n}));
        desk.ends(&mut asker, &mut c, declined("time"), "time");

        // The ten minutes run on.
        let (desk, mut c, mut asker, n) = begins();
        let gate = desk.fake.gate.lock().unwrap();
        sent(&desk, &c, &n, ALL);
        desk.ends(&mut asker, &mut c, declined("time"), "time");
        drop(gate);
        assert_eq!(c.hears(), json!({"answer": "unavailable", "question": n, "reason": "over"}));
    }

    /// The minute comes after three in a row that were seen and got no yes: not where
    /// a yes lies between them, nor for one that was taken back before it was shown.
    #[test]
    fn only_three_noes_in_a_row_make_the_long_pause() {
        let (desk, mut c) = Desk::new();
        let mut ends = |how: &str| {
            let mut asker = desk.restart();
            let line = c.hears();
            let n = &line["question"];
            assert_eq!(line["say"], "ask", "{how}: {line}");
            if how != "unseen" {
                c.says(&json!({"op": "asked", "question": n}), b"");
                until("shown", || desk.stage() == Some(Stage::Shown));
            }
            match how {
                "yes" => {
                    assert_eq!(c.approves(n, 0, RIGHT)["answer"], "right");
                    c.says(&json!({"op": "confirm", "question": n}), b"");
                    assert_eq!(asker.hears(), json!({"parameters": {}}));
                }
                "no" => {
                    c.says(&json!({"op": "decline", "question": n, "why": "person"}), b"");
                    assert_eq!(asker.hears(), declined("declined"));
                }
                _ => asker.goes(),
            }
            assert_eq!(c.hears()["say"], "ended");
            desk.is_free();
            let pause = desk.sessions.state().asked.pauses.get(&(KIM, None)).map_or(Duration::ZERO, |p| p.until - desk.fake.now());
            desk.fake.passes(pause);
            pause
        };
        let pauses: Vec<_> = ["no", "no", "yes", "no", "unseen", "unseen", "unseen", "taken back", "no", "no"].iter().map(|how| ends(how)).collect();
        assert_eq!(pauses, [PAUSE, PAUSE, Duration::ZERO, PAUSE, PAUSE, PAUSE, PAUSE, PAUSE, LONG_PAUSE, PAUSE]);
    }

    #[test]
    fn a_question_ends_at_each_limit_and_not_before() {
        let ms = Duration::from_millis;
        // Not shown within 2 s.
        let (desk, mut c) = Desk::new();
        let mut asker = desk.restart();
        let n = c.hears()["question"].clone();
        desk.fake.passes(SHOWN - ms(1));
        c.says(&json!({"op": "asked", "question": n}), b"");
        until("shown", || desk.stage() == Some(Stage::Shown));
        // 2 minutes from there, and again from a wrong password; from no other answer.
        for says in [None, Some(Answer::Busy), Some(Answer::Early(9)), Some(Answer::Unavailable("memory")), Some(Answer::Unavailable("not_allowed"))] {
            let is_wrong = says.is_none();
            *desk.fake.says.lock().unwrap() = says;
            desk.fake.passes(TRY - ms(1));
            assert!(c.approves(&n, 0, WRONG)["answer"] != "right" && desk.stage() == Some(Stage::Shown));
            if !is_wrong {
                desk.fake.passes(ms(1));
                desk.ends(&mut asker, &mut c, declined("time"), "time");
                break;
            }
        }
        for other in [Answer::Early(9), Answer::Unavailable("memory"), Answer::Unavailable("not_allowed"), Answer::Unavailable("error")] {
            desk.fake.passes(LONG_PAUSE);
            let (mut asker, n) = desk.shown(&mut c);
            desk.fake.passes(TRY - ms(1));
            *desk.fake.says.lock().unwrap() = Some(other);
            c.approves(&n, 0, WRONG);
            desk.fake.passes(ms(1));
            desk.ends(&mut asker, &mut c, declined("time"), "time");
        }
        // 10 minutes in all, whatever is tried; and also after a right one.
        for is_right in [false, true] {
            desk.fake.passes(LONG_PAUSE);
            let (mut asker, n) = desk.shown(&mut c);
            for _ in 0..5 {
                desk.fake.passes(seconds(119));
                desk.fake.tries[0].forget(&id(KIM as usize));
                assert_eq!(c.approves(&n, 0, WRONG)["answer"], "wrong");
            }
            desk.fake.passes(seconds(5) - ms(1));
            if is_right {
                desk.fake.tries[0].forget(&id(KIM as usize));
                assert_eq!(c.approves(&n, 0, RIGHT)["answer"], "right");
            } else {
                assert_eq!(desk.stage(), Some(Stage::Shown));
            }
            desk.fake.passes(ms(1));
            desk.ends(&mut asker, &mut c, declined("time"), "time");
        }
        // 2 s from a right one to the confirm.
        for (wait, reply, how) in [(CONFIRM - ms(1), json!({"parameters": {}}), "answered"), (CONFIRM, declined("time"), "time")] {
            desk.fake.passes(LONG_PAUSE);
            let (mut asker, n) = desk.shown(&mut c);
            assert_eq!(c.approves(&n, 0, RIGHT)["answer"], "right");
            desk.fake.passes(wait);
            c.says(&json!({"op": "confirm", "question": n}), b"");
            desk.ends(&mut asker, &mut c, reply, how);
        }
    }

    #[test]
    fn a_lock_a_sleep_and_somebody_else_in_front_end_it_and_other_writings_do_not() {
        for (what, reply) in [("lock", "locked"), ("sleep", "sleep"), ("behind", "behind"), ("nobody", "behind"), ("unknown", "failed")] {
            let (desk, mut c) = Desk::new();
            let (mut asker, _) = desk.shown(&mut c);
            // Another session's file, and this one's for another reason.
            for file in ["sessions/31", "seats/seat1", "sessions/3", "seats/seat0"] {
                desk.fake.writes(file);
            }
            std::thread::sleep(3 * LOOK);
            assert_eq!(desk.stage(), Some(Stage::Shown));
            match what {
                "lock" => desk.fake.locks(),
                "sleep" => desk.fake.sleeps(Duration::from_millis(1)),
                "unknown" => {
                    *desk.fake.locked.lock().unwrap() = None;
                    desk.fake.writes("sessions/3");
                }
                _ => {
                    *desk.fake.front.lock().unwrap() = (what == "behind").then(|| ("2".into(), 1001));
                    desk.fake.writes("seats/seat0");
                }
            }
            desk.ends(&mut asker, &mut c, declined(reply), reply);
        }
    }

    /// A sleep as short or as long as it likes, at each stage: no yes comes of it, and
    /// nothing that is typed after it is looked at.
    #[test]
    fn a_computer_that_sleeps_in_the_middle_ends_it() {
        for stage in ["sent", "shown", "right"] {
            for time in [Duration::from_millis(1), TRY, ALL, seconds(8 * 3600)] {
                let (desk, mut c) = Desk::new();
                let mut asker = desk.restart();
                let n = c.hears()["question"].clone();
                if stage != "sent" {
                    c.says(&json!({"op": "asked", "question": n}), b"");
                    until("shown", || desk.stage() == Some(Stage::Shown));
                }
                if stage == "right" {
                    assert_eq!(c.approves(&n, 0, RIGHT)["answer"], "right");
                }
                desk.fake.checked();
                desk.fake.sleeps(time);
                let reply = asker.hears();
                let how = c.hears()["how"].clone();
                assert_eq!(how, "sleep", "{stage} {time:?}");
                assert_eq!(reply, if stage == "sent" { not_asked("screen") } else { declined("sleep") }, "{stage} {time:?}");
                c.says(&json!({"op": "confirm", "question": n}), b"");
                assert_eq!(c.approves(&n, 0, RIGHT)["reason"], "over");
                assert!(desk.fake.checked().is_empty());
                c.goes();
            }
        }
    }

    /// Before the asker's thread has seen it: neither the password that comes first
    /// after it is looked at, nor does one count that was typed before it.
    #[test]
    fn a_sleep_ends_it_for_whoever_comes_first() {
        let (desk, mut c) = Desk::new();
        let (mut asker, n) = desk.shown(&mut c);
        // Its thread is held at a look, and the connection's comes first.
        let slow = desk.fake.slow_look.lock().unwrap();
        let looks = desk.fake.looks.load(Ordering::SeqCst);
        desk.fake.writes("sessions/3");
        until("a look", || desk.fake.looks.load(Ordering::SeqCst) > looks);
        desk.fake.sleeps(Duration::from_millis(1));
        assert_eq!(c.approves(&n, 0, RIGHT)["reason"], "over");
        assert!(desk.fake.checked().is_empty());
        drop(slow);
        desk.ends(&mut asker, &mut c, declined("sleep"), "sleep");
        // While the confirm is being looked at, after everything else was.
        desk.fake.passes(PAUSE);
        let (mut asker, n) = desk.shown(&mut c);
        assert_eq!(c.approves(&n, 0, RIGHT)["answer"], "right");
        *desk.fake.at_the_last_look.lock().unwrap() = Some(|f| f.sleeps(Duration::from_millis(1)));
        c.says(&json!({"op": "confirm", "question": n}), b"");
        desk.ends(&mut asker, &mut c, declined("sleep"), "sleep");
    }

    /// Nothing told the service of any of these: the look at the confirm finds them.
    #[test]
    fn at_the_confirm_everything_is_looked_at_once_more() {
        let changes: [Change; 6] = [
            ("locked", |f| *f.locked.lock().unwrap() = Some(true)),
            // Another session of theirs, and this one's number at somebody else's.
            ("behind", |f| *f.front.lock().unwrap() = Some(("2".into(), KIM))),
            ("behind", |f| *f.front.lock().unwrap() = Some((FRONT.into(), 1001))),
            ("sleep", |f| f.sleeps(Duration::from_millis(1))),
            // No administrator any more: both of them, and the one who typed alone.
            ("failed", |f| f.accounts.lock().unwrap().iter_mut().for_each(|r| r.admin = false)),
            ("failed", |f| f.accounts.lock().unwrap()[2].admin = false),
        ];
        for (how, change) in changes {
            let (desk, mut c) = Desk::new();
            let (mut asker, n) = desk.shown(&mut c);
            // Place 0 is anna's.
            assert_eq!(c.approves(&n, 0, RIGHT)["answer"], "right");
            // In one go with the confirm, so that no look comes between them.
            let state = desk.sessions.state();
            change(&desk.fake);
            c.says(&json!({"op": "confirm", "question": n}), b"");
            drop(state);
            desk.ends(&mut asker, &mut c, declined(how), how);
        }
    }

    #[test]
    fn a_word_out_of_its_turn_does_nothing() {
        let (desk, mut c) = Desk::new();
        let say = |c: &Compositor, op: &str, n: &Value| c.says(&json!({"op": op, "question": n, "why": "person"}), b"");
        // Before there is any.
        ["asked", "confirm", "decline"].iter().for_each(|op| say(&c, op, &json!(1)));
        let mut asker = desk.restart();
        let n = c.hears()["question"].clone();
        let other = json!(n.as_u64().unwrap() + 1);
        // No password before it is shown, and no yes without one.
        assert_eq!(c.approves(&n, 0, RIGHT)["reason"], "request");
        say(&c, "confirm", &n);
        c.hears_nothing_more();
        assert_eq!(desk.stage(), Some(Stage::Sent));
        say(&c, "asked", &n);
        say(&c, "confirm", &n);
        // Another number is no question of now.
        say(&c, "decline", &other);
        assert_eq!(c.approves(&other, 0, RIGHT)["reason"], "over");
        for place in [2, u64::MAX] {
            assert_eq!(c.approves(&n, place, RIGHT)["reason"], "request");
        }
        // No text.
        assert_eq!(c.approves(&n, 0, &[0xff, 0xfe])["reason"], "request");
        assert!(desk.fake.checked().is_empty(), "none of these was checked");
        assert_eq!((c.approves(&n, 0, WRONG)["answer"].clone(), desk.stage()), (json!("wrong"), Some(Stage::Shown)));
        say(&c, "confirm", &n);
        c.hears_nothing_more();
        assert_eq!(desk.stage(), Some(Stage::Shown), "a wrong password is no yes");
        assert_eq!(c.approves(&n, 1, RIGHT)["answer"], "right");
        // It does not go back, and no second password is taken.
        say(&c, "asked", &n);
        assert_eq!(c.approves(&n, 0, RIGHT)["reason"], "request");
        say(&c, "confirm", &n);
        desk.ends(&mut asker, &mut c, json!({"parameters": {}}), "answered");
        assert_eq!(desk.fake.checked().iter().map(|(who, _)| who.as_str()).collect::<Vec<_>>(), ["anna", "paul"]);
        // Once: a second confirm makes nothing.
        say(&c, "confirm", &n);
        assert_eq!(c.approves(&n, 0, RIGHT)["reason"], "over");
        c.goes();
    }

    /// The yes names the administrator whose password it was, for the one asker of
    /// this service's own.
    #[test]
    fn the_yes_is_that_of_the_one_whose_password_it_was() {
        for (place, who) in [(0, (1002, "anna")), (1, (1000, "paul"))] {
            let (desk, mut c) = Desk::new();
            let (sessions, fake) = (desk.sessions.clone(), desk.fake.clone());
            let near = c.near.try_clone().unwrap();
            let asking = std::thread::spawn(move || {
                let mut reply = None;
                ask(&sessions, fake, &Ask { what: What::AppData, uid: KIM, people: None, thing: None, app: None }, &|| false, &mut |r| {
                    // Before the desktop is told that it is over.
                    // SAFETY: one byte of ours.
                    let n = unsafe { libc::recv(near.as_raw_fd(), (&mut 0u8 as *mut u8).cast(), 1, libc::MSG_PEEK | libc::MSG_DONTWAIT) };
                    assert_eq!(n, -1, "the desktop heard it first");
                    reply.replace(r).is_none()
                });
                reply
            });
            let n = c.hears()["question"].clone();
            c.says(&json!({"op": "asked", "question": n}), b"");
            assert_eq!(c.approves(&n, place, RIGHT)["answer"], "right");
            c.says(&json!({"op": "confirm", "question": n}), b"");
            assert_eq!(asking.join().unwrap(), Some(Reply::Yes((who.0, who.1.into()))));
        }
    }

    #[test]
    fn a_yes_that_nobody_takes_is_none() {
        let (desk, mut c) = Desk::new();
        let (sessions, fake) = (desk.sessions.clone(), desk.fake.clone());
        let asking = std::thread::spawn(move || {
            ask(&sessions, fake, &Ask { what: What::AppData, uid: KIM, people: None, thing: None, app: None }, &|| false, &mut |_| false);
        });
        let n = c.hears()["question"].clone();
        c.says(&json!({"op": "asked", "question": n}), b"");
        assert_eq!(c.approves(&n, 0, RIGHT)["answer"], "right");
        c.says(&json!({"op": "confirm", "question": n}), b"");
        assert_eq!(c.hears()["how"], "withdrawn");
        asking.join().unwrap();
    }

    #[test]
    fn a_recovery_key_is_a_wrong_password_and_counts() {
        let (desk, mut c) = Desk::new();
        let (_asker, n) = desk.shown(&mut c);
        for wait in [0, 0, 60] {
            assert_eq!(c.approves(&n, 0, KEY), json!({"answer": "wrong", "question": n, "seconds": wait}));
        }
        assert_eq!(c.approves(&n, 0, KEY), json!({"answer": "early", "question": n, "seconds": 60}));
        assert!(desk.fake.checked().is_empty(), "it is not even tried");
        c.goes();
    }

    /// One count for the account that asks, whoever's password is tried, by its ID.
    #[test]
    fn wrong_tries_are_the_askers_own_and_slow_nobody_else() {
        let (desk, mut c) = Desk::new();
        let left = |dir: usize, who: &str| match desk.fake.tries[dir].enter(who, b"", Instant::now(), &|| false) {
            Err(tries::Refused::Early(s)) => s,
            _ => 0,
        };
        let kim = id(KIM as usize);
        let (asker, n) = desk.shown(&mut c);
        for (place, wait) in [(0, 0), (1, 0), (0, 60)] {
            assert_eq!(c.approves(&n, place, WRONG)["seconds"], wait);
        }
        // The other's password waits as well, and it is not looked at.
        desk.fake.checked();
        assert_eq!(c.approves(&n, 1, RIGHT), json!({"answer": "early", "question": n, "seconds": 60}));
        assert!(desk.fake.checked().is_empty());
        assert_eq!(left(0, &kim), 60);
        for who in ["anna", "paul", "kim", &id(1000), &id(1002)] {
            assert_eq!((left(0, who), left(1, who)), (0, 0), "{who}");
        }
        // The next question says so.
        asker.goes();
        assert_eq!(c.hears()["how"], "withdrawn");
        desk.is_free();
        desk.fake.passes(PAUSE);
        let _asker = desk.restart();
        let line = c.hears();
        assert_eq!(line["seconds"], 55);
        // A service that has started again knows it, from the folder alone.
        let dir = desk.fake.dir.join("tries-question");
        let after_a_start = || tries_in(&dir, &desk.fake.clock).enter(&kim, b"", Instant::now(), &|| false).err();
        assert!(matches!(after_a_start(), Some(tries::Refused::Early(55))));
        // A right one sets it back.
        let n = &line["question"];
        c.says(&json!({"op": "asked", "question": n}), b"");
        until("shown", || desk.stage() == Some(Stage::Shown));
        desk.fake.passes(seconds(55));
        assert_eq!(c.approves(n, 0, RIGHT)["answer"], "right");
        assert_eq!((left(0, &kim), dir.join(format!("{kim}.json")).exists()), (0, false));
        assert!(after_a_start().is_none());
    }

    #[test]
    fn an_administrator_in_front_gives_their_own_password_on_their_locks_count() {
        let (desk, mut c) = Desk::new();
        *desk.fake.front.lock().unwrap() = Some((FRONT.into(), 1000));
        for _ in 0..2 {
            desk.fake.tries[1].enter("paul", b"", Instant::now(), &|| false).unwrap().finish(tries::Said::Wrong);
        }
        let _asker = desk.asks(&call(json!({"what": "restart", "uid": 1000, "people": [1001]})));
        let line = c.hears();
        assert_eq!(line["by"], json!([{"name": "Paul", "user": "paul", "own": true}]));
        let n = &line["question"];
        c.says(&json!({"op": "asked", "question": n}), b"");
        assert_eq!(c.approves(n, 1, RIGHT)["reason"], "request", "there is nobody else");
        // The third in a row, with the two at the lock.
        assert_eq!(c.approves(n, 0, WRONG)["seconds"], 60);
        assert!(!desk.fake.dir.join("tries-question").exists());
    }

    #[test]
    fn each_answer_of_the_check_has_its_word() {
        let (desk, mut c) = Desk::new();
        let (_asker, n) = desk.shown(&mut c);
        for (says, line) in [
            (Answer::Busy, json!({"answer": "busy"})),
            (Answer::Unavailable("memory"), json!({"answer": "unavailable", "reason": "memory"})),
            (Answer::Unavailable("account"), json!({"answer": "unavailable", "reason": "account"})),
            (Answer::Unavailable("image"), json!({"answer": "unavailable", "reason": "image"})),
            (Answer::Unavailable("repair"), json!({"answer": "unavailable", "reason": "repair"})),
            (Answer::Unavailable("error"), json!({"answer": "unavailable", "reason": "error"})),
            // One that no line has.
            (Answer::Unavailable("changed"), json!({"answer": "unavailable", "reason": "error"})),
            (Answer::Unavailable("not_allowed"), json!({"answer": "unavailable", "reason": "not_administrator"})),
        ] {
            *desk.fake.says.lock().unwrap() = Some(says);
            let mut line = line;
            line["question"] = n.clone();
            // Right, had it been looked at only as a password.
            assert_eq!(c.approves(&n, 0, RIGHT), line);
            assert_eq!(desk.stage(), Some(Stage::Shown));
        }
    }

    /// A stop of the service waits for what is held here (own.rs, `Requests`).
    #[test]
    fn only_from_a_right_password_on_is_a_stop_held_up() {
        let (desk, mut c) = Desk::new();
        let held = || desk.sessions.state().asked.standing.as_ref().and_then(|q| q._holds.as_ref().map(|h| h.1));
        let (mut asker, n) = desk.shown(&mut c);
        c.approves(&n, 0, WRONG);
        assert_eq!(held(), None);
        c.approves(&n, 0, RIGHT);
        let number = held().unwrap();
        assert!(own::tests::is_waited_for(number));
        desk.fake.passes(CONFIRM);
        desk.ends(&mut asker, &mut c, declined("time"), "time");
        assert!(!own::tests::is_waited_for(number));
    }

    /// Though the one before is still open: its place is what counts.
    #[test]
    fn a_connection_that_is_replaced_takes_its_question_with_it() {
        let (desk, mut old) = Desk::new();
        let (mut asker, n) = desk.shown(&mut old);
        assert_eq!(old.approves(&n, 0, RIGHT)["answer"], "right");
        let mut new = Compositor::connects(&desk.sessions, FRONT, 2);
        old.says(&json!({"op": "confirm", "question": n}), b"");
        desk.ends(&mut asker, &mut old, declined("failed"), "failed");
        new.hears_nothing_more();
        // Nor can one connection answer for another's question.
        desk.fake.passes(PAUSE);
        let (_asker, n) = desk.shown(&mut new);
        old.says(&json!({"op": "decline", "question": n, "why": "person"}), b"");
        assert_eq!(old.approves(&n, 0, RIGHT)["reason"], "over");
        assert_eq!(desk.stage(), Some(Stage::Shown));
    }

    #[test]
    fn a_question_that_cannot_be_said_was_never_asked() {
        let desk = Desk { fake: Fake::new(family()), sessions: Sessions::switched_on() };
        let (_near, mut far) = UnixStream::pair().unwrap();
        // Its buffer full, so that no line is taken.
        far.set_nonblocking(true).unwrap();
        while far.write(&[0; 4096]).is_ok() {}
        far.set_nonblocking(false).unwrap();
        let out = Arc::new(Out::new(&far, pidfd().as_raw_fd(), Duration::from_millis(100)).unwrap());
        desk.sessions.spoke(FRONT, between::Who::Person("kim".into()), 2, &out);
        assert_eq!(desk.restart().hears(), not_asked("failed"));
        desk.is_free();
    }
}
