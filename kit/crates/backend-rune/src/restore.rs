//! Which of the app's windows the desktop has to bring back after a restart (T426, D242;
//! docs/proposals/restoring-apps.md, "How `restore` reaches it"): our compositor's
//! `rouge_restore_v1` (desktop/compositor/protocols/rouge-restore-v1.xml). The only file that names it.
//! What the app is told of it, and what waits for that, is launches.rs's. And which of them it may
//! still be asked for at all (T1771; the same page, "Which windows are forgotten"), since version 2.
//!
//! - **One question, one connection, one thread,** each time. The app may have no window yet, so it
//!   cannot be the windows' own connection; the compositor knows the app by its process either way.
//! - **`brought` follows the windows.** Their names went on the windows' connection, so that one is
//!   made to answer first: the compositor has read the names by then, and gives up no window that was
//!   made.
//! - **Bounds.** The answer is waited for [`ANSWER_WITHIN`]; of it [`WINDOWS_MAX`] names are kept, no
//!   longer than the desktop keeps one.
//! - **What is still held** is told whole or not at all: an answer that says so, that is too long
//!   ([`HELD_MAX`]) or that does not come within [`HELD_WITHIN`] is "nobody knows", as is a desktop
//!   of version 1.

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
/// and where to say that they were brought: nowhere for windows that the desktop did not tell of
/// (window_names.rs, those refused before).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) struct Found {
    pub windows: Vec<String>,
    pub brought: Option<Sender<Theirs>>,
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

