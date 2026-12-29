//! The password, as it is typed at the lock (T1516;
//! docs/proposals/lock-and-sign-in.md, section 5).
//!
//! - **One block of memory holds it**, made once at the start. It is never moved
//!   or grown, it is locked in memory, and it is in no core dump and in no child
//!   process. Nothing outside this file reads a byte of it: what it gives away is
//!   how many characters there are (`dots`), for the drawing.
//! - **It is typed for one thing** (`For`): the lock, or a question for an administrator, by who is to
//!   say yes. Of what was typed for one thing nothing is there for another: the first key for that
//!   zeroes it, and it is neither counted nor sent for it.
//! - **It is sent from there** (`send`) to the account service, with the request's
//!   line before it, so that there is no second copy of ours.
//! - **It is zeroed** once it is sent, and whenever lock.rs says (`wipe`); at the
//!   end, and in a panic of the thread that types.
//! - **Editing is small**: characters are added at the end, Backspace takes the
//!   last one, Escape all. Dead keys and Compose sequences are xkbcommon's.
//!
//! On its way here a key is a code, and then a symbol, in the libraries and on the
//! stack, and nobody zeroes those. They are why no other program of the person may
//! read the compositor's memory at all (main.rs, `shut_memory`).

use std::{
    ffi::OsStr,
    io,
    os::{fd::AsRawFd, unix::net::UnixStream},
    sync::atomic::{AtomicU8, Ordering, compiler_fence},
};

use smithay::input::keyboard::{
    Keysym, ModifiersState, keysyms,
    xkb::{self, compose, ffi},
};

use crate::greet::Way;

/// The longest password, in bytes: what the service takes (spec 26, 18.4).
const TEXT: usize = 1024;
/// The room before it for the request's line: a sign-in's, with the longest name.
pub const LINE: usize = 72;

/// The request: its line, up to `LINE`, and then the text, up to the first zero.
/// One byte more is for the zero that xkbcommon writes after a text.
///
/// Atomics, as the panic's hook has it too, which any thread may run.
struct Block([AtomicU8; LINE + TEXT + 1]);

impl Block {
    fn new() -> io::Result<&'static Block> {
        let size = size_of::<Block>();
        // SAFETY: a new private mapping of our own.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), size, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0) };
        if at == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the mapping just made.
        if unsafe { libc::mlock(at, size) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // In no core dump, and empty in a child.
        for advice in [libc::MADV_DONTDUMP, libc::MADV_WIPEONFORK] {
            // SAFETY: the mapping just made.
            if unsafe { libc::madvise(at, size, advice) } != 0 {
                return Err(io::Error::last_os_error());
            }
        }
        // SAFETY: a page's start, zeroed, of that size, and never unmapped.
        Ok(unsafe { &*at.cast() })
    }

    /// From now on a panic of this thread zeroes it, before anything else. It is
    /// the one that types. Another's does not end the compositor, and would zero
    /// it under the hands of this one, which goes on.
    fn zero_in_a_panic(&'static self) {
        let types = std::thread::current().id();
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            // Nothing more than this: no lock, no memory asked for, no line.
            if std::thread::current().id() == types {
                Block::zero(&self.0);
            }
            before(info);
        }));
    }

    fn zero(bytes: &[AtomicU8]) {
        for b in bytes {
            b.store(0, Ordering::Relaxed);
        }
        compiler_fence(Ordering::SeqCst);
    }
}

/// What a password is typed for.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum For {
    /// The lock, or whoever is chosen at the sign-in screen (which wipes it for somebody else itself).
    #[default]
    Lock,
    /// A question for an administrator (administrator.rs): its number, and the place in its list of the
    /// one who is to say yes.
    Question { number: u64, by: usize },
}

impl For {
    /// The question's number.
    pub fn question(self) -> Option<u64> {
        match self {
            For::Lock => None,
            For::Question { number, .. } => Some(number),
        }
    }
}

/// What a key did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Did {
    Nothing,
    /// Something was typed, or taken back; also a part of a sequence.
    Changed,
    /// Escape: there is nothing any more.
    Emptied,
    /// Return, and there is something to ask about.
    Ask,
    /// Another person, at the sign-in screen (greet.rs).
    Chooses(Way),
    /// Tab, where the cover has a sign for somebody else (between.rs): to that, or back. And Return
    /// on it.
    Turns,
    Others,
}

