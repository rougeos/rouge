//! The machine stops or starts anew (T426; specs/34-session.md, section 5): the
//! login service says so to whoever asks, and waits for the lines that they hold
//! ("delay"), 5 s at the most, before anything is stopped. The compositor holds one
//! until what is open is on the disk (restore.rs).
//!
//! - **On a thread of its own,** since the bus may take its time. It has nothing of
//!   the compositor's but a channel to it.
//! - **Who says it** is the login service itself: the library takes the signal from
//!   the one that has its name on the bus, and from nobody else.
//! - **It may be taken back:** the end did not happen. A new line is taken before
//!   that is told.
//! - **Without it** (no bus, no such service) the log says so once, and the
//!   compositor's own order to stop is the word.

use std::thread;

use smithay::reexports::calloop::{
    LoopHandle,
    channel::{Event, Sender, channel},
};
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::OwnedFd,
};

use crate::state::Comp;

enum Told {
    /// With our line, which is let go as it is dropped.
    Ends(Option<OwnedFd>),
    TakenBack,
}

pub fn start(handle: &LoopHandle<'static, Comp>) -> Result<(), String> {
    let (tell, told) = channel();
    handle
        .insert_source(told, |event, _, state| match event {
            Event::Msg(Told::Ends(line)) => state.end_told("the login service", false, Box::new(move || drop(line))),
            Event::Msg(Told::TakenBack) => state.end_taken_back(),
            Event::Closed => {}
        })
        .map_err(|e| e.to_string())?;
    let follows = move || {
        if let Err(e) = follow(&tell) {
            tracing::warn!("the login service does not tell us when the machine stops: {e}");
        }
    };
    thread::Builder::new().name("login".into()).spawn(follows).map(|_| ()).map_err(|e| e.to_string())
}

fn follow(tell: &Sender<Told>) -> zbus::Result<()> {
    let bus = Connection::system()?;
    let login = Proxy::new(&bus, "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager")?;
    // Heard before the line is taken, so that none is missed.
    let words = login.receive_signal("PrepareForShutdown")?;
    let mut line = Some(line_of(&login)?);
    for word in words {
        let told = if word.body().deserialize()? {
            Told::Ends(line.take())
        } else {
            line = Some(line_of(&login)?);
            Told::TakenBack
        };
        if tell.send(told).is_err() {
            break;
        }
    }
    Ok(())
}

fn line_of(login: &Proxy) -> zbus::Result<OwnedFd> {
    login.call("Inhibit", &("shutdown", "Rouge", "The open windows are kept", "delay"))
}
