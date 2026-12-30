//! What the login service says, and what it is told.
//!
//! Our session is to be locked: its own "Lock" signal, which other programs ask the login
//! service for, locks by the same rule as the key (lock.rs, `lock_order`). "Unlock" is ignored:
//! only the password opens (docs/proposals/lock-and-sign-in.md, section 7).
//!
//! The machine sleeps: it says so before it does, and waits for the same kind of line, held for
//! a sleep. The compositor holds one all the time, and lets it go once nothing of the desktop is
//! on a screen (lock.rs). A new one is taken as the machine is awake again, and asked for again
//! every `AGAIN` while it is refused. The word that it is awake says whether its own clock woke
//! it, to look at the battery (T2683): the base system's file says so (`WOKE_BY`), which is read
//! here, before that word is passed on.
//!
//! The machine stops or starts anew (T426; specs/34-session.md, section 5): the
//! login service says so to whoever asks, and waits for the lines that they hold
//! ("delay"), 5 s at the most, before anything is stopped. The compositor holds one
//! until what is open is on the disk (restore.rs), and no longer than `HOLDS`.
//!
//! - **On a thread of its own,** since the bus may take its time. It has nothing of
//!   the compositor's but a channel to it.
//! - **Who says it** is the login service itself: it is followed by its connection. One
//!   that starts again has another: that one is heard from then on, is asked whether the
//!   machine stops already, gives a new line, and is told again whether nobody is there.
//! - **It may be taken back:** the end did not happen. That is told first, and then a
//!   new line is taken. A line that is refused is a warning in the log: the next end
//!   is told all the same, and waits for nobody.
//! - **Nobody is there** (away.rs) is told to it, of our own session, in the order it is
//!   said. A refusal is one line in the log. It says that the machine is awake again.
//! - **Our screen is locked** (lock.rs, `hint`) is told to it in the same way, and the newest
//!   word to a login service that starts again.
//! - **No answer within `LIMIT`:** the same from the start, on a new connection.
//! - **Without it** (no bus, no such service, or one that went) the log says so once, and
//!   the compositor's own order to stop is the word. An end that it told before stands,
//!   since the bus may be ending with the machine: it is over by itself (restore.rs,
//!   `STAYS`).

use std::{
    ffi::OsString,
    fs::OpenOptions,
    future::poll_fn,
    io::{self, Read},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    pin::Pin,
    task::{Context, Poll},
    thread,
    time::Duration,
};

use smithay::reexports::calloop::{
    LoopHandle,
    channel::{Event, Sender, channel},
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use zbus::{
    Connection, MatchRule, Message, MessageStream, Proxy,
    export::futures_core::Stream,
    message::Type,
    zvariant::{OwnedFd, OwnedObjectPath, OwnedValue},
};

use crate::state::Comp;

/// How long the line is held at the most: the 5 s are for all lines together.
const HOLDS: Duration = Duration::from_secs(2);
/// How long the bus and the login service have for an answer.
const LIMIT: Duration = Duration::from_secs(10);
/// How long after a line for a sleep was refused it is asked for again.
const AGAIN: Duration = Duration::from_secs(5);
/// What the base system puts there before the login service says that a sleep is over, where the
/// computer woke by its own clock; at any other wake there is no such file.
const WOKE_BY: &str = "/run/rouge/sleep/woke-by";
const BY_CLOCK: &[u8] = br#"{"woke_by":"clock"}"#;

const BUS: &str = "org.freedesktop.DBus";
const LOGIN: &str = "org.freedesktop.login1";
const PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";

/// What the login service is told of our own session.
#[derive(Clone, Copy)]
pub enum Say {
    /// Nobody is there (away.rs).
    Nobody(bool),
    /// The screen is locked (lock.rs).
    Locked(bool),
}

enum Told {
    /// With our line, which is let go as it is dropped.
    Ends(Option<OwnedFd>),
    TakenBack,
    /// The machine is about to sleep, with our line for that.
    Sleeps(Option<OwnedFd>),
    /// The machine is awake, after a sleep or one that was called off; whether its clock woke it.
    Awake(bool),
    /// We hold a line for the next sleep.
    Held,
    /// Our session is to be locked.
    Lock,
}

/// What there is to do next, on the thread.
enum Next {
    /// A word of the login service's.
    Said(Message),
    /// One about our session.
    Ours(Message),
    /// Its name has another connection, or none.
    Owner(Message),
    Says(Say),
    /// It is time to ask again for the line for a sleep.
    Again,
}

/// What one start of the login service is heard on.
struct Words {
    manager: MessageStream,
    /// Our session's. None: it does not say which that is.
    session: Option<MessageStream>,
}

/// What stands, whichever connection it is said on.
#[derive(Default)]
struct Held {
    line: Option<OwnedFd>,
    is_ending: bool,
    /// The line for a sleep, until that is told.
    sleep: Option<OwnedFd>,
    is_sleeping: bool,
    /// The file that says what woke the computer.
    woke_by: PathBuf,
    /// The log has it that a line for a sleep was refused.
    is_sleep_refused: bool,
    /// What was said last, of each.
    is_nobody: Option<bool>,
    is_locked: Option<bool>,
    is_refused: bool,
    is_lock_refused: bool,
}

/// Whether the file says, whole and plainly, that the clock woke the computer. Anything else, and
/// no file, is a person's wake.
fn is_clock_wake(file: &Path) -> bool {
    let read = || -> io::Result<Vec<u8>> {
        // Not waited for, whatever stands there.
        let file = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY).open(file)?;
        if !file.metadata()?.is_file() {
            return Ok(Vec::new());
        }
        let mut text = Vec::new();
        // One byte more than the line with its end, so that a longer one is seen to be.
        file.take(BY_CLOCK.len() as u64 + 2).read_to_end(&mut text)?;
        Ok(text)
    };
    read().is_ok_and(|text| text.strip_suffix(b"\n").unwrap_or(&text) == BY_CLOCK)
}

