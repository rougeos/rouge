//! A window's name, told to the desktop before the window's first commit (`<Window id>`; T423, T426;
//! docs/proposals/restoring-apps.md, "The window's id"). By it the desktop puts a window that is opened
//! again where it was, with the size it had. The protocol is the public `xdg-session-management`
//! (desktop/compositor/protocols/); the only file that names it.
//!
//! - **The first commit waits for the name.** It asks for the window's first size, and a window can be
//!   given its place only before it. But the app's own window is made before the app has said anything. So
//!   the renderer leaves that commit to us (`App::hold_first_commit`), and it is made at the first batch
//!   that says what is in the window ([`says`]), content or not. Nothing else is waited for: whether the
//!   desktop knew the window ([`is_back`]) is read when its first size is chosen.
//! - **Every window is restored,** a new one too: a name that the desktop does not know is added by the
//!   same request. The other one, for new names alone, would end the app over one that it knows.
//! - **A name is a window's `id`,** with a word before it ([`name_of`]), so that no `id` can be the one name
//!   that the windows without an `id` have between them. One name is one window's at a time: another
//!   that asks for it while the first is open has none, and is placed as new.
//! - **A window that was left** ([`left`]) gives its name up to the next that asks for it, though it is
//!   still there: it stays on the screen for the one in its place, or the renderer has not closed it yet.
//!   The desktop keeps where it was at that moment. If something else is shown in it instead (the app's own
//!   window, opened again before it had gone), it gives the name up too, as it can have no other.
//! - **Whose the windows are** is the session's id, which the desktop gives the app once. It is kept in the
//!   app's `data` folder ([`FILE`]). An app without that folder has no session, and one whose file cannot be
//!   read a new one: its windows are placed as new.
//! - **Windows that the app refuses** are kept beside it ([`REFUSED`]): an app that answers `restore` with
//!   `false` cannot use what it keeps of them (a version from before the one that saved it), and the
//!   desktop gives them up as it hears the answer. A later start that knows this file asks the app for
//!   them again, for [`REFUSED_FOR`] from the first refusal. A version that does not know the file leaves
//!   it, and the desktop's own record stays as every version reads it.
//! - **On our desktop alone so far** (`shape::active`): on another the names have not been tried.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::host::Slot;

/// The session's id, in the app's `data` folder. Hidden: it is no file of the app's or the person's.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
const FILE: &str = ".window-session";
/// The file of the windows that the app has refused, beside that one.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
const REFUSED: &str = ".window-refused";
/// How long they are asked for again, in seconds.
const REFUSED_FOR: u64 = 30 * 24 * 3600;
/// As many as the desktop keeps of an app (desktop/compositor/src/places.rs).
const REFUSED_MAX: usize = 64;
/// The longest name the desktop keeps a place for, in bytes (desktop/compositor/src/places.rs).
const NAME_MAX: usize = 128;

/// The file of the session's id, where the app's windows have names. Set at the app's start.
static KEPT_IN: OnceLock<Option<PathBuf>> = OnceLock::new();

/// At the app's start, before its window, and after `shape::probe` has said which desktop it is.
pub(crate) fn start(app_id: Option<&str>, holds: bool) {
    #[cfg(target_os = "linux")]
    let folder = app_id.filter(|_| holds && crate::shape::active()).and_then(kit_core::app_data::data);
    #[cfg(not(target_os = "linux"))]
    let folder = {
        let _ = (app_id, holds);
        None::<PathBuf>
    };
    let _ = KEPT_IN.set(folder.map(|folder| folder.join(FILE)));
}

/// Whether the app's windows have names, and so are made without their first commit.
pub(crate) fn holds() -> bool {
    KEPT_IN.get().is_some_and(Option::is_some)
}

/// What the desktop is to know a window by; None: by nothing, it is placed as new.
type Name = Option<String>;

