//! A password field: the app places it and never has its text (D248,
//! docs/proposals/password-field.md). The text is in the renderer's editor and nowhere else of ours,
//! and the editor wipes what it drops. The app is told whether it is empty and whether it is the
//! same as another (`tell`); it is emptied when the app asks and when nobody touches it for its time.
//! It goes out in one way: in a call to one of our services that takes a password (`call`).
//!
//! What may still tell of the text goes through here too: the keys pressed in the field (`may_tell`),
//! and a dump of the program if it crashes meanwhile (`Held`).

use std::collections::BTreeMap;
use std::os::fd::OwnedFd;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use kit_core::NodeId;
use kit_core::password_calls::{Done, Field, PasswordCall, Unsent};
use kit_core::props::Password;
use kit_core::protocol::Event;
use kit_core::tree::PasswordTold;
use rune::{Key, KeyEvent};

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

/// The password fields whose editor holds a text, in every window: in from just before the first letter,
/// out once it is wiped.
struct Held {
    /// When each is emptied, by [`now`].
    due: BTreeMap<NodeId, Duration>,
    /// The one thread that waits for them all is there ([`wait`]).
    is_waited_for: bool,
    /// The process's own limit for a core dump. While a field holds something it is zero, and a crash
    /// leaves no dump of the program's memory. (os/docs/sealing.md, 5.5: systemd-coredump keeps
    /// nothing then. A program started meanwhile has the same limit.)
    core_limit: Option<libc::rlim_t>,
}

static HELD: Mutex<Held> = Mutex::new(Held { due: BTreeMap::new(), is_waited_for: false, core_limit: None });

fn held() -> MutexGuard<'static, Held> {
    HELD.lock().unwrap_or_else(|e| e.into_inner())
}

impl Held {
    fn limit_dumps(&mut self) {
        let is_held = !self.due.is_empty();
        if self.core_limit.is_some() == is_held {
            return;
        }
        let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        // SAFETY: `limit` is a valid `rlimit` to write to.
        if unsafe { libc::getrlimit(libc::RLIMIT_CORE, &mut limit) } != 0 {
            return;
        }
        let before = std::mem::replace(&mut limit.rlim_cur, self.core_limit.unwrap_or(0));
        // SAFETY: `limit` is a valid `rlimit` to read, its hard limit unchanged.
        if unsafe { libc::setrlimit(libc::RLIMIT_CORE, &limit) } == 0 {
            self.core_limit = is_held.then_some(before);
        }
    }
}

/// Field `id` holds something, or is about to: its time begins, or begins again.
fn hold(id: NodeId) {
    let mut held = held();
    held.due.insert(id, now() + life());
    held.limit_dumps();
    if !held.is_waited_for {
        // With no thread to be had the next key asks again, and finds what has run out by itself.
        held.is_waited_for = std::thread::Builder::new().name("kit-password".into()).spawn(wait).is_ok();
    }
}

/// Field `id`'s text is wiped. Whether it held any.
pub(crate) fn let_go(id: NodeId) -> bool {
    let mut held = held();
    let has_held = held.due.remove(&id).is_some();
    held.limit_dumps();
    has_held
}

pub(crate) fn is_held(id: NodeId) -> bool {
    held().due.contains_key(&id)
}

fn has_run_out(id: NodeId) -> bool {
    held().due.get(&id).is_some_and(|due| *due <= now())
}

/// Has the fields emptied that have run out, for as long as any holds something. A thread's sleep stands
/// still while the machine's own lasts, so it looks at the clock every few seconds, and soon after the
/// machine wakes.
fn wait() {
    loop {
        let mut next = Duration::from_secs(5);
        let mut out = vec![];
        let mut held = held();
        if held.due.is_empty() {
            held.is_waited_for = false;
            return;
        }
        let now = now();
        for (id, due) in &held.due {
            match due.checked_sub(now).filter(|left| !left.is_zero()) {
                Some(left) => next = next.min(left),
                None => out.push(*id),
            }
        }
        drop(held);
        for id in out {
            if let Some(handle) = crate::HANDLE.get() {
                handle.update_where(move |_| Some(id), move |h, _| has_run_out(id) && clear(h, id, true));
            }
        }
        std::thread::sleep(next);
    }
}