/// What is sent to it is told of our session. `woke_by`: instead of the base system's file (the
/// check's).
pub fn start(handle: &LoopHandle<'static, Comp>, woke_by: Option<OsString>) -> Result<UnboundedSender<Say>, String> {
    let (tell, told) = channel();
    handle
        .insert_source(told, |event, _, state| match event {
            Event::Msg(Told::Ends(line)) => state.end_told("the login service", false, HOLDS, Box::new(move || drop(line))),
            Event::Msg(Told::TakenBack) => state.end_taken_back(),
            Event::Msg(Told::Sleeps(line)) => state.sleep_coming(line),
            Event::Msg(Told::Awake(is_by_clock)) => state.sleep_over(is_by_clock),
            Event::Msg(Told::Held) => state.sleep_held(),
            // (Refused, it says so in the log.)
            Event::Msg(Told::Lock) => drop(state.lock_order("the login service")),
            // (The thread has ended, and said why in the log.)
            Event::Closed => state.sleep_unheard(),
        })
        .map_err(|e| e.to_string())?;
    let (say, mut says) = unbounded_channel();
    let follows = move || {
        // (What it hands to a thread of its own is seldom, and that one goes at once.)
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().thread_keep_alive(Duration::from_millis(1)).build();
        let woke_by = woke_by.map_or_else(|| WOKE_BY.into(), PathBuf::from);
        let (mut held, mut is_late) = (Held { woke_by, ..Held::default() }, false);
        let followed = runtime.map_err(zbus::Error::from).and_then(|runtime| {
            loop {
                match runtime.block_on(follow(&tell, &mut says, &mut held)) {
                    Err(zbus::Error::InputOutput(e)) if e.kind() == io::ErrorKind::TimedOut => {
                        if !std::mem::replace(&mut is_late, true) {
                            tracing::warn!("the login service or the bus does not answer: it is asked again on a new connection");
                        }
                    }
                    over => break over,
                }
            }
        });
        if let Err(e) = followed {
            tracing::warn!("the login service does not tell us when the machine stops, and is not told that nobody is there or that the screen is locked: {e}");
        }
    };
    thread::Builder::new().name("login".into()).spawn(follows).map(|_| say).map_err(|e| e.to_string())
}