/// The `id` in a name that the desktop gives back; none for the one without.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn id_of(name: &str) -> Option<&str> {
    name.strip_prefix("id/").filter(|_| name.len() <= NAME_MAX)
}

/// The id of the session in which the desktop may keep windows for the app: none for a new one.
pub(crate) fn kept_session() -> Option<String> {
    #[cfg(unix)]
    return KEPT_IN.get().and_then(Option::as_deref).and_then(read);
    #[cfg(not(unix))]
    None
}

/// The windows that the app has refused: since when (seconds since 1970), and their `id`s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Refused {
    pub since: u64,
    pub ids: Vec<String>,
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// `ids` added to those refused before, which count from their first refusal.
fn joined(was: Option<Refused>, ids: &[String], now: u64) -> Refused {
    let mut all = was.unwrap_or(Refused { since: now, ids: Vec::new() });
    for id in ids {
        if all.ids.len() < REFUSED_MAX && !all.ids.contains(id) {
            all.ids.push(id.clone());
        }
    }
    all
}

/// What the file says, if it is not too old at `now`. (One from a later date was written by a wrong clock.)
fn parsed(text: &str, now: u64) -> Option<Refused> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let since = value.get("since")?.as_u64()?.min(now);
    let ids = value.get("ids")?.as_array()?.iter().filter_map(|id| id.as_str().map(str::to_owned)).take(REFUSED_MAX).collect();
    (now - since < REFUSED_FOR).then_some(Refused { since, ids })
}

fn refused_file() -> Option<PathBuf> {
    KEPT_IN.get().and_then(Option::as_deref).map(|file| file.with_file_name(REFUSED))
}

/// Those that are still to be asked for.
pub(crate) fn refused() -> Option<Refused> {
    #[cfg(unix)]
    return refused_file().and_then(|file| read_text(&file, 64 * 1024)).and_then(|text| parsed(&text, now()));
    #[cfg(not(unix))]
    None
}

/// The app has refused these.
pub(crate) fn refuse(ids: &[String]) {
    #[cfg(unix)]
    if let Some(file) = refused_file().filter(|_| !ids.is_empty()) {
        let all = joined(refused(), ids, now());
        let text = serde_json::json!({ "since": all.since, "ids": all.ids }).to_string();
        // At once, and not on a thread of its own: an app that says so may be quit the next moment.
        if let Err(e) = keep(&file, &text) {
            eprintln!("kit: the windows that the app could not bring back are forgotten: {e}");
        }
    }
    #[cfg(not(unix))]
    let _ = ids;
}

/// The app has answered for its windows: none is asked for again.
pub(crate) fn forget_refused() {
    if let Some(file) = refused_file() {
        let _ = std::fs::remove_file(file);
    }
}

/// Whether the desktop has been told the name of each open window that is to have one.
pub(crate) fn all_named() -> bool {
    crate::windows::named().iter().all(|(slot, _)| of(*slot).is_settled.get())
}

/// The windows' connection, on which their names went.
pub(crate) fn connection() -> crate::restore::Theirs {
    #[cfg(target_os = "linux")]
    return wl::connection();
}

/// The name of a window with this `id`, or of the ones without.
fn name_of(id: Option<&str>) -> Name {
    let name = id.map_or("window".to_owned(), |id| format!("id/{id}"));
    (name.len() <= NAME_MAX && !name.contains('\0')).then_some(name)
}

/// Of a window: what it is called, and what became of it.
#[derive(Default)]
struct Of {
    /// None: the app has not said which window it is.
    said: RefCell<Option<Name>>,
    /// Its first commit is asked for: nothing said later is heard, but for a window that was left.
    is_settled: Cell<bool>,
    /// It was closed, or what was in it went, since it got its name.
    is_left: Cell<bool>,
    /// It has drawn its first frame, so the desktop has answered.
    is_answered: Cell<bool>,
    /// Dropped as the window is released or goes; what is left at the thread's end is not (shape.rs, `Held`).
    #[cfg(target_os = "linux")]
    named: crate::shape::Held<wl::Named>,
}

