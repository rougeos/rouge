//! A password field: the app places it and never has its text (D248,
//! docs/proposals/password-field.md). The text is in the renderer's editor and nowhere else of ours,
//! and the editor wipes what it drops. The app is told whether it is empty and whether it is the
//! same as another (`tell`); it is emptied when the app asks and when nobody touches it for its time.
//!
//! What may still tell of the text goes through here too: the keys pressed in the field (`keeps`),
//! and a dump of the program if it crashes meanwhile (`hold_dumps`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Duration;

use kit_core::NodeId;
use kit_core::props::{Password, told_from_password};
use kit_core::protocol::Event;
use kit_core::tree::PasswordTold;
use rune::{Key, KeyEvent, TextEdit};

use crate::emit;
use crate::host::Host;

/// A field that nobody touches for this long is emptied (D248).
const LIFE: Duration = Duration::from_secs(300);

/// [`LIFE`], or less for the checks: KIT_PASSWORD_LIFE, in milliseconds.
fn life() -> Duration {
    static ASKED: OnceLock<Duration> = OnceLock::new();
    *ASKED.get_or_init(|| {
        let asked = std::env::var("KIT_PASSWORD_LIFE").ok().and_then(|ms| ms.parse().ok());
        asked.map_or(LIFE, |ms| LIFE.min(Duration::from_millis(ms)))
    })
}

thread_local! {
    /// The fields that a thread waits for (`wait`), one thread each: when it is emptied, by [`now`], or
    /// None for one that holds nothing any more, which its thread finds and ends.
    static DUE: RefCell<HashMap<NodeId, Option<Duration>>> = RefCell::default();
}

/// The time since the machine started, its sleep included: a password typed before the lid was closed is
/// not there the next morning.
fn now() -> Duration {
    // macOS's monotonic clock goes on while the machine sleeps, and Linux's does not.
    #[cfg(target_os = "linux")]
    const CLOCK: libc::clockid_t = libc::CLOCK_BOOTTIME;
    #[cfg(not(target_os = "linux"))]
    const CLOCK: libc::clockid_t = libc::CLOCK_MONOTONIC;
    let mut at = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `at` is a valid `timespec` to write to. Both systems have the clock.
    unsafe { libc::clock_gettime(CLOCK, &mut at) };
    Duration::new(at.tv_sec as u64, at.tv_nsec as u32)
}

fn of(h: &Host, id: NodeId) -> Option<Password> {
    h.tree().inputs.get(&id)?.password
}

/// Tells the app what it may know of its password fields, after `id` was edited: of that one, and
/// of those that repeat it. One in another window than what it repeats is not the same as it.
pub(crate) fn tell(h: &Host, id: NodeId, expired: bool) {
    touch(h, id);
    tell_all(h, expired.then_some(id));
}

/// The same, with no field edited: this state may draw others than before.
pub(crate) fn tell_all(h: &Host, expired: Option<NodeId>) {
    let fields: Vec<NodeId> = h.editors.keys().copied().filter(|&f| of(h, f).is_some()).collect();
    for field in fields {
        let repeated = h.tree().repeated_by(field);
        let text = &h.editors[&field].text;
        let same = !text.is_empty() && repeated.and_then(|r| h.editors.get(&r)).is_some_and(|r| r.text == *text);
        let now = PasswordTold { empty: text.is_empty(), same };
        let is_news = h.tree_mut().password_is(field, now);
        let expired = expired == Some(field);
        if is_news || expired {
            emit(Event::Password { id: field, empty: now.empty, same: now.same, expired });
        }
    }
    hold_dumps(h.tree().inputs.values().any(|i| !i.told.empty));
}

/// Empties a field. Whether it held anything.
pub(crate) fn clear(h: &mut Host, id: NodeId, expired: bool) -> bool {
    let Some(e) = h.editors.get_mut(&id).filter(|e| !e.text.is_empty()) else { return false };
    e.replace_text("");
    untouch(id);
    h.carets.get_mut().remove(&id);
    tell(h, id, expired);
    true
}

/// A field's editor is gone, which wiped the text: the field left, or the window it is in did, which
/// the app may not have heard of yet.
pub(crate) fn gone(h: &Host, id: NodeId) {
    untouch(id);
    let is_news = h.tree_mut().password_is(id, PasswordTold::default());
    if is_news {
        emit(Event::Password { id, empty: true, same: false, expired: false });
    }
    tell(h, id, false);
}

