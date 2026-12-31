//! The keyboard's layout, as the person or the computer is set to it (T1774).
//!
//! What holds, the first of these that there is:
//!
//! 1. **The person's own** (D421): a file of the base system's, `FOLDER`/<uid>.json.
//! 2. **The computer's:** the system's locale service (`org.freedesktop.locale1`)
//!    keeps it, and the installer and the first-start setup write it there. When
//!    it says there is none, it is none here too.
//! 3. The keymap that the seat was made with (state.rs, `XKB_DEFAULT_*`).
//!
//! **One of the person's list** (T2485) holds in place of all three while it is on, and not on a locked screen:
//! typing.rs says which. The seat's keymap has the layout in force and no other, so a switch is another keymap,
//! and no app is told which more the person has.
//!
//! We type with a source's layout and variant, the first of each where it has
//! several, and follow a change.
//!
//! A layout without Latin letters, such as the Russian one, comes second in its
//! keymap, after the American one, and is the group that is typed with (T2376).
//! Every program is given the keymap, and those that are not ours look in its
//! groups for the letter of a shortcut: with the Russian one alone Control-C
//! copies nothing. The American one is first since a terminal, foot, looks there
//! alone. A key that the person's layout leaves empty types what the American one
//! has there.
//!
//! - **The person's file** is on a memory disk. It is read where the loop runs, at
//!   the start before any key is taken, and again at each change in its folder.
//!   The folder, and the one above, may be made after our start. Once it is
//!   watched, those above are not: what else is written there wakes nobody. A
//!   folder that cannot be watched is read once, at the start.
//!
//! The computer's:
//!
//! - **On a thread of its own,** with a connection of its own, since the service
//!   may take its time and the start waits for nobody. It has nothing of the
//!   compositor's but a channel to it.
//! - **A signal is only a hint.** The service is started by the bus when it is
//!   asked and ends itself when idle, so its connection changes all the time.
//!   After any `PropertiesChanged` of its path, or a new owner of its name, both
//!   properties are asked by the name, and only that answer is believed.
//! - **One question at a time,** with a pause after it: a flood of signals makes
//!   no flood of calls. What comes meanwhile is taken out of the queues at once,
//!   since an answer behind a full queue never arrives.
//! - **The names are checked,** and the keymap is compiled from the system's own
//!   folder alone, not from the person's home or `XKB_CONFIG_*`. The model and the
//!   options stay what they were.
//! - **What does not work** leaves the keymap that was there, with one line in the
//!   log for each kind, and no value in it. A keymap that the seat does not take
//!   is tried again at the next reading of a source.

use std::{
    collections::HashMap,
    ffi::OsString,
    fs::File,
    future::poll_fn,
    io::{self, Read},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::{ffi::OsStrExt, fs::OpenOptionsExt},
    },
    path::{Path, PathBuf},
    pin::pin,
    sync::Arc,
    task::Poll,
    thread,
    time::Duration,
};

use smithay::{
    input::keyboard::{KeysymHandle, SerializedMods, xkb},
    reexports::calloop::{
        Interest, LoopHandle, Mode, PostAction,
        channel::{Event, Sender, channel},
        generic::Generic,
    },
};
use zbus::{Connection, MatchRule, Message, MessageStream, export::futures_core::Stream, message::Type, zvariant::OwnedValue};

use crate::state::Comp;

/// How long the bus and the service have for an answer.
const LIMIT: Duration = Duration::from_secs(10);
/// How long after an answer the next question waits.
const PAUSE: Duration = Duration::from_millis(250);
/// The system's keyboard data.
const XKB: &str = "/usr/share/X11/xkb";
/// The longest name of a layout or variant that is taken.
const NAME: usize = 64;
/// The eight real modifiers, which have the same place in every keymap.
const REAL: u32 = 0xff;
/// Where the base system keeps a person's own layout.
const FOLDER: &str = "/run/rouge/keyboard";
/// The longest file of it that is read.
const FILE_MOST: u64 = 4096;

