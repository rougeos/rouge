//! The focused window, for the shell's pieces that ask for it (T431): what
//! a menu bar needs to name the app in front.
//!
//! - **Who gets it**: a piece of the shell (shell.rs) whose file says
//!   `feed = yes` (pieces.rs), and nothing else: not a piece without it,
//!   not a `--shell` command (it has no file to ask in), never a client. At
//!   the piece's start the compositor makes a socket pair, keeps one end,
//!   and hands the other to the child as an inherited descriptor, its number
//!   in `ROUGE_SHELL_FEED`, beside `WAYLAND_SOCKET`. There is no path on
//!   disk and nothing to connect to: an app has no way to ask for it.
//!   Decided by how the process was started, never by what a client says it
//!   is. The piece's launcher marks the descriptor close-on-exec and removes
//!   the variable before any of the piece's own code runs, so that a child
//!   the piece starts (an app it opens) has neither (kit's `launch.mjs`).
//! - **What it says**: lines of JSON, one object a line. First
//!   `{"feed":1}`, the feed's version; then the state now; then one line at
//!   each change:
//!   `{"focus":{"app_id":"…","title":"…"}}`, or `{"focus":null}` when no
//!   window has the focus. The window is the mapped toplevel the keyboard
//!   is on (a popup or a subsurface is its window's); a surface found to be
//!   a layer surface (the shell's own, or a popup of one) changes nothing,
//!   nor does nobody having the keyboard while an app opens (opening.rs);
//!   anything else (a window not mapped, a surface of no known role) is no
//!   focus, and a window unmapped or gone is no longer the focus. A reader
//!   ignores keys it does not know: later lines may carry more.
//!   While windows ask for attention (T511), the line says of which apps:
//!   `{"attention":[{"app_id":"…"}],"focus":…}`, each app once, the one
//!   whose window came first ahead, `ATTENTION_MAX` at most. With no such
//!   key none asks. A window asks until it has the keyboard or is no longer
//!   shown (activation.rs).
//!   While an app is chosen with Command-Tab, the piece that draws the row of them is told
//!   `"switcher"`, and says what it drew and what was pressed on (switcher_row.rs).
//!   In the same way the piece that draws the words of a typing method is told `"words"`, and it
//!   alone: they are what the person is typing (word_list.rs).
//!   The piece that shows the dock alone is told of the person's windows, `"windows"`, and brings one
//!   forward at their press, or has the pointer move it (dock.rs, dock_move.rs).
//! - **Whose window it is** (T2065): of an app in a sandbox, `app_id` is the id
//!   that its sandbox gave (sandbox.rs), in `focus` and in `attention`, whatever
//!   the window says; empty if it gave none, or none that is one. So such an app
//!   shows its own name alone, and one name for all its windows.
//! - **The other strings are claims**: a title, and the app id of a program in no
//!   sandbox, are what a client says, not who it is. Control characters (C0 and C1), the line and
//!   paragraph separators and the explicit bidirectional controls (U+202A
//!   to U+202E, U+2066 to U+2069) are taken out, then the strings are cut
//!   (512 and 255 characters). U+061C, U+200E and U+200F stay, on purpose:
//!   they are ordinary marks of right-to-left text and cannot reorder
//!   anything across an isolate, and the reader draws the string isolated.
//!   Nothing more is taken out: zero-width joiners and tag characters are
//!   parts of emoji, combining marks are text. The cut is by character, so
//!   it can end inside a cluster.
//!   What bounds the work: a Wayland request is at most 4096 bytes, so a
//!   title is, and finding the focus scans the mapped windows.
//! - **One line a change of what a bar shows**: two different windows with
//!   the same app id and title, one after the other, are no line, nor is a
//!   change past the cuts. If a piece ever needs the window's identity, that
//!   is a new key, not this one. A change goes from the loop's idle when no
//!   line went in the last `SPACING` (16 ms), else once at the end of it (a
//!   timer): a bar is told a single change with no delay, and never more
//!   than about 60 lines a second, however many changes a client makes or
//!   however it waits between them; a window without the focus costs none, but for the dock's piece a few a
//!   second (dock.rs). `built` (the
//!   control socket's `feed`) counts those sends prepared from the idle,
//!   not the line of an attach.
//! - **A title that changes all the time** (T2402) makes a line at once, and after that four a second
//!   at most, the last title always among them: the window in front's and the others' each by a clock of
//!   their own (`feed_titled`).
//! - **A reader that does not keep up** holds nothing back: nothing is
//!   written blocking. What the compositor keeps for a piece is at most the
//!   rest of the line being sent (at the start, the version line) and, after
//!   it, the latest state not yet started: a newer one replaces it, and one
//!   that is the line the piece was last given (sent, or being sent) is
//!   dropped, so a piece never reads the same state twice in a row.
//!   "Latest" is the latest when the line is started: a state waiting for a
//!   full socket can go out, when the socket takes it, before a newer one is
//!   offered from the idle; the order is kept. The first state a piece reads
//!   is the latest at that moment. The socket's own buffer holds what it
//!   already took. A writable watch left after the state went back to the
//!   line last given ends at the next writable event; while one is set, the
//!   loop's report of an error or a hang-up drops the piece's end, also with
//!   nothing left to write. Otherwise a piece that closes its end while it
//!   runs is noticed at the next line sent to it, and dropped; a write never
//!   raises SIGPIPE. Our end is shut down before it is dropped, so the piece
//!   reads end-of-file at once. The piece cannot write to it (its side is
//!   shut for writing), but for the one below.
//! - **The lock** (lock.rs): while the screen is locked nobody has the
//!   keyboard, so the feed says `{"focus":null}` and sends no title. Nothing
//!   that is typed there comes on it. A piece whose file says `may_lock = yes`
//!   (T1516) has `"canLock":true` in its state line while an order to lock is
//!   taken (a password can be checked), else `false`. It can say one thing back,
//!   by the rules below: `{"lock":"now"}`. It counts only when the person's last
//!   press went to that piece, once for each press (`feed_is_pressed`). One that is
//!   refused changes nothing, and has its line in the log. While the screen is
//!   locked `"capsLock"` (below) stays as it was: that key types too.
//! - **The closing before an end** (closing.rs, T933): a piece whose file says
//!   `ends = yes` can say `{"end":"begins"}`, with a press as the lock's order,
//!   and `{"end":"back"}`. While the order stands its state line carries
//!   `"ending":{"left":[…]}`, what is still open of what was asked to close.
//! - **The system keys** (T555): a piece whose file also says
//!   `keys = system` (pieces.rs) is told of the keys the compositor keeps
//!   for the system (state.rs, `key_input`): volume up, down and mute, the
//!   microphone's mute, the screen's and the keyboard's light up and down,
//!   play, next and previous (by the key's first-level symbol: no modifier
//!   changes who gets one). While that piece runs with its feed open, or is
//!   between two starts, those keys go to no client; left stopped, or running
//!   with its feed closed, it gives them back to the focused client, in one
//!   line; with none declared, they go to the focused client as any key. A
//!   kept key's press records no serial of input for any client. A key is one line, `{"key":"volumeUp","repeat":false}`, sent at
//!   once (not held to `SPACING`) and in order: two presses are two steps,
//!   so key lines are events, not state. A key held repeats, from the
//!   compositor, at the keyboard's delay and rate (`repeat: true`); the
//!   media and mute keys do not repeat. A repeat ends with the feed that was
//!   told, and after 10 s in any case (state.rs, `key_repeat_start`). For a piece that does not read, at
//!   most `EVENTS_MAX` key lines wait, the oldest dropped past that, in one
//!   line of the log until it reads again. A key pressed while no such
//!   piece runs (between its starts) is lost: nothing owns the levels but
//!   their own services, so nothing is changed behind the bar's back. The
//!   state line of such a piece carries `"capsLock"` too (true when Caps
//!   Lock is on), the keyboard's lock as the compositor holds it; a piece
//!   without `keys = system` has neither. The names, and that `repeat`
//!   comes on every key line, are the version's: a reader ignores a line
//!   with keys it does not know.
//! - **The dock's keyboard** (T2613, dock_keys.rs): the dock's line says `"dockKeys":2` while it has it,
//!   and the piece with the launcher can say `{"toDock":true}` to give it to the dock.
//! - **The screen reader** (T2603, reader_switch.rs): that piece's state line says `"reader": true` or
//!   `false`, whether it is on, and it can say `{"reader":"on"}` or `{"reader":"off"}`.
//! - **Another session in front** (T2489): the state line of that piece carries
//!   `"behind":true` meanwhile, so that it can pause what plays (D265). It is not
//!   there while the session is in front, locked or not.
//! - **What a key made of a level** (T2219): while the screen is locked that
//!   state line carries `"levels":true`, and the piece says, by the rules below,
//!   what its own pill would show: `{"level":"volume","at":4375,"muted":false}`,
//!   or `"brightness"` or `"keyboard"`, in hundredths of a percent. The program that
//!   draws the locked screen is told it only just after such a key
//!   (lock_program.rs, `Comp::lock_program_level`). The same while personal setup covers the desktop, for
//!   its program (personal_setup.rs). Nothing else is done with it.
//! - **What keeps the screen on** (T868, awake.rs): for a piece whose file also
//!   says `awake = yes`, the state line carries
//!   `"awake":[{"id":"org.example.Video","stopped":false}]`: every app whose
//!   request to keep the screen on counts now, or would if the person had not
//!   stopped it; the whole list at each change. The id is who the app is and
//!   no claim of its own. That piece alone can write to its feed, one line of
//!   JSON for one act of the person's: `{"awake":"stop","id":"…"}` or
//!   `{"awake":"allow","id":"…"}`, and `{"awake":"hold","seconds":3600}` for the
//!   person's own hour (0 ends it), whose end is `"awakeUntil"` in the line,
//!   in milliseconds since 1970. There is no answer but the next state line.
//!   So what is read there can take from an app what it asked for, give that
//!   back, or hold the screen on for an hour at most, and no more. Anything else, or a line of more than `HEARD_MAX` bytes,
//!   ends the piece's side for writing, in one line of the log: it reads its
//!   feed as before, and as nobody could stop an app then, no app keeps the
//!   screen on until the piece starts again; nothing it said in the same read
//!   is done. At most a `CHUNK` is read in one turn of the loop; what is left
//!   when the piece ends is read then.
//!   No app keeps the screen on either until the piece has read its first
//!   state, nor once something sent has waited `TAKEN_WITHIN` for it to read,
//!   until it has read all: what it shows is not what is.
//! - **The game in front** (T1961, game.rs): the same piece has, from the first time that game mode
//!   is on for an app until that app has quit, `"game":{"id":"org.example.Game","on":true,"stopped":false}`:
//!   whether it is on now, and whether the person has turned it off for that app. It says
//!   `{"game":"stop","id":"…"}` or `{"game":"allow","id":"…"}`, for one act of the person's.
//! - **How each app is** (T662, apps.rs): for a piece whose file also says
//!   `apps = yes`, the state line carries two lists, whole at each change:
//!   `"apps":[{"id":"org.example.Mail","windows":2,"answers":true}]`, every app
//!   that runs here or is opening, and `"programs":[{"program":3,"app_id":"…",
//!   "title":"…","windows":1,"answers":false}]`, every program with a window
//!   that is no app's, its two strings the claims of its window in front. An
//!   app that opens has `"opening":{"since":8123456,"late":false}` too: since
//!   when, in milliseconds of the machine's time without its sleep
//!   (CLOCK_MONOTONIC), and whether it takes long. The `focus` says which it
//!   is, `"id"` or `"program"`, beside the claims.
//!   That piece can say, by the rules above, `{"apps":"ask","id":"…"}` at a
//!   press on that app's icon or menu, `{"apps":"ask"}` once a second while it
//!   shows a list of them: whether they answer is looked at then. And
//!   `{"apps":"end","program":3}` for a Force Quit: that program is ended. And
//!   `{"apps":"quit","by":"disk","ids":["…"]}`, at a press, for those apps' windows to be
//!   asked to close (closing.rs, with what is said back).
//! - **The apps of the last session** (T426, restore.rs): for a piece whose file
//!   also says `restores = yes`, the state line carries
//!   `"restore":{"on":true,"start":["org.example.Mail"],"offer":[]}`: the
//!   person's setting, the apps to start now, in that order, and those that did
//!   not come back by themselves and are offered. An app is in `start` until the
//!   piece says that it has started it, so a piece that starts anew is told what
//!   is left, and one that says nothing holds up the others.
//!   It says, by the rules above, `{"restore":"started","id":"…"}` and
//!   `{"restore":"failed","id":"…"}` (it could not be started, or has ended);
//!   `{"restore":"open"}` and `{"restore":"dismiss"}` for the offer;
//!   `{"restore":"setting","on":true}`; and `{"restore":"end","on":false}` as the
//!   person confirms an end after which nothing is to come back.
//! - **Where the front window's menus are** (T741, app_menus.rs): for a piece whose
//!   file also says `app_menus = yes`, `focus` has
//!   `"menus":{"service":":1.42","path":"/MenuBar/1"}` when the window's app gave
//!   such an address, and always whose window it is: `"client":{"process":1234}`, or
//!   for an app in a sandbox
//!   `"client":{"sandbox":{"engine":"org.flatpak","app":"…","instance":"…"}}`.
//!   The address is the app's claim: whoever reads it asks the bus whether that
//!   connection is this client's. `"isFullScreen":true` while the window is in
//!   front over the whole of the screen that has the bar. At a press the piece can
//!   say `{"full_screen":"leave","window":12}`, and that window leaves it
//!   (full_screen_bar.rs). `"window":12` is the window's number, and
//!   `"isOnly"` whether it is its program's only one but for those above it
//!   (dialogs, palettes): a menu that a program gives for itself, and for no window,
//!   is this window's only then.
//!   It says, by the rules above, `{"app_menu":"press","window":12,"n":5}` when the
//!   person has chosen an item of that window's menus, `n` being its own number for
//!   that, and is answered with a line of its own: `{"app_menu":"now","n":5}` once the
//!   app has the keyboard and the press, or `{"app_menu":"refused","n":5}`. No other
//!   piece is told, or heard.
//! - **The launcher** (T972, launcher.rs): the piece whose file gives a
//!   `launcher` has `"launcher":"closed"` or `"launcher":"opened"` in its state
//!   line: whether its panel is on the screen. So it says from the first line
//!   on that this compositor shows the panel at its key, and it is never lost.
//!   `"launcherOpenings":3` is how often it was: a panel that came and went
//!   between two lines is seen in that.
//!   `{"launcher":"wanted"}` is a line of its own, when the key was pressed and
//!   no panel was ready: an event, sent at once and in order with the key
//!   lines, under the same bound. No other piece is told.
//!   It can say `{"launcher":"open"}`, by the rules above, for a press on its own
//!   button for the panel: the panel then opens as at its key. It counts as the
//!   order to lock does, only when the person's last press went to that piece and
//!   once for each press (`feed_is_pressed`). `"launcherOnPress":true` in its state
//!   line says that this compositor knows the word (T780).
//!   `"launcherView":"apps"`, or `"shortcuts"`, is what the panel is to show (T741): it
//!   becomes another before the panel is shown, and while it is. The panel's own button for
//!   the other one says `{"launcher":"open","view":"shortcuts"}`, by the same rules.
//!   `"launcherViews":4` beside it is new at each change of it. `{"launcher":"drawn","n":4}`
//!   says that the picture of that one is with the compositor, on the program's display
//!   connection.
//!   And it can say `{"launcher":"open","opening":3}`, once it has read that the panel is
//!   closed, when an app that was started from it did not open; the number is
//!   the `launcherOpenings` at which it was started. The panel comes back only
//!   while nobody has the keyboard for that app and nothing was typed
//!   (launcher.rs, opening.rs).
//! - **The desktop's area** (T1731, edge.rs): the piece whose file gives an `area`
//!   has `"area":{"end":392,"backs":2}` in its state line: how many points in from
//!   the screen's end the area's end edge is, or goes; 0 is away. `backs` is how
//!   many of its asks are over, one that came to nothing too: such a one is seen in
//!   that `backs` went up and no line had the edge in before it. While the edge is
//!   away, `"why"` says why the last one is over: `asked`, `press`, `keyboard`,
//!   `lock`, `fullScreen`, `surface` or `screen`.
//!   Its state line also says `"locked"`: whether the screen is locked (T1781);
//!   `"wakes":2` (T1866): how often the computer woke since the compositor started, or a sleep
//!   was called off, for what shows the time of day: the clock that programs' timers run on
//!   stands still in a sleep. A count, so that none is lost to a slow reader; the first one a piece
//!   reads is where it starts from, and no wake; and
//!   `"desktops":{"all":[1,3],"inSight":3}` (T629, desktops.rs): the main screen's desktops, from left
//!   to right, each by a number that is never used again, and the one shown. It says
//!   `{"desktop":3}` to go there, at the person's press on the bar.
//!   For a person with a typing method (T1922, typing.rs) there is
//!   `"typing":{"methods":[{"layout":"us","name":"English (US)"},{"typing":"korean"}],"on":1,"plain":null}`:
//!   the account's own layout, then the person's list as their file has it, and which is on. `"plain"` says why
//!   the keys type plain letters though a method is on: `"app"`, the one in front takes no text, or `"field"`,
//!   it may want a password. It says `{"method":{"typing":"korean"}}`, one of those, at the person's choice.
//!   It says, by the rules above, `{"area":"in","end":392}` and `{"area":"back"}`;
//!   and `{"motion":"reduced"}` or `{"motion":"full"}`, the person's choice as it
//!   starts and at each change, which holds for all that the compositor moves, and
//!   stays when the piece ends.
//! - **The system's questions** (T1734, questions.rs): the piece whose file gives `questions`
//!   has `"question":{"mayShow":true}` in its state line, and says what became of the one it
//!   shows; the words are in questions.rs.
//! - **The key that goes to what waits** (T2431, waiting_key.rs): the piece whose file gives `banners`
//!   is told where it went, a line of its own each time: `{"waiting":"question"}`, `"banner"` or
//!   `"nothing"`.
//! - **The paused apps** (T1485, paused.rs): the piece whose file gives `memory` has `"memory"` in its state
//!   line while memory has run out, and may end one or let all go on; the words are in docs/memory-line.md.
//! - **Its limit**: a piece runs as the person's user, so another process of
//!   the same user that can inspect it (ptrace, its descriptors under /proc)
//!   could read the feed through it, as it could the piece's display
//!   connection.