thread_local! {
    static WINDOWS: crate::windows::PerWindow<Of> = const { crate::windows::PerWindow::new() };
}

fn of(slot: Slot) -> std::rc::Rc<Of> {
    WINDOWS.with(|all| all.of(slot))
}

/// What the app says of the window in `slot`, after each batch that concerns it. `is_there`: it has said
/// what is in it. `is_restorable`: the desktop is to know it again.
pub(crate) fn says(slot: Slot, is_there: bool, id: Option<&str>, is_restorable: bool) {
    if !holds() {
        return;
    }
    let ours = of(slot);
    // (One that stays on the screen for another still draws what the app took away.)
    let is_there = is_there && crate::windows::is_open(slot);
    let name = is_there.then(|| if is_restorable { name_of(id) } else { None });
    if is_restorable && id.is_some() && name == Some(None) && *ours.said.borrow() != name {
        eprintln!("kit: a window's id cannot be used by the desktop to put it back where it was: it is too long, or has a zero in it");
    }
    *ours.said.borrow_mut() = name;
    settle(slot, &ours);
}

/// A window was made, without its first commit.
pub(crate) fn made(slot: Slot) {
    if holds() {
        let ours = of(slot);
        ours.is_settled.set(false);
        ours.is_left.set(false);
        ours.is_answered.set(false);
        settle(slot, &ours);
    }
}

/// A window was closed, or the app took away what was in it. It may be there for a while, and something
/// else come into it.
pub(crate) fn left(slot: Slot) {
    if holds() {
        of(slot).is_left.set(true);
    }
}