const BUS: &str = "org.freedesktop.DBus";
const LOCALE: &str = "org.freedesktop.locale1";
const PATH: &str = "/org/freedesktop/locale1";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// The lines of the log, each said once.
const NOT_THERE: &str = "the locale service is not there: the keyboard's layout stays";
const SILENT: &str = "the locale service does not answer: the keyboard's layout stays";
const REFUSED: &str = "the locale service gives no layout: the keyboard's layout stays";
const EMPTY: &str = "the locale service says no layout: the computer has none";
const UNUSABLE: &str = "the locale service's layout is not a name that is taken: the keyboard's layout stays";
const UNKNOWN: &str = "the computer's layout cannot be compiled: the keyboard's layout stays";
const PERSON_UNREAD: &str = "the person's keyboard layout cannot be read: the computer's holds";
const PERSON_UNUSED: &str = "the person's keyboard layout cannot be used: the computer's holds";
const NOT_TAKEN: &str = "a keymap is not taken: the keyboard's layout stays";

/// A layout by its names: its code ("ch"), and the variant ("fr"), if it is one.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize)]
pub struct Names {
    pub layout: String,
    #[serde(default)]
    pub variant: String,
}

/// The keymap of one, what the keyboard's data calls it ("French (Switzerland)"), and the group that is typed
/// with. The menu bar finds the translation by this name, so it is told as it is here, in English.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keymap {
    pub names: Names,
    pub name: String,
    text: String,
    group: xkb::LayoutIndex,
    /// The keys of a declared shortcut that none of its layouts gives (chord.rs).
    pub lacks: Vec<String>,
}

/// The keymaps of the sources, and which one the seat has.
#[derive(Default)]
pub struct Layouts {
    seats: Keymap,
    computer: Option<Keymap>,
    person: Option<Keymap>,
    /// What was last found in the person's file.
    found: Option<Result<Names, ()>>,
    /// One of the person's list that holds in place of the account's own (typing.rs).
    listed: Option<Arc<Keymap>>,
    /// The seat's now.
    has: Keymap,
    said: Vec<&'static str>,
    /// The check's: while this file is there, the seat takes no keymap.
    pub refuse: Option<PathBuf>,
}

impl Layouts {
    fn once(&mut self, line: &'static str) {
        if !self.said.contains(&line) {
            self.said.push(line);
            tracing::warn!("{line}");
        }
    }

    /// The one that is typed with now.
    pub fn has(&self) -> &Keymap {
        &self.has
    }

    /// The account's own, or the computer's where it has none.
    pub fn own(&self) -> &Keymap {
        self.person.as_ref().or(self.computer.as_ref()).unwrap_or(&self.seats)
    }

    fn holds(&self) -> &Keymap {
        self.listed.as_deref().unwrap_or_else(|| self.own())
    }
}