use std::{
    cell::RefCell,
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    io::{ErrorKind, Read, Write},
    time::{Duration, Instant},
    net::Shutdown,
    os::{
        fd::{AsRawFd, OwnedFd},
        unix::net::UnixStream,
    },
};

use smithay::{
    backend::input::InputTime,
    reexports::{
        calloop::{
            Interest, Mode, PostAction, RegistrationToken,
            generic::Generic,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
    desktop::{Window, WindowSurfaceType, layer_map_for_output},
    wayland::{
        compositor::{get_parent, with_states},
        shell::xdg::XdgToplevelSurfaceData,
    },
};

use crate::{
    apps::{self, Which},
    awake::{Say, id_of},
    dock::LIST_EVERY,
    edge,
    launcher::View,
    restore,
    state::{ClientState, Comp, WinData, win_id},
};

/// The environment variable that names the piece's descriptor.
pub const ENV: &str = "ROUGE_SHELL_FEED";
/// The feed's version, its first line.
pub const VERSION: u32 = 1;
/// The longest title and app id sent, in characters (a client's are not
/// bounded otherwise).
const TITLE_MAX: usize = 512;
const APP_ID_MAX: usize = 255;
/// The apps named in one line as asking for attention.
const ATTENTION_MAX: usize = 32;
/// At most one line in this time: about 60 a second.
const SPACING: Duration = Duration::from_millis(16);
/// The key lines kept for a piece that does not read (T555): a second of a
/// held key's repeat, and more.
const EVENTS_MAX: usize = 32;
/// The longest line a piece may say (T868): an app's id and the words.
const HEARD_MAX: usize = 512;
/// What is read of a piece in one turn of the loop.
pub const CHUNK: usize = 4096;
/// The turns' worth that is read of a piece that ends: more than its socket
/// holds.
const CHUNKS_LEFT: usize = 128;
/// How long a piece may leave what it is sent unread (T868).
const TAKEN_WITHIN: Duration = Duration::from_secs(5);
/// How soon a piece that starts is looked at, whether it has read its first
/// state; then after twice the time, and so on up to `TAKEN_WITHIN`.
const TAKEN_LOOK: Duration = Duration::from_millis(100);

/// A key the compositor keeps for the system (T555): what a piece with
/// `keys = system` is told, by the name on its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemKey {
    VolumeUp,
    VolumeDown,
    Mute,
    MicMute,
    BrightnessUp,
    BrightnessDown,
    KeyboardLightUp,
    KeyboardLightDown,
    Play,
    Next,
    Previous,
}

impl SystemKey {
    /// The key a keysym is, if it is one of ours.
    pub fn from_sym(sym: u32) -> Option<Self> {
        use smithay::input::keyboard::keysyms as k;
        Some(match sym {
            k::KEY_XF86AudioRaiseVolume => Self::VolumeUp,
            k::KEY_XF86AudioLowerVolume => Self::VolumeDown,
            k::KEY_XF86AudioMute => Self::Mute,
            k::KEY_XF86AudioMicMute => Self::MicMute,
            k::KEY_XF86MonBrightnessUp => Self::BrightnessUp,
            k::KEY_XF86MonBrightnessDown => Self::BrightnessDown,
            k::KEY_XF86KbdBrightnessUp => Self::KeyboardLightUp,
            k::KEY_XF86KbdBrightnessDown => Self::KeyboardLightDown,
            k::KEY_XF86AudioPlay => Self::Play,
            k::KEY_XF86AudioNext => Self::Next,
            k::KEY_XF86AudioPrev => Self::Previous,
            _ => return None,
        })
    }

    /// Its name on the feed.
    pub fn name(self) -> &'static str {
        match self {
            Self::VolumeUp => "volumeUp",
            Self::VolumeDown => "volumeDown",
            Self::Mute => "mute",
            Self::MicMute => "micMute",
            Self::BrightnessUp => "brightnessUp",
            Self::BrightnessDown => "brightnessDown",
            Self::KeyboardLightUp => "keyboardLightUp",
            Self::KeyboardLightDown => "keyboardLightDown",
            Self::Play => "play",
            Self::Next => "next",
            Self::Previous => "previous",
        }
    }

    /// Held, it steps again: the levels do, a toggle or a track does not.
    pub fn repeats(self) -> bool {
        matches!(self, Self::VolumeUp | Self::VolumeDown | Self::BrightnessUp | Self::BrightnessDown | Self::KeyboardLightUp | Self::KeyboardLightDown)
    }

    /// The level that it changes, which a pill shows.
    pub fn level(self) -> Option<Level> {
        Some(match self {
            Self::VolumeUp | Self::VolumeDown | Self::Mute => Level::Volume,
            Self::BrightnessUp | Self::BrightnessDown => Level::Brightness,
            Self::KeyboardLightUp | Self::KeyboardLightDown => Level::Keyboard,
            Self::MicMute | Self::Play | Self::Next | Self::Previous => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Volume,
    Brightness,
    Keyboard,
}

/// `{"level":"volume","at":4375,"muted":false}`: how a level stands, in hundredths of a percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct LevelIs {
    pub level: Level,
    #[serde(deserialize_with = "hundredths")]
    at: u16,
    muted: bool,
}

/// No more than the whole.
fn hundredths<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
    let at: u16 = serde::Deserialize::deserialize(d)?;
    if at <= 10_000 { Ok(at) } else { Err(serde::de::Error::custom("more than the whole")) }
}

#[derive(Default)]
pub struct Feed {
    /// Each piece's end, by its index in `Comp::shell` (a list that never
    /// changes once the compositor runs).
    conns: HashMap<usize, Conn>,
    /// The toplevel surface with the keyboard; None: no window has it.
    focus: Option<WlSurface>,
    /// The apps with a window that asks for attention, as a line says them.
    attention: Vec<String>,
    /// A change waits for the loop's idle.
    dirty: bool,
    /// The titles that wait for their time (`feed_titled`): the window in front's, the others', and
    /// the windows that became another part's (`parts_changed`).
    titled: [Titled; 3],
    /// The state lines built, for the control socket's `feed`.
    built: u64,
    /// When the last was built (`SPACING`).
    last_sent: Option<Instant>,
    /// Caps Lock, as the keyboard holds it (T555).
    caps_lock: bool,
    /// The key lines built, for the control socket's `feed`.
    keys: u64,
    /// How often the computer woke.
    wakes: u64,
    /// `TAKEN_WITHIN`, or the check's (main.rs).
    pub taken_within: Option<Duration>,
}

/// The clock of `Feed::titled` for `parts_changed`.
const PARTS: usize = 2;

/// When a changed title was last told, and the timer for one that changed since.
#[derive(Default)]
struct Titled {
    at: Option<Instant>,
    due: Option<RegistrationToken>,
}

struct Conn {
    stream: UnixStream,
    queue: Queue,
    /// Waiting for the socket to take more: while it is set, nothing is
    /// written but from it.
    watch: Option<RegistrationToken>,
    /// Which start of the piece it belongs to.
    generation: u64,
    /// Its file says `keys = system`.
    keys: bool,
    /// Its file says `awake = yes`.
    awake: bool,
    /// Its file says `apps = yes`.
    apps: bool,
    /// Its file says `restores = yes`.
    restores: bool,
    /// Its file says `app_menus = yes`.
    app_menus: bool,
    /// Its file says `may_lock = yes`.
    may_lock: bool,
    /// Its file says `ends = yes`.
    ends: bool,
    /// Its file gives a `launcher`.
    launcher: bool,
    /// Its file gives a `switcher`.
    switcher: bool,
    /// Its file gives `words`.
    words: bool,
    /// Its file gives a `dock`.
    dock: bool,
    /// Its file gives an `area`.
    area: bool,
    /// Its file gives `questions`.
    questions: bool,
    /// Its file gives `memory`.
    memory: bool,
    /// What it says is read; the line not yet whole.
    is_heard: bool,
    heard: Vec<u8>,
    /// It has read its first state, and nothing since has waited
    /// `TAKEN_WITHIN`. (Followed only for `awake`, as the next.)
    is_current: bool,
    /// Since when something sent is not read, while a timer looks at it.
    unread_since: Option<Instant>,
    /// The state it was given last is one behind the lock, which asks for the levels.
    levels: bool,
}

/// What a piece's state line holds beside the focus: Caps Lock (it has the
/// keys), what keeps the screen on, how the launcher's panel stands, which apps
/// come back, whether the screen can be locked, where the desktop's area ends,
/// how each app is, what an end waits for, the row of the open apps, the person's windows,
/// the system's question, the paused apps, and where the front window's menus are. Read by name: a field added does not move another's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Kind {
    keys: bool,
    awake: bool,
    launcher: bool,
    restores: bool,
    app_menus: bool,
    may_lock: bool,
    area: bool,
    apps: bool,
    ends: bool,
    switcher: bool,
    words: bool,
    dock: bool,
    questions: bool,
    memory: bool,
}

