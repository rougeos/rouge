//! `rouge-portal-notices`: the notifications of apps (docs/notifications.md). The portal's front end
//! hands them in, `rouge-answers` says whether the person allows them, and the desktop's program
//! fetches those that are allowed.
//!
//! One thread, and one task that has everything (`run`). It waits for nobody but the bus: a question
//! and each connection of the desktop's have tasks of their own.
#![cfg_attr(test, allow(clippy::arithmetic_side_effects, clippy::expect_used, clippy::indexing_slicing, clippy::panic))]

mod answers;
mod desk;
mod portal;
mod rules;
mod text;
mod wire;

use std::fmt::Display;
use std::future::poll_fn;
use std::io::Write;
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::pin::pin;
use std::process::ExitCode;
use std::task::Poll;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rouge_bus as bus;
use rouge_portal::{alive::alive, app::is_app_id};
use serde::Serialize;
use tokio::sync::{mpsc, oneshot};
use zbus::fdo::RequestNameFlags;
use zbus::{Connection, Message};

use crate::desk::{Refusal, Take};
use crate::portal::{Asked, FRONT_END, FrontEnd, Portal};
use crate::rules::{Answer, Given, Notices};

const NAME: &str = "org.freedesktop.impl.portal.desktop.rouge-notices";
const PATH: &str = "/org/freedesktop/portal/desktop";
/// How much may wait for the one task. Past it, nothing more is read from the bus.
const EVENTS: usize = 32;
/// How often it is said that nobody can tell what the person allows.
const SAID_EVERY: Duration = Duration::from_secs(60);

type Failure = Box<dyn std::error::Error>;

#[derive(Debug)]
pub enum Event {
    /// By the front end.
    Called(Message),
    Desk(Take),
    /// To the question that was asked last.
    Answered(Answer),
}

fn main() -> ExitCode {
    // First, for the socket is known by its number alone.
    let listener = rouge_peer::listen_activated();
    let Some(service) = service() else {
        say(format_args!("usage: rouge-portal-notices [--answers SOCKET] (by default {})", answers::SERVICE));
        return ExitCode::from(2);
    };
    match listener.map_err(Failure::from).and_then(|listener| start(listener, service)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            say(error);
            ExitCode::FAILURE
        }
    }
}

/// A line for the journal, and never a word of a notice. When it cannot be written there is nobody to
/// tell.
fn say(line: impl Display) {
    let _ = std::io::stderr().write_all(format!("rouge-portal-notices: {line}\n").as_bytes());
}

/// Where `rouge-answers` listens. (Another place is for the checks.)
fn service() -> Option<PathBuf> {
    let mut arguments = std::env::args_os().skip(1);
    let service = match arguments.next() {
        None => answers::SERVICE.into(),
        Some(option) if option == "--answers" => arguments.next()?.into(),
        Some(_) => return None,
    };
    arguments.next().is_none().then_some(service)
}

fn start(listener: UnixListener, service: PathBuf) -> Result<(), Failure> {
    listener.set_nonblocking(true)?;
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(serve(listener, service))
}

/// Returns only when it could not start, the bus is gone, or a part of it has ended. Each is an error,
/// and the bus or the socket starts the program again.
async fn serve(listener: UnixListener, service: PathBuf) -> Result<(), Failure> {
    tokio::spawn(alive());
    let (tell, events) = mpsc::channel(EVENTS);
    let who = to_bus("GetNameOwner", FRONT_END)?;
    let connection = bus::connect(rouge_portal::LIMITS, FrontEnd::new(tell.clone(), &who)).await?.serve_at(PATH, Portal)?.build().await?;
    let desk = tokio::spawn(desk::listen(tokio::net::UnixListener::from_std(listener)?, tell.clone()));
    let parts = async {
        // In this order: who the front end is comes to be known before it can call, and what changes
        // meanwhile is told of.
        let rule = format!("type='signal',sender='{0}',path='/org/freedesktop/DBus',interface='{0}',member='NameOwnerChanged',arg0='{FRONT_END}'", bus::BUS);
        connection.call_method(Some(bus::BUS), "/org/freedesktop/DBus", Some(bus::BUS), "AddMatch", &rule).await?;
        connection.send(&who).await?;
        // The front end waits for the name as it starts itself, and apps wait for the front end. (Another
        // program that has it is an error of this call's.)
        connection.request_name_with_flags(NAME, RequestNameFlags::DoNotQueue.into()).await?;
        let mut all = pin!(run(&connection, events, tell, service));
        let mut desk = pin!(desk);
        poll_fn(|context| match desk.as_mut().poll(context) {
            Poll::Ready(why) => Poll::Ready(Err(why.unwrap_or_else(|error| format!("the desktop's socket broke off: {error}")).into())),
            Poll::Pending => all.as_mut().poll(context),
        })
        .await
    };
    // From here on, what waits for the bus is not told when it goes.
    let (mut closed, mut parts) = (pin!(connection.closed()), pin!(parts));
    poll_fn(|context| match (closed.as_mut().poll(context), parts.as_mut().poll(context)) {
        (Poll::Ready(()), _) => Poll::Ready(Err("the session bus went away".into())),
        (_, ended) => ended,
    })
    .await
}

