//! What `test/input-devices-check.py` compares the compositor with (T3195),
//! and never a file of an image.
//!
//!   input-oracle list   the event nodes that the input library's own udev
//!                       backend takes on seat0, one name a line (run as root:
//!                       it opens them itself)
//!   input-oracle seat   a second client of the seat: says `active` and
//!                       `paused` as the seat gives and takes it, and does
//!                       what a line of its input asks: `switch N`

use std::{
    fs::OpenOptions,
    io::{BufRead, Write},
    os::{fd::OwnedFd, unix::fs::OpenOptionsExt},
    path::Path,
    sync::mpsc,
    time::Duration,
};

use smithay::{
    backend::session::{Event, Session, libseat::LibSeatSession},
    reexports::{
        calloop::EventLoop,
        input::{Libinput, LibinputInterface, event::EventTrait},
    },
};

struct Direct;

impl LibinputInterface for Direct {
    fn open_restricted(&mut self, path: &Path, flags: i32) -> Result<OwnedFd, i32> {
        OpenOptions::new()
            .read(true)
            .write(flags & libc::O_ACCMODE != libc::O_RDONLY)
            .custom_flags(flags & !libc::O_ACCMODE)
            .open(path)
            .map(OwnedFd::from)
            .map_err(|e| e.raw_os_error().unwrap_or(libc::EIO))
    }

    fn close_restricted(&mut self, fd: OwnedFd) {
        drop(fd);
    }
}

fn say(line: &str) {
    println!("{line}");
    let _ = std::io::stdout().flush();
}

fn list() -> Result<(), String> {
    let mut library = Libinput::new_with_udev(Direct);
    library.udev_assign_seat("seat0").map_err(|_| "the library cannot take seat0")?;
    library.dispatch().map_err(|e| e.to_string())?;
    for event in &mut library {
        if let smithay::reexports::input::Event::Device(added) = &event {
            say(added.device().sysname());
        }
    }
    Ok(())
}

fn seat() -> Result<(), String> {
    let mut wait: EventLoop<'static, ()> = EventLoop::try_new().map_err(|e| e.to_string())?;
    let (mut session, notifier) = LibSeatSession::new().map_err(|e| e.to_string())?;
    wait.handle()
        .insert_source(notifier, |event, _, _| match event {
            Event::ActivateSession => say("active"),
            Event::PauseSession => say("paused"),
        })
        .map_err(|e| e.to_string())?;
    let (send, asked) = mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if send.send(line).is_err() {
                return;
            }
        }
    });
    say(if session.is_active() { "ready active" } else { "ready paused" });
    loop {
        wait.dispatch(Duration::from_millis(50), &mut ()).map_err(|e| e.to_string())?;
        match asked.try_recv() {
            Ok(line) => {
                if let Some(vt) = line.strip_prefix("switch ").and_then(|n| n.parse().ok()) {
                    session.change_vt(vt).map_err(|e| e.to_string())?;
                }
            }
            Err(mpsc::TryRecvError::Disconnected) => return Ok(()),
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }
}

fn main() {
    let done = match std::env::args().nth(1).as_deref() {
        Some("list") => list(),
        Some("seat") => seat(),
        _ => Err("usage: input-oracle list|seat".to_string()),
    };
    if let Err(e) = done {
        eprintln!("input-oracle: {e}");
        std::process::exit(1);
    }
}
