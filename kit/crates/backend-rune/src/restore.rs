//! Which of the app's windows the desktop has to bring back after a restart (T426, D242;
//! docs/proposals/restoring-apps.md, "How `restore` reaches it"): our compositor's
//! `rouge_restore_v1` (desktop/compositor/protocols/rouge-restore-v1.xml). The only file that names it.
//! What the app is told of it, and what waits for that, is launches.rs's.
//!
//! - **One question, one connection, one thread,** each time. The app may have no window yet, so it
//!   cannot be the windows' own connection; the compositor knows the app by its process either way.
//! - **`brought` follows the windows.** Their names went on the windows' connection, so that one is
//!   made to answer first: the compositor has read the names by then, and gives up no window that was
//!   made.
//! - **Bounds.** The answer is waited for [`ANSWER_WITHIN`]; of it [`WINDOWS_MAX`] names are kept, no
//!   longer than the desktop keeps one.

use std::sync::mpsc::Sender;

/// The protocol's global, looked for by the probe before the first window (shape.rs).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) const MANAGER: &str = "rouge_restore_manager_v1";

/// The windows' own connection, where there is one.
#[cfg(target_os = "linux")]
pub(crate) type Theirs = Option<wayland_client::Connection>;
#[cfg(not(target_os = "linux"))]
pub(crate) type Theirs = ();

/// The windows that wait: the `id`s, from the front to the back (none for the window without one),
/// and where to say that they were brought.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) struct Found {
    pub windows: Vec<String>,
    pub brought: Sender<Theirs>,
}

/// Asks which windows of `session` wait, and calls `heard` once, on another thread, with them or with
/// nothing. False: it could not be asked, and `heard` is not called.
pub(crate) fn ask(session: String, heard: impl FnOnce(Option<Found>) + Send + 'static) -> bool {
    #[cfg(target_os = "linux")]
    return std::thread::Builder::new().name("kit-restore".into()).spawn(move || wl::exchange(session, heard)).is_ok();
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (session, heard);
        false
    }
}

#[cfg(target_os = "linux")]
mod wl {
    use std::time::{Duration, Instant};

    use wayland_client::protocol::{wl_callback, wl_registry};
    use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};

    use super::{Found, MANAGER};
    use crate::shape::wl::wait_until;

    /// The longest the compositor is waited for. It answers at once, but for the first moments after a sign-in: then
    /// it has first to read what was open (5 s at most). The desktop's program starts the app again in its turn.
    const ANSWER_WITHIN: Duration = Duration::from_secs(3);
    /// As many windows as the desktop keeps of an app (desktop/compositor/src/places.rs).
    const WINDOWS_MAX: usize = 64;

    #[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
    mod proto {
        use wayland_client;
        use wayland_client::protocol::*;
        pub mod __interfaces {
            use wayland_client::backend as wayland_backend;
            use wayland_client::protocol::__interfaces::*;
            wayland_scanner::generate_interfaces!("../../../desktop/compositor/protocols/rouge-restore-v1.xml");
        }
        use self::__interfaces::*;
        wayland_scanner::generate_client_code!("../../../desktop/compositor/protocols/rouge-restore-v1.xml");
    }
    use proto::rouge_restore_manager_v1::RougeRestoreManagerV1;
    use proto::rouge_restore_waiting_v1::{self, RougeRestoreWaitingV1};

    /// The XML as an input of this file, so a change to it rebuilds the crate.
    const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/rouge-restore-v1.xml");

    #[derive(Default)]
    struct Heard {
        /// The manager's number in the registry.
        manager: Option<u32>,
        /// The answers to our syncs.
        synced: u32,
        ids: Vec<String>,
        /// Some window waits, whether or not it has an `id`.
        is_any: bool,
        is_done: bool,
    }

    impl Dispatch<wl_registry::WlRegistry, ()> for Heard {
        fn event(s: &mut Self, _: &wl_registry::WlRegistry, e: wl_registry::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            if let wl_registry::Event::Global { name, interface, .. } = e
                && interface == MANAGER
            {
                s.manager = Some(name);
            }
        }
    }

    impl Dispatch<wl_callback::WlCallback, ()> for Heard {
        fn event(s: &mut Self, _: &wl_callback::WlCallback, e: wl_callback::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            if let wl_callback::Event::Done { .. } = e {
                s.synced += 1;
            }
        }
    }

    delegate_noop!(Heard: ignore RougeRestoreManagerV1);

    impl Dispatch<RougeRestoreWaitingV1, ()> for Heard {
        fn event(s: &mut Self, _: &RougeRestoreWaitingV1, e: rouge_restore_waiting_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            match e {
                rouge_restore_waiting_v1::Event::Window { name } => {
                    s.is_any = true;
                    if s.ids.len() < WINDOWS_MAX
                        && let Some(id) = crate::window_names::id_of(&name)
                    {
                        s.ids.push(id.to_owned());
                    }
                }
                rouge_restore_waiting_v1::Event::Done => s.is_done = true,
            }
        }
    }

    struct Asked {
        conn: Connection,
        queue: EventQueue<Heard>,
        heard: Heard,
        waiting: RougeRestoreWaitingV1,
    }

    fn question(session: String) -> Option<Asked> {
        let conn = Connection::connect_to_env().ok()?;
        let mut queue: EventQueue<Heard> = conn.new_event_queue();
        let qh = queue.handle();
        let mut heard = Heard::default();
        let deadline = Instant::now() + ANSWER_WITHIN;
        let registry = conn.display().get_registry(&qh, ());
        conn.display().sync(&qh, ());
        wait_until(&conn, &mut queue, &mut heard, deadline, |s| s.synced > 0).ok()?;
        let manager: RougeRestoreManagerV1 = registry.bind(heard.manager?, 1, &qh, ());
        let waiting = manager.get_waiting(session, &qh, ());
        manager.destroy();
        wait_until(&conn, &mut queue, &mut heard, deadline, |s| s.is_done).ok()?;
        Some(Asked { conn, queue, heard, waiting })
    }

    pub(super) fn exchange(session: String, answer: impl FnOnce(Option<Found>)) {
        let Some(mut asked) = question(session).filter(|asked| asked.heard.is_any) else { return answer(None) };
        let (brought, is_brought) = std::sync::mpsc::channel::<super::Theirs>();
        answer(Some(Found { windows: std::mem::take(&mut asked.heard.ids), brought }));
        let Ok(theirs) = is_brought.recv() else { return };
        if let Some(theirs) = theirs {
            let _ = theirs.roundtrip();
        }
        asked.waiting.brought();
        // Read by the compositor before the connection goes.
        let before = asked.heard.synced;
        asked.conn.display().sync(&asked.queue.handle(), ());
        let _ = wait_until(&asked.conn, &mut asked.queue, &mut asked.heard, Instant::now() + ANSWER_WITHIN, |s| s.synced > before);
    }
}
