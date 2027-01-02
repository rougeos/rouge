//! `rouge-portal`: the desktop's portal backend, one session service for the portals that show or
//! hold something of the desktop's (README.md). An app reaches it through the portal's front end.
//!
//! Each interface is a module with its own state: none waits for another, none shares a lock, and a
//! panic in a call ends that call alone.
#![cfg_attr(test, allow(clippy::arithmetic_side_effects, clippy::expect_used, clippy::indexing_slicing, clippy::panic))]

mod app_settings;
mod awake;
mod dialogs;
mod disks;
mod links;
mod settings;
mod store;
mod ways;

use std::fmt::Display;
use std::future::poll_fn;
use std::io::Write;
use std::path::PathBuf;
use std::pin::{Pin, pin};
use std::process::ExitCode;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use rouge_bus as bus;
use rouge_portal::{alive::alive, appearance};
use tokio::sync::{Notify, mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use zbus::fdo::{RequestNameFlags, RequestNameReply};
use zbus::object_server::SignalEmitter;

use crate::app_settings::AppSettings;
use crate::awake::Awake;
use crate::dialogs::Dialogs;
use crate::links::{Desk, Links};
use crate::settings::Said;
use crate::ways::Ways;

const NAME: &str = "org.freedesktop.impl.portal.desktop.rouge";
const PATH: &str = "/org/freedesktop/portal/desktop";
/// How long the first read of the file may hold up the start. The front end waits for this program
/// as it starts itself, and apps wait for the front end.
const FIRST_READ: Duration = Duration::from_millis(500);
/// How much may wait for a module's task. Past it, nothing more is read from the bus.
const EVENTS: usize = 32;

type Failure = Box<dyn std::error::Error>;

fn main() -> ExitCode {
    let Some((folder, disks)) = folders() else {
        say("usage: rouge-portal [--folder FOLDER] [--disks FOLDER] (by default ~/config/desktop and /run/rouge/disks/USER)");
        return ExitCode::from(2);
    };
    match start(folder, disks) {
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

/// The folder of the desktop's own settings (specs/04-state-model.md, section 9.3), and the one that
/// says which external disks are closing.
fn folders() -> Option<(PathBuf, PathBuf)> {
    let (mut folder, mut disks) = (None, None);
    let mut arguments = std::env::args_os().skip(1);
    while let Some(option) = arguments.next() {
        let named = if option == "--folder" { &mut folder } else if option == "--disks" { &mut disks } else { return None };
        *named = Some(PathBuf::from(arguments.next()?));
    }
    let folder = folder.or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join("config/desktop")))?;
    let disks = disks.unwrap_or_else(disks::folder);
    (folder.is_absolute() && disks.is_absolute()).then_some((folder, disks))
}

/// Where the apps that run are read (`disks/running.rs`). Without a runtime folder, Flatpak's
/// instances are not there either.
fn places() -> disks::Places {
    let uid = rustix::process::getuid().as_raw();
    disks::Places {
        slice: format!("/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service/app.slice").into(),
        instances: runtime_folder().map(|folder| folder.join(".flatpak")).unwrap_or_default(),
    }
}

/// A file in the unit's own runtime folder: `holds.json`, in which the desktop reads for whom a drive is held,
/// and `awake.json`, which this program reads when it is started again (`awake/kept.rs`).
fn own(name: &str) -> Option<PathBuf> {
    runtime_folder().map(|folder| folder.join("rouge-portal").join(name))
}

/// Where Kit asks for the drive of a file it is about to hand over (`disks/hand_over.rs`). Without the
/// socket, everything else works.
fn hold_for_callers(tell: mpsc::Sender<disks::Event>) {
    let Some(socket) = runtime_folder().map(|folder| folder.join(disks::HOLD_SOCKET)) else { return };
    // What is there is of an earlier run.
    let _ = std::fs::remove_file(&socket);
    match tokio::net::UnixListener::bind(&socket) {
        Ok(listener) => drop(tokio::spawn(disks::listen(listener, tell, disks::CONNECTED))),
        Err(error) => say(format_args!("a file on its way to an app cannot hold its drive: {error}")),
    }
}

fn runtime_folder() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|folder| folder.is_absolute())
}