/// The names in the file. None: there is no file.
fn chosen(file: &Path) -> Option<Result<Names, ()>> {
    let open = File::options().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(file);
    let read = |file: File| -> Result<Names, ()> {
        if !file.metadata().map_err(drop)?.is_file() {
            return Err(());
        }
        let mut text = Vec::new();
        file.take(FILE_MOST + 1).read_to_end(&mut text).map_err(drop)?;
        if text.len() as u64 > FILE_MOST {
            return Err(());
        }
        serde_json::from_slice(&text).map_err(drop)
    };
    match open {
        Ok(file) => Some(read(file)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(_) => Some(Err(())),
    }
}

/// Watches `folder`, or while it is not there the nearest one above it that is, so
/// that its making is told. `above`: those watched for that, until it is there.
pub(crate) fn watch(inotify: &OwnedFd, folder: &Path, above: &mut Vec<libc::c_int>) -> io::Result<()> {
    // (The folder's own going is told too, so that the one above is watched again.)
    const CHANGES: u32 = libc::IN_CREATE | libc::IN_MOVED_TO | libc::IN_CLOSE_WRITE | libc::IN_DELETE | libc::IN_DELETE_SELF | libc::IN_MOVE_SELF;
    let add = |dir: &Path| -> io::Result<libc::c_int> {
        let path = std::ffi::CString::new(dir.as_os_str().as_bytes())?;
        // SAFETY: a plain libc call; the path is NUL-terminated.
        match unsafe { libc::inotify_add_watch(inotify.as_raw_fd(), path.as_ptr(), CHANGES) } {
            wd @ 0.. => Ok(wd),
            _ => Err(io::Error::last_os_error()),
        }
    };
    let mut last = None;
    loop {
        let there = folder.ancestors().find(|dir| dir.is_dir()).ok_or(io::ErrorKind::NotFound)?;
        // (Looked again once it is watched: one below may have been made meanwhile.)
        if last == Some(there) {
            if there == folder {
                for wd in above.drain(..) {
                    // SAFETY: a plain libc call; one that is gone already is refused.
                    unsafe { libc::inotify_rm_watch(inotify.as_raw_fd(), wd) };
                }
            }
            return Ok(());
        }
        let wd = add(there)?;
        if there != folder && !above.contains(&wd) {
            above.push(wd);
        }
        last = Some(there);
    }
}

/// Notes the keymap that the seat was made with.
pub fn begins(state: &mut Comp) {
    let (name, text, lacks) = state.seat.get_keyboard().unwrap().with_xkb_state(state, |xkb| {
        let xkb = xkb.xkb().lock().unwrap();
        // SAFETY: it is not kept.
        let lacks = crate::chord::lacks(unsafe { xkb.keymap() });
        (xkb.layout_name(xkb.active_layout()).to_owned(), xkb.keymap_as_string(), lacks)
    });
    // (What the library made it of; with none, it is American.)
    let said = |of: &str| std::env::var(of).ok().and_then(|l| first_of(&l).map(str::to_owned)).filter(|l| !l.is_empty());
    let names = match said("XKB_DEFAULT_LAYOUT") {
        Some(layout) => Names { layout, variant: said("XKB_DEFAULT_VARIANT").unwrap_or_default() },
        None => Names { layout: "us".into(), variant: String::new() },
    };
    let after_american = keymap_of(&names.layout, &names.variant).ok().filter(|k| k.group != 0);
    state.layouts.has = Keymap { names, name, text, group: 0, lacks };
    state.layouts.seats = after_american.unwrap_or_else(|| state.layouts.has.clone());
    state.keymap_take();
}

/// `folder`: instead of the base system's (the check's).
pub fn start(state: &mut Comp, folder: Option<OsString>) -> Result<(), String> {
    if let Err(e) = person_start(state, folder.map_or_else(|| FOLDER.into(), PathBuf::from)) {
        tracing::warn!("the folder of the person's keyboard layout is not watched: {e}");
    }
    let handle = state.handle.clone();
    computer_start(&handle)
}

/// The person's file, read now, before any key is taken, and from then on as its
/// folder changes.
fn person_start(state: &mut Comp, folder: PathBuf) -> io::Result<()> {
    // SAFETY: geteuid cannot fail.
    let file = folder.join(format!("{}.json", unsafe { libc::geteuid() }));
    let mut above = Vec::new();
    // SAFETY: a plain libc call, and a new descriptor of our own.
    let watched = match unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) } {
        ..0 => Err(io::Error::last_os_error()),
        fd => {
            // SAFETY: it is open, and nobody else's.
            let inotify = unsafe { OwnedFd::from_raw_fd(fd) };
            watch(&inotify, &folder, &mut above).map(|()| inotify)
        }
    };
    // Read once it is watched, so that no change is missed; and where it cannot be, too.
    state.person_look(&file);
    let inotify = watched?;
    state
        .handle
        .insert_source(Generic::new(inotify, Interest::READ, Mode::Level), move |_, inotify, state| {
            let mut buf = [0u8; 4096];
            // SAFETY: reading into a local buffer of its size; the events are not parsed.
            while unsafe { libc::read(inotify.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) } > 0 {}
            if let Err(e) = watch(inotify, &folder, &mut above) {
                tracing::warn!("the folder of the person's keyboard layout is not watched: {e}");
            }
            state.person_look(&file);
            Ok(PostAction::Continue)
        })
        .map(drop)
        .map_err(|e| io::Error::other(e.to_string()))
}