/// Goes before every change that a key, a paste or a menu makes to an input. In a password field, what
/// has run out goes first (the machine may have woken with this key), its time begins again, and the
/// first letter finds the dumps off. Whether `typed` may go in, in the place of what is selected: a
/// password field takes no more than [`Password::MAX_BYTES`], and no part of what does not fit.
pub(crate) fn admits(h: &mut Host, id: NodeId, typed: &str) -> bool {
    if !h.is_password(id) {
        return true;
    }
    if crate::shell::active() {
        crate::shell::note_used_node(id);
    }
    if has_run_out(id) {
        clear(h, id, true);
    }
    let Some(e) = h.editors.get(&id) else { return false };
    let fits = e.text.len() - e.anchor.abs_diff(e.focus) + typed.len() <= Password::MAX_BYTES;
    // A line break alone does not go in.
    let is_filled = !e.text.is_empty() || fits && typed.contains(|c: char| !c.is_control());
    if is_filled && h.tree().takes_edits(id) {
        hold(id);
    }
    fits
}

/// What a key types in a field: nothing with a modifier that makes it a chord, which Control and Alt
/// together do not.
fn text_of(k: &KeyEvent) -> &str {
    match &k.key {
        Key::Text(t) if !k.is_command_chord() => t,
        _ => "",
    }
}

/// A key pressed in password field `id`, before the field has it. Whether it ends here: a letter there
/// is no room for.
pub(crate) fn on_key(h: &mut Host, id: NodeId, k: &KeyEvent) -> bool {
    !admits(h, id, text_of(k))
}

/// A field was edited. What assistive technology puts in comes by no key and no paste, so `admits` has not
/// seen it: too much, or joined to what had run out, it goes with the rest.
pub(crate) fn edited(h: &mut Host, id: NodeId) {
    let has_run_out = has_run_out(id);
    let is_over = h.editors.get(&id).is_some_and(|e| e.text.len() > Password::MAX_BYTES);
    let is_wiped = (has_run_out || is_over) && clear(h, id, has_run_out);
    if !is_wiped {
        tell(h, Some(id), false);
    }
}

/// Empties a field, `expired` when its time ran out. Whether it held anything.
pub(crate) fn clear(h: &mut Host, id: NodeId, expired: bool) -> bool {
    let is_filled = h.editors.get_mut(&id).filter(|e| !e.text.is_empty()).map(|e| e.replace_text("")).is_some();
    let_go(id);
    if is_filled {
        h.carets.get_mut().remove(&id);
        tell(h, Some(id), expired);
    }
    is_filled
}

/// A field's editor is gone, which wiped the text: the field left, or the window it is in did, which
/// the app may not have heard of yet.
pub(crate) fn gone(h: &Host, id: NodeId) {
    if !let_go(id) {
        return;
    }
    tell(h, None, false);
    let is_news = h.tree_mut().password_is(id, PasswordTold::default());
    if is_news {
        emit(Event::Password { id, empty: true, same: false, expired: false });
    }
}

/// Tells the app what it may know of the password fields drawn from here, after `edited` was, or after there
/// are others than before. One in another window than what it repeats is not the same as it.
pub(crate) fn tell(h: &Host, edited: Option<NodeId>, expired: bool) {
    let is_empty = |id: NodeId| h.editors.get(&id).is_none_or(|e| e.text.is_empty());
    let mut fields: Vec<NodeId> = h.editors.keys().copied().filter(|&f| h.is_password(f)).collect();
    // One that was emptied comes last: the app then hears of it when no other is the same as it.
    let is_emptied = edited.is_some_and(is_empty);
    fields.sort_unstable_by_key(|&f| (edited == Some(f)) == is_emptied);
    for field in fields {
        let empty = is_empty(field);
        // One that is only drawn from here on may be empty here and still have its text where it was.
        if empty && edited == Some(field) {
            let_go(field);
        } else if !empty && (edited == Some(field) || !is_held(field)) {
            hold(field);
        }
        let repeated = h.tree().repeated_by(field).and_then(|r| h.editors.get(&r));
        let same = !empty && repeated.is_some_and(|r| r.text == h.editors[&field].text);
        let is_news = h.tree_mut().password_is(field, PasswordTold { empty, same });
        let expired = expired && edited == Some(field);
        if is_news || expired {
            emit(Event::Password { id: field, empty, same, expired });
        }
    }
}