fn to_bus(member: &'static str, argument: &str) -> zbus::Result<Message> {
    Message::method_call("/org/freedesktop/DBus", member)?.destination(bus::BUS)?.interface(bus::BUS)?.build(&argument)
}

async fn run(connection: &Connection, mut events: mpsc::Receiver<Event>, tell: mpsc::Sender<Event>, service: PathBuf) -> Result<(), Failure> {
    let mut notices = Notices::new(run_name());
    let (mut to_front_end, mut desk): (Vec<Message>, Option<oneshot::Sender<Vec<u8>>>) = Default::default();
    let mut said: Option<Instant> = None;
    loop {
        let now = Instant::now();
        notices.go_on(now);
        if let Some(app) = notices.question() {
            let (tell, asked) = (tell.clone(), tokio::spawn(answers::ask(service.clone(), app)));
            // One that broke off has told nothing, and the next one is asked all the same.
            tokio::spawn(async move { tell.send(Event::Answered(asked.await.unwrap_or(Answer::Unknown))).await });
        }
        give(&mut notices, &mut desk)?;
        notices.lines.drain(..).for_each(say);
        bus::send(connection, &mut to_front_end).await?;

        let event = match notices.next(now) {
            Some(next) => match tokio::time::timeout_at(next.into(), events.recv()).await {
                Ok(event) => event,
                Err(_) => continue,
            },
            None => events.recv().await,
        };
        let now = Instant::now();
        match event.ok_or("nobody can call any more")? {
            Event::Called(call) => to_front_end.push(called(&mut notices, &call, now)?),
            Event::Answered(answer) => {
                notices.answered(answer, now);
                if answer == Answer::Unknown && said.is_none_or(|said| now.duration_since(said) >= SAID_EVERY) {
                    say("it cannot be told whether an app's notices are allowed, so they are not shown");
                    said = Some(now);
                }
            }
            Event::Desk(take) => sent_for(&mut notices, &mut desk, take),
        }
    }
}

/// The answer to the front end. It says nothing of what becomes of the notice.
fn called(notices: &mut Notices, call: &Message, now: Instant) -> zbus::Result<Message> {
    let posted = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    match portal::read(call, u64::try_from(posted).unwrap_or(u64::MAX)) {
        Err(rule) => return Message::error(&call.header(), "org.freedesktop.portal.Error.InvalidArgument")?.build(&rule),
        // A program outside a sandbox, which has no id.
        Ok(Asked::Add { app, .. } | Asked::TakeBack { app, .. }) if !is_app_id(&app) => {}
        Ok(Asked::Add { app, id, notice: Some(notice) }) => notices.add(&app, &id, notice, now),
        Ok(Asked::Add { notice: None, .. }) => {}
        Ok(Asked::TakeBack { app, id }) => notices.take_back(&app, &id, now),
    }
    Message::method_return(&call.header())?.build(&())
}

/// The desktop's call waits from here on.
fn sent_for(notices: &mut Notices, desk: &mut Option<oneshot::Sender<Vec<u8>>>, take: Take) {
    let refusal = if desk.as_ref().is_some_and(|waiting| !waiting.is_closed()) {
        Refusal::Busy
    } else if take.stored.is_some_and(|(run, number)| notices.stored(&run, number).is_err()) {
        Refusal::BadRequest
    } else {
        *desk = Some(take.answer);
        return;
    };
    // (It went: nobody is told.)
    let _ = take.answer.send(refusal.message());
}

#[derive(Serialize)]
struct Reply<'a> {
    parameters: Given<'a>,
}

fn give(notices: &mut Notices, desk: &mut Option<oneshot::Sender<Vec<u8>>>) -> Result<(), Failure> {
    // One that went was given nothing.
    let Some(waiting) = desk.take().filter(|waiting| !waiting.is_closed()) else { return Ok(()) };
    let parameters = notices.give();
    if parameters.entries.is_empty() {
        *desk = Some(waiting);
        return Ok(());
    }
    // (If it goes now, the next one is given the same: all of it is held until it is stored.)
    let _ = waiting.send(serde_json::to_vec(&Reply { parameters })?);
    Ok(())
}

/// Another one each time the program starts: its number, and when.
fn run_name() -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    format!("{}-{}", std::process::id(), now.as_nanos())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{NeverGiven, Notice};

    #[test]
    fn a_desktop_that_went_was_given_nothing() {
        let (mut notices, now) = (Notices::new("run".into()), Instant::now());
        notices.add("org.example.Chat", "a", Notice { title: "Hello".into(), body: String::new(), posted: 0, is_transient: false, is_quiet: false }, now);
        notices.question();
        notices.answered(Answer::Yes, now);
        let (answer, waiting) = oneshot::channel();
        drop(waiting);
        let mut desk = Some(answer);
        give(&mut notices, &mut desk).expect("JSON");
        assert!(desk.is_none());
        assert_eq!(notices.stored("run", 1), Err(NeverGiven));

        let (answer, mut waiting) = oneshot::channel();
        desk = Some(answer);
        give(&mut notices, &mut desk).expect("JSON");
        assert!(waiting.try_recv().is_ok_and(|given| String::from_utf8_lossy(&given).contains("Hello")));
        assert_eq!(notices.stored("run", 1), Ok(()));
    }
}
