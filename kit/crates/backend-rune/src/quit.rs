//! The order to quit copies of an app, for the system's Task Manager (`rouge_quit_v1`,
//! desktop/compositor/protocols/rouge-quit-v1.xml). The only file that names it. The desktop offers it
//! to Task Manager alone, and takes an order only with the person's press.

use kit_core::protocol::QuitWord;

/// A word, and for which copy (its number in the order); none for one of the whole order.
pub(crate) type Said = (QuitWord, Option<u32>);

/// Asks the windows of `copies`, each the starts of its units, to close, and calls `said` on another
/// thread with what the desktop says: refused, or asked or no window for each copy; after asked, kept
/// if a window stays. False: it could not be asked, and `said` is not called.
pub(crate) fn ask(copies: Vec<Vec<String>>, said: impl FnMut(Said) + Send + 'static) -> bool {
    #[cfg(target_os = "linux")]
    return std::thread::Builder::new().name("kit-quit-copies".into()).spawn(move || wl::exchange(copies, said)).is_ok();
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (copies, said);
        false
    }
}

#[cfg(target_os = "linux")]
mod wl {
    use std::time::{Duration, Instant};

    use kit_core::protocol::QuitWord;
    use wayland_client::globals::{GlobalListContents, registry_queue_init};
    use wayland_client::protocol::wl_registry;
    use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};

    use crate::shape::wl::wait_until;

    /// The longest the compositor is waited for to take an order: it answers at once.
    const ANSWER_WITHIN: Duration = Duration::from_secs(3);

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
        /// What was said and not told on yet.
        words: Vec<super::Said>,
        /// How many copies have their first word.
        answered: usize,
        /// Nothing more comes.
        is_over: bool,
    }

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Heard {
        fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
    }

    delegate_noop!(Heard: ignore RougeQuitManagerV1);

    impl Dispatch<RougeQuitOrderV1, ()> for Heard {
        fn event(s: &mut Self, _: &RougeQuitOrderV1, e: rouge_quit_order_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            use rouge_quit_order_v1::Event;
            let (word, copy, is_over) = match e {
                Event::Asked { copy } => (QuitWord::Asked, Some(copy), false),
                Event::NoWindow { copy } => (QuitWord::NoWindow, Some(copy), false),
                Event::Refused => (QuitWord::Refused, None, true),
                Event::Kept { copy } => (QuitWord::Kept, Some(copy), false),
                Event::Done => return s.is_over = true,
            };
            s.answered += usize::from(matches!(word, QuitWord::Asked | QuitWord::NoWindow));
            s.words.push((word, copy));
            s.is_over |= is_over;
        }
    }

    pub(super) fn exchange(copies: Vec<Vec<String>>, mut said: impl FnMut(super::Said)) {
        let count = copies.len();
        // A connection of its own: the desktop looks for the press on any of this program's. It stays
        // while the order stands, as the order goes with it.
        let ordered = Connection::connect_to_env().ok().and_then(|conn| {
            let (globals, queue) = registry_queue_init::<Heard>(&conn).ok()?;
            let manager: RougeQuitManagerV1 = globals.bind(&queue.handle(), 1..=1, ()).ok()?;
            let order = manager.get_order(&queue.handle(), ());
            for (copy, starts) in (0..).zip(copies) {
                starts.into_iter().for_each(|start| order.add(copy, start));
            }
            order.commit();
            Some((conn, queue))
        });
        let Some((conn, mut queue)) = ordered else { return said((QuitWord::Refused, None)) };
        let mut heard = Heard::default();
        let answered = wait_until(&conn, &mut queue, &mut heard, Instant::now() + ANSWER_WITHIN, |h| h.answered >= count || h.is_over);
        if answered.is_err() {
            return said((QuitWord::Refused, None));
        }
        loop {
            heard.words.drain(..).for_each(&mut said);
            if heard.is_over || queue.blocking_dispatch(&mut heard).is_err() {
                return;
            }
        }
    }
}