/// Asks which windows of `session` the desktop may still ask the app for, and calls `heard` once, on
/// another thread, with their `id`s. None: nobody knows. False: as for [`ask`].
pub(crate) fn ask_held(session: String, heard: impl FnOnce(Option<Vec<String>>) + Send + 'static) -> bool {
    #[cfg(target_os = "linux")]
    return std::thread::Builder::new().name("kit-held".into()).spawn(move || heard(wl::held(session))).is_ok();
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
    /// The longest it is waited for which windows are held: longer than the compositor's own 5 s.
    const HELD_WITHIN: Duration = Duration::from_secs(6);
    /// As many as the compositor tells (desktop/compositor/src/waiting.rs).
    const HELD_MAX: usize = 1024;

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
    use proto::rouge_restore_held_v1::{self, RougeRestoreHeldV1};
    use proto::rouge_restore_manager_v1::RougeRestoreManagerV1;
    use proto::rouge_restore_waiting_v1::{self, RougeRestoreWaitingV1};

    /// The XML as an input of this file, so a change to it rebuilds the crate.
    const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/rouge-restore-v1.xml");

    #[derive(Default)]
    struct Heard {
        /// The manager's number in the registry, and its version.
        manager: Option<(u32, u32)>,
        /// The answers to our syncs.
        synced: u32,
        ids: Vec<String>,
        /// Some window waits, whether or not it has an `id`.
        is_any: bool,
        is_done: bool,
        held: Held,
    }

    /// The windows that are held, as far as they are told.
    #[derive(Default)]
    struct Held {
        ids: Vec<String>,
        /// How many names came, also those of windows without an `id`.
        told: usize,
        /// Whether these were all, or nobody knows.
        is_all: Option<bool>,
    }

    impl Held {
        fn hears(&mut self, e: rouge_restore_held_v1::Event) {
            match e {
                rouge_restore_held_v1::Event::Window { name } => {
                    self.told += 1;
                    if self.told <= HELD_MAX {
                        self.ids.extend(crate::window_names::id_of(&name).map(str::to_owned));
                    }
                }
                rouge_restore_held_v1::Event::Done => self.is_all = Some(self.told <= HELD_MAX),
                rouge_restore_held_v1::Event::Unknown => self.is_all = Some(false),
            }
        }

        fn whole(self) -> Option<Vec<String>> {
            (self.is_all == Some(true)).then_some(self.ids)
        }
    }

    impl Dispatch<wl_registry::WlRegistry, ()> for Heard {
        fn event(s: &mut Self, _: &wl_registry::WlRegistry, e: wl_registry::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            if let wl_registry::Event::Global { name, interface, version } = e
                && interface == MANAGER
            {
                s.manager = Some((name, version));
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

    impl Dispatch<RougeRestoreHeldV1, ()> for Heard {
        fn event(s: &mut Self, _: &RougeRestoreHeldV1, e: rouge_restore_held_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            s.held.hears(e);
        }
    }

    struct Asked {
        conn: Connection,
        queue: EventQueue<Heard>,
        heard: Heard,
        waiting: RougeRestoreWaitingV1,
    }

    /// A connection of its own, and the desktop's manager if it is of that version.
    fn connected(version: u32, deadline: Instant) -> Option<(Connection, EventQueue<Heard>, Heard, RougeRestoreManagerV1)> {
        let conn = Connection::connect_to_env().ok()?;
        let mut queue: EventQueue<Heard> = conn.new_event_queue();
        let qh = queue.handle();
        let mut heard = Heard::default();
        let registry = conn.display().get_registry(&qh, ());
        conn.display().sync(&qh, ());
        wait_until(&conn, &mut queue, &mut heard, deadline, |s| s.synced > 0).ok()?;
        let (name, _) = heard.manager.filter(|(_, offered)| *offered >= version)?;
        let manager = registry.bind(name, version, &qh, ());
        Some((conn, queue, heard, manager))
    }

    pub(super) fn held(session: String) -> Option<Vec<String>> {
        let deadline = Instant::now() + HELD_WITHIN;
        let (conn, mut queue, mut heard, manager) = connected(2, deadline)?;
        manager.get_held(session, &queue.handle(), ());
        wait_until(&conn, &mut queue, &mut heard, deadline, |s| s.held.is_all.is_some()).ok()?;
        heard.held.whole()
    }

    fn question(session: String) -> Option<Asked> {
        let deadline = Instant::now() + ANSWER_WITHIN;
        let (conn, mut queue, mut heard, manager) = connected(1, deadline)?;
        let waiting = manager.get_waiting(session, &queue.handle(), ());
        manager.destroy();
        wait_until(&conn, &mut queue, &mut heard, deadline, |s| s.is_done).ok()?;
        Some(Asked { conn, queue, heard, waiting })
    }

    pub(super) fn exchange(session: String, answer: impl FnOnce(Option<Found>)) {
        let Some(mut asked) = question(session).filter(|asked| asked.heard.is_any) else { return answer(None) };
        let (brought, is_brought) = std::sync::mpsc::channel::<super::Theirs>();
        answer(Some(Found { windows: std::mem::take(&mut asked.heard.ids), brought: Some(brought) }));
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

    #[cfg(test)]
    mod tests {
        use super::*;
        use rouge_restore_held_v1::Event;

        #[test]
        fn what_is_held_is_told_whole_or_nobody_knows() {
            let window = |name: String| Event::Window { name };
            let heard = |names: Vec<String>, end: Option<Event>| {
                let mut held = Held::default();
                names.into_iter().map(window).chain(end).for_each(|e| held.hears(e));
                held.whole()
            };
            let two = || vec!["id/a".to_string(), "window".into(), "id/b".into()];
            assert_eq!(heard(two(), Some(Event::Done)), Some(vec!["a".to_string(), "b".into()]));
            assert_eq!(heard(vec![], Some(Event::Done)), Some(vec![]));
            assert_eq!(heard(two(), Some(Event::Unknown)), None, "what came before counts for nothing");
            assert_eq!(heard(two(), None), None, "it is not over");
            let many = |n: usize| (0..n).map(|n| format!("id/{n}")).collect::<Vec<_>>();
            assert_eq!(heard(many(HELD_MAX), Some(Event::Done)).map(|all| all.len()), Some(HELD_MAX));
            assert_eq!(heard(many(HELD_MAX + 1), Some(Event::Done)), None, "never a part of them");
        }
    }
}
