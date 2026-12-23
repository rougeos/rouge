//! The activation token of a start that hands its launch to the app's own process: a command typed
//! in a terminal, which nobody gave one (T511). The compositor knows that a program started for the
//! person's last press was asked for, and gives it a token as good as one from that press
//! (desktop/compositor/docs/activation.md, "Started by another app"). So the command asks for one,
//! over a connection of its own, and hands it on.

use std::os::fd::AsRawFd;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use kit_core::launch;
use wayland_client::protocol::{wl_callback, wl_registry};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::xdg::activation::v1::client::xdg_activation_token_v1::{self, XdgActivationTokenV1};
use wayland_protocols::xdg::activation::v1::client::xdg_activation_v1::XdgActivationV1;

/// How long a compositor that does not answer may hold the command up.
const WITHIN: Duration = Duration::from_millis(500);

/// The token asked for, with its connection, which is held until this process ends: a token that
/// opens nothing is forgotten with it, and the app's window would then not even ask for attention.
static ASKED: Mutex<Option<(Connection, String)>> = Mutex::new(None);

/// The token this start hands on with its launch: the one it was started with, or its own.
pub(crate) fn get() -> Option<String> {
    let given = std::env::var("XDG_ACTIVATION_TOKEN").ok();
    if let Some(t) = given.as_deref().and_then(launch::token) {
        return Some(t.to_string());
    }
    let mut asked = ASKED.lock().unwrap();
    if asked.is_none() && std::env::var_os("WAYLAND_DISPLAY").is_some() && std::env::var_os("WAYLAND_SOCKET").is_none() {
        *asked = ask();
    }
    asked.as_ref().map(|(_, t)| t.clone())
}

/// This start is the app's process after all: its window has the connection that counts.
pub(crate) fn forget() {
    *ASKED.lock().unwrap() = None;
}

#[derive(Default)]
struct Ask {
    /// The compositor has listed what it offers.
    is_listed: bool,
    is_asked: bool,
    text: Option<String>,
}

fn ask() -> Option<(Connection, String)> {
    let until = Instant::now() + WITHIN;
    let conn = Connection::connect_to_env().ok()?;
    let mut queue = conn.new_event_queue::<Ask>();
    conn.display().get_registry(&queue.handle(), ());
    conn.display().sync(&queue.handle(), ());
    let mut ask = Ask::default();
    while ask.text.is_none() {
        if ask.is_listed && !ask.is_asked {
            return None;
        }
        queue.flush().ok()?;
        if let Some(events) = queue.prepare_read() {
            let left = until.checked_duration_since(Instant::now())?;
            let mut fd = libc::pollfd { fd: events.connection_fd().as_raw_fd(), events: libc::POLLIN, revents: 0 };
            // SAFETY: one pollfd, of a descriptor that `events` holds open.
            if unsafe { libc::poll(&mut fd, 1, left.as_millis() as libc::c_int + 1) } > 0 {
                events.read().ok()?;
            }
        }
        queue.dispatch_pending(&mut ask).ok()?;
    }
    launch::token(&ask.text?).map(|t| (conn, t.to_string()))
}

impl Dispatch<wl_registry::WlRegistry, ()> for Ask {
    fn event(ask: &mut Self, registry: &wl_registry::WlRegistry, event: wl_registry::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        if let wl_registry::Event::Global { name, interface, .. } = event
            && interface == "xdg_activation_v1"
        {
            let token = registry.bind::<XdgActivationV1, _, _>(name, 1, qh, ()).get_activation_token(qh, ());
            token.commit();
            ask.is_asked = true;
        }
    }
}

impl Dispatch<wl_callback::WlCallback, ()> for Ask {
    fn event(ask: &mut Self, _: &wl_callback::WlCallback, _: wl_callback::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        ask.is_listed = true;
    }
}

impl Dispatch<XdgActivationTokenV1, ()> for Ask {
    fn event(ask: &mut Self, _: &XdgActivationTokenV1, event: xdg_activation_token_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let xdg_activation_token_v1::Event::Done { token } = event {
            ask.text = Some(token);
        }
    }
}

delegate_noop!(Ask: ignore XdgActivationV1);