#[derive(Default)]
pub struct Password {
    /// None: it could not be made, and nothing can be typed.
    block: Option<&'static Block>,
    /// None: this system has no sequences.
    compose: Option<compose::State>,
    /// What the text is for, if there is any.
    what: For,
}

impl Password {
    /// At the start, by the thread that types (`zero_in_a_panic`), while there is
    /// no other (`system_compose`).
    pub fn start() -> Password {
        let block = Block::new().inspect_err(|e| tracing::warn!("no password can be typed at the lock: no memory for it: {e}")).ok();
        if let Some(b) = block {
            b.zero_in_a_panic();
        }
        Password { block, compose: system_compose(), what: For::Lock }
    }

    /// The sequences, for the fields that keys are written in as text (accents.rs).
    pub fn sequences(&self) -> Option<compose::Table> {
        self.compose.as_ref().map(compose::State::compose_table)
    }

    /// Whether one can be typed at all.
    pub fn is_there(&self) -> bool {
        self.block.is_some()
    }

    /// A key pressed for `what`: `syms` is what it gives with all that is held,
    /// one symbol but on a few layouts. Several are in no sequence, and break one.
    pub fn key(&mut self, what: For, syms: &[Keysym], held: &ModifiersState) -> Did {
        if self.what != what {
            self.wipe();
            self.what = what;
        }
        // (AltGr is none of these: it chooses a character.)
        if held.ctrl || held.alt || held.logo {
            return Did::Nothing;
        }
        let sym = if let [one] = syms { *one } else { Keysym::NoSymbol };
        match sym.raw() {
            keysyms::KEY_Escape => {
                self.wipe();
                return Did::Emptied;
            }
            keysyms::KEY_BackSpace => return self.take_back(),
            keysyms::KEY_Return | keysyms::KEY_KP_Enter => {
                self.end_sequence();
                return if self.len() > 0 { Did::Ask } else { Did::Nothing };
            }
            _ => {}
        }
        let status = self.compose.as_mut().map(|c| {
            c.feed(sym);
            c.status()
        });
        match status {
            Some(compose::Status::Composing) => Did::Changed,
            // The key that breaks a sequence goes with it.
            Some(compose::Status::Cancelled) => {
                self.end_sequence();
                Did::Changed
            }
            Some(compose::Status::Composed) => {
                let did = self.add_composed();
                self.end_sequence();
                did
            }
            Some(compose::Status::Nothing) | None => self.add(syms),
        }
    }

    /// How many characters there are for `what`.
    pub fn dots(&self, what: For) -> usize {
        if self.what != what {
            return 0;
        }
        let is_first = |b: &&AtomicU8| b.load(Ordering::Relaxed) & 0xC0 != 0x80;
        self.text()[..self.len()].iter().filter(is_first).count()
    }

    /// Nothing is left of it.
    pub fn wipe(&mut self) {
        if let Some(b) = self.block {
            Block::zero(&b.0);
        }
        self.end_sequence();
    }

    /// The request, to the account service in one piece and without waiting; and
    /// nothing is left of it here, whatever came of that. `asks`: its line up to
    /// the text's length, which is added here. False: it was typed for something else than
    /// `what`, the line has no room, or the socket did not take the whole at once and
    /// nothing more may be said on it.
    pub fn send(&mut self, what: For, to: &UnixStream, asks: &str) -> bool {
        let Some(block) = self.block else { return false };
        let end = LINE + self.len();
        let line = format!("{asks},\"length\":{}}}\n", end - LINE);
        let is_whole = self.what == what && LINE.checked_sub(line.len()).is_some_and(|from| {
            for (at, b) in block.0[from..LINE].iter().zip(line.bytes()) {
                at.store(b, Ordering::Relaxed);
            }
            let all = &block.0[from..end];
            // SAFETY: bytes of the block, which is there until the end.
            let sent = unsafe { libc::send(to.as_raw_fd(), all.as_ptr().cast(), all.len(), libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL) };
            usize::try_from(sent) == Ok(all.len())
        });
        self.wipe();
        is_whole
    }