async fn follow(tell: &Sender<Told>, says: &mut UnboundedReceiver<Say>, held: &mut Held) -> zbus::Result<()> {
    let (bus, mut owners, mut owner) = in_time(async {
        let bus = Connection::system().await?;
        // Heard before it is asked who has the name, so that no change of it is missed.
        let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
        let owners = MessageStream::for_match_rule(rule.arg(0, LOGIN)?.build(), &bus, None).await?;
        let owner = owner_now(&bus).await?;
        zbus::Result::Ok((bus, owners, owner))
    })
    .await??;
    let login = Proxy::new(&bus, LOGIN, PATH, MANAGER).await?;
    let ours = Proxy::new(&bus, LOGIN, "/org/freedesktop/login1/session/auto", "org.freedesktop.login1.Session").await?;
    let mut words = in_time(begin(&login, &ours, &owner, tell, held)).await??;
    let mut again = None;
    loop {
        if held.sleep.is_some() || held.is_sleeping || words.is_none() {
            again = None;
        } else if again.is_none() {
            again = Some(Box::pin(tokio::time::sleep(AGAIN)));
        }
        let next = poll_fn(|cx| {
            // (What it said before its name went is taken first.)
            if let Some(words) = &mut words {
                if let Poll::Ready(word) = next_of(&mut words.manager, cx) {
                    return Poll::Ready(word.map(Next::Said));
                }
                if let Some(session) = &mut words.session
                    && let Poll::Ready(word) = next_of(session, cx)
                {
                    return Poll::Ready(word.map(Next::Ours));
                }
            }
            if let Poll::Ready(change) = next_of(&mut owners, cx) {
                return Poll::Ready(change.map(Next::Owner));
            }
            if let Some(at) = &mut again
                && at.as_mut().poll(cx).is_ready()
            {
                return Poll::Ready(Ok(Next::Again));
            }
            let gone = || zbus::Error::Failure("the compositor is gone".into());
            says.poll_recv(cx).map(|said| said.map(Next::Says).ok_or_else(gone))
        });
        let told = match next.await? {
            Next::Said(word) => match word.header().member().map(|m| m.as_str()) {
                Some("PrepareForShutdown") if word.body().deserialize()? => Told::Ends(held.line.take()),
                Some("PrepareForShutdown") => Told::TakenBack,
                Some("PrepareForSleep") if word.body().deserialize()? => Told::Sleeps(held.sleep.take()),
                Some("PrepareForSleep") => Told::Awake(is_clock_wake(&held.woke_by)),
                _ => continue,
            },
            Next::Ours(word) => match word.header().member().map(|m| m.as_str()) {
                Some("Lock") => Told::Lock,
                Some("Unlock") => {
                    tracing::info!("the login service says to unlock: ignored, only the password opens");
                    continue;
                }
                _ => continue,
            },
            Next::Owner(change) => {
                let (_, _, new): (String, String, String) = change.body().deserialize()?;
                // (It may have had the name as it was asked for.)
                if new != owner {
                    owner = new;
                    words = in_time(begin(&login, &ours, &owner, tell, held)).await??;
                }
                continue;
            }
            Next::Says(say) => {
                match say {
                    Say::Nobody(is_so) => held.is_nobody = Some(is_so),
                    Say::Locked(is_so) => held.is_locked = Some(is_so),
                }
                in_time(hint(&ours, say, held)).await?;
                continue;
            }
            Next::Again => {
                again = None;
                in_time(take_sleep(&login, tell, held)).await?;
                continue;
            }
        };
        let is_taken_back = matches!(told, Told::TakenBack);
        match told {
            Told::Ends(_) => held.is_ending = true,
            Told::TakenBack => held.is_ending = false,
            Told::Sleeps(_) => held.is_sleeping = true,
            Told::Awake(_) => held.is_sleeping = false,
            Told::Held | Told::Lock => {}
        }
        let is_awake = matches!(told, Told::Awake(_));
        if tell.send(told).is_err() {
            return Ok(());
        }
        if is_taken_back {
            held.line = in_time(line_of(&login)).await?;
        }
        if is_awake {
            in_time(take_sleep(&login, tell, held)).await?;
        }
    }
}

/// Takes the line for the next sleep, and says so.
async fn take_sleep(login: &Proxy<'_>, tell: &Sender<Told>, held: &mut Held) {
    let line = login.call("Inhibit", &("sleep", "Rouge", "The screen is locked first", "delay")).await;
    match line {
        Ok(line) => {
            held.sleep = Some(line);
            // (Nobody to tell is seen at the next word.)
            let _ = tell.send(Told::Held);
        }
        Err(e) => {
            if !std::mem::replace(&mut held.is_sleep_refused, true) {
                tracing::warn!("the login service gives us no line for a sleep, and may not wait for the locked screen: {e}");
            }
        }
    }
}

/// What it does in time, or an error that says it did not.
pub async fn in_time<T>(work: impl Future<Output = T>) -> zbus::Result<T> {
    tokio::time::timeout(LIMIT, work).await.map_err(|e| io::Error::from(e).into())
}

/// The connection that has the login service's name, or "". Asked of the bus, which starts nothing for it.
async fn owner_now(bus: &Connection) -> zbus::Result<String> {
    match bus.call_method(Some(BUS), "/org/freedesktop/DBus", Some(BUS), "GetNameOwner", &(LOGIN,)).await {
        Ok(reply) => reply.body().deserialize(),
        Err(zbus::Error::MethodError(name, ..)) if name.as_str() == "org.freedesktop.DBus.Error.NameHasNoOwner" => Ok(String::new()),
        Err(e) => Err(e),
    }
}