/// What waits for a call's end hears of it whatever becomes of the state that was to send it: a window
/// that closes drops what is asked of it. Until then the next key waits: the call goes out in the app's answer
/// to the one before (busy.rs).
struct Asked(Option<Done>);

impl Asked {
    /// On the app's thread, as it calls.
    fn new(done: Done) -> Asked {
        crate::busy::call_begins();
        Asked(Some(done))
    }

    fn answer(&mut self, result: Result<OwnedFd, Unsent>) {
        if let Some(done) = self.0.take() {
            done(result);
        }
    }
}

impl Drop for Asked {
    fn drop(&mut self) {
        crate::busy::call_ends();
        self.answer(Err(Unsent::NoPassword));
    }
}

/// Sends a call that takes passwords, from the state that draws their fields.
pub(crate) fn call(call: PasswordCall, done: Done) {
    let mut asked = Asked::new(done);
    let Some(handle) = crate::HANDLE.get() else { return };
    let first = call.first_field().id;
    handle.update_where(
        move |_| Some(first),
        move |h, _| {
            asked.answer(call.send(|alike, is_twice| text_to_send(h, alike, is_twice)));
            false
        },
    );
}

/// What a password's field holds now, the first of `named`, drawn from here as the call's other fields are.
/// After it are those that have to hold the same, as the app's handles have them. The tree has to have the
/// very same ones: a field that a newer one took the password from may still be there, and no handle hears
/// what is typed in it.
///
/// The app's own look at whether two are the same may be old, or never have been, so each is asked here, as it
/// is itself. The one that it repeats has to be there, and with `is_twice` one more in any case.
fn text_to_send<'a>(h: &'a Host, named: &[Field], is_twice: bool) -> Result<&'a str, Unsent> {
    let text_of = |id| h.editors.get(&id).map(|e| e.text.as_str()).filter(|text| !text.is_empty() && !has_run_out(id));
    let (first, tree) = (named[0], h.tree());
    let there = tree.alike(first.id);
    let is_as_named = named.iter().all(|f| there.contains(f)) && there.iter().all(|f| named.contains(f));
    let text = text_of(first.id).filter(|_| is_as_named).ok_or(Unsent::NoPassword)?;
    let repeats = tree.inputs[&first.id].password.and_then(|p| p.repeats);
    let is_whole = repeats.is_none_or(|key| there.iter().any(|f| f.key == key)) && (there.len() > 1 || !is_twice);
    if is_whole && there.iter().all(|f| text_of(f.id) == Some(text)) { Ok(text) } else { Err(Unsent::NotSame) }
}

/// Whether the app may be told of a key pressed in a password field, wherever it asks for it: of Return,
/// Escape, Tab and those with Command or Control that type nothing. Any other says something of the text:
/// a letter what it is, Backspace and the arrows how long it is or where the caret stands. Asked before
/// the key has our name for it, which would be a copy of the letter that nobody wipes.
pub(crate) fn may_tell(k: &KeyEvent) -> bool {
    matches!(k.key, Key::Enter | Key::Escape | Key::Tab) || (k.mods.cmd || k.mods.ctrl) && text_of(k).is_empty()
}

