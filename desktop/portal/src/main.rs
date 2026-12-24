//! `rouge-portal`: the desktop's portal backend, one session service for the portals that show or
//! hold something of the desktop's (README.md). An app reaches it through the portal's front end.
//!
//! Each interface is a module with its own state: none waits for another, none shares a lock, and a
//! panic in a call ends that call alone.
#![cfg_attr(test, allow(clippy::arithmetic_side_effects, clippy::expect_used, clippy::indexing_slicing))]

mod appearance;
mod awake;
mod bus;
mod dialogs;
mod settings;
mod store;

use std::fmt::Display;
use std::future::poll_fn;
use std::io::Write;
use std::path::PathBuf;
use std::pin::pin;
use std::process::ExitCode;
use std::task::Poll;
use std::time::Duration;

use tokio::sync::{mpsc, watch};
use zbus::fdo::RequestNameFlags;
use zbus::object_server::SignalEmitter;

use crate::appearance::Appearance;
use crate::awake::Awake;
use crate::bus::Ways;
use crate::dialogs::Dialogs;

const NAME: &str = "org.freedesktop.impl.portal.desktop.rouge";
const PATH: &str = "/org/freedesktop/portal/desktop";
/// How long the first read of the file may hold up the start. The front end waits for this program
/// as it starts itself, and apps wait for the front end.
const FIRST_READ: Duration = Duration::from_millis(500);
/// How much may wait for a module's task. Past it, nothing more is read from the bus.
const EVENTS: usize = 32;

fn main() -> ExitCode {
    let Some(folder) = folder() else {
        say("usage: rouge-portal [--folder FOLDER] (by default ~/config/desktop)");
        return ExitCode::from(2);
    };
    match start(folder) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            say(error);
            ExitCode::FAILURE
        }
    }
}

/// A line for the journal. When it cannot be written there is nobody to tell, and nothing stops for
/// it (`eprintln!` would panic).
fn say(line: impl Display) {
    let _ = std::io::stderr().write_all(format!("rouge-portal: {line}\n").as_bytes());
}

/// The folder of the desktop's own settings (specs/04-state-model.md, section 9.3).
fn folder() -> Option<PathBuf> {
    let mut arguments = std::env::args_os().skip(1);
    let folder = match arguments.next() {
        None => PathBuf::from(std::env::var_os("HOME")?).join("config/desktop"),
        Some(option) if option == "--folder" => arguments.next()?.into(),
        Some(_) => return None,
    };
    (arguments.next().is_none() && folder.is_absolute()).then_some(folder)
}

fn start(folder: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let (send, values) = watch::channel(None);
    std::thread::Builder::new().name("store".into()).spawn(move || store::follow(&folder, &send))?;
    // One thread answers everything: no handler does blocking work.
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().thread_keep_alive(Duration::from_millis(1)).build()?;
    runtime.block_on(serve(values))
}

/// Returns only when it could not start, the bus is gone, or no change would be told any more. Each
/// is an error, and the service manager starts the program again.
async fn serve(mut file: watch::Receiver<Option<Appearance>>) -> Result<(), Box<dyn std::error::Error>> {
    // Past the wait it starts with the defaults, and what the file says is signaled when it is read.
    if matches!(tokio::time::timeout(FIRST_READ, file.wait_for(Option::is_some)).await, Ok(Err(_))) {
        return Err(settings::UNREAD.into());
    }
    let (show, shown) = watch::channel(file.borrow().unwrap_or_default());
    let (tell, events) = mpsc::channel(EVENTS);
    let gate = dialogs::Gate::default();
    let (tell_awake, awake_events) = mpsc::channel(EVENTS);
    let awake_gate = awake::Gate::default();
    let ways = Ways { dialogs: (gate.clone(), tell.clone()), awake: (awake_gate.clone(), tell_awake) };
    let connection = bus::connect(ways).await?.serve_at(PATH, settings::Settings { shown })?.build().await?;
    // Tasks of their own, and at work before the name is asked for: what the bus answers goes past them.
    let mut awake = tokio::spawn(Awake::new(connection.clone(), awake_gate, awake_events).await.run());
    let mut dialogs = tokio::spawn(Dialogs::new(connection.clone(), gate, events, tell).await?.run());
    connection.request_name_with_flags(NAME, RequestNameFlags::DoNotQueue.into()).await?;
    let emitter = SignalEmitter::new(&connection, PATH)?;

    let mut closed = pin!(connection.closed());
    let mut announcer = pin!(settings::announce(&emitter, file, show));
    let why = poll_fn(|context| match (closed.as_mut().poll(context), pin!(&mut dialogs).poll(context), pin!(&mut awake).poll(context)) {
        (Poll::Ready(()), ..) => Poll::Ready("the session bus went away".into()),
        (_, Poll::Ready(ended), _) => Poll::Ready(ended.unwrap_or_else(|error| format!("the file dialogs broke off: {error}"))),
        (.., Poll::Ready(ended)) => Poll::Ready(ended.unwrap_or_else(|error| format!("the requests to keep the screen on broke off: {error}"))),
        _ => announcer.as_mut().poll(context),
    });
    Err(why.await.into())
}
