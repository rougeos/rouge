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
//! - **Without it** (no bus, no such service, or one that went) the log says so once, and
//!   the compositor's own order to stop is the word. An end that it told before stands,
//!   since the bus may be ending with the machine: it is over by itself (restore.rs,
//!   `STAYS`).

use std::{future::poll_fn, pin::Pin, thread, time::Duration};

use smithay::reexports::calloop::{
    LoopHandle,
    channel::{Event, Sender, channel},
};
use zbus::{Connection, Proxy, export::futures_core::Stream, zvariant::OwnedFd};

use crate::state::Comp;

/// How long the line is held at the most: the 5 s are for all lines together.
const HOLDS: Duration = Duration::from_secs(2);

enum Told {
    /// With our line, which is let go as it is dropped.
    Ends(Option<OwnedFd>),
    TakenBack,
}

pub fn start(handle: &LoopHandle<'static, Comp>) -> Result<(), String> {
    let (tell, told) = channel();
    handle
        .insert_source(told, |event, _, state| match event {
            Event::Msg(Told::Ends(line)) => state.end_told("the login service", false, HOLDS, Box::new(move || drop(line))),
            Event::Msg(Told::TakenBack) => state.end_taken_back(),
            Event::Closed => {}
        })
        .map_err(|e| e.to_string())?;
    let follows = move || {
        // (What it hands to a thread of its own is seldom, and that one goes at once.)
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().thread_keep_alive(Duration::from_millis(1)).build();
        if let Err(e) = runtime.map_err(zbus::Error::from).and_then(|r| r.block_on(follow(&tell))) {
            tracing::warn!("the login service does not tell us when the machine stops: {e}");
        }
    };
    thread::Builder::new().name("login".into()).spawn(follows).map(|_| ()).map_err(|e| e.to_string())
}

async fn follow(tell: &Sender<Told>) -> zbus::Result<()> {
    let bus = Connection::system().await?;
    let login = Proxy::new(&bus, "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager").await?;
    // Heard before the line is taken, so that none is missed.
    let mut words = login.receive_signal("PrepareForShutdown").await?;
    let mut line = line_of(&login).await;
    while let Some(word) = poll_fn(|cx| Pin::new(&mut words).poll_next(cx)).await {
        let ends = word.body().deserialize()?;
        if tell.send(if ends { Told::Ends(line.take()) } else { Told::TakenBack }).is_err() {
            return Ok(());
        }
        if !ends {
            line = line_of(&login).await;
        }
    }
    Err(zbus::Error::Failure("the bus is gone".into()))
}

async fn line_of(login: &Proxy<'_>) -> Option<OwnedFd> {
    let line = login.call("Inhibit", &("shutdown", "Rouge", "The open windows are kept", "delay")).await;
    line.map_err(|e| tracing::warn!("the login service gives us no line, and does not wait for us as the machine stops: {e}")).ok()
}