fn computer_start(handle: &LoopHandle<'static, Comp>) -> Result<(), String> {
    let (tell, told) = channel();
    handle
        .insert_source(told, |event, _, state| {
            if let Event::Msg(keymap) = event {
                state.layouts.computer = keymap;
                state.keymap_take();
                state.typing_list_settles();
            }
        })
        .map_err(|e| e.to_string())?;
    let follows = move || {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().thread_keep_alive(Duration::from_millis(1)).build();
        let followed = runtime.map_err(zbus::Error::from).and_then(|runtime| runtime.block_on(follow(&tell)));
        if let Err(e) = followed {
            tracing::warn!("the computer's keyboard layout is not followed: {e}");
        }
    };
    thread::Builder::new().name("layout".into()).spawn(follows).map(drop).map_err(|e| e.to_string())
}

/// What is heard of the service, out of the queues.
struct Heard {
    changes: MessageStream,
    owners: MessageStream,
    /// Something was said since the last question.
    is_news: bool,
    said: Vec<&'static str>,
}

impl Heard {
    fn once(&mut self, line: &'static str) {
        if !self.said.contains(&line) {
            self.said.push(line);
            // (Nobody has chosen yet: no fault.)
            if line == EMPTY {
                tracing::info!("{line}");
            } else {
                tracing::warn!("{line}");
            }
        }
    }

    /// What has come is taken; `cx` is woken when more does.
    fn take(&mut self, cx: &mut std::task::Context<'_>) -> zbus::Result<()> {
        // (Bounded, so that a flood does not keep the rest from its turn.)
        for n in 0.. {
            let mut is_any = false;
            if let Some(word) = next_of(&mut self.changes, cx)? {
                drop(word);
                (self.is_news, is_any) = (true, true);
            }
            if let Some(change) = next_of(&mut self.owners, cx)? {
                is_any = true;
                // (Others' words come through too: only one of this name counts. An owner that goes
                // is none: the service ends itself when it has nothing to do.)
                if let Ok((name, _, new)) = change.body().deserialize::<(String, String, String)>()
                    && name == LOCALE
                    && !new.is_empty()
                {
                    self.is_news = true;
                }
            }
            if !is_any {
                break;
            }
            if n == 64 {
                cx.waker().wake_by_ref();
                break;
            }
        }
        Ok(())
    }

    /// `work`'s result, with what is said meanwhile taken.
    async fn during<T>(&mut self, work: impl Future<Output = T>) -> zbus::Result<T> {
        let mut work = pin!(work);
        poll_fn(|cx| match self.take(cx) {
            Ok(()) => work.as_mut().poll(cx).map(Ok),
            Err(e) => Poll::Ready(Err(e)),
        })
        .await
    }

    /// Until something is said.
    async fn news(&mut self) -> zbus::Result<()> {
        poll_fn(|cx| match self.take(cx) {
            Ok(()) if std::mem::take(&mut self.is_news) => Poll::Ready(Ok(())),
            Ok(()) => Poll::Pending,
            Err(e) => Poll::Ready(Err(e)),
        })
        .await
    }
}

fn next_of(stream: &mut MessageStream, cx: &mut std::task::Context<'_>) -> zbus::Result<Option<Message>> {
    match std::pin::Pin::new(stream).poll_next(cx) {
        Poll::Ready(Some(word)) => word.map(Some),
        Poll::Ready(None) => Err(zbus::Error::Failure("the bus is gone".into())),
        Poll::Pending => Ok(None),
    }
}

/// What it does in time, or an error that says it did not.
async fn in_time<T>(work: impl Future<Output = T>) -> zbus::Result<T> {
    tokio::time::timeout(LIMIT, work).await.map_err(|e| io::Error::from(e).into())
}