impl Conn {
    fn kind(&self) -> Kind {
        Kind {
            keys: self.keys,
            awake: self.awake,
            launcher: self.launcher,
            restores: self.restores,
            app_menus: self.app_menus,
            may_lock: self.may_lock,
            area: self.area,
            apps: self.apps,
            ends: self.ends,
            switcher: self.switcher,
            words: self.words,
            dock: self.dock,
            questions: self.questions,
            memory: self.memory,
        }
    }

    /// What the piece said, a turn's at most. Err: it is not heard any more,
    /// and why; nothing is given if it is ending, as its end says that.
    fn hear(&mut self) -> Result<Vec<Said>, &'static str> {
        let mut chunk = [0; CHUNK];
        match (&self.stream).read(&mut chunk) {
            Ok(n) if n > 0 => {
                let said = hear(&mut self.heard, &chunk[..n])?;
                // What another piece may say is no word of this one's.
                let is_its = |s: &Said| match s {
                    Said::Level(_) | Said::Reader(_) => self.keys,
                    Said::Awake(_) | Said::Game(_) => self.awake,
                    Said::Launcher(_) | Said::LauncherDrawn(_) => self.launcher,
                    Said::Switcher(_) => self.switcher,
                    Said::Words(_) => self.words,
                    Said::Dock(_) => self.dock,
                    Said::ToDock(_) => self.launcher,
                    Said::Apps(_) => self.apps,
                    Said::Restore(_) => self.restores,
                    Said::AppMenu(_) => self.app_menus,
                    Said::Hide(_) | Said::FullScreen(_) => self.app_menus,
                    Said::Lock(_) => self.may_lock,
                    Said::End(_) | Said::Leaves(_) | Said::Joins(_) => self.ends,
                    Said::Area(_) | Said::Motion(_) | Said::Desktop(_) | Said::Method(_) => self.area,
                    Said::Question(_) => self.questions,
                    Said::Memory(_) => self.memory,
                };
                if said.iter().all(is_its) { Ok(said) } else { Err(NOT_KNOWN) }
            }
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => Ok(Vec::new()),
            _ if hung_up(&self.stream) => Err(""),
            _ => Err("nothing more"),
        }
    }

    fn has_read_all(&self) -> bool {
        self.watch.is_none() && !is_unread(&self.stream)
    }
}

/// What waits for one piece: the rest of the line being sent, and the
/// latest state not yet started.
#[derive(Debug)]
struct Queue {
    /// The rest of the line being sent: a byte of it has gone (or it is the
    /// version line, which always goes whole).
    out: Vec<u8>,
    /// The state to send next, not one byte of it gone: only the latest.
    pending: Option<String>,
    /// The state line last started (sent, or being sent).
    started: String,
    /// The key lines not yet started, oldest first: every one goes, in
    /// order, before the state; at most `EVENTS_MAX`.
    events: VecDeque<String>,
    /// The key lines wait for the next state, which goes first (`Comp::feed_key`).
    is_state_first: bool,
    /// Key lines were dropped since the queue was last empty.
    dropping: bool,
}

impl Queue {
    /// The version line, then `state`.
    fn new(state: String) -> Self {
        Queue {
            out: format!("{{\"feed\":{VERSION}}}\n").into_bytes(),
            pending: Some(state),
            started: String::new(),
            events: VecDeque::new(),
            is_state_first: false,
            dropping: false,
        }
    }

    /// A key line, after those before it; past `EVENTS_MAX` the oldest not
    /// started goes. True for the first drop since the queue was empty.
    fn push_event(&mut self, line: String) -> bool {
        let mut first = false;
        if self.events.len() >= EVENTS_MAX {
            self.events.pop_front();
            first = !self.dropping;
            self.dropping = true;
        }
        self.events.push_back(line);
        first
    }

    /// The state is now `line`: it replaces a state not yet started; the
    /// line last started is not offered again.
    fn offer(&mut self, line: &str) {
        self.pending = (line != self.started).then(|| line.to_string());
        self.is_state_first &= self.pending.is_some();
    }

    /// Writes what `w` takes now. Ok(true): all sent; Ok(false): `w` is
    /// full; an error: the piece's end is broken.
    fn flush(&mut self, w: &mut impl Write) -> std::io::Result<bool> {
        loop {
            if self.out.is_empty() {
                // The first state goes before any key line; after it, key
                // lines go first, but for those that wait for a state.
                if self.is_state_first && self.pending.is_none() {
                    return Ok(true);
                }
                let first = (self.started.is_empty() || self.is_state_first) && self.pending.is_some();
                let next = if first { None } else { self.events.pop_front() };
                let (line, is_event) = match next {
                    Some(e) => (e, true),
                    None => {
                        if self.events.is_empty() {
                            self.dropping = false;
                        }
                        let Some(line) = self.pending.take() else { return Ok(true) };
                        (line, false)
                    }
                };
                let bytes = format!("{line}\n").into_bytes();
                match w.write(&bytes) {
                    Ok(0) => return Err(ErrorKind::WriteZero.into()),
                    Ok(n) => {
                        if !is_event {
                            (self.started, self.is_state_first) = (line, false);
                        }
                        self.out = bytes[n..].to_vec();
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => {
                        self.put_back(line, is_event);
                        return Ok(false);
                    }
                    Err(e) if e.kind() == ErrorKind::Interrupted => self.put_back(line, is_event),
                    Err(e) => return Err(e),
                }
            } else {
                match w.write(&self.out) {
                    Ok(0) => return Err(ErrorKind::WriteZero.into()),
                    Ok(n) => {
                        self.out.drain(..n);
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(false),
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    Err(e) => return Err(e),
                }
            }
        }
    }
}

impl Queue {
    /// A line not one byte of which went, back where it was.
    fn put_back(&mut self, line: String, is_event: bool) {
        if is_event {
            self.events.push_front(line);
        } else {
            self.pending = Some(line);
        }
    }
}

/// Writes with `send(MSG_NOSIGNAL)`: a piece that closed its end is an
/// error (EPIPE), never SIGPIPE, whatever the process's disposition.
pub struct Sender<'a>(pub &'a UnixStream);

impl Write for Sender<'_> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        // SAFETY: a valid descriptor and a buffer of `b.len()` bytes.
        let n = unsafe { libc::send(self.0.as_raw_fd(), b.as_ptr().cast(), b.len(), libc::MSG_NOSIGNAL | libc::MSG_DONTWAIT) };
        if n < 0 { Err(std::io::Error::last_os_error()) } else { Ok(n as usize) }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// What the keyboard's surface belongs to (`Comp::feed_owner`).
pub enum Owner {
    Window(WlSurface),
    Layer,
    Unknown,
}

/// What a writable watch does when the loop wakes it.
#[derive(Debug, PartialEq)]
enum Wake {
    /// The socket is still full: it stays.
    Keep,
    /// All sent: it goes.
    Done,
    /// The piece's end is broken or hung up: the connection goes.
    Drop,
}

/// The loop woke a writable watch (`error`: it reported an error): write
/// what the socket takes, and drop the connection on an error or a hang-up
/// even when nothing is left to write.
fn on_writable(q: &mut Queue, stream: &UnixStream, error: bool) -> Wake {
    if error || hung_up(stream) {
        return Wake::Drop;
    }
    match q.flush(&mut Sender(stream)) {
        Ok(false) => Wake::Keep,
        Ok(true) => Wake::Done,
        Err(_) => Wake::Drop,
    }
}

/// Whether the piece has not read all that was sent to it. (Of a Unix socket
/// the kernel counts what its other end has not read.)
fn is_unread(stream: &UnixStream) -> bool {
    let mut n: libc::c_int = 0;
    // SAFETY: writes one int into a value of its size.
    let r = unsafe { libc::ioctl(stream.as_raw_fd(), libc::TIOCOUTQ, &raw mut n) };
    r != 0 || n > 0
}

/// Why a piece is heard no more: it said what is none of its words.
const NOT_KNOWN: &str = "a line that is not known";

/// `{"reader":"on"}`, `{"reader":"off"}`.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ReaderSay {
    reader: OnOff,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum OnOff {
    On,
    Off,
}

/// One line of what a piece says back.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(untagged)]
enum Said {
    /// Of the piece with `keys = system` (lock_program.rs).
    Level(LevelIs),
    /// Of the same: the screen reader on or off (reader_switch.rs).
    Reader(ReaderSay),
    /// Of a piece with `awake = yes` (awake.rs).
    Awake(Say),
    /// Of the same (game.rs).
    Game(crate::game::Say),
    /// Of the piece that has the launcher (launcher.rs).
    Launcher(Ask),
    LauncherDrawn(LauncherDrawn),
    /// Of the piece that shows the apps while one is chosen (switcher_row.rs).
    Switcher(RowSaid),
    /// Of the piece that shows the words to choose from (word_list.rs).
    Words(WordsSaid),
    /// Of the piece that shows the person's windows (dock.rs).
    Dock(crate::dock::Say),
    /// Of the piece that has the launcher: the keyboard to the dock, from its list of shortcuts
    /// (dock_keys.rs).
    ToDock(ToDock),
    /// Of a piece with `apps = yes` (apps.rs).
    Apps(apps::Say),
    /// Of the piece that shows the apps' menus: an app to hide, or all to show (minimize.rs).
    Hide(crate::minimize::Say),
    /// Of the same: the window under the bar to leave full screen (full_screen_bar.rs).
    FullScreen(crate::full_screen_bar::Say),
    /// Of a piece with `restores = yes` (restore.rs).
    Restore(restore::Say),
    /// Of the piece that shows the apps' menus (app_menus.rs).
    AppMenu(crate::app_menus::Say),
    /// Of the piece that may lock the screen (lock.rs).
    Lock(Order),
    /// Of the piece that may order the closing before an end (closing.rs).
    End(EndOrder),
    /// Of the same: what became of what was started at the locked screen (leave.rs).
    Leaves(LeavesIs),
    Joins(JoinsIs),
    /// Of the piece that may move the edge of the desktop's area (edge.rs).
    Area(edge::Say),
    Motion(MotionIs),
    /// Of the same: the desktop to be shown (desktops.rs).
    Desktop(crate::desktops::Say),
    /// Of the same: how the person types from now on (typing.rs).
    Method(crate::typing::Say),
    /// Of the piece that draws the system's questions (questions.rs).
    Question(crate::questions::Say),
    /// Of the piece that asks about the paused apps (paused.rs).
    Memory(crate::paused::Say),
}

/// `{"toDock":true}`.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ToDock {
    #[serde(rename = "toDock")]
    _to_dock: bool,
}

/// `{"motion":"reduced"}`, `{"motion":"full"}`: whether the person wants less of it.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct MotionIs {
    motion: Motion,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Motion {
    Reduced,
    Full,
}

/// `{"end":"begins"}`, `{"end":"later"}`, `{"end":"back"}`; with `"n":4` for what was started at the locked screen.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct EndOrder {
    end: End,
    n: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum End {
    Begins,
    /// The press is taken now, for a `begins` that comes later with none.
    Later,
    Back,
}

/// `{"leaves":"work","n":4}`, `"people"`, `"failed"`.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct LeavesIs {
    leaves: crate::leave::Came,
    n: u64,
}

/// `{"joins":"done","n":5}`, `"failed"`.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct JoinsIs {
    joins: crate::leave::Joined,
    n: u64,
}

/// `{"lock":"now"}`.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Order {
    #[serde(rename = "lock")]
    _now: Now,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Now {
    Now,
}

/// `{"switcher":"drawn","n":N}` and `{"switcher":"choose","n":N,"at":I}` (switcher_row.rs).
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RowSaid {
    switcher: RowWord,
    n: u64,
    at: Option<usize>,
}