fn start(folder: PathBuf, disks: PathBuf) -> Result<(), Failure> {
    let (send, values) = watch::channel(None);
    // Where `rouge-gtk-style` writes KDE's file of ours.
    let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")));
    let look = data.filter(|data| data.is_absolute()).map(|data| data.join("icons/rouge-look"));
    std::thread::Builder::new().name("store".into()).spawn(move || store::follow(&folder, &send, look))?;
    let (tell_disks, of_disks) = mpsc::channel(EVENTS);
    let (tell_news, news) = mpsc::unbounded_channel();
    if let Some(watched) = disks::watch(&disks) {
        std::thread::Builder::new().name("disks".into()).spawn(move || disks::follow(&disks, watched, &tell_news))?;
    }
    // One thread answers everything: no handler does blocking work.
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().thread_keep_alive(Duration::from_millis(1)).build()?;
    runtime.block_on(serve(values, tell_disks, (of_disks, news)))
}

/// Returns only when it could not start, the bus is gone, or a part of it has ended. Each is an error,
/// and the service manager starts the program again.
async fn serve(
    mut file: watch::Receiver<Option<Said>>, tell_disks: mpsc::Sender<disks::Event>,
    (of_disks, news): (mpsc::Receiver<disks::Event>, mpsc::UnboundedReceiver<disks::Snapshot>),
) -> Result<(), Failure> {
    tokio::spawn(alive());
    // Past the wait it starts with the defaults, and what the file says is signaled when it is read.
    if matches!(tokio::time::timeout(FIRST_READ, file.wait_for(Option::is_some)).await, Ok(Err(_))) {
        return Err(settings::UNREAD.into());
    }
    let (show, shown) = watch::channel(settings::values(file.borrow().unwrap_or_default()));
    let (tell, events) = mpsc::channel(EVENTS);
    let gate = dialogs::Gate::default();
    let (tell_awake, awake_events) = mpsc::channel(EVENTS);
    let awake_gate = awake::Gate::default();
    let (tell_links, link_events) = mpsc::channel(EVENTS);
    let link_gate = links::Gate::default();
    let front_end_came = Arc::new(Notify::new());
    let ways = Ways { dialogs: (gate.clone(), tell.clone()), awake: (awake_gate.clone(), tell_awake), links: (link_gate.clone(), tell_links.clone()), settings: front_end_came.clone() };
    let builder = bus::connect(rouge_portal::LIMITS, ways).await?.serve_at(PATH, settings::Settings { shown })?;
    let connection = builder.serve_at(app_settings::PATH, AppSettings::default())?.build().await?;
    let parts = async {
        forget_holds(&connection).await?;
        // Tasks of their own, and at work before the name is asked for: what the bus answers goes past them.
        let (awake, told) = Awake::new(connection.clone(), awake_gate, awake_events, own("awake.json"));
        let (named, is_named) = oneshot::channel();
        let (awake, told) = (tokio::spawn(awake.run(is_named)), tokio::spawn(told));
        let desk = Arc::new(Desk::default());
        let links = tokio::spawn(Links::new(connection.clone(), link_gate, link_events, tell_links, desk.clone()).run());
        let dialogs = tokio::spawn(Dialogs::new(connection.clone(), gate, events, tell, tell_disks.clone(), own("failed-dialog.json")).await?.run());
        // (Another program that has it is an error of this call's.)
        connection.request_name_with_flags(NAME, RequestNameFlags::DoNotQueue.into()).await?;
        // Apps' own call for their settings. Whoever else has the name, the rest of this program goes on,
        // and waits in line for it. Nothing takes it from this program, and it takes it from none.
        // (No flag at all: two flags have none in common. The flags' `Default` is all three, which would
        // let another take the name.)
        let in_line = RequestNameFlags::DoNotQueue & RequestNameFlags::AllowReplacement;
        match connection.request_name_with_flags(app_settings::NAME, in_line).await {
            Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => {}
            Ok(_) => say(format_args!("apps cannot ask for their settings until another program lets go of {}", app_settings::NAME)),
            Err(error) => say(format_args!("apps cannot ask for their settings: {error}")),
        }
        // Only now: a second start of this program must not take the first one's socket away, nor say to the
        // compositor, or for whom a drive is held, what that one says.
        hold_for_callers(tell_disks.clone());
        if let Some(folder) = runtime_folder() {
            links::listen_in(&folder, desk);
        }
        let _ = named.send(());
        let keeper = disks::Keeper::new(places(), own("holds.json"), tell_disks);
        let disks = tokio::spawn(disks::run(connection.clone(), keeper, of_disks, news));
        let mut tasks = [("the file dialogs", dialogs), ("the requests to keep the screen on", awake), ("what tells the compositor of them", told), ("the files on external disks", disks), ("the opening of web links", links)];
        let emitter = SignalEmitter::new(&connection, PATH)?;
        let mut announcer = pin!(settings::announce(&emitter, file, show, &front_end_came));
        let why: String = poll_fn(|context| match first_end(&mut tasks, context) {
            Poll::Pending => announcer.as_mut().poll(context),
            ended => ended,
        })
        .await;
        Err::<(), Failure>(why.into())
    };
    // From here on, what waits for the bus is not told when it goes.
    let (mut closed, mut parts) = (pin!(connection.closed()), pin!(parts));
    poll_fn(|context| match (closed.as_mut().poll(context), parts.as_mut().poll(context)) {
        (Poll::Ready(()), _) => Poll::Ready(Err("the session bus went away".into())),
        (_, ended) => ended,
    })
    .await
}