async fn follow(tell: &Sender<Option<Keymap>>) -> zbus::Result<()> {
    let (bus, mut heard) = in_time(async {
        let bus = Connection::system().await?;
        // Both heard before the first question, so that no change is missed.
        let rule = MatchRule::builder().msg_type(Type::Signal).sender(BUS)?.interface(BUS)?.member("NameOwnerChanged")?;
        let owners = MessageStream::for_match_rule(rule.arg(0, LOCALE)?.build(), &bus, None).await?;
        let rule = MatchRule::builder().msg_type(Type::Signal).sender(LOCALE)?.path(PATH)?.interface(PROPERTIES)?;
        let changes = MessageStream::for_match_rule(rule.member("PropertiesChanged")?.build(), &bus, None).await?;
        zbus::Result::Ok((bus, Heard { changes, owners, is_news: false, said: Vec::new() }))
    })
    .await??;
    loop {
        let asked = bus.call_method(Some(LOCALE), PATH, Some(PROPERTIES), "GetAll", &(LOCALE,));
        match heard.during(in_time(asked)).await? {
            Ok(answer) => match answer.and_then(|answer| names_of(&answer)) {
                Ok((layout, variant)) => match keymap_of(&layout, &variant) {
                    // (Also the same as before: the loop may not have taken it.)
                    Ok(keymap) => {
                        if tell.send(Some(keymap)).is_err() {
                            return Ok(());
                        }
                    }
                    Err(line) => {
                        heard.once(line);
                        // Taken back: none, where the others only cannot be used.
                        if line == EMPTY && tell.send(None).is_err() {
                            return Ok(());
                        }
                    }
                },
                Err(zbus::Error::MethodError(name, ..)) if matches!(name.as_str(), "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner") => {
                    heard.once(NOT_THERE);
                }
                Err(_) => heard.once(REFUSED),
            },
            Err(_) => heard.once(SILENT),
        }
        heard.during(tokio::time::sleep(PAUSE)).await?;
        heard.news().await?;
    }
}

/// The layout and the variant of an answer of `GetAll`.
fn names_of(answer: &Message) -> zbus::Result<(String, String)> {
    let mut all: HashMap<String, OwnedValue> = answer.body().deserialize()?;
    let mut text = |name: &str| -> zbus::Result<String> {
        let value = all.remove(name).ok_or_else(|| zbus::Error::Failure("a property is missing".into()))?;
        Ok(String::try_from(value)?)
    };
    Ok((text("X11Layout")?, text("X11Variant")?))
}

/// The first of a list's names, if it is one that may go to the keymap compiler
/// ("" too, which a variant may be).
fn first_of(list: &str) -> Option<&str> {
    let first = list.split(',').next().unwrap_or_default();
    (first.len() <= NAME && first.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')).then_some(first)
}

/// The keymap of those names, or the line that says why there is none.
pub fn keymap_of(layouts: &str, variants: &str) -> Result<Keymap, &'static str> {
    let (Some(layout), Some(variant)) = (first_of(layouts), first_of(variants)) else { return Err(UNUSABLE) };
    if layout.is_empty() {
        return Err(EMPTY);
    }
    let mut context = xkb::Context::new(xkb::CONTEXT_NO_DEFAULT_INCLUDES);
    // (What it would say holds the names.)
    context.set_log_level(xkb::LogLevel::Critical);
    context.include_path_append(Path::new(XKB));
    // "": the model and the rules of the environment, or the library's; no options of ours.
    let compile = |layout: &str, variant: &str| xkb::Keymap::new_from_names(&context, "", "", layout, variant, None, xkb::KEYMAP_COMPILE_NO_FLAGS).ok_or(UNKNOWN);
    let alone = compile(layout, variant)?;
    let (keymap, group) = if has_latin_letters(&alone) {
        (alone, 0)
    } else {
        // (The data has Y and Z where the first layout has them. So Germany's Russian one comes after
        // Germany's American one: after the other, two of its letters change places.)
        let (american, its) = if layout == "de" { ("de", "us") } else { ("us", "") };
        (compile(&format!("{american},{layout}"), &format!("{its},{variant}"))?, 1)
    };
    let names = Names { layout: layout.into(), variant: variant.into() };
    let (name, text) = (keymap.layout_get_name(group).into(), keymap.get_as_string(xkb::KEYMAP_FORMAT_TEXT_V1));
    Ok(Keymap { names, name, text, group, lacks: crate::chord::lacks(&keymap) })
}

