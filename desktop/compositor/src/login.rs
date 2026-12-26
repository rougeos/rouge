//! What the login service says, and what it is told.
//!
//! The machine stops or starts anew (T426; specs/34-session.md, section 5): the
//! login service says so to whoever asks, and waits for the lines that they hold
//! ("delay"), 5 s at the most, before anything is stopped. The compositor holds one
//! until what is open is on the disk (restore.rs), and no longer than `HOLDS`.
//!
//! - **On a thread of its own,** since the bus may take its time. It has nothing of
//!   the compositor's but a channel to it.
//! - **Who says it** is the login service itself: the library takes the signal from
//!   the one that has its name on the bus, and from nobody else.
//! - **It may be taken back:** the end did not happen. That is told first, and then a
//!   new line is taken. A line that is refused is a warning in the log: the next end
//!   is told all the same, and waits for nobody.
//! - **Nobody is there** (away.rs) is told to it, of our own session, in the order it is
//!   said. A refusal is one line in the log. It says that the machine is awake again.
//! - **Without it** (no bus, no such service, or one that went) the log says so once, and
//!   the compositor's own order to stop is the word. An end that it told before stands,
//!   since the bus may be ending with the machine: it is over by itself (restore.rs,
//!   `STAYS`).

use std::{
    future::poll_fn,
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
use zbus::{Connection, Proxy, export::futures_core::Stream, proxy::SignalStream, zvariant::OwnedFd};

use crate::state::Comp;

/// How long the line is held at the most: the 5 s are for all lines together.
const HOLDS: Duration = Duration::from_secs(2);

enum Told {
    /// With our line, which is let go as it is dropped.
    Ends(Option<OwnedFd>),
    TakenBack,
    /// The machine is awake, after a sleep or one that was called off.
    Awake,
}

/// What there is to do next, on the thread.
enum Next {
    Ends(bool),
    Sleeps(bool),
    IsNobody(bool),
}

/// What is sent to it says whether nobody is there.
pub fn start(handle: &LoopHandle<'static, Comp>) -> Result<UnboundedSender<bool>, String> {
    let (tell, told) = channel();
    handle
        .insert_source(told, |event, _, state| match event {
            Event::Msg(Told::Ends(line)) => state.end_told("the login service", false, HOLDS, Box::new(move || drop(line))),
            Event::Msg(Told::TakenBack) => state.end_taken_back(),
            Event::Msg(Told::Awake) => state.away_woke(),
            Event::Closed => {}
        })
        .map_err(|e| e.to_string())?;
    let (say, says) = unbounded_channel();
    let follows = move || {
        // (What it hands to a thread of its own is seldom, and that one goes at once.)
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().thread_keep_alive(Duration::from_millis(1)).build();
        if let Err(e) = runtime.map_err(zbus::Error::from).and_then(|r| r.block_on(follow(&tell, says))) {
            tracing::warn!("the login service does not tell us when the machine stops, and is not told that nobody is there: {e}");
        }
    };
    thread::Builder::new().name("login".into()).spawn(follows).map(|_| say).map_err(|e| e.to_string())
}

async fn follow(tell: &Sender<Told>, mut says: UnboundedReceiver<bool>) -> zbus::Result<()> {
    let bus = Connection::system().await?;
    let login = Proxy::new(&bus, "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager").await?;
    let ours = Proxy::new(&bus, "org.freedesktop.login1", "/org/freedesktop/login1/session/auto", "org.freedesktop.login1.Session").await?;
    // Heard before the line is taken, so that none is missed.
    let mut ends = login.receive_signal("PrepareForShutdown").await?;
    let mut sleeps = login.receive_signal("PrepareForSleep").await?;
    let mut line = line_of(&login).await;
    let mut is_refused = false;
    loop {
        let next = poll_fn(|cx| {
            if let Poll::Ready(word) = word_of(&mut ends, cx) {
                return Poll::Ready(word.map(Next::Ends));
            }
            if let Poll::Ready(word) = word_of(&mut sleeps, cx) {
                return Poll::Ready(word.map(Next::Sleeps));
            }
            let gone = || zbus::Error::Failure("the compositor is gone".into());
            says.poll_recv(cx).map(|said| said.map(Next::IsNobody).ok_or_else(gone))
        });
        let told = match next.await? {
            Next::Ends(true) => Told::Ends(line.take()),
            Next::Ends(false) => Told::TakenBack,
            Next::Sleeps(true) => continue,
            Next::Sleeps(false) => Told::Awake,
            Next::IsNobody(is_so) => {
                let r: zbus::Result<()> = ours.call("SetIdleHint", &(is_so,)).await;
                if let Err(e) = r
                    && !std::mem::replace(&mut is_refused, true)
                {
                    tracing::warn!("the login service does not take from us whether nobody is there: {e}");
                }
                continue;
            }
        };
        let is_taken_back = matches!(told, Told::TakenBack);
        if tell.send(told).is_err() {
            return Ok(());
        }
        if is_taken_back {
            line = line_of(&login).await;
        }
    }
}

/// The next word of a signal that says one thing, yes or no.
fn word_of(signal: &mut SignalStream<'_>, cx: &mut Context<'_>) -> Poll<zbus::Result<bool>> {
    let gone = || zbus::Error::Failure("the bus is gone".into());
    Pin::new(signal).poll_next(cx).map(|word| word.ok_or_else(gone)?.body().deserialize())
}

async fn line_of(login: &Proxy<'_>) -> Option<OwnedFd> {
    let line = login.call("Inhibit", &("shutdown", "Rouge", "The open windows are kept", "delay")).await;
    line.map_err(|e| tracing::warn!("the login service gives us no line, and does not wait for us as the machine stops: {e}")).ok()
}