/// Names the window and lets its first commit be made, once it is there and the app has said which it is.
fn settle(slot: Slot, ours: &Of) {
    #[cfg(target_os = "linux")]
    {
        if ours.is_settled.get() {
            // Something is in it again. Is it still the window that the desktop knows by that name?
            let said = ours.said.borrow();
            let Some(now) = &*said else { return };
            if ours.is_left.take() {
                ours.named.borrow_mut().take_if(|named| now.as_ref() != Some(&named.name));
            }
            return;
        }
        let Some((window, handle)) = crate::windows::native(slot).zip(crate::windows::of_slot(slot)) else { return };
        if wl::has_session(&window) {
            let said = ours.said.borrow();
            let Some(name) = &*said else { return };
            let name = name.as_deref().filter(|name| is_free(slot, name));
            *ours.named.borrow_mut() = name.and_then(|name| wl::name(&window, name));
        }
        ours.is_settled.set(true);
        // With the renderer's next turn, after what the window was asked in this one: whose dialog it is.
        handle.release_first_commit();
        crate::launches::named();
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (slot, ours);
}

/// Whether the window may have the name. Another that has it and was left gives it up here.
#[cfg(target_os = "linux")]
fn is_free(slot: Slot, name: &str) -> bool {
    let all = WINDOWS.with(|all| all.all());
    let Some((_, has)) = all.iter().find(|(other, of)| *other != slot && of.named.borrow().as_ref().is_some_and(|n| n.name == name)) else { return true };
    has.named.borrow_mut().take_if(|_| has.is_left.get()).is_some()
}

/// Whether the desktop had a place for the window, and so gave it its first size. Known once that size
/// has come.
pub(crate) fn is_back(slot: Slot) -> bool {
    #[cfg(target_os = "linux")]
    if holds() {
        wl::hear();
        let is_back = of(slot).named.borrow().as_ref().is_some_and(|n| n.is_back.load(std::sync::atomic::Ordering::Relaxed));
        if is_back {
            // The app's own window is opened again by the renderer at the size it had.
            crate::first_content::leaves_a_size(slot);
        }
        return is_back;
    }
    let _ = slot;
    false
}

/// A frame of the window was drawn. At the first one the desktop's answers are there to be read.
#[cfg(target_os = "linux")]
pub(crate) fn frame_drawn(slot: Slot) {
    if holds() && !of(slot).is_answered.replace(true) {
        is_back(slot);
    }
}

/// The window is about to be destroyed: its name goes first, and is free.
pub(crate) fn released(slot: Slot) {
    #[cfg(target_os = "linux")]
    if holds() {
        of(slot).named.borrow_mut().take();
    }
    let _ = slot;
}

/// A further window's go with it. Its name first: dropping what is kept of it destroys nothing (`Held`),
/// and the renderer may say only later that the window is released.
pub(crate) fn forget(slot: Slot) {
    released(slot);
    WINDOWS.with(|all| all.forget(slot));
}

#[cfg(target_os = "linux")]
mod wl {
    use std::cell::RefCell;
    use std::mem::ManuallyDrop;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use rune_window::platform::wayland::WindowExtWayland;
    use rune_window::window::Window;
    use wayland_client::backend::{Backend, ObjectId};
    use wayland_client::globals::{GlobalListContents, registry_queue_init};
    use wayland_client::protocol::wl_registry;
    use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};
    use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;

    #[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
    mod proto {
        use wayland_client;
        use wayland_client::protocol::*;
        use wayland_protocols::xdg::shell::client::*;
        pub mod __interfaces {
            use wayland_client::backend as wayland_backend;
            use wayland_client::protocol::__interfaces::*;
            use wayland_protocols::xdg::shell::client::__interfaces::*;
            wayland_scanner::generate_interfaces!("../../../desktop/compositor/protocols/xdg-session-management-v1.xml");
        }
        use self::__interfaces::*;
        wayland_scanner::generate_client_code!("../../../desktop/compositor/protocols/xdg-session-management-v1.xml");
    }
    use proto::xdg_session_manager_v1::{Reason, XdgSessionManagerV1};
    use proto::xdg_session_v1::{self, XdgSessionV1};
    use proto::xdg_toplevel_session_v1::{self, XdgToplevelSessionV1};

    /// The XML as an input of this file, so a change to it rebuilds the crate.
    const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/xdg-session-management-v1.xml");

    /// The app's session, on the connection of its windows.
    struct Session {
        conn: Connection,
        queue: EventQueue<Heard>,
        heard: Heard,
        object: XdgSessionV1,
    }

    /// What the desktop has said and nothing was done about yet.
    #[derive(Default)]
    struct Heard {
        /// The id of a session that it made.
        new_id: Option<String>,
    }

    enum Asked {
        NotYet,
        /// None: it offers none. Never dropped: it would be as the thread ends, when the renderer's display
        /// is closed, and destroying its queue and objects there ends the app with a fault (shape.rs, `Held`).
        Once(Option<ManuallyDrop<Session>>),
    }

    thread_local! {
        /// Asked for with the process's first window: every window is on that connection.
        static SESSION: RefCell<Asked> = const { RefCell::new(Asked::NotYet) };
    }

    /// A window's name, while it has one.
    pub(super) struct Named {
        pub name: String,
        pub is_back: Arc<AtomicBool>,
        object: XdgToplevelSessionV1,
        conn: Connection,
    }

    impl Drop for Named {
        fn drop(&mut self) {
            self.object.destroy();
            let _ = self.conn.flush();
        }
    }

    delegate_noop!(Heard: ignore XdgSessionManagerV1);

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Heard {
        fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
    }

    impl Dispatch<XdgSessionV1, ()> for Heard {
        fn event(s: &mut Self, _: &XdgSessionV1, e: xdg_session_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            // Replaced: another start of the app has it now, and what is asked of ours does nothing.
            if let xdg_session_v1::Event::Created { session_id } = e {
                s.new_id = Some(session_id);
            }
        }
    }

    impl Dispatch<XdgToplevelSessionV1, Arc<AtomicBool>> for Heard {
        fn event(_: &mut Self, _: &XdgToplevelSessionV1, e: xdg_toplevel_session_v1::Event, is_back: &Arc<AtomicBool>, _: &Connection, _: &QueueHandle<Self>) {
            // (The one event there is in its version 1, which is the one asked for.)
            let xdg_toplevel_session_v1::Event::Restored = e;
            is_back.store(true, Ordering::Relaxed);
        }
    }

    impl Session {
        fn open(window: &Window) -> Option<Session> {
            let display = window.wayland_display_ptr()?;
            // SAFETY: the renderer's `wl_display` for its event loop, which outlives the window; we never
            // close it (a connection made from a foreign display does not).
            let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
            let conn = Connection::from_backend(backend);
            let (globals, queue) = registry_queue_init::<Heard>(&conn).ok()?;
            let qh = queue.handle();
            let manager: XdgSessionManagerV1 = globals.bind(&qh, 1..=1, ()).ok()?;
            let kept = super::KEPT_IN.get()?.as_deref().and_then(super::read);
            let object = manager.get_session(Reason::Launch, kept, &qh, ());
            manager.destroy();
            Some(Session { conn, queue, heard: Heard::default(), object })
        }
    }

    /// Whether the desktop has a session for the app's windows; asked at the first of them.
    pub(super) fn has_session(window: &Window) -> bool {
        SESSION.with(|s| {
            let s = &mut *s.borrow_mut();
            if let Asked::NotYet = s {
                *s = Asked::Once(Session::open(window).map(ManuallyDrop::new));
            }
            matches!(s, Asked::Once(Some(_)))
        })
    }

    /// The connection of the windows, once a session was had on it.
    pub(super) fn connection() -> Option<Connection> {
        SESSION.with(|s| match &*s.borrow() {
            Asked::Once(Some(session)) => Some(session.conn.clone()),
            _ => None,
        })
    }

    /// Names a window that has had no commit yet.
    pub(super) fn name(window: &Window, name: &str) -> Option<Named> {
        SESSION.with(|s| {
            let asked = s.borrow();
            let Asked::Once(Some(session)) = &*asked else { return None };
            // SAFETY: the window's live `xdg_toplevel` (`windows::native`), used on the thread that draws
            // the window, before it is released.
            let id = unsafe { ObjectId::from_ptr(XdgToplevel::interface(), window.xdg_toplevel()?.as_ptr().cast()) }.ok()?;
            let toplevel = XdgToplevel::from_id(&session.conn, id).ok()?;
            let is_back = Arc::new(AtomicBool::new(false));
            let object = session.object.restore_toplevel(&toplevel, name.to_owned(), &session.queue.handle(), is_back.clone());
            Some(Named { name: name.to_owned(), is_back, object, conn: session.conn.clone() })
        })
    }

    /// What the desktop has said since: the renderer reads the connection, and leaves here what is ours.
    pub(super) fn hear() {
        SESSION.with(|s| {
            let mut asked = s.borrow_mut();
            let Asked::Once(Some(session)) = &mut *asked else { return };
            let session = &mut **session;
            let _ = session.queue.dispatch_pending(&mut session.heard);
            let Some(id) = session.heard.new_id.take() else { return };
            let Some(file) = super::KEPT_IN.get().and_then(|file| file.as_deref()) else { return };
            super::keep_soon(file.to_owned(), id);
        });
    }
}