    fn text(&self) -> &'static [AtomicU8] {
        self.block.map(|b| &b.0[LINE..LINE + TEXT]).unwrap_or_default()
    }

    /// The text's bytes. Counted in the block each time: a number beside it would
    /// be wrong once a panic's hook has zeroed it.
    fn len(&self) -> usize {
        let text = self.text();
        text.iter().position(|b| b.load(Ordering::Relaxed) == 0).unwrap_or(text.len())
    }

    /// The characters of a key, if it has any and there is room for them all. A
    /// control character is none.
    fn add(&mut self, syms: &[Keysym]) -> Did {
        let free = &self.text()[self.len()..];
        let mut end = 0;
        for c in syms.iter().filter_map(|s| char::from_u32(xkb::keysym_to_utf32(*s))).filter(|c| !c.is_control()) {
            let mut utf8 = [0; 4];
            let new = c.encode_utf8(&mut utf8).as_bytes();
            let Some(room) = free.get(end..end + new.len()) else {
                Block::zero(&free[..end]);
                return Did::Nothing;
            };
            for (at, b) in room.iter().zip(new) {
                at.store(*b, Ordering::Relaxed);
            }
            end += new.len();
        }
        if end > 0 { Did::Changed } else { Did::Nothing }
    }

    /// What a sequence gave, written into the block by xkbcommon itself: its Rust
    /// side would leave it in a string.
    fn add_composed(&mut self) -> Did {
        let (Some(block), Some(c)) = (self.block, &self.compose) else { return Did::Nothing };
        let free = &block.0[LINE + self.len()..];
        // SAFETY: a state of ours, and bytes that may be written through a shared
        // reference; it writes no more than `free.len()`, the last a zero.
        let n = unsafe { ffi::compose::xkb_compose_state_get_utf8(c.get_raw_ptr(), free.as_ptr().cast_mut().cast(), free.len()) };
        // Its length without the zero, also where there was no room for it: then
        // no part of it counts.
        if usize::try_from(n).is_ok_and(|n| (1..free.len()).contains(&n) && !has_control(&free[..n])) {
            return Did::Changed;
        }
        Block::zero(free);
        Did::Nothing
    }

    /// Backspace: a sequence that is under way, or else the last character.
    fn take_back(&mut self) -> Did {
        if self.compose.as_ref().is_some_and(|c| c.status() == compose::Status::Composing) {
            self.end_sequence();
            return Did::Changed;
        }
        for b in self.text()[..self.len()].iter().rev() {
            // A character's first byte is the last that goes.
            if b.swap(0, Ordering::Relaxed) & 0xC0 != 0x80 {
                return Did::Changed;
            }
        }
        Did::Nothing
    }

    fn end_sequence(&mut self) {
        if let Some(c) = &mut self.compose {
            c.reset();
        }
    }
}

impl Drop for Password {
    fn drop(&mut self) {
        self.wipe();
    }
}

/// Whether there is a control character in this UTF-8, as `char::is_control` has
/// it. Looked for in place, with no copy.
fn has_control(text: &[AtomicU8]) -> bool {
    let mut before = 0;
    text.iter().any(|b| {
        let (b, first) = (b.load(Ordering::Relaxed), before);
        before = b;
        b < 0x20 || b == 0x7F || (first == 0xC2 && b < 0xA0)
    })
}

