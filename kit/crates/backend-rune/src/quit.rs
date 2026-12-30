//! The order to quit copies of an app, for the system's Task Manager (`rouge_quit_v1`,
//! desktop/compositor/protocols/rouge-quit-v1.xml). The only file that names it. The desktop offers it
//! to Task Manager alone, and takes an order only with the person's press.

use std::time::{Duration, Instant};

use kit_core::protocol::QuitWord;

/// A word, for which copy (its number in the order; none for one of the whole order), and with
/// `Kept`, whether its app answers, if the desktop says.
pub(crate) type Said = (QuitWord, Option<u32>, Option<bool>);

/// Asks the windows of `copies`, each the starts of its units, to close, and calls `said` on another
/// thread with what the desktop says: refused, or asked or no window for each copy; after asked, kept
/// if a window stays, or its app does not answer; and at the end, however it came, done. The desktop is waited for `within` at the
/// most to take it. False: it could not be asked, and `said` is not called.
pub(crate) fn ask(copies: Vec<Vec<String>>, within: Duration, mut said: impl FnMut(Said) + Send + 'static) -> bool {
    let deadline = Instant::now() + within;
    #[cfg(target_os = "linux")]
    return std::thread::Builder::new()
        .name("kit-quit-copies".into())
        .spawn(move || {
            wl::exchange(copies, deadline, &mut said);
            said((QuitWord::Done, None, None));
        })
        .is_ok();
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (copies, deadline, &mut said);
        false
    }
}

#[cfg(target_os = "linux")]
mod wl {
    use std::time::Instant;

    use kit_core::protocol::QuitWord;
    use wayland_client::protocol::{wl_callback, wl_registry};
    use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};

    use crate::shape::wl::wait_until;

    const MANAGER: &str = "rouge_quit_manager_v1";

    #[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
    mod proto {
        use wayland_client;
        use wayland_client::protocol::*;
        pub mod __interfaces {
            use wayland_client::backend as wayland_backend;
            use wayland_client::protocol::__interfaces::*;
            wayland_scanner::generate_interfaces!("../../../desktop/compositor/protocols/rouge-quit-v1.xml");
        }
        use self::__interfaces::*;
        wayland_scanner::generate_client_code!("../../../desktop/compositor/protocols/rouge-quit-v1.xml");
    }
    use proto::rouge_quit_manager_v1::RougeQuitManagerV1;
    use proto::rouge_quit_order_v1::{self, RougeQuitOrderV1};

    /// The XML as an input of this file, so a change to it rebuilds the crate.
    const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/rouge-quit-v1.xml");

    #[derive(Default)]
    struct Heard {
        /// The manager's number in the registry, and its version there.
        manager: Option<(u32, u32)>,
        is_listed: bool,
        /// What was said and not told on yet.
        words: Vec<super::Said>,
        /// How many copies have their first word.
        answered: usize,
        /// Nothing more comes.
        is_over: bool,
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
            s.is_listed |= matches!(e, wl_callback::Event::Done { .. });
        }
    }

    delegate_noop!(Heard: ignore RougeQuitManagerV1);

    impl Dispatch<RougeQuitOrderV1, ()> for Heard {
        fn event(s: &mut Self, _: &RougeQuitOrderV1, e: rouge_quit_order_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            use rouge_quit_order_v1::Event;
            let mut answers = None;
            let (word, copy, is_over) = match e {
                Event::Asked { copy } => (QuitWord::Asked, Some(copy), false),
                Event::NoWindow { copy } => (QuitWord::NoWindow, Some(copy), false),
                Event::Refused => (QuitWord::Refused, None, true),
                Event::Kept { copy } => (QuitWord::Kept, Some(copy), false),
                Event::Stays { copy, answers: its } => {
                    answers = Some(its != 0);
                    (QuitWord::Kept, Some(copy), false)
                }
                Event::Done => return s.is_over = true,
            };
            s.answered += usize::from(matches!(word, QuitWord::Asked | QuitWord::NoWindow));
            s.words.push((word, copy, answers));
            s.is_over |= is_over;
        }
    }

    /// Returns when the order is over, or was not taken by `deadline`.
    pub(super) fn exchange(copies: Vec<Vec<String>>, deadline: Instant, said: &mut impl FnMut(super::Said)) {
        let count = copies.len();
        // A connection of its own: the desktop looks for the press on any of this program's. It stays
        // while the order stands, as the order goes with it.
        let Ok(conn) = Connection::connect_to_env() else { return };
        let mut queue = conn.new_event_queue::<Heard>();
        let qh = queue.handle();
        let mut heard = Heard::default();
        let registry = conn.display().get_registry(&qh, ());
        conn.display().sync(&qh, ());
        if wait_until(&conn, &mut queue, &mut heard, deadline, |h| h.is_listed).is_err() || Instant::now() >= deadline {
            return;
        }
        let Some((name, version)) = heard.manager else { return };
        // (Version 2 says whether an app that stays answers.)
        let manager: RougeQuitManagerV1 = registry.bind(name, version.min(2), &qh, ());
        let order = manager.get_order(&qh, ());
        for (copy, starts) in (0..).zip(copies) {
            starts.into_iter().for_each(|start| order.add(copy, start));
        }
        order.commit();
        if wait_until(&conn, &mut queue, &mut heard, deadline, |h| h.answered >= count || h.is_over).is_err() {
            return;
        }
        loop {
            heard.words.drain(..).for_each(&mut *said);
            if heard.is_over || queue.blocking_dispatch(&mut heard).is_err() {
                return;
            }
        }
    }
}