// ------------------------------------------------------------------ the session's id on the disk

/// More than any desktop gives (ours: 32 letters). A longer one is not kept: its windows are new each time.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
const ID_MAX: usize = 256;

/// The id as `read` takes it.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn is_id(id: &str) -> bool {
    (1..=ID_MAX).contains(&id.len()) && id.chars().all(|c| !c.is_control() && !c.is_whitespace())
}

#[cfg(unix)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn read(file: &std::path::Path) -> Option<String> {
    let id = read_text(file, ID_MAX as u64 + 2)?;
    let id = id.strip_suffix('\n').unwrap_or(&id);
    is_id(id).then(|| id.to_owned())
}

/// The first `most` bytes of a file of the app's `data`.
#[cfg(unix)]
fn read_text(file: &std::path::Path, most: u64) -> Option<String> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    // Never a link, and no wait where it is no file at all.
    let opened = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(file).ok()?;
    let mut text = String::new();
    opened.take(most).read_to_string(&mut text).ok()?;
    Some(text)
}

/// Writes it, aside and then in its place, for this person alone.
#[cfg(unix)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn keep(file: &std::path::Path, id: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let aside = file.with_extension("new");
    let _ = std::fs::remove_file(&aside);
    let mut new = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&aside)?;
    new.write_all(format!("{id}\n").as_bytes())?;
    new.sync_all()?;
    std::fs::rename(&aside, file)
}

