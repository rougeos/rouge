// SPDX-License-Identifier: MIT
//! Pure-Rust Wayland client for `ext_idle_notifier_v1` v2
//! (`get_input_idle_notification`).
//!
//! - Runs on a plain `std::thread` (never `tokio::task::spawn_blocking`) so
//!   blocking connect/registry roundtrips never stall the main Tokio runtime
//!   or block `runtime.shutdown_timeout(...)`.
//! - Uses `Connection::connect_to_env()` (supports both `WAYLAND_SOCKET` from
//!   `rouge-compositor`'s `shell.d` and `WAYLAND_DISPLAY`).
//! - Receives timeout changes via a `watch::Receiver<u32>` slot (never a
//!   bounded queue that can fill up); `0` destroys the notification.
//! - On any Wayland connection drop or error, emits `WaylandIdleEvent::Resumed`
//!   before ending so the keyboard backlight never stays stuck dark.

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

/// Testable abstraction over `ext_idle_notifier_v1` notification creation and
/// destruction.
pub trait IdleNotifierBackend {
    type Handle;
    fn destroy(&mut self, handle: Self::Handle);
    fn create(&mut self, timeout_ms: u32) -> Self::Handle;
}

/// Replace any existing idle notification when `keyboard_idle_timeout_sec`
/// changes (including changing between two non-zero timeouts or disabling with
/// `0`). Always emits `WaylandIdleEvent::Resumed` so the keyboard never stays
/// stuck dark after the old notification is destroyed.
pub fn update_idle_notification<B: IdleNotifierBackend>(
    backend: &mut B,
    active: &mut Option<B::Handle>,
    timeout_sec: u32,
    events_tx: &mpsc::Sender<WaylandIdleEvent>,
) {
    if let Some(old) = active.take() {
        backend.destroy(old);
    }
    *active = if timeout_sec == 0 {
        None
    } else {
        Some(backend.create(timeout_sec.saturating_mul(1_000)))
    };
    let _ = events_tx.try_send(WaylandIdleEvent::Resumed);
}

struct LiveIdleBackend<'a> {
    notifier: &'a ExtIdleNotifierV1,
    seat: &'a wl_seat::WlSeat,
    qh: &'a QueueHandle<IdleClientState>,
}

impl IdleNotifierBackend for LiveIdleBackend<'_> {
    type Handle = ExtIdleNotificationV1;

    fn destroy(&mut self, handle: Self::Handle) {
        handle.destroy();
    }

    fn create(&mut self, timeout_ms: u32) -> Self::Handle {
        self.notifier
            .get_input_idle_notification(timeout_ms, self.seat, self.qh, ())
    }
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

/// Spawn the Wayland `ext_idle_notifier_v1` v2 client on a plain `std::thread`.
/// Call ONLY when a keyboard backlight exists.
pub fn spawn_wayland_idle_thread(
    timeout_rx: watch::Receiver<u32>,
    events_tx: mpsc::Sender<WaylandIdleEvent>,
    shutdown_rx: watch::Receiver<bool>,
) {
    let _ = std::thread::Builder::new()
        .name("rouge-power-wayland".into())
        .spawn(move || {
            if std::env::var_os("WAYLAND_SOCKET").is_none()
                && std::env::var_os("WAYLAND_DISPLAY").is_none()
            {
                eprintln!(
                    "rouge-power: Wayland idle notices unavailable (WAYLAND_DISPLAY and WAYLAND_SOCKET are unset); continuing without idle dim"
                );
                return;
            }
            let conn = match Connection::connect_to_env() {
                Ok(c) => c,
                Err(e) => {
                    eprintln!(
                        "rouge-power: Wayland idle notices unavailable (connect: {e}); continuing without idle dim"
                    );
                    return;
                }
            };
            run_wayland_thread_with_conn(conn, timeout_rx, events_tx, shutdown_rx);
        });
}

/// Run the Wayland registry roundtrip and epoll event loop on the current
/// `std::thread` over an already-connected `Connection` (also used in tests to
/// verify disconnect -> `WaylandIdleEvent::Resumed`).
pub fn run_wayland_thread_with_conn(
    conn: Connection,
    timeout_rx: watch::Receiver<u32>,
    events_tx: mpsc::Sender<WaylandIdleEvent>,
    shutdown_rx: watch::Receiver<bool>,
) {
    let res = run_wayland_blocking(conn, timeout_rx, &events_tx, shutdown_rx);
    if let Err(reason) = res {
        eprintln!(
            "rouge-power: Wayland idle connection ended ({reason}); restoring keyboard backlight"
        );
        // Point 15: never leave the keyboard stuck dark when Wayland drops.
        let _ = events_tx.blocking_send(WaylandIdleEvent::Resumed);
    }
}

fn run_wayland_blocking(
    conn: Connection,
    mut timeout_rx: watch::Receiver<u32>,
    events_tx: &mpsc::Sender<WaylandIdleEvent>,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<(), String> {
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
    let initial_timeout_sec = *timeout_rx.borrow_and_update();
    let mut active_notif: Option<ExtIdleNotificationV1> =
        create_notification(&notifier, &seat, &qh, initial_timeout_sec);
    conn.flush().map_err(|e| format!("initial flush: {e}"))?;

    // Duplicate the Wayland socket fd with CLOEXEC so a private single-threaded
    // epoll reactor on this std::thread can await readability + watch changes
    // with zero unsafe and zero periodic wakeups.
    let dup_fd = rustix::io::fcntl_dupfd_cloexec(conn.as_fd(), 0)
        .map_err(|e| format!("dup wayland fd: {e}"))?;
    let std_stream = StdUnixStream::from(dup_fd);
    std_stream
        .set_nonblocking(true)
        .map_err(|e| format!("set_nonblocking wayland fd: {e}"))?;

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .map_err(|e| format!("wayland reactor: {e}"))?;

    rt.block_on(async move {
        let wl_io =
            UnixStream::from_std(std_stream).map_err(|e| format!("tokio wayland fd: {e}"))?;
        loop {
            queue
                .dispatch_pending(&mut state)
                .map_err(|e| format!("dispatch_pending: {e}"))?;
            let _ = conn.flush();

            let Some(read_guard) = queue.prepare_read() else {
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
                changed = timeout_rx.changed() => {
                    drop(read_guard);
                    if changed.is_err() {
                        if let Some(n) = active_notif.take() {
                            n.destroy();
                            let _ = conn.flush();
                        }
                        return Ok(());
                    }
                    let timeout_sec = *timeout_rx.borrow_and_update();
                    let mut backend = LiveIdleBackend {
                        notifier: &notifier,
                        seat: &seat,
                        qh: &qh,
                    };
                    update_idle_notification(&mut backend, &mut active_notif, timeout_sec, events_tx);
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
    })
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