/// The person did something in a field: its time begins again, if it holds anything.
pub(crate) fn touch(h: &Host, id: NodeId) {
    if of(h, id).is_none() {
        return;
    }
    if h.editors.get(&id).is_none_or(|e| e.text.is_empty()) {
        return untouch(id);
    }
    let due = now() + life();
    let is_waited_for = DUE.with_borrow_mut(|d| d.insert(id, Some(due))).is_some();
    if !is_waited_for {
        wait(id, due);
    }
}

fn untouch(id: NodeId) {
    DUE.with_borrow_mut(|d| {
        if let Some(due) = d.get_mut(&id) {
            *due = None;
        }
    });
}

fn due(id: NodeId) -> Option<Duration> {
    DUE.with_borrow(|d| d.get(&id).copied().flatten())
}

/// Looks at a field again when it is `due`. A thread's sleep stands still while the machine's own lasts, so
/// it looks at the clock every few seconds, and soon after the machine wakes.
fn wait(id: NodeId, due: Duration) {
    let waits = std::thread::Builder::new().name("kit-password".into()).spawn(move || {
        while let Some(left) = due.checked_sub(now()).filter(|left| !left.is_zero()) {
            std::thread::sleep(left.min(Duration::from_secs(5)));
        }
        if let Some(handle) = crate::HANDLE.get() {
            handle.update_where(move |_| Some(id), move |h, _| look_again(h, id));
        }
    });
    if waits.is_err() {
        // The next key asks for one again.
        DUE.with_borrow_mut(|d| d.remove(&id));
    }
}

fn look_again(h: &mut Host, id: NodeId) -> bool {
    let due = due(id);
    if let Some(later) = due.filter(|due| *due > now()) {
        wait(id, later);
        return false;
    }
    DUE.with_borrow_mut(|d| d.remove(&id));
    due.is_some() && clear(h, id, true)
}

/// Whether `typed` fits in input `id` in the place of its selection: anything does, but in a password
/// field, which takes no more than [`Password::MAX_BYTES`]. What does not fit goes in not at all.
pub(crate) fn has_room(h: &Host, id: NodeId, typed: &str) -> bool {
    of(h, id).is_none() || h.editors.get(&id).is_none_or(|e| fits(e, typed))
}

fn fits(e: &TextEdit, typed: &str) -> bool {
    e.text.len() - e.anchor.abs_diff(e.focus) + typed.len() <= Password::MAX_BYTES
}

/// A key pressed in password field `id`, before the field has it. Whether it ends here: a letter there
/// is no room for. The machine may have woken with it: what was typed too long ago goes first.
pub(crate) fn on_key(h: &mut Host, id: NodeId, k: &KeyEvent) -> bool {
    if due(id).is_some_and(|due| due <= now()) {
        clear(h, id, true);
    }
    touch(h, id);
    matches!(&k.key, Key::Text(t) if !k.mods.cmd && !k.mods.ctrl && !has_room(h, id, t))
}

/// Whether a key is not to be told to the app, by nobody: it was pressed in a password field, and
/// says something of the text (`told_from_password`).
pub(crate) fn keeps(h: &Host, name: &str, k: &KeyEvent) -> bool {
    has_keyboard(h) && !told_from_password(name, k.mods.cmd, k.mods.ctrl)
}

/// Whether a password field has the keyboard.
pub(crate) fn has_keyboard(h: &Host) -> bool {
    h.field_edits.focused.is_some_and(|id| of(h, id).is_some())
}