/// With the connection that has the name now: what it says from here on. None without one.
async fn begin(login: &Proxy<'_>, ours: &Proxy<'_>, owner: &str, tell: &Sender<Told>, held: &mut Held) -> zbus::Result<Option<Words>> {
    if owner.is_empty() {
        return Ok(None);
    }
    // Heard before anything is asked, so that no word is missed.
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(owner)?.path(PATH)?.interface(MANAGER)?.build();
    let manager = MessageStream::for_match_rule(rule, login.connection(), None).await?;
    let session = session_words(login, owner).await;
    let session = session.inspect_err(|e| tracing::warn!("the login service does not say which session is ours, and cannot ask for the lock: {e}")).ok();
    if !held.is_ending {
        if is_preparing(login.connection(), owner, "PreparingForShutdown").await {
            held.is_ending = true;
            // (Nobody to tell is seen at the next word.)
            let _ = tell.send(Told::Ends(held.line.take()));
        } else if let Some(line) = line_of(login).await {
            held.line = Some(line);
        }
    }
    // A line of another start of it is worth nothing.
    held.sleep = None;
    if is_preparing(login.connection(), owner, "PreparingForSleep").await {
        if !std::mem::replace(&mut held.is_sleeping, true) {
            let _ = tell.send(Told::Sleeps(None));
        }
    } else {
        if std::mem::take(&mut held.is_sleeping) {
            let _ = tell.send(Told::Awake(is_clock_wake(&held.woke_by)));
        }
        take_sleep(login, tell, held).await;
    }
    for say in [held.is_nobody.map(Say::Nobody), held.is_locked.map(Say::Locked)].into_iter().flatten() {
        hint(ours, say, held).await;
    }
    Ok(Some(Words { manager, session }))
}

/// What is said of our session alone. (Its signals are sent from its own path, not from "auto".)
async fn session_words(login: &Proxy<'_>, owner: &str) -> zbus::Result<MessageStream> {
    let path: OwnedObjectPath = login.call("GetSession", &("auto",)).await?;
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(owner)?.path(path.as_ref())?.interface("org.freedesktop.login1.Session")?.build();
    MessageStream::for_match_rule(rule.to_owned(), login.connection(), None).await
}

/// Whether the machine stops or sleeps already, by the property `of` that.
async fn is_preparing(bus: &Connection, owner: &str, of: &str) -> bool {
    let said = bus.call_method(Some(owner), PATH, Some("org.freedesktop.DBus.Properties"), "Get", &(MANAGER, of)).await;
    let is_so = said.and_then(|said| Ok(bool::try_from(said.body().deserialize::<OwnedValue>()?)?));
    is_so.unwrap_or_else(|e| {
        tracing::warn!("the login service does not say what it prepares for ({of}): {e}");
        false
    })
}

async fn hint(ours: &Proxy<'_>, say: Say, held: &mut Held) {
    let (method, is_so, is_refused, what) = match say {
        Say::Nobody(is_so) => ("SetIdleHint", is_so, &mut held.is_refused, "nobody is there"),
        Say::Locked(is_so) => ("SetLockedHint", is_so, &mut held.is_lock_refused, "the screen is locked"),
    };
    let r: zbus::Result<()> = ours.call(method, &(is_so,)).await;
    if let Err(e) = r
        && !std::mem::replace(is_refused, true)
    {
        tracing::warn!("the login service does not take from us whether {what}: {e}");
    }
}

pub fn next_of(stream: &mut MessageStream, cx: &mut Context<'_>) -> Poll<zbus::Result<Message>> {
    let gone = || zbus::Error::Failure("the bus is gone".into());
    Pin::new(stream).poll_next(cx).map(|next| next.ok_or_else(gone)?)
}

async fn line_of(login: &Proxy<'_>) -> Option<OwnedFd> {
    let line = login.call("Inhibit", &("shutdown", "Rouge", "The open windows are kept", "delay")).await;
    line.map_err(|e| tracing::warn!("the login service gives us no line, and does not wait for us as the machine stops: {e}")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_woke_it_only_where_the_file_says_so_plainly() {
        let folder = std::env::temp_dir().join(format!("rouge-woke-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("woke-by");
        assert!(!is_clock_wake(&file), "none there");
        for (words, is_so) in [
            ("{\"woke_by\":\"clock\"}\n", true),
            ("{\"woke_by\":\"clock\"}", true),
            ("{\"woke_by\":\"clock\"}\n\n", false),
            ("{\"woke_by\":\"clock\"} ", false),
            ("{\"woke_by\":\"clock\"}x", false),
            ("{\"woke_by\":\"lid\"}\n", false),
            ("{ \"woke_by\": \"clock\" }\n", false),
            ("{\"woke_by\":\"clock\"", false),
            ("clock\n", false),
            ("", false),
        ] {
            std::fs::write(&file, words).unwrap();
            assert_eq!(is_clock_wake(&file), is_so, "{words:?}");
        }
        std::fs::write(&file, "{\"woke_by\":\"clock\"}".repeat(1000)).unwrap();
        assert!(!is_clock_wake(&file), "too long");
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        assert!(!is_clock_wake(&file), "a folder");
        std::fs::remove_dir(&file).unwrap();
        // A pipe with nobody to write is not waited for.
        let path = std::ffi::CString::new(file.as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: the path is NUL-terminated.
        assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
        assert!(!is_clock_wake(&file), "a pipe");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