/// `{"words":"drawn","n":N}` and `{"words":"choose","n":N,"at":I}` (word_list.rs).
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WordsSaid {
    words: RowWord,
    n: u64,
    at: Option<usize>,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum RowWord {
    Drawn,
    Choose,
}

/// `{"launcher":"open"}`: its panel is asked for, for a press on the piece. With
/// `"opening":N` it is asked for again, for an app that was started from it at
/// its opening N (`launcherOpenings`). With a `"view"` it is to show that, open or not.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Ask {
    #[serde(rename = "launcher")]
    _open: Open,
    opening: Option<u64>,
    view: Option<View>,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Open {
    Open,
}

/// `{"launcher":"drawn","n":N}`: its picture of the view N is there (launcher.rs).
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct LauncherDrawn {
    #[serde(rename = "launcher")]
    _drawn: Drawn,
    n: u64,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Drawn {
    Drawn,
}

/// The lines in what was read, after the `rest` of what was read before, which
/// then keeps the line not yet whole. Err: one is none of ours, or too long to
/// be one; the others count for nothing then.
pub fn hear<T: serde::de::DeserializeOwned>(rest: &mut Vec<u8>, chunk: &[u8]) -> Result<Vec<T>, &'static str> {
    hear_most(rest, chunk, HEARD_MAX)
}

/// The same for a line that may be of `most` bytes.
pub fn hear_most<T: serde::de::DeserializeOwned>(rest: &mut Vec<u8>, chunk: &[u8], most: usize) -> Result<Vec<T>, &'static str> {
    rest.extend_from_slice(chunk);
    let mut said = Vec::new();
    while let Some(n) = rest.iter().position(|b| *b == b'\n') {
        let line: Vec<u8> = rest.drain(..=n).collect();
        if n > most {
            return Err("a line that is too long");
        }
        match serde_json::from_slice(&line) {
            Ok(say) => said.push(say),
            Err(_) => return Err(NOT_KNOWN),
        }
    }
    if rest.len() > most { Err("a line that is too long") } else { Ok(said) }
}

/// The piece closed its end, or shut it both ways. (Shut for writing alone,
/// as ours of a piece that says nothing is, it is no hang-up.)
fn hung_up(stream: &UnixStream) -> bool {
    let mut p = libc::pollfd { fd: stream.as_raw_fd(), events: libc::POLLOUT, revents: 0 };
    // SAFETY: one valid pollfd, no wait.
    let n = unsafe { libc::poll(&mut p, 1, 0) };
    n > 0 && p.revents & (libc::POLLHUP | libc::POLLERR) != 0
}

/// Our end, shut down both ways before it is dropped: the piece reads
/// end-of-file at once, even while a clone of it is still in the loop.
pub fn close(stream: UnixStream) {
    let _ = stream.shutdown(Shutdown::Both);
}

/// A new pair: our end (non-blocking) and the piece's. The piece can only read
/// from its end, and ours is never read, unless it is `heard` (T868).
pub fn pair(heard: bool) -> std::io::Result<(UnixStream, OwnedFd)> {
    let (ours, theirs) = UnixStream::pair()?;
    ours.set_nonblocking(true)?;
    if !heard {
        ours.shutdown(Shutdown::Read)?;
        theirs.shutdown(Shutdown::Write)?;
    }
    Ok((ours, OwnedFd::from(theirs)))
}

/// What is sent of a client's string: without control characters, line
/// and paragraph separators and explicit bidirectional controls, then cut
/// at `max` characters. Read in place: nothing longer than the cut is
/// copied.
fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|c| !is_taken_out(*c)).take(max).collect()
}