/// Clears `holds.json` as the program starts, before the name is asked for and so before a call is
/// answered; while another copy has the name, the list is that one's. The start ends if the list cannot be
/// removed. (Removing a link removes the link.)
async fn forget_holds(connection: &zbus::Connection) -> Result<(), Failure> {
    let Some(file) = own("holds.json") else { return Ok(()) };
    let answer = connection.call_method(Some(bus::BUS), "/org/freedesktop/DBus", Some(bus::BUS), "NameHasOwner", &NAME).await?;
    if answer.body().deserialize::<bool>()? {
        return Ok(());
    }
    match std::fs::remove_file(file) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(format!("the old list of held drives cannot be removed: {error}").into()),
        _ => Ok(()),
    }
}

/// Which of the parts has ended, and why. None of them does while the program is as it should be.
fn first_end(tasks: &mut [(&str, JoinHandle<String>)], context: &mut Context<'_>) -> Poll<String> {
    for (what, task) in tasks {
        if let Poll::Ready(ended) = Pin::new(task).poll(context) {
            return Poll::Ready(ended.unwrap_or_else(|error| format!("{what} broke off: {error}")));
        }
    }
    Poll::Pending
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_that_ends_or_breaks_off_is_named() {
        let runtime = tokio::runtime::Builder::new_current_thread().build().expect("a runtime");
        runtime.block_on(async {
            let ended = tokio::spawn(async { "it has ended".to_owned() });
            let broken: JoinHandle<String> = tokio::spawn(async { std::panic::resume_unwind(Box::new(())) });
            for (last, said) in [(ended, "it has ended"), (broken, "the third broke off: ")] {
                let mut tasks = [("the first", tokio::spawn(std::future::pending())), ("the second", tokio::spawn(std::future::pending())), ("the third", last)];
                let why = poll_fn(|context| first_end(&mut tasks, context)).await;
                assert!(why.starts_with(said), "{why}");
            }
        });
    }
}