/// Whether the only layout of `keymap` types Latin letters with no modifier. One
/// alone is a stray: the Bengali, Gujarati and Punjabi ones type a "z". (Our own
/// apps go by the same rule for a shortcut: the renderer's `command_sym`.)
fn has_latin_letters(keymap: &xkb::Keymap) -> bool {
    let codes = keymap.min_keycode().raw()..=keymap.max_keycode().raw();
    codes.filter(|&code| typed_letter(keymap, 0, code.into()).is_some()).nth(1).is_some()
}

/// The Latin letter that the key `code` types with no modifier in `layout` of `keymap`.
fn typed_letter(keymap: &xkb::Keymap, layout: xkb::LayoutIndex, code: xkb::Keycode) -> Option<char> {
    match keymap.key_get_syms_by_level(code, layout, 0) {
        [sym] => sym.key_char().filter(char::is_ascii_lowercase),
        _ => None,
    }
}

/// The American layout's three rows of letters, each from its first key's code.
const AMERICAN: [(u32, &str); 3] = [(24, "qwertyuiop"), (38, "asdfghjkl"), (52, "zxcvbnm")];

/// The Latin letter that the key `code` stands for in `layout` of `keymap`: the
/// one it types with no modifier. Where no key of the layout types the letter
/// that the American layout has in this key's place, the key stands for that
/// one, by its place: no two keys stand for one letter so.
pub fn latin_letter(keymap: &xkb::Keymap, layout: xkb::LayoutIndex, code: xkb::Keycode) -> Option<char> {
    let types = |code| typed_letter(keymap, layout, code);
    let american = AMERICAN.iter().find_map(|(first, row)| row.chars().nth(code.raw().checked_sub(*first)? as usize));
    let (min, max) = (keymap.min_keycode().raw(), keymap.max_keycode().raw());
    american.filter(|&letter| !(min..=max).any(|c| types(c.into()) == Some(letter))).or_else(|| types(code))
}

/// `latin_letter` of a key of the seat's, in the layout it types with.
pub fn letter_of(key: &KeysymHandle) -> Option<char> {
    let xkb = key.xkb().lock().unwrap();
    // SAFETY: neither is kept.
    let (keymap, state) = unsafe { (xkb.keymap(), xkb.state()) };
    latin_letter(keymap, state.key_get_layout(key.raw_code()), key.raw_code())
}

impl Comp {
    fn person_look(&mut self, file: &Path) {
        let found = chosen(file);
        // (Its folder may change without it.)
        if found == self.layouts.found {
            // (What the seat did not take before is tried again.)
            return self.keymap_take();
        }
        self.layouts.found = found.clone();
        let mut said = None;
        self.layouts.person = found.and_then(|read| match read {
            Ok(Names { layout, variant }) => keymap_of(&layout, &variant).map_err(|_| said = Some(PERSON_UNUSED)).ok(),
            Err(()) => {
                said = Some(PERSON_UNREAD);
                None
            }
        });
        if let Some(line) = said {
            self.layouts.once(line);
        }
        self.keymap_take();
        self.typing_list_settles();
    }

    /// That one of the person's list holds from now, or the account's own again. (Also the same as before: the seat
    /// may not have taken it.)
    pub fn layout_is(&mut self, listed: Option<Arc<Keymap>>) {
        self.layouts.listed = listed;
        self.keymap_take();
    }

