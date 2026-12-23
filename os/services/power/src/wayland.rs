// SPDX-License-Identifier: MIT
//! Pure-Rust Wayland client for `ext_idle_notifier_v1` v2
//! (`get_input_idle_notification`).
//!
//! - Uses `Connection::connect_to_env()` (supports both `WAYLAND_SOCKET` from
//!   `rouge-compositor`'s `shell.d` and `WAYLAND_DISPLAY`).
//! - Dynamically creates, recreates, or destroys the input-idle notification
//!   whenever `keyboard_idle_timeout_sec` changes (`0` destroys it).
//! - Event-driven via `tokio::io::unix::AsyncFd` with zero polling.
//! - Degrades gracefully if Wayland or `ext_idle_notifier_v1` v2 is unavailable.

use std::os::fd::AsFd;
use std::os::unix::net::UnixStream as StdUnixStream;

use tokio::io::Interest;
use tokio::net::UnixStream;
use tokio::sync::{mpsc, watch};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols::ext::idle_notify::v1::client::{
    ext_idle_notification_v1::{self, ExtIdleNotificationV1},
    ext_idle_notifier_v1::ExtIdleNotifierV1,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaylandIdleEvent {
    Idled,
    Resumed,
}

struct IdleClientState {
    tx: mpsc::Sender<WaylandIdleEvent>,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for IdleClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_registry::WlRegistry,
        _event: wl_registry::Event,
        _data: &GlobalListContents,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for IdleClientState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_seat::WlSeat,
        _event: wl_seat::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtIdleNotifierV1, ()> for IdleClientState {
    fn event(
        _state: &mut Self,
        _proxy: &ExtIdleNotifierV1,
        _event: <ExtIdleNotifierV1 as wayland_client::Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtIdleNotificationV1, ()> for IdleClientState {
    fn event(
        state: &mut Self,
        _proxy: &ExtIdleNotificationV1,
        event: ext_idle_notification_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            ext_idle_notification_v1::Event::Idled => {
                let _ = state.tx.try_send(WaylandIdleEvent::Idled);
            }
            ext_idle_notification_v1::Event::Resumed => {
                let _ = state.tx.try_send(WaylandIdleEvent::Resumed);
            }
            _ => {}
        }
    }
}

/// Spawn the Wayland `ext_idle_notifier_v1` v2 client task.
/// Degrades gracefully if `WAYLAND_DISPLAY`/`WAYLAND_SOCKET` or the protocol
/// is unavailable.
pub fn spawn_wayland_idle_task(
    initial_timeout_sec: u32,
    timeout_rx: mpsc::Receiver<u32>,
    events_tx: mpsc::Sender<WaylandIdleEvent>,
    shutdown_rx: watch::Receiver<bool>,
) {
    tokio::spawn(async move {
        if let Err(reason) =
            run_wayland_idle(initial_timeout_sec, timeout_rx, events_tx, shutdown_rx).await
        {
            eprintln!("rouge-power: Wayland idle notices unavailable ({reason}); continuing without idle dim");
        }
    });
}

async fn run_wayland_idle(
    initial_timeout_sec: u32,
    mut timeout_rx: mpsc::Receiver<u32>,
    events_tx: mpsc::Sender<WaylandIdleEvent>,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<(), String> {
    if std::env::var_os("WAYLAND_SOCKET").is_none()
        && std::env::var_os("WAYLAND_DISPLAY").is_none()
    {
        return Err("WAYLAND_DISPLAY and WAYLAND_SOCKET are unset".into());
    }

    let conn = Connection::connect_to_env().map_err(|e| format!("connect: {e}"))?;
    let (globals, mut queue) =
        registry_queue_init::<IdleClientState>(&conn).map_err(|e| format!("registry: {e}"))?;
    let qh = queue.handle();

    let seat: wl_seat::WlSeat = globals
        .bind(&qh, 1..=9, ())
        .map_err(|e| format!("bind wl_seat: {e}"))?;
    let notifier: ExtIdleNotifierV1 = globals
        .bind(&qh, 2..=2, ())
        .map_err(|e| format!("bind ext_idle_notifier_v1 v2: {e}"))?;

    let mut state = IdleClientState {
        tx: events_tx.clone(),
    };
    let mut active_notif: Option<ExtIdleNotificationV1> =
        create_notification(&notifier, &seat, &qh, initial_timeout_sec);
    conn.flush().map_err(|e| format!("initial flush: {e}"))?;

    // Duplicate the Wayland socket fd with CLOEXEC so Tokio can await epoll
    // readability via safe `UnixStream::readable` + `try_io` with zero unsafe.
    let dup_fd = rustix::io::fcntl_dupfd_cloexec(conn.as_fd(), 0)
        .map_err(|e| format!("dup wayland fd: {e}"))?;
    let std_stream = StdUnixStream::from(dup_fd);
    std_stream
        .set_nonblocking(true)
        .map_err(|e| format!("set_nonblocking wayland fd: {e}"))?;
    let wl_io = UnixStream::from_std(std_stream).map_err(|e| format!("tokio wayland fd: {e}"))?;

    loop {
        // Dispatch any already-queued events first.
        queue
            .dispatch_pending(&mut state)
            .map_err(|e| format!("dispatch_pending: {e}"))?;
        let _ = conn.flush();

        let guard_opt = conn.prepare_read();
        let Some(read_guard) = guard_opt else {
            // More events were queued by another path; loop and dispatch them.
            continue;
        };

        tokio::select! {
            _ = shutdown_rx.changed() => {
                drop(read_guard);
                if let Some(n) = active_notif.take() {
                    n.destroy();
                    let _ = conn.flush();
                }
                return Ok(());
            }
            new_timeout = timeout_rx.recv() => {
                drop(read_guard);
                let Some(timeout_sec) = new_timeout else {
                    if let Some(n) = active_notif.take() {
                        n.destroy();
                        let _ = conn.flush();
                    }
                    return Ok(());
                };
                if let Some(old) = active_notif.take() {
                    old.destroy();
                }
                active_notif = create_notification(&notifier, &seat, &qh, timeout_sec);
                if timeout_sec == 0 {
                    let _ = events_tx.try_send(WaylandIdleEvent::Resumed);
                }
                conn.flush()
                    .map_err(|e| format!("flush on timeout update: {e}"))?;
            }
            ready = wl_io.readable() => {
                ready.map_err(|e| format!("wayland poll error: {e}"))?;
                let res = wl_io.try_io(Interest::READABLE, || match read_guard.read() {
                    Ok(n) => Ok(n),
                    Err(wayland_client::backend::WaylandError::Io(e)) => Err(e),
                    Err(e) => Err(std::io::Error::other(e.to_string())),
                });
                match res {
                    Ok(_) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                    Err(e) => return Err(format!("wayland read: {e}")),
                }
            }
        }
    }
}

fn create_notification(
    notifier: &ExtIdleNotifierV1,
    seat: &wl_seat::WlSeat,
    qh: &QueueHandle<IdleClientState>,
    timeout_sec: u32,
) -> Option<ExtIdleNotificationV1> {
    if timeout_sec == 0 {
        return None;
    }
    let timeout_ms = timeout_sec.saturating_mul(1_000);
    Some(notifier.get_input_idle_notification(timeout_ms, seat, qh, ()))
}