/// The system's Compose sequences for the environment's language, or those of
/// `en_US.UTF-8` where it has none for that: a dead key that gives nothing would
/// be a password that is wrong for no reason one can see.
///
/// xkbcommon takes a file of the person's own before the system's, and that one
/// does not count here: the sign-in screen cannot read it, since the person's
/// folder is closed then, and the same keys are to give the same password at
/// both. So all that xkbcommon reads of the environment here is out of it for the
/// time of the call: what leads to such a file, and `XLOCALEDIR`, which says
/// where the system's tables are. That is why there must be no other thread yet.
fn system_compose() -> Option<compose::State> {
    let locale = ["LC_ALL", "LC_CTYPE", "LANG"].iter().find_map(|v| std::env::var_os(v).filter(|v| !v.is_empty())).unwrap_or_else(|| "C".into());
    let kept = ["XCOMPOSEFILE", "XDG_CONFIG_HOME", "HOME", "XLOCALEDIR"].map(|name| (name, std::env::var_os(name)));
    for (name, _) in &kept {
        // SAFETY: no other thread (above).
        unsafe { std::env::remove_var(name) };
    }
    let context = xkb::Context::new(xkb::CONTEXT_NO_DEFAULT_INCLUDES);
    let of = |locale: &OsStr| compose::Table::new_from_locale(&context, locale, compose::COMPILE_NO_FLAGS).ok();
    let table = of(&locale).or_else(|| {
        tracing::warn!("no sequences of dead keys and Compose for {locale:?}: at the lock those of en_US.UTF-8 count");
        of("en_US.UTF-8".as_ref())
    });
    for (name, value) in kept {
        if let Some(value) = value {
            // SAFETY: as above.
            unsafe { std::env::set_var(name, value) };
        }
    }
    if table.is_none() {
        tracing::warn!("dead keys and Compose give nothing at the lock: this system has no sequences");
    }
    table.map(|t| compose::State::new(&t, compose::STATE_NO_FLAGS))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    /// A block of its own, and four sequences.
    fn new() -> Password {
        let sequences = "<dead_acute> <e> : \"é\" eacute\n<Multi_key> <o> <o> : \"two\"\n<dead_acute> <dead_acute> : \"\\302\\264\" acute\n<Multi_key> <x> : \"a\\033b\"\n";
        let context = xkb::Context::new(xkb::CONTEXT_NO_DEFAULT_INCLUDES);
        let table = compose::Table::new_from_buffer(&context, sequences, "C", compose::FORMAT_TEXT_V1, compose::COMPILE_NO_FLAGS).unwrap();
        Password { block: Some(Block::new().unwrap()), compose: Some(compose::State::new(&table, compose::STATE_NO_FLAGS)), what: For::Lock }
    }

    fn press_for(what: For, p: &mut Password, syms: &[u32]) -> Did {
        syms.iter().fold(Did::Nothing, |_, s| p.key(what, &[Keysym::new(*s)], &ModifiersState::default()))
    }

    fn press(p: &mut Password, syms: &[u32]) -> Did {
        press_for(For::Lock, p, syms)
    }

    fn typed(p: &Password) -> String {
        String::from_utf8(p.text()[..p.len()].iter().map(|b| b.load(Ordering::Relaxed)).collect()).unwrap()
    }

    fn is_zero(p: &Password) -> bool {
        p.block.unwrap().0.iter().all(|b| b.load(Ordering::Relaxed) == 0)
    }

    /// What check.rs asks with.
    const CHECK: &str = "{\"op\":\"check\"";

    use keysyms::*;

    #[test]
    fn characters_are_added_and_taken_at_the_end() {
        let mut p = new();
        assert_eq!(press(&mut p, &[KEY_a, KEY_Udiaeresis, KEY_EuroSign, KEY_space, KEY_KP_7]), Did::Changed);
        assert_eq!((typed(&p).as_str(), p.dots(For::Lock)), ("aÜ€ 7", 5));
        assert_eq!(press(&mut p, &[KEY_BackSpace, KEY_BackSpace, KEY_BackSpace]), Did::Changed);
        assert_eq!((typed(&p).as_str(), p.dots(For::Lock)), ("aÜ", 2));
        assert_eq!(press(&mut p, &[KEY_BackSpace, KEY_BackSpace]), Did::Changed);
        assert!(is_zero(&p));
        assert_eq!(press(&mut p, &[KEY_BackSpace]), Did::Nothing);
        // What types nothing.
        for s in [KEY_Shift_L, KEY_Tab, KEY_Delete, KEY_Left, KEY_F5, KEY_NoSymbol] {
            assert_eq!(press(&mut p, &[s]), Did::Nothing);
        }
        let none = ModifiersState::default();
        for held in [ModifiersState { ctrl: true, ..none }, ModifiersState { alt: true, ..none }, ModifiersState { logo: true, ..none }] {
            assert_eq!(p.key(For::Lock, &[Keysym::new(KEY_a)], &held), Did::Nothing);
        }
        assert_eq!(p.key(For::Lock, &[Keysym::new(KEY_at)], &ModifiersState { iso_level3_shift: true, ..none }), Did::Changed);
    }

    #[test]
    fn a_key_that_gives_several_characters_gives_them_all() {
        let mut p = new();
        let (none, two) = (ModifiersState::default(), [KEY_e, KEY_EuroSign].map(Keysym::new));
        assert_eq!(p.key(For::Lock, &two, &none), Did::Changed);
        assert_eq!((typed(&p).as_str(), p.dots(For::Lock)), ("e€", 2));
        // They end a sequence, and go with it.
        press(&mut p, &[KEY_dead_acute]);
        assert_eq!(p.key(For::Lock, &two, &none), Did::Changed);
        assert_eq!(p.key(For::Lock, &two, &none), Did::Changed);
        assert_eq!(typed(&p), "e€e€");
        assert_eq!(p.key(For::Lock, &[], &none), Did::Nothing);
        // All of them, or none.
        press(&mut p, &[KEY_Escape]);
        for _ in 0..TEXT - 3 {
            press(&mut p, &[KEY_a]);
        }
        assert_eq!(p.key(For::Lock, &two, &none), Did::Nothing);
        assert_eq!(p.len(), TEXT - 3);
    }

    #[test]
    fn no_control_character_is_taken() {
        let mut p = new();
        assert_eq!(press(&mut p, &[KEY_Tab, KEY_Linefeed]), Did::Nothing);
        press(&mut p, &[KEY_Multi_key, KEY_x]);
        assert!(is_zero(&p));
        for c in ('\0'..'\u{3000}').chain(['\u{fffd}', '\u{1f600}']) {
            let text: Vec<AtomicU8> = format!("a{c}b").bytes().map(AtomicU8::new).collect();
            assert_eq!(has_control(&text), c.is_control(), "{c:?}");
        }
    }

    #[test]
    fn return_asks_and_escape_empties() {
        let mut p = new();
        assert_eq!(press(&mut p, &[KEY_Return]), Did::Nothing);
        assert_eq!(press(&mut p, &[KEY_a, KEY_Return]), Did::Ask);
        assert_eq!(press(&mut p, &[KEY_KP_Enter]), Did::Ask);
        assert_eq!(typed(&p), "a");
        assert_eq!(press(&mut p, &[KEY_Escape]), Did::Emptied);
        assert!(is_zero(&p));
    }

    #[test]
    fn sequences_give_what_the_table_says() {
        let mut p = new();
        // (A part of one counts as typing: the clock of what was typed starts again.)
        assert_eq!(press(&mut p, &[KEY_dead_acute]), Did::Changed);
        assert_eq!((press(&mut p, &[KEY_Shift_L]), press(&mut p, &[KEY_e])), (Did::Changed, Did::Changed));
        assert_eq!((typed(&p).as_str(), p.dots(For::Lock)), ("é", 1));
        press(&mut p, &[KEY_Multi_key, KEY_o, KEY_o]);
        assert_eq!((typed(&p).as_str(), p.dots(For::Lock)), ("étwo", 4));
        // One that is broken gives nothing, and the next key is itself.
        assert_eq!(press(&mut p, &[KEY_dead_acute, KEY_z]), Did::Changed);
        press(&mut p, &[KEY_z]);
        assert_eq!(typed(&p), "étwoz");
        // Backspace, Return and Escape end one.
        assert_eq!(press(&mut p, &[KEY_dead_acute, KEY_BackSpace]), Did::Changed);
        press(&mut p, &[KEY_e]);
        assert_eq!(press(&mut p, &[KEY_dead_acute, KEY_Return]), Did::Ask);
        press(&mut p, &[KEY_e]);
        assert_eq!(typed(&p), "étwozee");
        press(&mut p, &[KEY_dead_acute, KEY_Escape, KEY_e]);
        assert_eq!(typed(&p), "e");
    }

    #[test]
    fn what_was_typed_for_one_thing_is_not_there_for_another() {
        let question = |number, by| For::Question { number, by };
        let all = [For::Lock, question(7, 0), question(7, 1), question(8, 0)];
        for (i, was) in all.into_iter().enumerate() {
            for other in all.into_iter().enumerate().filter(|(j, _)| *j != i).map(|(_, other)| other) {
                let mut p = new();
                press_for(was, &mut p, &[KEY_a, KEY_b, KEY_dead_acute]);
                assert_eq!((p.dots(was), p.dots(other)), (2, 0), "{was:?}, {other:?}");
                // Any key for the other, also one that types nothing, and one with Control.
                let ctrl = ModifiersState { ctrl: true, ..Default::default() };
                for (sym, held, want) in [(KEY_e, ModifiersState::default(), "e"), (KEY_Shift_L, ModifiersState::default(), ""), (KEY_c, ctrl, ""), (KEY_Return, ModifiersState::default(), "")] {
                    p.wipe();
                    press_for(was, &mut p, &[KEY_a, KEY_b, KEY_dead_acute]);
                    let did = p.key(other, &[Keysym::new(sym)], &held);
                    assert_eq!((typed(&p).as_str(), p.dots(was)), (want, 0), "{was:?}, {other:?}");
                    assert!(did != Did::Ask);
                }
                // It is not sent for the other, and is gone then.
                p.wipe();
                press_for(was, &mut p, &[KEY_a]);
                let (to, mut from) = UnixStream::pair().unwrap();
                assert!(!p.send(other, &to, CHECK) && is_zero(&p));
                press_for(was, &mut p, &[KEY_b]);
                assert!(p.send(was, &to, CHECK));
                drop(to);
                let mut got = String::new();
                from.read_to_string(&mut got).unwrap();
                assert_eq!(got, format!("{CHECK},\"length\":1}}\nb"));
            }
        }
    }

    #[test]
    fn what_has_no_room_is_not_taken_in_part() {
        let mut p = new();
        for _ in 0..TEXT - 2 {
            press(&mut p, &[KEY_a]);
        }
        // Three bytes, then three as a sequence, with room for two.
        assert_eq!(press(&mut p, &[KEY_EuroSign]), Did::Nothing);
        assert_eq!(press(&mut p, &[KEY_Multi_key, KEY_o, KEY_o]), Did::Nothing);
        assert_eq!(p.len(), TEXT - 2);
        assert_eq!(press(&mut p, &[KEY_dead_acute, KEY_e]), Did::Changed);
        assert_eq!(press(&mut p, &[KEY_a]), Did::Nothing);
        assert_eq!((p.len(), p.dots(For::Lock)), (TEXT, TEXT - 1));
        // The longest is sent whole.
        let (to, mut from) = UnixStream::pair().unwrap();
        assert!(p.send(For::Lock, &to, CHECK));
        assert!(is_zero(&p));
        drop(to);
        let mut got = String::new();
        from.read_to_string(&mut got).unwrap();
        assert_eq!(got, format!("{{\"op\":\"check\",\"length\":1024}}\n{}é", "a".repeat(TEXT - 2)));
    }

    #[test]
    fn it_is_zeroed_also_when_it_was_not_sent() {
        let (to, _from) = UnixStream::pair().unwrap();
        // A socket that is full takes nothing.
        to.set_nonblocking(true).unwrap();
        while io::Write::write(&mut (&to), &[0; 4096]).is_ok() {}
        let mut p = new();
        press(&mut p, &[KEY_a]);
        assert!(!p.send(For::Lock, &to, CHECK));
        assert!(is_zero(&p));
        assert!(!Password::default().send(For::Lock, &to, CHECK));
        assert_eq!(press(&mut Password::default(), &[KEY_a]), Did::Nothing);
    }

    #[test]
    fn a_request_whose_line_has_no_room_is_not_sent() {
        let (to, mut from) = UnixStream::pair().unwrap();
        assert!(format!("{{\"op\":\"signin\",\"user\":\"{}\",\"length\":{TEXT}}}\n", "a".repeat(31)).len() <= LINE);
        // What `send` adds to it, for a text of one byte.
        let room = LINE - ",\"length\":1}\n".len();
        let mut p = new();
        for (n, is_sent) in [(room, true), (room + 1, false)] {
            press(&mut p, &[KEY_a]);
            assert_eq!(p.send(For::Lock, &to, &"{".repeat(n)), is_sent, "{n}");
            assert!(is_zero(&p));
        }
        drop(to);
        let mut got = String::new();
        from.read_to_string(&mut got).unwrap();
        assert_eq!(got, "{".repeat(room) + ",\"length\":1}\na");
    }

    #[test]
    fn a_panic_of_the_thread_that_types_zeroes_it_and_no_other() {
        let mut p = new();
        p.block.unwrap().zero_in_a_panic();
        press(&mut p, &[KEY_a, KEY_b]);
        assert_eq!(p.dots(For::Lock), 2);
        std::thread::spawn(|| panic!("on purpose")).join().unwrap_err();
        assert_eq!(typed(&p), "ab");
        std::panic::catch_unwind(|| panic!("on purpose")).unwrap_err();
        assert!(is_zero(&p));
        assert_eq!(press(&mut p, &[KEY_Return]), Did::Nothing);
    }
}