    /// The seat types with what holds now. Every client is sent its keymap, and what
    /// is held is pressed in it, so that its release lets it go.
    fn keymap_take(&mut self) {
        let keymap = self.layouts.holds().clone();
        if keymap == self.layouts.has {
            return;
        }
        let keyboard = self.seat.get_keyboard().unwrap();
        // The library makes a new state, and what was locked (Caps Lock, Num Lock) is not in it.
        let SerializedMods { locked, .. } = keyboard.modifier_state().serialized;
        // (The check's: the library is given what it cannot take.)
        let given = if self.layouts.refuse.as_ref().is_some_and(|file| file.exists()) { String::new() } else { keymap.text.clone() };
        if keyboard.set_keymap_from_string(self, given).is_err() {
            self.layouts.once(NOT_TAKEN);
            return;
        }
        let group = keymap.group;
        self.layouts.has = keymap;
        let now = keyboard.modifier_state().serialized;
        keyboard.with_xkb_state(self, |mut xkb| xkb.set_modifier_mask(now.depressed, now.latched, locked & REAL, group));
        // (The new keymap came with the true modifiers, also to an app that is told others (translate.rs).)
        self.translate_sync();
        // (Which rows of a declared menu are gray: feed.rs.)
        self.feed_update();
        tracing::info!("the keyboard's layout has changed");
    }
}

#[cfg(test)]
mod tests {
    use smithay::input::keyboard::ModifiersState;

    use super::*;