/// While a password is typed, a crash leaves no dump of the program's memory: its own limit for one is
/// zero, and what it was again afterwards. (os/docs/sealing.md, 5.5: systemd-coredump keeps nothing
/// then. A program started meanwhile has the same limit.)
fn hold_dumps(is_held: bool) {
    static WAS: std::sync::Mutex<Option<libc::rlim_t>> = std::sync::Mutex::new(None);
    let mut was = WAS.lock().unwrap_or_else(|e| e.into_inner());
    if was.is_some() == is_held {
        return;
    }
    let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: `limit` is a valid `rlimit` to write to.
    if unsafe { libc::getrlimit(libc::RLIMIT_CORE, &mut limit) } != 0 {
        return;
    }
    let before = std::mem::replace(&mut limit.rlim_cur, was.unwrap_or(0));
    // SAFETY: `limit` is a valid `rlimit` to read, its hard limit unchanged.
    if unsafe { libc::setrlimit(libc::RLIMIT_CORE, &limit) } == 0 {
        *was = is_held.then_some(before);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(json: &str) -> Host {
        let app = Host::default();
        app.program.apply(kit_core::protocol::decode_batch(&format!(r#"{{"ops": {json}}}"#)).unwrap().ops);
        Host::of_surface(&app.program, 1, 1)
    }

    /// Two passwords, the second to repeat the first, and an ordinary field.
    fn fields() -> Host {
        host(
            r#"[["c",1,"shell_surface",{"shell":{"name":"a","level":"aboveAll"}}],["a",0,1,0],
            ["c",2,"input",{"password":{"key":7}}],["c",3,"input",{"password":{"key":8,"repeats":7}}],["c",4,"input",{}],
            ["a",1,2,0],["a",1,3,0],["a",1,4,0]]"#,
        )
    }

    fn typed(h: &mut Host, id: NodeId, text: &str) {
        h.editors.get_mut(&id).unwrap().paste(text);
        h.tell_text(id);
    }

    #[test]
    fn the_tree_never_has_the_text() {
        let mut h = fields();
        typed(&mut h, 2, "mzkqvwpx");
        typed(&mut h, 3, "mzkq");
        assert_eq!(h.tree().inputs[&2].told, PasswordTold { empty: false, same: false });
        assert_eq!(h.tree().inputs[&3].told, PasswordTold { empty: false, same: false });
        typed(&mut h, 3, "vwpx");
        assert_eq!(h.tree().inputs[&3].told, PasswordTold { empty: false, same: true });
        assert!(h.tree().inputs.values().all(|i| i.value.is_empty()));
        // The one it repeats changes: it is not the same any more, with no key in it.
        typed(&mut h, 2, "j");
        assert!(!h.tree().inputs[&3].told.same);
        assert!(clear(&mut h, 3, false) && !clear(&mut h, 3, false));
        assert_eq!((h.editors[&3].text.as_str(), h.tree().inputs[&3].told), ("", PasswordTold::default()));
    }

    #[test]
    fn a_state_that_draws_it_from_here_on_has_the_text_or_says_that_it_is_gone() {
        let mut h = fields();
        typed(&mut h, 2, "mzkq");
        let mut other = Host::of_surface(&h.program, 2, 1);
        other.take_inputs(h.give_inputs());
        tell_all(&other, None);
        assert_eq!((other.editors[&2].text.as_str(), h.tree().inputs[&2].told.empty), ("mzkq", false));
        tell_all(&Host::of_surface(&h.program, 3, 1), None);
        assert!(h.tree().inputs[&2].told.empty);
    }

    #[test]
    fn a_password_takes_1024_bytes_and_no_part_of_what_does_not_fit() {
        let mut h = fields();
        typed(&mut h, 2, &"é".repeat(511));
        assert!(has_room(&h, 2, "ab") && !has_room(&h, 2, "abc") && has_room(&h, 4, &"a".repeat(5000)));
        // In the place of a selection there is that much more.
        h.editors.get_mut(&2).unwrap().set_selection(0, 4);
        assert!(has_room(&h, 2, "abcdef") && !has_room(&h, 2, "abcdefg"));
    }

    #[test]
    fn a_key_after_its_time_finds_the_field_empty() {
        let mut h = fields();
        typed(&mut h, 2, "mzkq");
        let key = KeyEvent { key: Key::Text("v".into()), mods: rune::Mods::default() };
        assert!(!on_key(&mut h, 2, &key) && h.editors[&2].text == "mzkq");
        // The machine slept over it.
        DUE.with_borrow_mut(|d| d.insert(2, Some(Duration::ZERO)));
        assert!(!on_key(&mut h, 2, &key) && h.editors[&2].text.is_empty());
        assert_eq!((h.tree().inputs[&2].told, due(2)), (PasswordTold::default(), None));
        assert!(now() > Duration::ZERO);
    }

    #[test]
    fn a_key_in_a_password_is_kept_from_the_app() {
        let mut h = fields();
        let key = |key: Key, cmd: bool| KeyEvent { key, mods: rune::Mods { cmd, ..Default::default() } };
        let kept = |h: &Host, name: &str, cmd: bool| keeps(h, name, &key(Key::Text(name.into()), cmd));
        assert!(!kept(&h, "a", false));
        h.field_edits.focused = Some(2);
        assert!(["a", " ", "Backspace", "Delete", "ArrowLeft", "ArrowUp", "Home", "End", "PageDown"].iter().all(|name| kept(&h, name, false)));
        assert!(["Enter", "Escape", "Tab"].iter().all(|name| !kept(&h, name, false)) && !kept(&h, "s", true));
        h.field_edits.focused = Some(4);
        assert!(!kept(&h, "a", false));
    }
}