/// Whether a name has no such character in a line of ours.
pub fn is_taken_out(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// The app id and the title a window's client says, ready for a line. Empty
/// for a surface that is no toplevel.
pub fn claims(s: &WlSurface) -> (String, String) {
    said(s, |app_id, title| (clean(app_id, APP_ID_MAX), clean(title, TITLE_MAX)))
}

/// The title alone, cut at `max` characters.
pub fn title_of(s: &WlSurface, max: usize) -> String {
    said(s, |_, title| clean(title, max))
}

/// The app id alone.
pub fn app_id_of(s: &WlSurface) -> String {
    said(s, |app_id, _| clean(app_id, APP_ID_MAX))
}

/// Cut in the library's lock: nothing longer is copied.
fn said<R: Default>(s: &WlSurface, cut: impl FnOnce(&str, &str) -> R) -> R {
    with_states(s, |st| {
        let said = st.data_map.get::<XdgToplevelSurfaceData>().map(|d| {
            // A lock poisoned by a panic elsewhere is still read: the
            // compositor does not die for a feed line.
            let d = d.lock().unwrap_or_else(|e| e.into_inner());
            cut(d.app_id.as_deref().unwrap_or(""), d.title.as_deref().unwrap_or(""))
        });
        said.unwrap_or_default()
    })
}

impl Comp {
    /// The app id that a piece is told of a window: of a sandbox's, the entry it is shown as
    /// (parts.rs). None: its client has gone.
    fn app_told(&self, s: &WlSurface) -> Option<String> {
        let client = s.client()?;
        let data = client.get_data::<ClientState>()?;
        if data.app.is_none() {
            return Some(app_id_of(s));
        }
        let package = id_of(data).unwrap_or_default();
        // (Who is who is looked at only for a window that names a part.)
        let Some(window) = self.window_for_surface(s).filter(|w| self.part_of(w, package).is_some()) else { return Some(package.to_string()) };
        match self.shown_as(&window, &self.apps_who()) {
            Some(Which::App(id)) => Some(id),
            _ => Some(package.to_string()),
        }
    }

    /// A piece's end of the feed, at its start: the version and the state
    /// now are its first lines. An earlier end of the same piece is closed.
    pub fn feed_attach(&mut self, i: usize, generation: u64, stream: UnixStream) {
        self.feed_detach(i);
        let p = &self.shell[i];
        let kind = Kind {
            keys: p.keys,
            awake: p.awake,
            launcher: p.launcher.is_some(),
            restores: p.restores,
            app_menus: p.app_menus,
            may_lock: p.may_lock,
            area: p.area.is_some(),
            apps: p.apps,
            ends: p.may_end,
            switcher: p.switcher.is_some(),
            words: p.words.is_some(),
            dock: p.dock.is_some(),
            questions: p.questions.is_some(),
            memory: p.memory.is_some(),
        };
        let Kind { keys, awake, launcher, restores, app_menus, may_lock, area, apps, ends, switcher, words, dock, questions, memory } = kind;
        if apps {
            self.launches_look();
        }
        if dock {
            self.dock_look();
        }
        if memory {
            self.memory_came();
        }
        let queue = Queue::new(self.feed_line(kind));
        let levels = self.desktop_is_covered();
        let conn = Conn { stream, queue, watch: None, generation, keys, awake, launcher, restores, app_menus, may_lock, area, apps, ends, switcher, words, dock, questions, memory, is_heard: false, heard: Vec::new(), is_current: false, unread_since: None, levels };
        self.feed.conns.insert(i, conn);
        if keys || awake || launcher || restores || app_menus || may_lock || area || apps || ends || switcher || words || dock || questions || memory {
            self.feed_listen(i);
        }
        self.feed_flush(i);
    }

    /// What the piece says is read from now on (T868). The source ends by
    /// itself once the feed it is for has gone: `close` shuts the socket, which
    /// wakes it. Nothing removes it, as the loop may have its event in hand.
    fn feed_listen(&mut self, i: usize) {
        let Some(c) = self.feed.conns.get_mut(&i) else { return };
        let generation = c.generation;
        let source = c.stream.try_clone().map_err(|e| e.to_string()).and_then(|fd| {
            self.handle
                .insert_source(Generic::new(fd, Interest::READ, Mode::Level), move |_, _, state: &mut Comp| {
                    let is_ours = state.feed.conns.get(&i).is_some_and(|c| c.generation == generation);
                    Ok(if is_ours && state.feed_hear(i) { PostAction::Continue } else { PostAction::Remove })
                })
                .map_err(|e| e.to_string())
        });
        match source {
            Ok(_) => c.is_heard = true,
            Err(e) => tracing::warn!("shell process `{}`: what it says on its feed cannot be read ({e}): no app keeps the screen on", self.shell[i].name()),
        }
    }

    /// Reads what the piece said, a turn's at most, and does it; whether it is
    /// heard further.
    fn feed_hear(&mut self, i: usize) -> bool {
        let Some(c) = self.feed.conns.get_mut(&i).filter(|c| c.is_heard) else { return false };
        let generation = c.generation;
        let why = match c.hear() {
            Ok(said) => {
                let mut ends = Vec::new();
                let (mut awake, mut apps, mut restore, mut locks) = (Vec::new(), BTreeSet::new(), Vec::new(), false);
                for s in said {
                    match s {
                        Said::Level(l) => {
                            self.lock_program_level(&l);
                            self.personal_setup_level(&l);
                        }
                        Said::Reader(s) => self.reader_switch_set(s.reader == OnOff::On),
                        Said::Awake(s) => awake.push(s),
                        Said::Game(s) => self.game_said(s),
                        Said::Launcher(Ask { opening: Some(n), .. }) => self.launcher_asked(n),
                        Said::Launcher(Ask { view, .. }) => self.feed_launcher_opens(i, view),
                        Said::LauncherDrawn(LauncherDrawn { n, .. }) => self.launcher_says_drawn(n),
                        Said::Switcher(RowSaid { switcher: RowWord::Drawn, n, at: None }) => self.switcher_row.kept.draws(n),
                        Said::Switcher(RowSaid { switcher: RowWord::Choose, n, at: Some(at) }) => self.switcher_row_chosen(n, at),
                        Said::Words(WordsSaid { words: RowWord::Drawn, n, at: None }) => self.word_list.kept.draws(n),
                        Said::Words(WordsSaid { words: RowWord::Choose, n, at: Some(at) }) => self.word_list_chosen(n, at),
                        // (A word with what it does not take says nothing.)
                        Said::Switcher(_) | Said::Words(_) => {}
                        Said::Dock(s) => self.dock_said(i, s),
                        Said::ToDock(_) => self.feed_to_dock(i),
                        // In the order said, as it is judged by the last press.
                        Said::Apps(crate::apps::Say::Quit(by, ids)) => self.quit_said(i, generation, by, &ids),
                        Said::Apps(s) => _ = apps.insert(s),
                        Said::Restore(s) => restore.push(s),
                        Said::AppMenu(s) => self.app_menu_said(i, generation, &s),
                        Said::Hide(s) => self.hide_said(i, s),
                        Said::FullScreen(s) => self.full_screen_said(i, s),
                        Said::Lock(_) => locks = true,
                        Said::End(o) => ends.push(o),
                        Said::Leaves(l) => self.leave_said(crate::leave::Order { piece: i, generation, n: l.n }, l.leaves),
                        Said::Joins(j) => self.join_said(crate::leave::Order { piece: i, generation, n: j.n }, j.joins),
                        Said::Area(s) => self.edge_said(s),
                        Said::Desktop(s) => self.desktop_said(s),
                        Said::Method(s) => self.typing_said(s),
                        Said::Motion(m) => self.motion_said(m.motion == Motion::Reduced),
                        // In the order said, as an answer is judged by the last press.
                        Said::Question(s) => self.question_said(i, s),
                        Said::Memory(s) => self.memory_said(i, s),
                    }
                }
                self.apps_said(apps);
                self.restore_said(restore);
                if !awake.is_empty() {
                    self.awake_said(awake);
                }
                if locks {
                    self.feed_lock(i);
                }
                for EndOrder { end, n } in ends {
                    match end {
                        End::Begins => self.end_begins(i, generation, n),
                        End::Later => self.end_later(i, generation),
                        End::Back => self.end_is_back(n),
                    }
                }
                return true;
            }
            Err(why) => why,
        };
        c.is_heard = false;
        c.heard = Vec::new();
        let _ = c.stream.shutdown(Shutdown::Read);
        if !why.is_empty() {
            let so = if c.awake { ", and no app keeps the screen on" } else { "" };
            tracing::warn!("shell process `{}` says {why} on its feed: it is not heard any more{so}", self.shell[i].name());
        }
        self.feed_unheard(i);
        self.keep_awake_look();
        false
    }

    /// The piece cannot say any more that the desktop's edge goes back: it does.
    /// (A key may be in hand here, `feed_is_open`, and the edge gives the keyboard
    /// away.)
    fn feed_unheard(&self, i: usize) {
        if self.shell[i].questions.is_some() {
            self.soon(|state| {
                state.stuck_forget();
                state.question_over();
            });
        }
        if self.shell[i].area.is_some() {
            self.soon(|state| state.edge_back(edge::Why::Surface));
        }
    }

    /// Whether the person wants less motion: of everything the compositor moves.
    fn motion_said(&mut self, is_reduced: bool) {
        self.reduced_motion = is_reduced;
        // (A spinner that stood still turns again.)
        self.schedule_redraw();
    }

    /// Whether the person can be told which app keeps the screen on, and stop
    /// it: the piece for that runs, has read what it was sent, and is heard.
    /// Not between two of its starts: one that keeps ending is never given up
    /// (shell.rs), and is away longer than it runs. Each change of this is
    /// looked at there and then (`keep_awake_look`), and waits for no frame.
    pub fn awake_is_told(&self) -> bool {
        self.feed.conns.values().any(|c| c.is_heard && c.is_current)
    }

    /// Something goes to the piece: it is waited for from now, if what went
    /// before is read.
    fn feed_sent(&mut self, i: usize) {
        let Some(c) = self.feed.conns.get_mut(&i).filter(|c| c.awake) else { return };
        let is_timed = c.unread_since.is_some();
        if !is_timed || c.has_read_all() {
            c.unread_since = Some(Instant::now());
        }
        if is_timed {
            return;
        }
        let (generation, within) = (c.generation, self.feed.taken_within.unwrap_or(TAKEN_WITHIN));
        let first = Timer::from_duration(if c.is_current { within } else { TAKEN_LOOK });
        if self.handle.insert_source(first, move |_, _, state| state.feed_read_look(i, generation, within)).is_err() {
            (c.unread_since, c.is_current) = (None, false);
            self.keep_awake_look();
        }
    }

    /// Whether the piece has read all it was sent: looked at when it should
    /// have, and from then on until it has.
    fn feed_read_look(&mut self, i: usize, generation: u64, within: Duration) -> TimeoutAction {
        let Some(c) = self.feed.conns.get_mut(&i).filter(|c| c.generation == generation) else { return TimeoutAction::Drop };
        let was = c.is_current;
        let waited = c.unread_since.map_or(Duration::ZERO, |t| t.elapsed());
        let next = if c.has_read_all() {
            (c.unread_since, c.is_current) = (None, true);
            TimeoutAction::Drop
        } else if was && waited < within {
            TimeoutAction::ToDuration(within - waited)
        } else {
            c.is_current = false;
            TimeoutAction::ToDuration(waited.max(TAKEN_LOOK).min(within))
        };
        if c.is_current != was {
            if was {
                tracing::warn!("shell process `{}` has not read its feed for {within:?}: no app keeps the screen on until it has", self.shell[i].name());
            }
            self.keep_awake_look();
        }
        next
    }

    /// The list of what keeps the screen on changed.
    pub fn feed_awake(&mut self) {
        if self.feed.conns.values().any(|c| c.awake) {
            self.feed_update();
        }
    }

    /// The piece's end closed (it stopped, or starts again). The repeat of a
    /// held system key ends with the feed of the piece that took it: a piece
    /// started again is told no repeat of a press it never saw.
    /// What it said last is done still.
    pub fn feed_detach(&mut self, i: usize) {
        let Some(mut c) = self.feed.conns.remove(&i) else { return };
        if let Some(t) = c.watch {
            self.handle.remove(t);
        }
        let mut said = Vec::new();
        for _ in 0..CHUNKS_LEFT {
            match c.is_heard.then(|| c.hear()) {
                Some(Ok(more)) if !more.is_empty() => said.extend(more),
                _ => break,
            }
        }
        close(c.stream);
        if c.keys {
            self.key_repeat_stop();
        }
        self.feed_unheard(i);
        if c.dock {
            self.dock_forget();
        }
        if c.memory {
            self.memory_rests();
        }
        // (The panel went with it, the dock, and what lies beside the desktop's area: a word on
        // those is of no use now.)
        let (mut awake, mut apps, mut restore, mut locks) = (Vec::new(), BTreeSet::new(), Vec::new(), false);
        for s in said {
            match s {
                Said::Awake(s) => awake.push(s),
                Said::Game(s) => self.game_said(s),
                Said::Reader(s) => self.reader_switch_set(s.reader == OnOff::On),
                Said::Level(_) | Said::Launcher(_) | Said::LauncherDrawn(_) | Said::Switcher(_) | Said::Words(_) | Said::Dock(_) | Said::ToDock(_) | Said::AppMenu(_) | Said::Hide(_) | Said::FullScreen(_) | Said::Area(_) | Said::Desktop(_) | Said::Method(_) | Said::Question(_) => {}
                Said::Motion(m) => self.motion_said(m.motion == Motion::Reduced),
                Said::Apps(s) => _ = apps.insert(s),
                Said::Restore(s) => restore.push(s),
                Said::Lock(_) => locks = true,
                // (Its feed goes: an order of its ends with it, closing.rs. The question about the paused
                // apps comes back with the program, paused.rs.)
                Said::End(_) | Said::Leaves(_) | Said::Joins(_) | Said::Memory(_) => {}
            }
        }
        if c.awake {
            self.awake_said(awake);
        }
        self.apps_said(apps);
        self.restore_said(restore);
        if locks {
            self.feed_lock(i);
        }
    }

    /// Whether the piece may have what it asks for: that needs a press of the
    /// person's on that piece, and one press gives one thing. Else a piece that says
    /// it again and again would lock the screen each time it has opened. (No press
    /// goes to the piece for a screen reader's action, which no device made: it does
    /// not count yet.)
    pub fn feed_is_pressed(&mut self, i: usize, what: &str) -> bool {
        let is_pressed = self.shell[i].client.as_ref().is_some_and(|c| self.activation.presses.take(c));
        if !is_pressed {
            // (No louder, as a piece can say it as often as it likes.)
            tracing::debug!("shell process `{}` asks for {what} with no press on it", self.shell[i].name());
        }
        is_pressed
    }

    /// The piece's order to open the launcher's panel (the dock's button): as its key. With a
    /// `view`, that of the panel's own button, which goes to the other one.
    fn feed_launcher_opens(&mut self, i: usize, view: Option<View>) {
        if self.feed_is_pressed(i, "the launcher") {
            match view {
                Some(view) => self.launcher_goes_to(view, InputTime::now()),
                None => self.launcher_key(View::Apps, InputTime::now()),
            }
        }
    }

    /// The piece's order for the keyboard to go to the dock (the row in the list of shortcuts).
    fn feed_to_dock(&mut self, i: usize) {
        if self.feed_is_pressed(i, "the dock") {
            // The panel's row was pressed: the panel goes first, and the keyboard with it.
            self.launcher_close("the keyboard to the dock");
            self.dock_keys_take();
        }
    }

    /// The piece's order to lock.
    fn feed_lock(&mut self, i: usize) {
        if self.feed_is_pressed(i, "the lock") {
            // The lock takes the keyboard, and a key may be in hand here (`feed_is_open`):
            // it goes where it was going, and the lock comes after it. The press is
            // taken now, as that key may be the next one. (Refused, it says so in the log.)
            self.soon(|state| _ = state.lock_order("the shell's menu"));
        }
    }

    /// The piece's end is broken while it runs (it closed its end, or the
    /// compositor cannot wait for it): the feed goes, and the piece lives on
    /// without one, not started again. If it took the system keys, they are
    /// the focused client's again from now, said in one line.
    fn feed_dropped(&mut self, i: usize) {
        let keys = self.feed.conns.get(&i).is_some_and(|c| c.keys);
        self.feed_detach(i);
        if keys {
            tracing::warn!("shell process `{}`: its feed is closed: the system keys go to the focused window again", self.shell[i].name());
        }
    }

    /// Whether piece `i` has a feed open. A feed with the keys whose piece
    /// closed its end is dropped first (`feed_dropped`, in one line), without
    /// waiting for a write to find it: a key is then the focused client's.
    pub fn feed_is_open(&mut self, i: usize) -> bool {
        if self.feed.conns.get(&i).is_some_and(|c| c.keys && hung_up(&c.stream)) {
            self.feed_dropped(i);
        }
        self.feed.conns.contains_key(&i)
    }

    /// Every piece's end closed (the compositor's clean exit).
    pub fn feed_detach_all(&mut self) {
        let ids: Vec<usize> = self.feed.conns.keys().copied().collect();
        for i in ids {
            self.feed_detach(i);
        }
    }

    /// For the control socket: the lines built, the key lines built, and
    /// the pieces with a feed and with the keys.
    pub fn feed_report(&self) -> serde_json::Value {
        let mut pieces: Vec<&str> = self.feed.conns.keys().map(|&i| self.shell[i].name()).collect();
        pieces.sort_unstable();
        let mut keyed: Vec<&str> = self.feed.conns.iter().filter(|(_, c)| c.keys).map(|(&i, _)| self.shell[i].name()).collect();
        keyed.sort_unstable();
        serde_json::json!({"built": self.feed.built, "keys": self.feed.keys, "pieces": pieces, "keyed": keyed, "windows_made": self.dock.made()})
    }

    /// A system key the compositor kept (state.rs, `key_input`): a line to
    /// the piece that took the keys (pieces.rs: one), at once, after the key
    /// lines before it. With none running, it is lost. True when it was
    /// queued for an open feed.
    pub fn feed_key(&mut self, key: SystemKey, repeat: bool) -> bool {
        let line = serde_json::json!({"key": key.name(), "repeat": repeat}).to_string();
        let (is_shut, is_covered) = (self.lock.is_shut(), self.desktop_is_covered());
        self.feed.keys += 1;
        let ids: Vec<usize> = self.feed.conns.iter().filter(|(_, c)| c.keys).map(|(&i, _)| i).collect();
        let (mut queued, mut waits) = (false, false);
        for i in ids {
            let Some(c) = self.feed.conns.get_mut(&i) else { continue };
            if c.queue.push_event(line.clone()) {
                tracing::warn!("shell process `{}`: it does not read its feed: past {EVENTS_MAX} system keys not yet sent, the oldest are dropped", self.shell[i].name());
            }
            // Right after the lock: the piece hears first that it is asked for the levels.
            if is_covered && !c.levels {
                (c.queue.is_state_first, waits) = (true, true);
            } else if c.watch.is_none() {
                self.feed_flush(i);
            }
            queued |= self.feed.conns.contains_key(&i);
        }
        if waits {
            self.feed_update();
        }
        if queued && is_shut && !self.lock.rests() {
            self.lock_program.level_key(key);
        } else if queued && !is_shut && is_covered {
            self.personal_setup_level_key(key);
        }
        queued
    }

    /// How an app is may have changed (apps.rs), or which windows there are (dock.rs).
    pub fn feed_apps(&mut self) {
        self.dock_changed();
        if self.feed.conns.values().any(|c| c.apps || c.app_menus) {
            self.feed_update();
        }
    }

    /// Which apps come back, or are offered, is another list (restore.rs).
    pub fn feed_restore(&mut self) {
        if self.feed.conns.values().any(|c| c.restores) {
            self.feed_update();
        }
    }

    /// What an end waits for has changed, or its order is over (closing.rs).
    pub fn feed_end(&mut self) {
        if self.feed.conns.values().any(|c| c.ends) {
            self.feed_update();
        }
    }

    /// A line to piece `i`: its order of an end was not taken.
    pub fn feed_end_refused(&mut self, i: usize) {
        self.feed_event(i, &serde_json::json!({"end": "refused"}));
    }

    /// A line of its own to piece `i`, beside its state.
    pub fn feed_event(&mut self, i: usize, line: &serde_json::Value) {
        let Some(c) = self.feed.conns.get_mut(&i) else { return };
        c.queue.push_event(line.to_string());
        if c.watch.is_none() {
            self.feed_flush(i);
        }
    }

    /// A line to the piece that may order an end, on what was started at the locked screen, with the order's
    /// number: the piece, and which feed of its. None: there is none.
    pub fn feed_order(&mut self, line: &serde_json::Value) -> Option<(usize, u64)> {
        let (&i, c) = self.feed.conns.iter_mut().find(|(_, c)| c.ends)?;
        c.queue.push_event(line.to_string());
        let (generation, is_free) = (c.generation, c.watch.is_none());
        if is_free {
            self.feed_flush(i);
        }
        Some((i, generation))
    }

    /// Whether the feed `generation` of piece `i` is still there, and its piece's end
    /// of it open.
    pub fn feed_stands(&self, i: usize, generation: u64) -> bool {
        self.feed.conns.get(&i).is_some_and(|c| c.generation == generation && !hung_up(&c.stream))
    }

    /// Whether the screen can be locked may have changed (check.rs).
    pub fn feed_can_lock(&mut self) {
        if self.feed.conns.values().any(|c| c.may_lock) {
            self.feed_update();
        }
    }

    /// The launcher's panel came or went (launcher.rs): the state of the piece
    /// that has it.
    pub fn feed_launcher(&mut self) {
        if self.feed.conns.values().any(|c| c.launcher) {
            self.feed_update();
        }
    }

    /// The choice of an app began, changed or ended (switcher_row.rs).
    pub fn feed_switcher(&mut self) {
        if self.feed.conns.values().any(|c| c.switcher) {
            self.feed_update();
        }
    }

    /// The words to choose from changed (word_list.rs).
    pub fn feed_words(&mut self) {
        if self.feed.conns.values().any(|c| c.words) {
            self.feed_update();
        }
    }

    /// Whether piece `i` is told of the person's windows now.
    pub fn feed_has_dock(&self, i: usize) -> bool {
        self.feed.conns.get(&i).is_some_and(|c| c.dock)
    }

    /// The list of the person's windows is to be made again now (dock.rs, which says when).
    pub fn feed_dock(&mut self) {
        if self.feed.conns.values().any(|c| c.dock) {
            self.feed_update();
        }
    }

    /// The edge of the desktop's area goes in or back, or an ask for it is over
    /// (edge.rs), or the screen is locked or open again, or another desktop is shown: the state of
    /// the piece that asks.
    pub fn feed_area(&mut self) {
        self.question_look();
        self.memory_look();
        if self.feed.conns.values().any(|c| c.area || c.questions || c.keys || c.memory) {
            self.feed_update();
        }
    }

    /// What is paused has changed, or is about to end (paused.rs).
    pub fn feed_memory(&mut self) {
        if self.feed.conns.values().any(|c| c.memory) {
            self.feed_update();
        }
    }

    /// The computer woke, or its sleep was called off.
    pub fn feed_woke(&mut self) {
        self.feed.wakes += 1;
        if self.feed.conns.values().any(|c| c.area) {
            self.feed_update();
        }
    }

    /// The launcher's key found no panel ready: a line to that piece, at once
    /// and in order, as a key's.
    pub fn feed_launcher_wanted(&mut self) {
        let line = serde_json::json!({"launcher": "wanted"}).to_string();
        let ids: Vec<usize> = self.feed.conns.iter().filter(|(_, c)| c.launcher).map(|(&i, _)| i).collect();
        for i in ids {
            let Some(c) = self.feed.conns.get_mut(&i) else { continue };
            if c.queue.push_event(line.clone()) {
                tracing::warn!("shell process `{}`: it does not read its feed: past {EVENTS_MAX} lines not yet sent, the oldest are dropped", self.shell[i].name());
            }
            if c.watch.is_none() {
                self.feed_flush(i);
            }
        }
    }

    /// Caps Lock as the keyboard holds it now: a state line, to the pieces
    /// with the keys, when it changed.
    pub fn feed_caps_lock(&mut self, on: bool) {
        if self.feed.caps_lock != on && !self.keys_are_taken() {
            self.feed.caps_lock = on;
            if self.feed.conns.values().any(|c| c.keys) {
                self.feed_update();
            }
        }
    }

    /// The keyboard went to `focused`: the mapped window it belongs to (a
    /// popup's or a subsurface's own) becomes the focus; a surface found to
    /// be a layer surface (the shell's own, or its popup) leaves it, if it is
    /// still a mapped window, and so does nobody while an app opens
    /// (opening.rs); anything else (none, a window not mapped, a
    /// popup whose root is not found, a surface of no known role) is no
    /// focus. A window that takes the focus when it maps is in the space by
    /// then (state.rs, `map_if_ready`: mapped, then focused, then
    /// `feed_sync`).
    pub fn feed_focus(&mut self, focused: Option<&WlSurface>) {
        let now = match focused.map(|s| self.feed_owner(s)) {
            Some(Owner::Window(w)) => Some(w),
            Some(Owner::Layer) => self.feed.focus.clone().filter(|f| self.feed_is_mapped(f)),
            None if self.is_opening() => self.feed.focus.clone().filter(|f| self.feed_is_mapped(f)),
            Some(Owner::Unknown) | None => None,
        };
        if now != self.feed.focus {
            self.feed.focus = now;
            self.feed_update();
        }
    }

    /// The focus again from the keyboard's (a window mapped again keeps the
    /// keyboard it had, and no `focus_changed` says so).
    pub fn feed_sync(&mut self) {
        let focused = self.seat.get_keyboard().and_then(|k| k.current_focus());
        self.feed_focus(focused.as_ref());
    }

    /// A window was unmapped or went: if it had the focus, none has it now
    /// (until the keyboard goes elsewhere).
    pub fn feed_gone(&mut self, surface: &WlSurface) {
        self.app_menu_window_gone(surface);
        if self.feed.focus.as_ref() == Some(surface) {
            self.feed.focus = None;
            self.feed_update();
        }
    }

    /// The windows that ask for attention may be others than before: a line
    /// only if the apps are.
    pub fn feed_attention(&mut self) {
        let apps = self.asking();
        if apps != self.feed.attention {
            self.feed.attention = apps;
            self.feed_update();
        }
    }

    /// The apps whose windows ask for attention, on any desktop.
    fn asking(&self) -> Vec<String> {
        let mut asking: Vec<_> = self
            .windows()
            .filter_map(|w| Some((w.user_data().get::<RefCell<WinData>>().filter(|d| d.borrow().attention)?.borrow().id, w)))
            .collect();
        asking.sort_by_key(|(id, _)| *id);
        let mut apps: Vec<String> = Vec::new();
        for (_, w) in asking {
            let Some(app) = w.toplevel().and_then(|t| self.app_told(t.wl_surface())) else { continue };
            if apps.len() < ATTENTION_MAX && !apps.contains(&app) {
                apps.push(app);
            }
        }
        apps
    }

    /// A window's title or app id changed: a line only if it has the focus,
    /// asks for attention under another app id, or says something else of the
    /// apps (apps.rs), which one in a sandbox never does. Whether it does is seen
    /// as the line is worked out, once however many changes come, and not for
    /// each. The dock has the title of every window, by its own clock (dock.rs).
    pub fn feed_changed(&mut self, surface: &WlSurface) {
        let asks = |w: Window| w.user_data().get::<RefCell<WinData>>().is_some_and(|d| d.borrow().attention);
        let is_front = self.feed.focus.as_ref() == Some(surface);
        let is_shown_so = is_front || !self.feed.attention.is_empty() && self.window_for_surface(surface).is_some_and(asks);
        self.dock_changed();
        let is_of_apps = !is_shown_so && surface.client().is_some_and(|c| crate::clients::app_of(&c).is_none()) && self.feed.conns.values().any(|c| c.apps);
        if is_shown_so || is_of_apps {
            self.feed_titled(usize::from(!is_front));
        }
    }

    /// A line for a changed title, by the dock's rule (dock.rs): at once, and after that
    /// `LIST_EVERY` at most, however often titles change. The last one is told when its time comes.
    /// The window in front has a clock of its own, so that no other window's title holds its back.
    fn feed_titled(&mut self, clock: usize) {
        if self.feed.titled[clock].due.is_some() {
            return;
        }
        let now = Instant::now();
        if let Some(next) = self.feed.titled[clock].at.map(|t| t + LIST_EVERY).filter(|t| *t > now) {
            let timer = self.handle.insert_source(Timer::from_deadline(next), move |_, _, state| {
                state.feed.titled[clock].due = None;
                state.feed_titled(clock);
                TimeoutAction::Drop
            });
            // (Without a timer it is told at once.)
            if let Ok(token) = timer {
                self.feed.titled[clock].due = Some(token);
                return;
            }
        }
        self.feed.titled[clock].at = Some(now);
        if clock == PARTS {
            // (The part's launch ends, and the list is told.)
            self.apps_look();
        } else {
            self.feed_update();
        }
    }

    /// A window is shown as another app than it was (parts.rs): by the titles' rule, at once and
    /// after that `LIST_EVERY` at most, whatever an app does with its name.
    pub fn parts_changed(&mut self) {
        self.feed_titled(PARTS);
    }

    /// Whether it is the one window of its program that is above no other: the main one, whatever
    /// dialogs and palettes it has. `client`: the program, as the piece is told of it, so an app's
    /// running instance with all its processes, or a process with all its connections.
    fn is_only_main(&self, window: &Window, client: &serde_json::Value) -> bool {
        let is_its = |w: &&Window| w.toplevel().is_some_and(|t| crate::app_menus::client_told(t.wl_surface()) == *client);
        let mut main = self.windows().filter(|w| crate::dialogs::parent_of(w).is_none()).filter(is_its);
        main.next() == Some(window) && main.next().is_none()
    }

    /// Where the menus of this window are is another place, or none (app_menus.rs). By the titles' rule: at
    /// once, and after that `LIST_EVERY` at most, whatever an app says, since each change has the menus looked up
    /// and read again.
    pub fn feed_menus_changed(&mut self, surface: &WlSurface) {
        if self.feed.focus.as_ref() == Some(surface) {
            // An address that is taken back is told at once: what was read there must not stay. (One that
            // follows it waits by the clock all the same, so no more lines come of it.)
            if crate::app_menus::menus_of(surface).is_none() {
                self.feed_update();
            } else {
                self.feed_titled(0);
            }
        }
    }

    /// What `s` belongs to: a mapped toplevel (itself, its subsurface's
    /// root, or its popup's), a layer surface of the output, or neither.
    pub fn feed_owner(&self, s: &WlSurface) -> Owner {
        // A dead surface (a popup or subsurface gone) belongs to nothing.
        if !s.is_alive() {
            return Owner::Unknown;
        }
        let mut root = s.clone();
        while let Some(p) = get_parent(&root) {
            root = p;
        }
        if let Some(popup) = self.popups.find_popup(&root) {
            let Ok(r) = smithay::desktop::find_popup_root_surface(&popup) else { return Owner::Unknown };
            root = r;
            while let Some(p) = get_parent(&root) {
                root = p;
            }
        }
        if self.feed_is_mapped(&root) {
            Owner::Window(root)
        } else if layer_map_for_output(&self.screens[self.surface_screen(&root)].output).layer_for_surface(&root, WindowSurfaceType::TOPLEVEL).is_some() {
            Owner::Layer
        } else {
            Owner::Unknown
        }
    }

    /// The window that has the focus, as the pieces are told.
    pub fn feed_focused(&self) -> Option<&WlSurface> {
        self.feed.focus.as_ref().filter(|s| self.feed_is_mapped(s))
    }

    fn feed_is_mapped(&self, s: &WlSurface) -> bool {
        s.is_alive() && self.windows().any(|w| w.toplevel().is_some_and(|t| t.wl_surface() == s))
    }

    /// The state may have changed: sent once however many changes come
    /// before it, from the loop's idle, or at the end of `SPACING` after the
    /// last line.
    pub fn feed_update(&mut self) {
        if self.feed.conns.is_empty() || self.feed.dirty {
            return;
        }
        self.feed.dirty = true;
        let wait = self.feed.last_sent.map_or(Duration::ZERO, |t| SPACING.saturating_sub(t.elapsed()));
        let timed = !wait.is_zero()
            && self
                .handle
                .insert_source(Timer::from_duration(wait), |_, _, state| {
                    state.feed_send();
                    TimeoutAction::Drop
                })
                .is_ok();
        if !timed {
            self.soon(|state| state.feed_send());
        }
    }

    /// Offered to every piece, which is sent it if it is not what it was
    /// last given; an end already waiting to be writable is not written to.
    fn feed_send(&mut self) {
        self.feed.dirty = false;
        if self.feed.conns.is_empty() {
            return;
        }
        // What the windows say may be another since.
        self.feed.attention = self.asking();
        let kinds: HashSet<Kind> = self.feed.conns.values().map(Conn::kind).collect();
        if kinds.iter().any(|k| k.apps) {
            self.launches_look();
        }
        if kinds.iter().any(|k| k.dock) {
            self.dock_look();
        }
        let lines: HashMap<Kind, String> = kinds.into_iter().map(|k| (k, self.feed_line(k))).collect();
        self.feed.built += 1;
        self.feed.last_sent = Some(Instant::now());
        let ids: Vec<usize> = self.feed.conns.keys().copied().collect();
        let is_covered = self.desktop_is_covered();
        for i in ids {
            let Some(c) = self.feed.conns.get_mut(&i) else { continue };
            let Some(line) = lines.get(&c.kind()) else { continue };
            c.levels = is_covered;
            c.queue.offer(line);
            if c.watch.is_none() {
                self.feed_flush(i);
            }
        }
    }

    /// The state line of a piece of that kind.
    fn feed_line(&self, kind: Kind) -> String {
        let Kind { keys, awake, launcher, restores, app_menus, may_lock, area, apps, ends, switcher, words, dock, questions, memory } = kind;
        let mut v = match self.feed_focused() {
            Some(s) => serde_json::json!({"focus": {"app_id": self.app_told(s).unwrap_or_default(), "title": claims(s).1}}),
            None => serde_json::json!({"focus": null}),
        };
        if apps {
            let told = self.apps_told();
            (v["apps"], v["programs"]) = (told.apps, told.programs);
            match told.focus {
                Some(Which::App(id)) => v["focus"]["id"] = id.into(),
                Some(Which::Program(n)) => v["focus"]["program"] = n.into(),
                None => {}
            }
        }
        if app_menus && let Some(s) = self.feed_focused() {
            let (window, client) = (self.window_for_surface(s), crate::app_menus::client_told(s));
            v["focus"]["window"] = window.as_ref().map(win_id).into();
            // A declared menu's shortcuts are gray with a dialog in front, and where no layout gives the key.
            if window.as_ref().is_some_and(|w| self.takes_no_chord(w)) {
                v["focus"]["isDialog"] = true.into();
            }
            if !self.layouts.has().lacks.is_empty() {
                v["focus"]["noKeys"] = serde_json::json!(self.layouts.has().lacks);
            }
            // The bar's key opens the app's menu over a full screen window (full_screen_bar.rs).
            if window.as_ref().is_some_and(|w| self.is_under_the_bar(w)) {
                v["focus"]["isFullScreen"] = true.into();
            }
            v["focus"]["isOnly"] = window.is_some_and(|w| self.is_only_main(&w, &client)).into();
            v["focus"]["client"] = client;
            if let Some(menus) = crate::app_menus::menus_of(s) {
                v["focus"]["menus"] = serde_json::json!({"service": menus.service, "path": menus.path});
            }
        }
        if !self.feed.attention.is_empty() {
            v["attention"] = self.feed.attention.iter().map(|a| serde_json::json!({"app_id": a})).collect();
        }
        if keys {
            v["capsLock"] = self.feed.caps_lock.into();
        }
        if keys && self.reader_switch.is_enabled() {
            v["reader"] = self.reader_switch.is_on().into();
        }
        if keys && self.desktop_is_covered() {
            v["levels"] = true.into();
        }
        if keys && self.is_behind() {
            v["behind"] = true.into();
        }
        if awake {
            v["awake"] = self.awake.list();
            if let Some(until) = self.awake.until() {
                v["awakeUntil"] = until.into();
            }
            if let Some(told) = self.game.told() {
                v["game"] = told;
            }
        }
        if launcher {
            let (now, openings, view, views) = self.launcher.told();
            (v["launcher"], v["launcherOpenings"], v["launcherOnPress"]) = (now.into(), openings.into(), true.into());
            (v["launcherView"], v["launcherViews"]) = (serde_json::json!(view), views.into());
        }
        if switcher {
            v["switcher"] = self.switcher_row.told();
        }
        // What the person is typing: this piece's alone.
        if words {
            v["words"] = self.typing_offers().map_or(serde_json::Value::Null, |_| self.word_list.told());
        }
        // What the person's windows are called stays behind the lock.
        if dock && !self.lock.is_shut() && let Some(windows) = self.dock.told() {
            v["windows"] = windows;
        }
        if dock && !self.lock.is_shut() && let Some(times) = self.dock_keys.told() {
            v["dockKeys"] = times.into();
        }
        if restores {
            v["restore"] = self.restore_told();
        }
        if may_lock {
            v["canLock"] = self.can_lock().into();
        }
        if ends {
            v["canEnd"] = true.into();
        }
        if ends && let Some(closing) = &self.closing {
            v["ending"] = serde_json::json!({"left": closing.left});
        }
        if area {
            v["area"] = self.edge.told();
            // What lies beside the area shows nothing of the person's behind a lock.
            v["locked"] = self.desktop_is_covered().into();
            v["wakes"] = self.feed.wakes.into();
            v["desktops"] = self.desktops_told();
            if let Some(typing) = &self.typing.told {
                v["typing"] = typing.clone();
            }
        }
        if questions {
            v["question"] = self.question_told();
        }
        if memory && let Some(told) = self.memory_told() {
            v["memory"] = told;
        }
        v.to_string()
    }

    /// Writes what the piece's socket takes now; when it is full, waits for
    /// it to take more, from one watch that stays until it has all; drops
    /// the piece's end on an error.
    fn feed_flush(&mut self, i: usize) {
        self.feed_sent(i);
        let Some(c) = self.feed.conns.get_mut(&i) else { return };
        match c.queue.flush(&mut Sender(&c.stream)) {
            Ok(true) => {}
            Ok(false) => {
                if c.watch.is_none() {
                    self.feed_watch(i);
                }
            }
            // Its end is closed: the piece went, or closed it.
            Err(_) => self.feed_dropped(i),
        }
    }

    fn feed_watch(&mut self, i: usize) {
        let Some(c) = self.feed.conns.get(&i) else { return };
        let generation = c.generation;
        // The check's fault (headless test input only): the watch cannot be set.
        let clone = match self.test_fault.as_deref() {
            Some("feed-watch") => Err(std::io::Error::other("test fault")),
            _ => c.stream.try_clone(),
        };
        let t = clone.map_err(|e| e.to_string()).and_then(|fd| {
            self.handle
                .insert_source(Generic::new(fd, Interest::WRITE, Mode::Level), move |ready, _, state: &mut Comp| {
                    let Some(c) = state.feed.conns.get_mut(&i).filter(|c| c.generation == generation) else { return Ok(PostAction::Remove) };
                    match on_writable(&mut c.queue, &c.stream, ready.error) {
                        Wake::Keep => Ok(PostAction::Continue),
                        Wake::Done => {
                            c.watch = None;
                            Ok(PostAction::Remove)
                        }
                        Wake::Drop => {
                            // This source ends itself: the connection goes without removing it.
                            c.watch = None;
                            state.feed_dropped(i);
                            Ok(PostAction::Remove)
                        }
                    }
                })
                .map_err(|e| e.to_string())
        });
        match t {
            Ok(t) => {
                if let Some(c) = self.feed.conns.get_mut(&i) {
                    c.watch = Some(t);
                }
            }
            Err(e) => {
                tracing::warn!("shell process `{}`: its feed of the focused window is closed: it cannot wait for the piece to read ({e})", self.shell[i].name());
                self.feed_dropped(i);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lines as they come in pieces of `n` bytes: the ids said, and how it ended.
    fn heard(bytes: &[u8], n: usize) -> (usize, Result<(), &'static str>) {
        let (mut rest, mut said) = (Vec::new(), 0);
        for chunk in bytes.chunks(n) {
            match hear::<Said>(&mut rest, chunk) {
                Ok(s) => said += s.len(),
                Err(why) => return (said, Err(why)),
            }
            assert!(rest.len() <= HEARD_MAX);
        }
        (said, Ok(()))
    }

    #[test]
    fn a_piece_is_heard_line_by_line_until_a_bad_one() {
        // T868.
        let stop = br#"{"awake":"stop","id":"org.a.A"}"#;
        let line = [&stop[..], b"\n"].concat();
        for n in [1, 7, line.len(), CHUNK] {
            assert_eq!(heard(&line.repeat(3), n), (3, Ok(())), "{n}");
            // Not whole yet: nothing said, nothing wrong.
            assert_eq!(heard(stop, n), (0, Ok(())), "{n}");
            // What came before the bad line is done, unless it came with it; what comes after is not.
            let before = usize::from(line.len() % n == 0);
            assert_eq!(heard(&[&line[..], b"x\n", &line[..]].concat(), n), (before, Err("a line that is not known")), "{n}");
            assert_eq!(heard(b"\n", n), (0, Err("a line that is not known")), "{n}");
            assert_eq!(heard(b"\xff\n", n), (0, Err("a line that is not known")), "{n}");
        }
        // A word on the apps (apps.rs).
        assert_eq!(heard(b"{\"apps\":\"ask\"}\n{\"apps\":\"end\",\"program\":3}\n", CHUNK), (2, Ok(())));
        assert_eq!(heard(b"{\"apps\":\"end\"}\n", CHUNK), (0, Err("a line that is not known")));
        // The launcher's word, and nothing like it.
        assert_eq!(heard(b"{\"launcher\":\"open\",\"opening\":3}\n{\"launcher\":\"open\"}\n", CHUNK), (2, Ok(())));
        assert_eq!(heard(b"{\"launcher\":\"open\",\"view\":\"shortcuts\"}\n{\"launcher\":\"open\",\"view\":\"apps\"}\n", CHUNK), (2, Ok(())));
        assert_eq!(heard(b"{\"launcher\":\"drawn\",\"n\":4}\n", CHUNK), (1, Ok(())));
        for bad in [
            &br#"{"launcher":"close"}"#[..],
            br#"{"launcher":"close","opening":3}"#,
            br#"{"launcher":true,"opening":3}"#,
            br#"{"launcher":"open","opening":-3}"#,
            br#"{"launcher":"open","opening":3,"id":"org.a.A"}"#,
            br#"{"launcher":"open","view":"all"}"#,
            br#"{"launcher":"drawn"}"#,
            br#"{"launcher":"open","n":4}"#,
        ] {
            assert_eq!(heard(&[bad, b"\n"].concat(), CHUNK), (0, Err(NOT_KNOWN)));
        }
        // The order to lock.
        assert_eq!(heard(b"{\"lock\":\"now\"}\n", CHUNK), (1, Ok(())));
        for bad in [&br#"{"lock":"open"}"#[..], br#"{"lock":true}"#, br#"{"lock":"now","unlock":"now"}"#, br#"{"unlock":"now"}"#] {
            assert_eq!(heard(&[bad, b"\n"].concat(), CHUNK), (0, Err(NOT_KNOWN)));
        }
        // How a level stands.
        assert_eq!(heard(b"{\"level\":\"volume\",\"at\":10000,\"muted\":true}\n{\"level\":\"keyboard\",\"at\":0,\"muted\":false}\n", CHUNK), (2, Ok(())));
        for bad in [
            &br#"{"level":"volume","at":10001,"muted":false}"#[..],
            br#"{"level":"volume","at":-1,"muted":false}"#,
            br#"{"level":"volume","at":0.5,"muted":false}"#,
            br#"{"level":"volume","at":1}"#,
            br#"{"level":"microphone","at":1,"muted":false}"#,
            br#"{"level":"volume","at":1,"muted":false,"app":"org.a.A"}"#,
        ] {
            assert_eq!(heard(&[bad, b"\n"].concat(), CHUNK), (0, Err(NOT_KNOWN)));
        }
        // The desktop's area, and motion.
        assert_eq!(heard(b"{\"area\":\"in\",\"end\":392}\n{\"area\":\"back\"}\n{\"motion\":\"reduced\"}\n{\"motion\":\"full\"}\n", CHUNK), (4, Ok(())));
        for bad in [&br#"{"area":"in"}"#[..], br#"{"area":"in","end":0}"#, br#"{"motion":"none"}"#, br#"{"motion":true}"#, br#"{"motion":"full","area":"back"}"#] {
            assert_eq!(heard(&[bad, b"\n"].concat(), CHUNK), (0, Err(NOT_KNOWN)));
        }
        // The dock's words.
        assert_eq!(heard(b"{\"bring\":3}\n{\"move\":3}\n", CHUNK), (2, Ok(())));
        assert_eq!(heard(b"{\"dock\":\"look\"}\n", CHUNK), (1, Ok(())));
        assert_eq!(heard(b"{\"starts\":3}\n{\"unopened\":3}\n", CHUNK), (2, Ok(())));
        for bad in [&br#"{"bring":-3}"#[..], br#"{"bring":"3"}"#, br#"{"bring":3,"move":3}"#, br#"{"move":-3}"#, br#"{"close":3}"#, br#"{"dock":"stay"}"#, br#"{"starts":-1}"#, br#"{"unopened":"3"}"#, br#"{"starts":3,"unopened":3}"#, br#"{"dock":"look","bring":3}"#] {
            assert_eq!(heard(&[bad, b"\n"].concat(), CHUNK), (0, Err(NOT_KNOWN)));
        }
        // The longest line, and one byte more, with and without its end.
        let long = |len: usize| [&stop[..], &vec![b' '; len - stop.len()]].concat();
        for n in [1, 100, CHUNK] {
            assert_eq!(heard(&[&long(HEARD_MAX)[..], b"\n"].concat(), n), (1, Ok(())), "{n}");
            assert_eq!(heard(&[&long(HEARD_MAX + 1)[..], b"\n"].concat(), n), (0, Err("a line that is too long")), "{n}");
            assert_eq!(heard(&long(HEARD_MAX + 1), n), (0, Err("a line that is too long")), "{n}");
        }
    }

    #[test]
    fn only_the_piece_that_may_say_a_word_is_heard_on_it() {
        // T1516, T1731, T2390, T2219, and T1922.
        let level = b"{\"level\":\"volume\",\"at\":5,\"muted\":false}\n";
        for (may_lock, area, dock, keys, words) in [(true, true, true, true, true), (false, true, true, true, true), (true, false, true, true, true), (true, true, false, true, true), (true, true, true, false, true), (true, true, true, true, false)] {
            for (line, is_its) in [(&b"{\"lock\":\"now\"}\n"[..], may_lock), (b"{\"area\":\"back\"}\n", area), (b"{\"motion\":\"full\"}\n", area), (b"{\"bring\":3}\n", dock), (b"{\"move\":3}\n", dock), (b"{\"dock\":\"look\"}\n", dock), (level, keys), (b"{\"words\":\"choose\",\"n\":3,\"at\":1}\n", words)] {
                let (stream, theirs) = pair(true).unwrap();
                UnixStream::from(theirs).write_all(&[b"{\"apps\":\"ask\"}\n", line].concat()).unwrap();
                let queue = Queue::new(String::new());
                let mut c = Conn { stream, queue, watch: None, generation: 0, keys, awake: true, apps: true, restores: true, app_menus: true, may_lock, ends: true, launcher: true, switcher: true, words, dock, area, questions: true, memory: true, is_heard: true, heard: Vec::new(), is_current: false, unread_since: None, levels: false };
                assert_eq!(c.hear().map(|said| said.len()), if is_its { Ok(2) } else { Err(NOT_KNOWN) });
            }
        }
    }

    #[test]
    fn only_a_piece_that_is_heard_can_write() {
        // T868.
        let (ours, theirs) = pair(false).unwrap();
        let mut theirs = UnixStream::from(theirs);
        assert_eq!(theirs.write(b"x").unwrap_err().kind(), ErrorKind::BrokenPipe);
        assert!(!hung_up(&ours));
        let (mut ours, theirs) = pair(true).unwrap();
        let mut theirs = UnixStream::from(theirs);
        let mut b = [0; 8];
        assert_eq!(ours.read(&mut b).unwrap_err().kind(), ErrorKind::WouldBlock);
        theirs.write_all(b"ab").unwrap();
        assert_eq!(ours.read(&mut b).unwrap(), 2);
        // It says no more, and still reads: no hang-up.
        theirs.shutdown(Shutdown::Write).unwrap();
        assert_eq!(ours.read(&mut b).unwrap(), 0);
        assert!(!hung_up(&ours));
        ours.write_all(b"c").unwrap();
        assert_eq!(theirs.read(&mut b).unwrap(), 1);
        // (Its close is a hang-up at the wake it brings: `woken`.)
        fill(&ours);
        drop(theirs);
        assert!(woken(&ours, 5000) && hung_up(&ours));
        // Not heard any more, it cannot write.
        let (ours, theirs) = pair(true).unwrap();
        ours.shutdown(Shutdown::Read).unwrap();
        assert_eq!(UnixStream::from(theirs).write(b"x").unwrap_err().kind(), ErrorKind::BrokenPipe);
    }

    #[test]
    fn what_a_piece_has_not_read_is_known() {
        // T868.
        let (mut ours, theirs) = pair(true).unwrap();
        let mut theirs = UnixStream::from(theirs);
        let mut b = [0; 2];
        assert!(!is_unread(&ours));
        ours.write_all(b"abc").unwrap();
        ours.write_all(b"d").unwrap();
        for left in [true, false] {
            assert!(is_unread(&ours));
            assert_eq!(theirs.read(&mut b).unwrap(), 2);
            assert_eq!(is_unread(&ours), left);
        }
        // What it says itself is no part of it.
        theirs.write_all(b"x").unwrap();
        assert!(!is_unread(&ours));
    }

    #[test]
    fn titles_are_cut_at_a_character() {
        assert_eq!(clean("abc", 2), "ab");
        assert_eq!(clean("été", 2), "ét");
        assert_eq!(clean("ab", 5), "ab");
    }

    #[test]
    fn controls_separators_and_bidi_controls_are_taken_out_before_the_cut() {
        assert_eq!(clean("a\u{1}b\u{1b}[31mc\u{7f}d\u{85}e\u{2028}f\u{2029}g", 64), "ab[31mcdefg");
        for c in ['\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}'] {
            assert_eq!(clean(&format!("x{c}y"), 64), "xy", "{:x}", c as u32);
        }
        // An override at the start of a long title is not left unclosed by the cut.
        let long = format!("\u{202e}{}\u{202c}", "a".repeat(600));
        assert_eq!(clean(&long, 512), "a".repeat(512));
        // Letters of every script stay.
        assert_eq!(clean("Café – 東京 – עברית", 64), "Café – 東京 – עברית");
    }

    /// Our end filled to the last byte with raw bytes: the socket is full.
    fn fill(ours: &UnixStream) {
        let big = vec![b'a'; 1 << 16];
        while let Ok(n) = Sender(ours).write(&big) {
            assert!(n > 0);
        }
    }

    /// Waits, at most `ms`, for what wakes the loop's writable watch (the
    /// socket writable, or the piece's end closed): true if it came.
    ///
    /// A close is a hang-up only once no process holds a copy of the
    /// piece's end. The tests of this binary run in parallel and two of them
    /// fork it (`a_closed_end_is_an_error_never_a_signal`, and shell.rs's
    /// `a_socket_end_on_0_to_2_is_moved_above_them`): their child holds a
    /// copy of every descriptor until it exits. So a test asks for the
    /// hang-up as the loop does, at the wake it brings, never at once after
    /// the close (T446: about 4% of closes were not a hang-up at once with a
    /// thread forking beside them; every one was by the wake).
    fn woken(ours: &UnixStream, ms: i32) -> bool {
        let mut p = libc::pollfd { fd: ours.as_raw_fd(), events: libc::POLLOUT, revents: 0 };
        // SAFETY: one valid pollfd.
        unsafe { libc::poll(&mut p, 1, ms) > 0 }
    }

    #[test]
    fn a_hang_up_drops_the_end_even_with_nothing_to_write() {
        let (ours, theirs) = pair(false).unwrap();
        fill(&ours);
        // A was sent, B blocked, then A again: nothing waits.
        let mut q = Queue { out: Vec::new(), pending: None, started: "A".into(), events: VecDeque::new(), is_state_first: false, dropping: false };
        q.offer("B");
        assert_eq!(on_writable(&mut q, &ours, false), Wake::Keep);
        q.offer("A");
        assert!(q.pending.is_none() && q.out.is_empty());
        assert!(!hung_up(&ours), "not hung up while the piece holds its end");
        drop(theirs);
        assert!(woken(&ours, 5000), "the close wakes the watch");
        assert_eq!(on_writable(&mut q, &ours, false), Wake::Drop);
        // And what the loop reports as an error drops it too.
        let (ours, _theirs) = pair(false).unwrap();
        let mut q = Queue { out: Vec::new(), pending: None, started: "A".into(), events: VecDeque::new(), is_state_first: false, dropping: false };
        assert_eq!(on_writable(&mut q, &ours, true), Wake::Drop);
    }

    /// What a fork that has not exited yet does (T446), made sure of: a
    /// copy of the piece's end is not a hang-up and wakes nothing while the
    /// socket is full; its close is, and the end is dropped at that wake.
    #[test]
    fn a_copy_of_the_pieces_end_holds_the_hang_up_until_it_closes() {
        let (ours, theirs) = pair(false).unwrap();
        fill(&ours);
        let copy = theirs.try_clone().unwrap();
        drop(theirs);
        assert!(!hung_up(&ours), "a copy is open: not a hang-up");
        assert!(!woken(&ours, 0), "a full socket with its reader's end open wakes nothing");
        drop(copy);
        assert!(woken(&ours, 5000), "the last close wakes the watch");
        let mut q = Queue { out: Vec::new(), pending: None, started: "A".into(), events: VecDeque::new(), is_state_first: false, dropping: false };
        assert_eq!(on_writable(&mut q, &ours, false), Wake::Drop);
    }

    #[test]
    fn a_closed_end_reads_end_of_file_at_once_with_a_clone_left() {
        let (ours, theirs) = pair(false).unwrap();
        let _clone = ours.try_clone().unwrap();
        close(ours);
        let mut theirs = UnixStream::from(theirs);
        theirs.set_nonblocking(true).unwrap();
        let mut b = [0u8; 8];
        assert_eq!(std::io::Read::read(&mut theirs, &mut b).map_err(|e| e.kind()), Ok(0));
    }

    #[test]
    fn a_closed_end_is_an_error_never_a_signal() {
        let (ours, theirs) = pair(false).unwrap();
        drop(theirs);
        // Full if a copy of the piece's end is still open somewhere, so that
        // `woken` waits for its close; nothing is sent if there is none.
        fill(&ours);
        // SAFETY: the child calls only signal, poll, send and _exit.
        let pid = unsafe { libc::fork() };
        assert!(pid >= 0, "no fork: {}", std::io::Error::last_os_error());
        if pid == 0 {
            unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
            // The hang-up first, as the loop would see it (`woken`): another
            // test's fork may still hold a copy of the piece's end.
            woken(&ours, 5000);
            let r = Sender(&ours).write(b"x\n");
            unsafe { libc::_exit(if r.is_err() { 0 } else { 1 }) }
        }
        let mut status = 0;
        // SAFETY: our own child.
        let waited = unsafe { libc::waitpid(pid, &mut status, 0) };
        assert_eq!(waited, pid, "not waited for: {}", std::io::Error::last_os_error());
        assert!(libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0, "the child: {status:#x} (signal {})", libc::WTERMSIG(status));
    }

    /// A writer that takes, at each call, what its script says (0: full),
    /// then everything.
    struct Script {
        takes: Vec<usize>,
        got: Vec<u8>,
    }

    impl Write for Script {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            let n = if self.takes.is_empty() { b.len() } else { self.takes.remove(0).min(b.len()) };
            if n == 0 {
                return Err(ErrorKind::WouldBlock.into());
            }
            self.got.extend_from_slice(&b[..n]);
            Ok(n)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn lines(w: &Script) -> Vec<String> {
        String::from_utf8_lossy(&w.got).lines().map(str::to_string).collect()
    }

    #[test]
    fn the_state_at_the_start_is_not_sent_again_unchanged() {
        let mut q = Queue::new("S".into());
        let mut w = Script { takes: vec![], got: vec![] };
        assert!(q.flush(&mut w).unwrap());
        q.offer("S");
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w), ["{\"feed\":1}", "S"]);
    }

    #[test]
    fn a_state_not_started_is_replaced_by_the_latest() {
        let mut q = Queue::new("S".into());
        let mut w = Script { takes: vec![usize::MAX, usize::MAX, 0], got: vec![] };
        q.flush(&mut w).unwrap();
        q.offer("A");
        // Full before a byte of A went.
        assert!(!q.flush(&mut w).unwrap());
        q.offer("B");
        q.offer("C");
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w), ["{\"feed\":1}", "S", "C"]);
    }

    #[test]
    fn the_same_state_is_never_read_twice_in_a_row() {
        let mut q = Queue::new("S".into());
        let mut w = Script { takes: vec![usize::MAX, usize::MAX, 2, 0], got: vec![] };
        q.flush(&mut w).unwrap();
        q.offer("AAAA");
        // Two bytes of A went, then full.
        assert!(!q.flush(&mut w).unwrap());
        q.offer("B");
        q.offer("AAAA");
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w), ["{\"feed\":1}", "S", "AAAA"]);
        // And back to the state before is a line.
        q.offer("S");
        q.flush(&mut w).unwrap();
        assert_eq!(lines(&w).last().map(String::as_str), Some("S"));
    }

    #[test]
    fn the_version_line_goes_whole_before_any_state() {
        let mut q = Queue::new("S".into());
        let mut w = Script { takes: vec![3, 0], got: vec![] };
        assert!(!q.flush(&mut w).unwrap());
        q.offer("T");
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w), ["{\"feed\":1}", "T"]);
    }

    #[test]
    fn key_lines_all_go_in_order_before_the_state() {
        // T555: two presses are two steps; the state is still only the latest.
        let mut q = Queue::new("S".into());
        let mut w = Script { takes: vec![usize::MAX, usize::MAX, 0], got: vec![] };
        q.flush(&mut w).unwrap();
        q.offer("A");
        assert!(!q.flush(&mut w).unwrap());
        assert!(!q.push_event("k1".into()));
        assert!(!q.push_event("k2".into()));
        q.offer("B");
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w), ["{\"feed\":1}", "S", "k1", "k2", "B"]);
        // A key line is not a state: the state after it is not sent again.
        q.push_event("k3".into());
        q.offer("B");
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w)[5..], ["k3"]);
    }

    #[test]
    fn a_key_line_can_wait_for_the_state_that_goes_first() {
        let mut q = Queue::new("S".into());
        let mut w = Script { takes: vec![usize::MAX, usize::MAX, 0], got: vec![] };
        q.flush(&mut w).unwrap();
        // The socket is full as the state comes, and that state still goes first.
        q.push_event("k1".into());
        q.is_state_first = true;
        assert!(q.flush(&mut w).unwrap(), "there is nothing to write yet");
        q.offer("A");
        assert!(!q.flush(&mut w).unwrap());
        q.push_event("k2".into());
        q.offer("B");
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w)[2..], ["B", "k1", "k2"]);
        // That is for one state, also where it is the one before again.
        q.push_event("k3".into());
        q.is_state_first = true;
        q.offer("B");
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w)[5..], ["k3"]);
    }

    #[test]
    fn a_key_line_started_goes_whole_and_one_not_started_waits() {
        let mut q = Queue::new("S".into());
        let mut w = Script { takes: vec![usize::MAX, usize::MAX, 2, 0, 0], got: vec![] };
        q.flush(&mut w).unwrap();
        q.push_event("k1k1".into());
        q.push_event("k2".into());
        // Two bytes of k1, then full; then full before a byte of k2.
        assert!(!q.flush(&mut w).unwrap());
        assert!(!q.flush(&mut w).unwrap());
        assert!(q.flush(&mut w).unwrap());
        assert_eq!(lines(&w), ["{\"feed\":1}", "S", "k1k1", "k2"]);
    }

    #[test]
    fn past_the_bound_the_oldest_key_lines_go_with_one_warning() {
        let mut q = Queue::new("S".into());
        let warned: Vec<bool> = (0..EVENTS_MAX + 5).map(|n| q.push_event(format!("k{n}"))).collect();
        assert_eq!(warned.iter().filter(|w| **w).count(), 1, "one warning until it reads");
        assert!(warned[EVENTS_MAX]);
        let mut w = Script { takes: vec![], got: vec![] };
        assert!(q.flush(&mut w).unwrap());
        let got = lines(&w);
        assert_eq!(got.len(), 2 + EVENTS_MAX);
        assert_eq!(got[2], "k5");
        assert_eq!(got.last().map(String::as_str), Some(format!("k{}", EVENTS_MAX + 4).as_str()));
        // Read again, a new drop warns again.
        let again: Vec<bool> = (0..EVENTS_MAX + 1).map(|n| q.push_event(format!("j{n}"))).collect();
        assert_eq!(again.iter().filter(|w| **w).count(), 1);
    }

    #[test]
    fn system_keys_have_their_names_and_only_levels_repeat() {
        use smithay::input::keyboard::keysyms as k;
        assert_eq!(SystemKey::from_sym(k::KEY_XF86AudioRaiseVolume), Some(SystemKey::VolumeUp));
        assert_eq!(SystemKey::from_sym(k::KEY_XF86KbdBrightnessDown).map(SystemKey::name), Some("keyboardLightDown"));
        assert_eq!(SystemKey::from_sym(k::KEY_a), None);
        assert_eq!(SystemKey::from_sym(k::KEY_Caps_Lock), None);
        assert!(SystemKey::VolumeUp.repeats() && SystemKey::BrightnessDown.repeats());
        assert!(!SystemKey::Mute.repeats() && !SystemKey::MicMute.repeats() && !SystemKey::Play.repeats() && !SystemKey::Next.repeats());
    }

    #[test]
    fn the_pieces_end_cannot_write_and_ours_never_blocks() {
        let (ours, theirs) = pair(false).unwrap();
        let mut theirs = UnixStream::from(theirs);
        assert!(theirs.write(b"x").is_err());
        let mut ours = ours;
        let big = vec![b'a'; 1 << 16];
        let mut wrote = 0;
        loop {
            match ours.write(&big) {
                Ok(n) => wrote += n,
                Err(e) => {
                    assert_eq!(e.kind(), ErrorKind::WouldBlock);
                    break;
                }
            }
            assert!(wrote < 64 << 20, "never full");
        }
    }
}