    #[test]
    fn the_persons_file_is_bounded_and_passes_over_what_it_does_not_know() {
        let folder = std::env::temp_dir().join(format!("rouge-layout-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("1.json");
        assert!(chosen(&file).is_none());
        let names = |text: &[u8]| {
            std::fs::write(&file, text).unwrap();
            chosen(&file).unwrap().ok().map(|c| (c.layout, c.variant))
        };
        assert_eq!(names(br#"{"layout":"ch,us","variant":",x","more":1}"#), Some(("ch,us".into(), ",x".into())));
        assert_eq!(names(br#"{"layout":"de"}"#), Some(("de".into(), String::new())));
        for bad in [&b""[..], b"{}", b"de", br#"{"layout":5}"#] {
            assert_eq!(names(bad), None);
        }
        let mut long = br#"{"layout":"de"}"#.to_vec();
        long.resize(FILE_MOST as usize, b' ');
        assert!(names(&long).is_some());
        long.push(b' ');
        assert_eq!(names(&long), None);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Every layout and variant that the system offers (evdev.lst).
    fn offered() -> Vec<(String, String)> {
        let list = std::fs::read_to_string(Path::new(XKB).join("rules/evdev.lst")).unwrap();
        let (mut section, mut names) = ("", Vec::new());
        for line in list.lines() {
            if let Some(name) = line.strip_prefix("! ") {
                section = name.trim();
                continue;
            }
            let mut words = line.split_whitespace();
            match (section, words.next(), words.next()) {
                ("layout", Some(layout), _) if layout != "custom" => names.push((layout.to_owned(), String::new())),
                ("variant", Some(variant), Some(layout)) => names.push((layout.trim_end_matches(':').to_owned(), variant.to_owned())),
                _ => {}
            }
        }
        names
    }

    /// With each of them one key locks, and it is not one that types another Latin letter, unless it is
    /// the key that types q with AltGr (Sinhala (US) has d there).
    #[test]
    fn one_key_locks_on_every_layout() {
        let names = offered();
        assert!(names.len() > 300, "{} names", names.len());
        let held = ModifiersState { ctrl: true, logo: true, ..ModifiersState::default() };
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let mut wrong = Vec::new();
        for (layout, variant) in &names {
            let Keymap { names, name, text, group, .. } = keymap_of(layout, variant).unwrap_or_else(|e| panic!("{layout}({variant}): {e}"));
            assert_eq!((names.layout, names.variant, name.is_empty()), (layout.clone(), variant.clone(), false));
            let keymap = xkb::Keymap::new_from_string(&context, text, xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS).unwrap();
            let codes = keymap.min_keycode().raw()..=keymap.max_keycode().raw();
            let locks: Vec<_> = codes.filter(|&c| crate::lock::is_key(|| latin_letter(&keymap, group, c.into()), &held)).collect();
            let is_other = |&c: &u32| keymap.key_get_syms_by_level(c.into(), group, 0).iter().any(|s| s.key_char().is_some_and(|c| c.is_ascii_alphabetic() && c != 'q'));
            let has_q = |&c: &u32| (0..keymap.num_levels_for_key(c.into(), group)).any(|l| keymap.key_get_syms_by_level(c.into(), group, l).iter().any(|s| s.key_char() == Some('q')));
            if locks.len() != 1 || locks.iter().any(|c| is_other(c) && !has_q(c)) {
                wrong.push(format!("{layout}({variant}): {locks:?}"));
            }
        }
        println!("{} layouts and variants", names.len());
        assert!(wrong.is_empty(), "{} of {}: {wrong:#?}", wrong.len(), names.len());
    }

    /// What each layout types, with Shift and AltGr too, is the same after the
    /// American one as alone, but for the keys that it leaves empty; and only one
    /// without Latin letters comes after it.
    #[test]
    fn a_layout_types_the_same_after_the_american_one() {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let alone = |layout: &str, variant: &str| xkb::Keymap::new_from_names(&context, "", "", layout, variant, None, xkb::KEYMAP_COMPILE_NO_FLAGS).unwrap();
        let (shift, altgr) = (50_u32.into(), 108_u32.into());
        let types = |keymap: &xkb::Keymap, group| {
            let mut all = Vec::new();
            for held in [&[][..], &[shift], &[altgr], &[shift, altgr]] {
                let mut state = xkb::State::new(keymap);
                state.update_mask(0, 0, 0, 0, 0, group);
                held.iter().for_each(|&key| _ = state.update_key(key, xkb::KeyDirection::Down));
                all.extend((10..=61).map(|code: u32| state.key_get_syms(code.into()).to_vec()));
            }
            all
        };
        let (mut second, mut wrong) = (Vec::new(), Vec::new());
        for (layout, variant) in offered() {
            let its = keymap_of(&layout, &variant).unwrap();
            let keymap = xkb::Keymap::new_from_string(&context, its.text, xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS).unwrap();
            assert_eq!(keymap.num_layouts(), its.group + 1, "{layout}({variant})");
            if its.group == 0 {
                continue;
            }
            let alone = alone(&layout, &variant);
            let is_same = types(&alone, 0).iter().zip(types(&keymap, 1)).all(|(alone, after)| alone.is_empty() || *alone == after);
            let mut american = AMERICAN.iter().flat_map(|(first, row)| (*first..).zip(row.chars()));
            let is_american = american.all(|(code, letter)| typed_letter(&keymap, 0, code.into()) == Some(letter));
            if !is_same || !is_american || keymap.layout_get_name(1) != alone.layout_get_name(0) {
                wrong.push(format!("{layout}({variant})"));
            }
            second.push(format!("{layout}({variant})"));
        }
        println!("{} after the American one", second.len());
        assert!(wrong.is_empty(), "{} of {}: {wrong:?}", wrong.len(), second.len());
        for (name, is_second) in [("ru()", true), ("gr()", true), ("il()", true), ("in(guj)", true), ("us()", false), ("de()", false), ("rs(latin)", false)] {
            assert_eq!(second.iter().any(|n| n == name), is_second, "{name}");
        }
    }

    #[test]
    fn only_the_first_of_a_list_and_only_a_name() {
        assert_eq!(first_of("us,de"), Some("us"));
        assert_eq!(first_of("de"), Some("de"));
        assert_eq!(first_of(""), Some(""));
        assert_eq!(first_of(",intl"), Some(""));
        assert_eq!(first_of("mac_intl-2"), Some("mac_intl-2"));
        for other in ["../de", "de(x)", "d e", "de\n", "dé", "a/b", &"a".repeat(NAME + 1)] {
            assert_eq!(first_of(other), None, "{other:?}");
        }
        assert!(first_of(&"a".repeat(NAME)).is_some());
        assert_eq!(keymap_of("", ""), Err(EMPTY));
        assert_eq!(keymap_of("../de", ""), Err(UNUSABLE));
        assert_eq!(keymap_of("de", "x y"), Err(UNUSABLE));
    }
}