/// On a thread of its own: the disk may be slow, and the window is being shown.
#[cfg(target_os = "linux")]
fn keep_soon(file: PathBuf, id: String) {
    if !is_id(&id) {
        return;
    }
    let write = move || {
        if let Err(e) = keep(&file, &id) {
            eprintln!("kit: the desktop will not know this app's windows the next time: {e}");
        }
    };
    let _ = std::thread::Builder::new().name("kit-window-names".into()).spawn(write);
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn refused_windows_are_kept_for_a_month_from_the_first_refusal_and_no_more_than_the_desktop_keeps() {
        let ids = |n: std::ops::Range<usize>| n.map(|i| i.to_string()).collect::<Vec<_>>();
        let first = joined(None, &ids(0..2), 100);
        let more = joined(Some(first), &ids(1..100), 5000);
        assert_eq!((more.since, more.ids), (100, ids(0..REFUSED_MAX)));
        let text = r#"{"since":100,"ids":["a"]}"#;
        assert_eq!(parsed(text, 100 + REFUSED_FOR - 1), Some(Refused { since: 100, ids: vec!["a".into()] }));
        assert_eq!(parsed(text, 100 + REFUSED_FOR), None);
        assert_eq!(parsed(text, 7).map(|r| r.since), Some(7));
        assert_eq!(parsed("half a fi", 7), None);
    }

    #[test]
    fn no_id_has_the_name_of_the_windows_without_one() {
        assert_eq!(name_of(None).as_deref(), Some("window"));
        assert_eq!(name_of(Some("window")).as_deref(), Some("id/window"));
        assert_eq!(name_of(Some("")).as_deref(), Some("id/"));
        // What the desktop would not keep, or the connection not carry.
        assert_eq!(name_of(Some(&"x".repeat(NAME_MAX - 3))).map(|n| n.len()), Some(NAME_MAX));
        assert_eq!(name_of(Some(&"x".repeat(NAME_MAX - 2))), None);
        assert_eq!(name_of(Some("a\0b")), None);
    }

    #[test]
    fn the_sessions_id_is_read_as_it_was_written_and_nothing_else_is_taken_for_one() {
        use std::os::unix::fs::PermissionsExt;
        let folder = std::env::temp_dir().join(format!("kit-window-names-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join(FILE);
        assert_eq!(read(&file), None);
        for id in ["abcdefgh", "another one's, written over it".replace(' ', "-").as_str()] {
            keep(&file, id).unwrap();
            assert_eq!(read(&file).as_deref(), Some(id));
        }
        assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "nothing is left beside it");
        for bad in ["", "\n", "two\nlines", "a b", &"x".repeat(ID_MAX + 1), "a\0b"] {
            std::fs::write(&file, bad).unwrap();
            assert_eq!(read(&file), None, "{bad:?}");
        }
        std::fs::write(&file, [0xff, 0xfe]).unwrap();
        assert_eq!(read(&file), None);
        // A link to another file of the person's.
        std::fs::write(folder.join("other"), "secret").unwrap();
        std::fs::remove_file(&file).unwrap();
        std::os::unix::fs::symlink(folder.join("other"), &file).unwrap();
        assert_eq!(read(&file), None);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