/// Whether a password field has the keyboard.
pub(crate) fn has_keyboard(h: &Host) -> bool {
    h.field_edits.focused.is_some_and(|id| h.is_password(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(json: &str) -> Host {
        let app = Host::default();
        app.program.apply(kit_core::protocol::decode_batch(&format!(r#"{{"ops": {json}}}"#)).unwrap().ops);
        Host::of_surface(&app.program, 1, 1)
    }

    /// Two passwords, the second to repeat the first, and an ordinary field. One test at a time, with what
    /// comes first: what is held is the process's.
    fn fields() -> (MutexGuard<'static, ()>, Host) {
        static ALONE: Mutex<()> = Mutex::new(());
        let alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
        held().due.clear();
        held().limit_dumps();
        let h = host(
            r#"[["c",1,"shell_surface",{"shell":{"name":"a","level":"aboveAll"}}],["a",0,1,0],
            ["c",2,"input",{"password":{"key":7}}],["c",3,"input",{"password":{"key":8,"repeats":7}}],["c",4,"input",{}],
            ["a",1,2,0],["a",1,3,0],["a",1,4,0]]"#,
        );
        (alone, h)
    }

    /// The two passwords of [`fields`].
    const TWO: Field = Field { id: 2, key: 7 };
    const THREE: Field = Field { id: 3, key: 8 };

    fn asked(h: &Host, named: &[Field], is_twice: bool) -> Result<String, Unsent> {
        text_to_send(h, named, is_twice).map(str::to_owned)
    }

    /// A batch of the app's. What it adds is drawn from here too, and the rest keeps its text.
    fn apply(h: &mut Host, ops: &str) {
        h.program.apply(kit_core::protocol::decode_batch(&format!(r#"{{"ops": {ops}}}"#)).unwrap().ops);
        let inputs = h.give_inputs();
        *h = Host::of_surface(&h.program, 1, 1);
        h.take_inputs(inputs);
    }

    /// An edit that nothing goes before, as assistive technology makes one.
    fn put_in(h: &mut Host, id: NodeId, text: &str) {
        h.editors.get_mut(&id).unwrap().paste(text);
        h.tell_text(id);
    }

    fn typed(h: &mut Host, id: NodeId, text: &str) {
        assert!(admits(h, id, text));
        put_in(h, id, text);
    }

    #[test]
    fn the_tree_never_has_the_text() {
        let (_alone, mut h) = fields();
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
        assert!(clear(&mut h, 3, false) && !clear(&mut h, 3, false) && !is_held(3) && is_held(2));
        assert_eq!((h.editors[&3].text.as_str(), h.tree().inputs[&3].told), ("", PasswordTold::default()));
    }

    #[test]
    fn a_state_that_draws_it_from_here_on_has_the_text_or_says_that_it_is_gone() {
        let (_alone, mut h) = fields();
        typed(&mut h, 2, "mzkq");
        let mut other = Host::of_surface(&h.program, 2, 1);
        other.take_inputs(h.give_inputs());
        tell(&other, None, false);
        assert_eq!((other.editors[&2].text.as_str(), h.tree().inputs[&2].told.empty, is_held(2)), ("mzkq", false, true));
        tell(&Host::of_surface(&h.program, 3, 1), None, false);
        assert!(h.tree().inputs[&2].told.empty && is_held(2));
        other.forget_inputs();
        assert!(!is_held(2));
    }

    #[test]
    fn what_was_cleared_on_its_way_to_another_state_does_not_come_back() {
        let (_alone, mut h) = fields();
        typed(&mut h, 2, "mzkq");
        let mut other = Host::of_surface(&h.program, 2, 1);
        clear(&mut other, 2, false);
        other.take_inputs(h.give_inputs());
        assert_eq!((other.editors[&2].text.as_str(), is_held(2)), ("", false));
    }

    #[test]
    fn what_no_state_takes_is_not_held_any_more() {
        let (_alone, mut h) = fields();
        // The surface it was for is gone.
        typed(&mut h, 2, "mzkq");
        h.give_inputs_to(9);
        // The field left on the way.
        let mut other = Host::of_surface(&h.program, 2, 1);
        typed(&mut other, 3, "mzkq");
        h.program.apply(kit_core::protocol::decode_batch(r#"{"ops": [["d",1,3]]}"#).unwrap().ops);
        h.take_inputs(other.give_inputs());
        assert_eq!((is_held(2), is_held(3), h.program.shares.borrow().len()), (false, false, 0));
    }

    #[test]
    fn a_call_takes_what_its_fields_hold_and_only_what_was_repeated_alike() {
        let (_alone, mut h) = fields();
        // Field 3 repeats field 2, whichever of them is asked for.
        let both = |h: &Host| [asked(h, &[TWO, THREE], true), asked(h, &[THREE, TWO], true)];
        assert_eq!(both(&h), [Err(Unsent::NoPassword), Err(Unsent::NoPassword)]);
        typed(&mut h, 2, "mzkq");
        assert_eq!(both(&h), [Err(Unsent::NotSame), Err(Unsent::NoPassword)]);
        typed(&mut h, 3, "mzk");
        assert_eq!(both(&h), [Err(Unsent::NotSame), Err(Unsent::NotSame)]);
        typed(&mut h, 3, "q");
        assert_eq!(both(&h), [Ok("mzkq".to_owned()), Ok("mzkq".to_owned())]);
        // The app has not heard of this letter yet.
        typed(&mut h, 2, "v");
        assert_eq!(both(&h), [Err(Unsent::NotSame), Err(Unsent::NotSame)]);
        typed(&mut h, 3, "v");
        // One whose time ran out while the machine slept: it is not sent, nor does it confirm the other.
        for (out, ends) in [(2, [Err(Unsent::NoPassword), Err(Unsent::NotSame)]), (3, [Err(Unsent::NotSame), Err(Unsent::NoPassword)])] {
            let due = held().due.insert(out, Duration::ZERO).unwrap();
            assert_eq!(both(&h), ends);
            held().due.insert(out, due);
        }
        // Drawn from elsewhere, the field of another password, an ordinary one, and one that never was.
        typed(&mut h, 4, "mzkq");
        assert_eq!(asked(&Host::of_surface(&h.program, 3, 1), &[THREE, TWO], false), Err(Unsent::NoPassword));
        for (id, key) in [(2, 8), (4, 7), (4, 0), (9, 7)] {
            assert_eq!(asked(&h, &[Field { id, key }], false), Err(Unsent::NoPassword), "{id}, {key}");
        }
        // Its repetition has left: a new password is not sent without one, and what is typed once is.
        apply(&mut h, r#"[["d",1,3]]"#);
        assert_eq!([asked(&h, &[TWO], true), asked(&h, &[TWO, TWO], true)], [Err(Unsent::NotSame), Err(Unsent::NotSame)]);
        assert_eq!([asked(&h, &[TWO], false), asked(&h, &[THREE], false)], [Ok("mzkqv".to_owned()), Err(Unsent::NoPassword)]);
    }

    #[test]
    fn a_call_takes_nothing_when_the_fields_there_are_not_those_the_handles_have() {
        const FIVE: Field = Field { id: 5, key: 8 };
        let (_alone, mut h) = fields();
        // Field 5 took the password of field 3, which is still there. All hold the same.
        apply(&mut h, r#"[["c",5,"input",{"password":{"key":8,"repeats":7}}],["a",1,5,0]]"#);
        for id in [2, 3, 5] {
            typed(&mut h, id, "mzkq");
        }
        let nothing = Err(Unsent::NoPassword);
        assert_eq!([&[TWO, FIVE], &[FIVE, TWO]].map(|named| asked(&h, named, true)), [nothing.clone(), nothing.clone()]);
        // Field 5 has left, and the handle with it: field 3 confirms nothing.
        apply(&mut h, r#"[["d",1,5]]"#);
        assert_eq!([true, false].map(|is_twice| asked(&h, &[TWO], is_twice)), [nothing.clone(), nothing.clone()]);
        // One that the handles have, and that has left.
        assert_eq!(asked(&h, &[TWO, THREE, FIVE], true), nothing);
        assert_eq!(asked(&h, &[TWO, THREE], true), Ok("mzkq".to_owned()));
        // The same with the password that field 3 repeats.
        const SIX: Field = Field { id: 6, key: 7 };
        apply(&mut h, r#"[["c",6,"input",{"password":{"key":7}}],["a",1,6,0]]"#);
        typed(&mut h, 6, "mzkq");
        assert_eq!([&[SIX, THREE], &[THREE, SIX]].map(|named| asked(&h, named, true)), [nothing.clone(), nothing.clone()]);
        assert_eq!([TWO, SIX].map(|field| asked(&h, &[field], false)), [nothing.clone(), nothing.clone()]);
        apply(&mut h, r#"[["d",1,6]]"#);
        assert_eq!(asked(&h, &[THREE], true), nothing);
        // None that it repeats is there: it is no password that is typed once.
        apply(&mut h, r#"[["d",1,2]]"#);
        assert_eq!([true, false].map(|is_twice| asked(&h, &[THREE], is_twice)), [Err(Unsent::NotSame), Err(Unsent::NotSame)]);
    }

    #[test]
    fn who_asked_hears_of_it_once_whatever_becomes_of_the_state() {
        let (told, heard) = std::sync::mpsc::channel();
        let done = || {
            let told = told.clone();
            Box::new(move |result: Result<OwnedFd, Unsent>| told.send(result.unwrap_err()).unwrap()) as Done
        };
        // A key waits for as long as it is not answered, and no longer: no other test here has an event or a batch.
        use crate::busy::{TEST_BATCHES, batch_applied, batch_submitted, input_outstanding, pong, sent, sent_so_far};
        let _alone = TEST_BATCHES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        sent(&Event::Submit { id: 2, v: String::new(), seq: 0, early: None });
        let (dropped, mut answered) = (Asked::new(done()), Asked::new(done()));
        assert_eq!(input_outstanding(), (1, 0));
        pong(sent_so_far());
        assert_eq!(input_outstanding(), (0, 2));
        // Another batch, sent after them, is applied first.
        batch_applied(batch_submitted());
        assert_eq!(input_outstanding(), (0, 2));
        drop(dropped);
        assert_eq!(input_outstanding(), (0, 1));
        answered.answer(Err(Unsent::TooLong));
        assert_eq!(input_outstanding(), (0, 1));
        drop(answered);
        assert_eq!(input_outstanding(), (0, 0));
        assert_eq!(heard.try_iter().collect::<Vec<_>>(), [Unsent::NoPassword, Unsent::TooLong]);
        // Nor when whoever asked fails as it hears.
        let asked = Asked::new(Box::new(|_| panic!("as the test has it")));
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(asked))).is_err());
        assert_eq!(input_outstanding(), (0, 0));
    }

    #[test]
    fn a_password_takes_1024_bytes_and_no_part_of_what_does_not_fit() {
        let (_alone, mut h) = fields();
        typed(&mut h, 2, &"é".repeat(511));
        assert!(admits(&mut h, 2, "ab") && !admits(&mut h, 2, "abc") && admits(&mut h, 4, &"a".repeat(5000)));
        // In the place of a selection there is that much more.
        h.editors.get_mut(&2).unwrap().set_selection(0, 4);
        assert!(admits(&mut h, 2, "abcdef") && !admits(&mut h, 2, "abcdefg"));
        put_in(&mut h, 3, &"a".repeat(1025));
        assert!(h.editors[&3].text.is_empty() && !is_held(3));
    }

    #[test]
    fn nothing_joins_what_has_run_out() {
        let (_alone, mut h) = fields();
        // The machine slept over it.
        let slept = |h: &mut Host| {
            h.editors.get_mut(&2).unwrap().replace_text("mzkq");
            h.tell_text(2);
            assert!(is_held(2) && !has_run_out(2));
            held().due.insert(2, Duration::ZERO);
        };
        let key = KeyEvent { key: Key::Text("v".into()), mods: rune::Mods::default() };
        slept(&mut h);
        assert!(!on_key(&mut h, 2, &key) && h.editors[&2].text.is_empty() && !has_run_out(2));
        // A paste, by the menu too.
        slept(&mut h);
        assert!(admits(&mut h, 2, "vwpx") && h.editors[&2].text.is_empty());
        slept(&mut h);
        put_in(&mut h, 2, "vwpx");
        assert_eq!((h.editors[&2].text.as_str(), h.tree().inputs[&2].told, is_held(2)), ("", PasswordTold::default(), false));
        assert!(now() > Duration::ZERO);
        // What comes in time, by no key either, begins it anew.
        typed(&mut h, 2, "mzkq");
        let soon = now() + Duration::from_secs(1);
        held().due.insert(2, soon);
        put_in(&mut h, 2, "vwpx");
        assert!(held().due[&2] > soon);
    }

    #[test]
    fn a_crash_leaves_no_dump_from_before_the_first_letter_until_the_last_is_wiped() {
        let (_alone, mut h) = fields();
        let mut own = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        // SAFETY: `own` is a valid `rlimit` to write to, and to read, its hard limit unchanged.
        unsafe {
            libc::getrlimit(libc::RLIMIT_CORE, &mut own);
            own.rlim_cur = own.rlim_max;
            libc::setrlimit(libc::RLIMIT_CORE, &own);
        }
        let limit = || {
            let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
            // SAFETY: `limit` is a valid `rlimit` to write to.
            unsafe { libc::getrlimit(libc::RLIMIT_CORE, &mut limit) };
            limit.rlim_cur
        };
        assert!(!admits(&mut h, 2, &"a".repeat(1025)) && admits(&mut h, 2, "") && admits(&mut h, 4, "a"));
        assert_eq!(limit(), own.rlim_max);
        assert!(admits(&mut h, 2, "m") && h.editors[&2].text.is_empty());
        assert_eq!(limit(), 0);
        typed(&mut h, 2, "m");
        typed(&mut h, 3, "m");
        clear(&mut h, 2, false);
        // The tree forgets a field before a further window has wiped its editor.
        h.program.apply(kit_core::protocol::decode_batch(r#"{"ops": [["d",1,3]]}"#).unwrap().ops);
        tell(&h, None, false);
        assert!(!h.tree().inputs.contains_key(&3) && limit() == 0);
        h.forget_inputs();
        assert_eq!(limit(), own.rlim_max);
    }

    #[test]
    fn a_key_in_a_password_is_kept_from_the_app() {
        let (_alone, mut h) = fields();
        let told = |key: Key, cmd: bool| may_tell(&KeyEvent { key, mods: rune::Mods { cmd, ..Default::default() } });
        let kept = [Key::Text("a".into()), Key::Text(" ".into()), Key::Backspace, Key::Delete, Key::Left, Key::Up, Key::Home, Key::End, Key::PageDown];
        assert!(kept.into_iter().all(|key| !told(key, false)));
        assert!([Key::Enter, Key::Escape, Key::Tab].into_iter().all(|key| told(key, false)));
        assert!(told(Key::Command('s'), true) && told(Key::Text(" ".into()), true));
        // Off macOS a space with Control and Alt goes in, so it is one of the password's.
        #[cfg(not(target_os = "macos"))]
        {
            let space = KeyEvent { key: Key::Text(" ".into()), mods: rune::Mods { cmd: true, ctrl: true, alt: true, ..Default::default() } };
            assert!(!may_tell(&space));
            typed(&mut h, 2, &"a".repeat(1024));
            assert!(on_key(&mut h, 2, &space));
        }
        assert!(!has_keyboard(&h));
        h.field_edits.focused = Some(2);
        assert!(has_keyboard(&h));
        h.field_edits.focused = Some(4);
        assert!(!has_keyboard(&h));
    }
}
