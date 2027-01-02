//! What a launch may carry to a running app, and who may send one (docs/proposals/app-lifetime.md,
//! section 4, "Who can call it, and what they can cause").
//!
//! A running app with an id owns that id as a name on the session bus and answers three calls:
//! activate (show the app), open (these files or folders) and activate an action (one the app's
//! declaration exports). Anything of the person's own session can make those calls. This file is
//! the whole of what decides whether one is acted on: plain functions from what is known of the
//! caller and of the call to an accepted launch or a refusal with its reason. It names no bus
//! library and does no input or output; the bus module (crates/backend-rune/src/bus.rs) reads the
//! caller's process and the call's arguments, asks these functions, and answers a refusal as an
//! error with the refusal's name, before any of the app's code sees the call.
//!
//! The rules, in the order they are applied:
//!
//! 1. The caller is known: its process was read through a process descriptor the bus gave
//!    (`ProcessFD`), so a reused process number cannot pass. Else refused (`UnknownCaller`). The
//!    descriptor names the process that connected, which may not be the one that sends now (a
//!    child that was handed the socket). What is read of it is kept for its unique name
//!    ([`Verdicts`], T584), its group with it: asking again at each call would read no more,
//!    since the bus answers for the connection with the credentials of the process that made it,
//!    whoever sends on it later. Only that same process moving to another group goes unseen: the
//!    process judged is the same, and the rate keeps its first key.
//! 2. The caller is the same user as the app. Else refused (`OtherUser`).
//! 3. The caller is not a Flatpak's: no part of its control group starts with `app-flatpak-` or
//!    `flatpak-`, and its root holds no `/.flatpak-info` (what the portal itself reads). An app
//!    that is itself in a user namespace of its own (the image's private `/tmp`, T657) may not
//!    look under another process's root: there the caller must not be Flatpak's bus proxy, by its
//!    name ([`is_bus_proxy`]). Else refused (`Sandboxed`). Only Flatpak is told: another kind of
//!    sandbox with access to the bus is not. The executable is never read: a sandboxed caller's
//!    bus connection is its proxy's (where that proxy runs is checked on the image, T519).
//!
//!    **An app that is itself in a Flatpak's sandbox** can apply none of the three: the bus names
//!    every other program's proxy, and no process of it can be read there. It has one rule in their
//!    place (T661, docs/proposals/second-start.md): the caller is a copy of the app, listed by its
//!    unique name in the folder Flatpak gives all copies of one app and no other app
//!    ([`Read::Copy`]). Else refused (`NotACopy`).
//! 4. At most [`MAX_PER_SECOND`] calls in any second from one caller ([`rate_key`]), and
//!    [`MAX_PER_SECOND_ALL`] from all of them. Else refused (`TooFast`).
//! 5. The call is within bounds: its body at most its method's bound before anything of it is
//!    decoded ([`check_body`]); an action found by its name before its parameter is decoded; an
//!    open carries at most [`MAX_URIS`] local `file:` URIs, each naming an absolute
//!    path of at most [`MAX_PATH_BYTES`] once its escapes are decoded; an action is one the app
//!    exports, with the input its declaration gives it. Else refused (`TooLong`, `TooMany`,
//!    `NotAFile`, `BadPath`, `UnknownAction`, `BadInput`). What an open names is then
//!    judged by what the app opens (crate::opens), within a bound (`Stalled`). An app that declares
//!    a scheme of links (`kit.links`, T646) is opened with one such link instead, alone and within
//!    [`check_link`]'s bounds, else refused (`BadLink`).
//!
//! A path is passed on as given, its escapes decoded: `.`, `..` and repeated slashes are the file
//! system's to resolve, on the app's own thread (a link on the way makes `/a/link/../x` another
//! file than `/a/x`). One that is not UTF-8 is passed on as its bytes, which the app cannot take
//! for text ([`Launch::Open`], T663). Nothing on disk is read here.
//!
//! So an installed app's desktop entry does not say `DBusActivatable` (T1315): a launcher that
//! calls the bus and ends at once cannot be identified, and rule 1 stays strict. Such a launcher
//! runs the entry's `Exec`, our own start, which waits for its answer. An app with
//! `kit.opensWithin` says it all the same, so that its caller hears a refusal (D504).
//!
//! Identity only ever restricts here: it grants no permission. A launch does act on the running
//! app (its window, its live state), which a start of a process of its own would not reach: what
//! it may ask is what these rules and the app's exported actions bound. What these rules need of
//! the system: control groups v2 only (the file `/proc/PID/cgroup` is its one `0::` line; our
//! image has no v1 hierarchy), and a bus that gives `ProcessFD` (Linux 6.5, with dbus-broker 34
//! or dbus-daemon 1.16). What they cannot enforce is in the proposal, section 4.
//!
//! A second start of the app (`kit-react start`) that finds the name owned checks the owner
//! before it sends anything ([`check_owner`]): never a Flatpak's process; on a system whose image
//! ships the app's unit, a process in exactly that unit's group; elsewhere one of the same user.
//! In a sandbox, a listed copy and nothing else ([`check_owner_read`]).
//! That tells a mistake or a sandboxed app from the app; it does not tell a program of the person
//! that put itself in the unit's group (a unit of the same name in the person's own folders).
//! On such a system a start from outside the unit goes through it ([`route`]).

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStringExt;
use std::path::Path;
use std::time::{Duration, Instant};

use serde::{Serialize, Serializer};

/// The longest link an app is given, in bytes (T646): the name of a page and of one thing on it.
pub const MAX_LINK_BYTES: usize = 512;
/// The most URIs one open may carry: a selection of photographs, not a folder of them. How long they
/// take to judge is measured in docs/proposals/open-file.md.
pub const MAX_URIS: usize = 256;
/// The longest path an open may name, in bytes, its escapes decoded (Linux's `PATH_MAX`).
pub const MAX_PATH_BYTES: usize = 4096;
/// The longest URI an open may carry, as sent: the longest path, every byte escaped as three, and
/// `file://localhost`.
pub const MAX_URI_BYTES: usize = 16 + 3 * MAX_PATH_BYTES;
/// The longest text an action's input may be, in bytes.
pub const MAX_INPUT_BYTES: usize = 4096;
/// The longest an action's name may be, in bytes.
pub const MAX_ACTION_NAME_BYTES: usize = 255;
/// The longest an activation token may be, in bytes.
pub const MAX_TOKEN_BYTES: usize = 4096;
/// The most a call's platform data (`a{sv}`) may take, in bytes as sent.
pub const MAX_PLATFORM_DATA_BYTES: usize = 16 * 1024;
/// The most a call's body may take, in bytes as sent, before anything of it is decoded: an open
/// at its bounds (each URI with its length and padding) and its platform data.
pub const MAX_BODY_BYTES: usize = MAX_URIS * (MAX_URI_BYTES + 8) + MAX_PLATFORM_DATA_BYTES + 64;
/// The most calls one caller may make in any second.
pub const MAX_PER_SECOND: usize = 10;
/// The most calls of all callers together in any second.
pub const MAX_PER_SECOND_ALL: usize = 50;
/// The most callers remembered, of each of the three kinds [`Verdicts`] keeps.
pub const MAX_VERDICTS: usize = 256;
/// How long the look under a caller's own root may take (`/.flatpak-info`), for a caller whose
/// root is not the app's (T584): on our image a look takes microseconds; past this the caller is
/// refused (`CallerStalled`) and the read is left to the kernel, counted (crate::stuck).
pub const ROOT_READ_WITHIN: Duration = Duration::from_millis(200);
/// How long a caller that was refused without being remembered (its process could not be read,
/// our question failed) is refused again without a question being asked about it.
pub const ASK_AGAIN_AFTER: Duration = Duration::from_secs(1);
/// The longest a unit's name may be (systemd's own bound).
pub const MAX_UNIT_NAME_BYTES: usize = 255;
/// How much of a text from outside a log line holds.
const MAX_PRINTED: usize = 256;

/// The error a running app answers with once it has begun to end: the call did not reach it, and
/// a start that sent it asks for the name again.
pub const ENDING: &str = "com.rougeos.Launch.Ending";
/// The error a running app answers an open with while another open's paths are still being judged
/// off its serving thread (crate::opens::JUDGE_INLINE, T584): nothing of the call was read from the
/// file system or taken, and a start that sent it sends it again, to the same app, every
/// [`BUSY_AGAIN_EVERY`].
pub const BUSY: &str = "com.rougeos.Launch.Busy";
/// The error a call is answered with when the start made for it failed (T714), the app's id its whole
/// message. Either the process ended before it owned the app's name, and the app's own unit answers
/// what the bus held, as it stops (`kit-react did-not-start`), nothing of the call read; or the app's
/// code failed as it loaded, and its process answers before it ends. Then the app may have been
/// handed the launch already: this says that the start failed, not that nothing was done, and a
/// sender does not send again by itself.
pub const DID_NOT_START: &str = "com.rougeos.Launch.DidNotStart";
/// How often a start sends an open again that was answered [`BUSY`]: 4 a second, well under the
/// rate one caller is held to ([`MAX_PER_SECOND`]). The count for all callers together
/// ([`MAX_PER_SECOND_ALL`]) still holds: with more than a dozen starts that each send an open again,
/// one of them may be answered `TooFast`, and ends.
pub const BUSY_AGAIN_EVERY: Duration = Duration::from_millis(250);

/// A launch the app is told of, once accepted: the `launch` event (docs/protocol.md).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Launch {
    /// Show the app: its window brought forward, or opened.
    Activate,
    /// Bring back these windows after a restart: their `id`s, from the front to the back (T426).
    /// The framework's own, from what the desktop says: no caller can send it.
    Restore { windows: Vec<String> },
    /// Show these files or folders: absolute paths, as given. In the event, one that is text is a
    /// string, and one that is not UTF-8 is `{"bytes":"2f61ff"}`, its bytes in hexadecimal: the
    /// app's side makes a `Buffer` of it.
    Open {
        #[serde(serialize_with = "given_paths")]
        paths: Vec<OsString>,
        /// The caller asks that they be shown in a window of their own, and those that are open left as
        /// they are ([`NEW_WINDOW_IN_CALL`]). The app's to heed.
        #[serde(rename = "isInNewWindow", skip_serializing_if = "std::ops::Not::not")]
        is_in_new_window: bool,
    },
    /// Follow this link, of a scheme the app declares: text anybody may have written, a web page
    /// included. Within [`check_link`]'s bounds, and nothing else is known of it.
    Link { uri: String },
    /// One of the actions the app exports, with its input when its declaration gives it one.
    Action {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        input: Option<String>,
    },
}

impl Launch {
    /// As the call that brought it says, beside what it names: `is_in_new_window` is an open's alone.
    pub fn as_called(mut self, is_new_window: bool) -> Launch {
        if let Launch::Open { is_in_new_window, .. } = &mut self {
            *is_in_new_window = is_new_window;
        }
        self
    }
}

pub(crate) fn given_paths<S: Serializer>(paths: &[OsString], serializer: S) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    #[serde(untagged)]
    enum Given<'a> {
        Text(&'a str),
        Bytes { bytes: String },
    }
    serializer.collect_seq(paths.iter().map(|path| match path.to_str() {
        Some(text) => Given::Text(text),
        None => Given::Bytes { bytes: path.as_encoded_bytes().iter().map(|b| format!("{b:02x}")).collect() },
    }))
}

/// A path as a message or a log line names it: each byte that is not UTF-8 as `\xE9`, the rest as
/// it is, as Files shows such a name. For a person to read, never to find the file by.
pub fn shown(path: &Path) -> String {
    let mut out = String::new();
    for chunk in path.as_os_str().as_encoded_bytes().utf8_chunks() {
        out.push_str(chunk.valid());
        for byte in chunk.invalid() {
            out.push_str(&format!("\\x{byte:02X}"));
        }
    }
    out
}

/// Why a call is not acted on. Each is answered to the caller as an error named by [`Refusal::name`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The caller's process could not be read through a process descriptor.
    UnknownCaller,
    /// The caller is another user.
    OtherUser,
    /// The caller runs in a sandbox.
    Sandboxed,
    /// This app runs in a sandbox, and the caller is not listed as a copy of it.
    NotACopy,
    /// The caller, or all callers, made more calls in a second than the rate allows.
    TooFast,
    /// More than [`MAX_URIS`] URIs.
    TooMany,
    /// A body, a URI, a path, an input, an action's name or platform data over its bound.
    TooLong,
    /// A URI that is not a local `file:` URI.
    NotAFile,
    /// A `file:` URI whose path is not absolute, or has a bad escape, an escaped slash, a NUL, or a
    /// raw character a URI must escape.
    BadPath,
    /// An open with a link of a scheme the app declares that is not one link alone, or is out of
    /// its bounds ([`check_link`]).
    BadLink,
    /// An action the app does not export.
    UnknownAction,
    /// An action's input that is not the one its declaration gives.
    BadInput,
    /// An open, to an app that declares no kind it opens (`kit.opens`; crate::opens).
    OpensNothing,
    /// An open of a path not of a kind the app declares: the first such path, its kind (None: a
    /// file, for an app that opens no kind of file), and the kinds the app declares. A refusal's
    /// path is as [`shown`] writes it.
    KindNotOpened { path: String, kind: Option<String>, opens: Vec<String> },
    /// An open of a path outside the one place the app opens files and folders in, the person's
    /// Home (`kit.opensWithin`; crate::opens::Within), or of any path when that place cannot be
    /// found. It names no path: the caller gave it, and the rule is about the app.
    NotInHome,
    /// An open of a path that could not be read (`stat`).
    Unreadable { path: String },
    /// An open whose paths were not judged within crate::opens::JUDGE_WITHIN: the path being read
    /// then (a mount that does not answer), or None when earlier opens still wait on such paths
    /// (crate::opens::MAX_STUCK) and this one was not begun.
    Stalled { path: Option<String> },
    /// The caller's process, read for whether it is a sandbox's, did not answer within
    /// [`ROOT_READ_WITHIN`] (a root of its own on a file system that does not answer), or earlier
    /// reads still wait (crate::stuck::MAX_STUCK) and this one was not begun. Never remembered.
    CallerStalled,
    /// An open that came while another open's paths are still being judged off the serving thread
    /// (crate::opens::JUDGE_INLINE): one at a time is judged that way. Nothing of it was read from
    /// the file system, and nothing taken.
    Busy,
    /// An open whose judging ended with no verdict: its thread panicked, a fault of the app's and
    /// not a slow disk. Answered with the bus's own `Failed`, as a reply dropped unsent is.
    Failed,
}

impl Refusal {
    /// The error's name on the bus: short, under the namespace of our apps' ids.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::UnknownCaller => "com.rougeos.Launch.UnknownCaller",
            Refusal::OtherUser => "com.rougeos.Launch.OtherUser",
            Refusal::Sandboxed => "com.rougeos.Launch.Sandboxed",
            Refusal::NotACopy => "com.rougeos.Launch.NotACopy",
            Refusal::TooFast => "com.rougeos.Launch.TooFast",
            Refusal::TooMany => "com.rougeos.Launch.TooMany",
            Refusal::TooLong => "com.rougeos.Launch.TooLong",
            Refusal::NotAFile => "com.rougeos.Launch.NotAFile",
            Refusal::BadPath => "com.rougeos.Launch.BadPath",
            Refusal::BadLink => "com.rougeos.Launch.BadLink",
            Refusal::UnknownAction => "com.rougeos.Launch.UnknownAction",
            Refusal::BadInput => "com.rougeos.Launch.BadInput",
            Refusal::OpensNothing => "com.rougeos.Launch.OpensNothing",
            Refusal::KindNotOpened { .. } => "com.rougeos.Launch.KindNotOpened",
            Refusal::NotInHome => "com.rougeos.Launch.NotInHome",
            Refusal::Unreadable { .. } => "com.rougeos.Launch.Unreadable",
            Refusal::Stalled { .. } | Refusal::CallerStalled => "com.rougeos.Launch.Stalled",
            Refusal::Busy => BUSY,
            Refusal::Failed => "org.freedesktop.DBus.Error.Failed",
        }
    }

    /// The error's text for the app's log: the caller's, without a path it names (a person's
    /// file names are not written to the log).
    pub fn logged(&self) -> String {
        match self {
            Refusal::KindNotOpened { kind, opens, .. } => format!(
                "a path is {}, which this app does not open; it opens {}",
                kind.as_deref().map(printable).unwrap_or_else(|| "a file".into()),
                opens.join(", ")
            ),
            Refusal::Unreadable { .. } => "a path could not be read".into(),
            Refusal::Stalled { path: Some(_) } => Refusal::Stalled { path: Some("a path".into()) }.message(),
            other => other.message(),
        }
    }

    /// The error's text, for the caller.
    pub fn message(&self) -> String {
        match self {
            Refusal::UnknownCaller => "the caller's process could not be read".into(),
            Refusal::OtherUser => "the caller is another user".into(),
            Refusal::Sandboxed => "a sandboxed app cannot launch another app this way; it opens files through the portal".into(),
            Refusal::NotACopy => "the caller is not a copy of this app, which runs in a sandbox and takes launches from its own copies only".into(),
            Refusal::TooFast => format!("more than {MAX_PER_SECOND} calls in a second from one caller, or {MAX_PER_SECOND_ALL} from all"),
            Refusal::TooMany => format!("more than {MAX_URIS} URIs"),
            Refusal::TooLong => format!("over a bound: a path of {MAX_PATH_BYTES} bytes, an input of {MAX_INPUT_BYTES}, an action's name of {MAX_ACTION_NAME_BYTES}, or the call's size"),
            Refusal::NotAFile => "only local file: URIs are opened (file:///path or file://localhost/path)".into(),
            Refusal::BadPath => "a file: URI whose path is not absolute, or has a bad escape, an escaped slash, a NUL, or a raw character it must escape".into(),
            Refusal::BadLink => format!("a link is opened alone, at most {MAX_LINK_BYTES} bytes of visible ASCII"),
            Refusal::UnknownAction => "the app exports no such action".into(),
            Refusal::BadInput => "the action's input is not the one it takes".into(),
            Refusal::OpensNothing => "this app opens no file or folder (it declares none in kit.opens)".into(),
            Refusal::KindNotOpened { path, kind, opens } => format!(
                "{} is {}, which this app does not open; it opens {}",
                printable(path),
                kind.as_deref().map(printable).unwrap_or_else(|| "a file".into()),
                opens.join(", ")
            ),
            Refusal::NotInHome => "this app opens only what is in Files".into(),
            Refusal::Unreadable { path } => format!("{} could not be read", printable(path)),
            Refusal::Stalled { path: Some(path) } => format!(
                "{} did not answer within {} s (a disk or a network folder that does not answer): nothing was opened",
                printable(path),
                crate::opens::JUDGE_WITHIN.as_secs()
            ),
            Refusal::Stalled { path: None } => format!(
                "earlier reads for launches still wait on a disk, a network folder or a caller's file system that do not answer ({} of them): nothing was opened; try again once they do",
                crate::stuck::MAX_STUCK
            ),
            Refusal::CallerStalled => format!(
                "the caller's process could not be read in time: its own root did not answer within {} ms, or earlier reads still wait on ones that do not ({} of them)",
                ROOT_READ_WITHIN.as_millis(),
                crate::stuck::MAX_STUCK
            ),
            Refusal::Busy => "another open's paths are still being read (a disk or a network folder that is slow to answer): nothing was opened; ask again".into(),
            Refusal::Failed => "the app's reading of the open's paths ended with no verdict (a fault of the app): nothing was opened".into(),
        }
    }
}

/// What is known of a caller's process (or an owner's), read through the process descriptor the
/// bus gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caller {
    /// Its user's id.
    pub uid: u32,
    /// Its control group's path, as `/proc/PID/cgroup`'s unified line gives it (`0::PATH`).
    pub cgroup: String,
    /// Its root holds `/.flatpak-info` (`/proc/PID/root/.flatpak-info`), or, read from a user
    /// namespace of our own, it is Flatpak's bus proxy ([`is_bus_proxy`]): a sandbox's process.
    pub has_flatpak_info: bool,
}

impl Caller {
    /// Whether it is a sandbox's process: by its group or by its root.
    pub fn is_sandboxed(&self) -> bool {
        self.has_flatpak_info || is_sandboxed(&self.cgroup)
    }
}

/// The kernel's `PF_SIGNALED`, "killed by a signal" (`include/linux/sched.h`): a bit of a thread's flags in
/// `/proc/PID/task/TID/stat`. proc(5) says that what those bits mean depends on the kernel's version; a test
/// below asks the running kernel, so that one that moves it is seen there.
const PF_SIGNALED: u32 = 0x400;

/// Whether the flags in the text of a thread's `stat` have [`PF_SIGNALED`]. They are the seventh word after
/// the thread's name, which is in brackets and can itself hold spaces and brackets. No, where the text is short.
fn is_signaled(stat: &str) -> bool {
    let flags = stat.rsplit_once(')').and_then(|(_, rest)| rest.split_ascii_whitespace().nth(6));
    flags.and_then(|flags| flags.parse::<u32>().ok()).is_some_and(|flags| flags & PF_SIGNALED != 0)
}

/// Whether a process runs none of its code any more, though it is still there and holds its connections
/// and its names on the bus (T693). `statuses` and `stats`: the text of each of its
/// `/proc/PID/task/*/status`, the first thread's first, and of each `stat`. With none it is not known, and it
/// is not said to be dying.
///
/// - A thread that a signal killed ([`PF_SIGNALED`]) says it of all: such a signal ends the whole process.
///   This holds where the rest does not yet: between the end of a crash's writing and the first thread
///   letting its memory go, the process reads like one that runs.
///
/// - A program that crashed is kept until its memory is written out, a second or more for an app
///   (`CoreDumping: 1`). The kernel stops all its threads before that begins.
/// - Then its memory is let go, or at once for one that was killed: no thread has the lines of its memory
///   any more. One thread without them says nothing: it can have ended alone while the others run.
/// - In between, the first thread has let its memory go and another still has it, with nothing more being
///   written. What `/proc` tells of a process is told by its first thread, so from then on it cannot be read:
///   `is_unreadable` says that reading it failed, and it is then dying too. A live program whose first thread
///   ended alone looks the same, and could be sent nothing either way.
///
/// What is sent to it now is never read: the bus answers for it once it is gone. This says what is so at the
/// look: one that crashes after it can have the launch, and its caller hears that no answer came
/// ([`AfterCall::Unknown`]).
pub fn is_dying(statuses: impl IntoIterator<Item = String>, stats: impl IntoIterator<Item = String>, is_unreadable: bool) -> bool {
    if stats.into_iter().any(|stat| is_signaled(&stat)) {
        return true;
    }
    let mut is_there = false;
    for status in statuses {
        let is_first = !is_there;
        is_there = true;
        let line = |name: &str| status.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix(':')).map(str::trim);
        // The memory is one for all of them, and so is what is being done with it.
        if line("VmSize").is_some() {
            return line("CoreDumping") == Some("1");
        }
        if is_first && is_unreadable {
            return true;
        }
    }
    is_there
}

/// What reading a caller's process came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Read {
    /// Read through its process descriptor.
    Known(Caller),
    /// The bus answered about the caller, and its process could not be read through it (no
    /// descriptor, or its root could not be read).
    Unreadable,
    /// The same, because the process has ended: the bus has yet to drop its connection.
    Ended,
    /// The caller's connection has gone from the bus.
    Gone,
    /// Our own question failed: the connection it went on, or its answer in time.
    Transport,
    /// The look under the caller's own root did not answer within [`ROOT_READ_WITHIN`], or was
    /// not begun for earlier ones still stuck (crate::stuck).
    Stalled,
    /// Asked in a sandbox only: it is listed as a copy of this app.
    Copy,
    /// Asked in a sandbox only: it is not listed.
    NotListed,
}

impl Read {
    /// Its kind, for a trace line.
    pub fn kind(&self) -> &'static str {
        match self {
            Read::Known(_) => "Known",
            Read::Unreadable => "Unreadable",
            Read::Ended => "Ended",
            Read::Gone => "Gone",
            Read::Transport => "Transport",
            Read::Stalled => "Stalled",
            Read::Copy => "Copy",
            Read::NotListed => "NotListed",
        }
    }

    /// What the log calls it, and what its calls are counted by ([`rate_key`]): its control group, or
    /// the words that stand for one in a sandbox. Empty when neither is known.
    pub fn group(&self) -> &str {
        match self {
            Read::Known(c) => &c.cgroup,
            Read::Copy => COPIES,
            _ => "",
        }
    }

    pub fn caller(&self) -> Option<&Caller> {
        match self {
            Read::Known(c) => Some(c),
            _ => None,
        }
    }
}

/// What stands for a copy's control group, which a sandbox cannot read: no group's path is it, for
/// each begins with a slash.
pub const COPIES: &str = "a copy of this app";

/// The key a caller's calls are counted by (rule 4): its control group, so that it cannot get past
/// the rate by connecting again. In a sandbox its unique name: every caller taken there is a copy
/// of the app, and each click is a new one. Counted together, eleven files opened one by one within
/// a second would lose one, and so would three copies that send an open again while another is
/// judged. [`MAX_PER_SECOND_ALL`] still bounds them together.
pub fn rate_key<'a>(group: &'a str, unique: &'a str) -> &'a str {
    if group == COPIES { unique } else { group }
}

/// The app's id in the text of `/.flatpak-info`: `name` in its `[Application]` part.
pub fn flatpak_app_id(info: &str) -> Option<&str> {
    let mut is_application = false;
    info.lines().find_map(|line| {
        if line.starts_with('[') {
            is_application = line.trim_end() == "[Application]";
        }
        line.strip_prefix("name=").filter(|id| is_application && !id.is_empty())
    })
}

/// Whether a text is a unique name as the session bus gives them, `:1.42`: a colon, digits, a dot,
/// digits. Asked before one is used as a file's name, so that no sender can name a path.
pub fn is_unique_name(name: &str) -> bool {
    let is_number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    name.len() <= 64 && name.strip_prefix(':').and_then(|n| n.split_once('.')).is_some_and(|(a, b)| is_number(a) && is_number(b))
}

/// Whether a text is a bus's id (`GetId`): 32 hexadecimal digits. It names a folder.
pub fn is_bus_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Whether a refusal of the caller itself (rules 1 to 3) is remembered for its unique name
/// ([`Verdicts`]): only when its process was read (another user's, a sandbox's). Never when our
/// own question failed, when the caller had gone, nor when its process could not be read, which
/// may pass (a descriptor's read failing for want of descriptors): the caller is asked about
/// again on its next call. What those cost is bounded by [`Questions`].
///
/// In a sandbox, one that is not listed is remembered: a copy lists itself before it makes any call.
pub fn is_remembered(read: &Read) -> bool {
    matches!(read, Read::Known(_) | Read::NotListed)
}

/// Whether a caller sees our root, from two links under `/proc` (T584): its mount namespace
/// (`/proc/PID/ns/mnt`) is ours (`ours`, None when ours could not be read), and its root
/// (`/proc/PID/root`) is `/`. A caller in a chroot, or in a mount namespace of its own (whose root
/// may also read as `/`), does not: its root is looked under.
pub fn is_our_root(ns: &std::path::Path, root: &std::path::Path, ours: Option<&std::path::Path>) -> bool {
    ours == Some(ns) && root == std::path::Path::new("/")
}

/// Whether this process is in a user namespace of its own that maps its user alone, from the text
/// of its `/proc/self/uid_map`: what systemd gives a person's program that has a private `/tmp`
/// (`PrivateTmp=yes`, T657). From there the kernel refuses to say what any other process's root
/// is, so a caller's is not looked under ([`is_bus_proxy`] is asked instead). About this process
/// and read once, never concluded from a look that was refused: a caller whose root cannot be
/// read is refused everywhere else. Any other map (the system's own, a container's) is not it.
///
/// `is_in_flatpak`: our own root holds `/.flatpak-info`, or could not be read. Then never: a
/// Flatpak's sandbox has the same map, and a `/proc` of its own in which a caller's number would
/// name another process, or none.
pub fn is_in_own_user_namespace(uid_map: &str, own_uid: u32, is_in_flatpak: bool) -> bool {
    let own = own_uid.to_string();
    let mut lines = uid_map.lines();
    let is_alone = lines.next().is_some_and(|l| l.split_whitespace().eq([own.as_str(), own.as_str(), "1"]));
    !is_in_flatpak && is_alone && lines.next().is_none()
}

/// Whether a process is the proxy through which Flatpak lets a sandboxed app on the bus, from its
/// name (the text of `/proc/PID/comm`), which a sandboxed app cannot change: the proxy is no
/// process of its sandbox's. Asked where a caller's root may not be looked under. It tells a sandboxed
/// app that has no scope of its own; one with a scope is told by its group. Not told there: such
/// an app that was given the whole session bus and so has no proxy (it can start any program
/// outside its sandbox: spec 03, section 5). Were the proxy's program ever renamed, any
/// sandboxed app with no scope of its own would be taken: the image's test, with a real sandbox that
/// has none, is what holds the name.
pub fn is_bus_proxy(comm: &str) -> bool {
    comm.trim_end_matches('\n') == "xdg-dbus-proxy"
}

/// Rules 1 to 3 for what reading a caller came to: [`check_caller`], and a read whose look under
/// the caller's root did not answer in time refused as that (`CallerStalled`). In a sandbox, the
/// one rule there: a copy, or not.
pub fn check_read(read: &Read, own_uid: u32) -> Result<(), Refusal> {
    match read {
        Read::Stalled => Err(Refusal::CallerStalled),
        Read::Copy => Ok(()),
        Read::NotListed => Err(Refusal::NotACopy),
        _ => check_caller(read.caller(), own_uid),
    }
}

/// Rules 1 to 3: whether calls from this caller may be acted on. `caller` is None when its
/// process could not be read through a descriptor, nor its root.
pub fn check_caller(caller: Option<&Caller>, own_uid: u32) -> Result<(), Refusal> {
    let caller = caller.ok_or(Refusal::UnknownCaller)?;
    if caller.uid != own_uid {
        return Err(Refusal::OtherUser);
    }
    if caller.is_sandboxed() {
        return Err(Refusal::Sandboxed);
    }
    Ok(())
}

/// Whether the process at the other end of a socket is the one that was expected (T2884): of this user
/// and in no sandbox (rules 1 to 3 of this file), and in exactly the control group `group`. `group` is None
/// where the expected one's is not known, and then no process is it.
pub fn is_peer(read: &Read, own_uid: u32, group: Option<&str>) -> bool {
    check_read(read, own_uid).is_ok() && matches!((read.caller(), group), (Some(caller), Some(group)) if caller.cgroup == group)
}

/// Whether a control group's path is in a sandbox's group: any of its parts names a Flatpak
/// app's scope (`app-flatpak-<id>-<n>.scope`, or an older Flatpak's `flatpak-<id>-<n>.scope`). A
/// part only, never a substring of a part: a host app's own group can't hide behind a name that
/// merely contains it.
///
/// Any part that starts with `flatpak-`, not only a scope, on purpose: it also takes the host's
/// `flatpak-session-helper.service` and `flatpak-portal.service`, so that a command a sandboxed
/// app runs on the host through the session helper is refused as the sandbox's. That is the side
/// to err on; do not narrow it to scopes.
pub fn is_sandboxed(cgroup: &str) -> bool {
    cgroup.split('/').any(|part| part.starts_with("app-flatpak-") || part.starts_with("flatpak-"))
}

/// The control group's path in the text of `/proc/PID/cgroup`, which on control groups v2 only
/// (our image's) is exactly one line, `0::PATH` and its line break. The path as written (a name
/// may end in a blank). None for anything else: more lines, a v1 line, a name with a line break
/// in it (which the kernel allows and prints as it is, so that it could pass for another group).
pub fn cgroup_of(proc_cgroup: &str) -> Option<String> {
    let path = proc_cgroup.strip_suffix('\n')?.strip_prefix("0::")?;
    (path.starts_with('/') && !path.contains('\n')).then(|| path.to_string())
}

/// Rule 4: at most [`MAX_PER_SECOND`] calls in any second from one caller, keyed by its control
/// group (a caller can't get past it by connecting again), and [`MAX_PER_SECOND_ALL`] from all of
/// them (nor by making groups). Holds only the callers of the last second, so at most
/// [`MAX_PER_SECOND_ALL`] of them.
#[derive(Default)]
pub struct Rate {
    calls: HashMap<String, VecDeque<Instant>>,
    all: VecDeque<Instant>,
}

impl Rate {
    pub fn allow(&mut self, caller: &str, now: Instant) -> Result<(), Refusal> {
        let second = Duration::from_secs(1);
        let old = |t: &Instant| now.saturating_duration_since(*t) >= second;
        while self.all.front().is_some_and(old) {
            self.all.pop_front();
        }
        self.calls.retain(|_, times| {
            while times.front().is_some_and(old) {
                times.pop_front();
            }
            !times.is_empty()
        });
        if self.all.len() >= MAX_PER_SECOND_ALL {
            return Err(Refusal::TooFast);
        }
        let times = self.calls.entry(caller.to_string()).or_default();
        if times.len() >= MAX_PER_SECOND {
            return Err(Refusal::TooFast);
        }
        times.push_back(now);
        self.all.push_back(now);
        Ok(())
    }
}

/// The most questions about callers the bus is asked in any second, for all callers together:
/// twice the calls all callers may have taken ([`MAX_PER_SECOND_ALL`]), so that callers within
/// the rate never meet it. A question is one round trip to the bus and four reads of `/proc`, on
/// the thread that serves the app's name; what callers that are refused but not remembered (too
/// fast, not readable) can cost that thread is at most this many a second. Not counted in a
/// sandbox, where no question goes to the bus: a look there is one `stat` in memory, and a count
/// that callers who are not copies could fill would refuse the copies.
pub const MAX_QUESTIONS_PER_SECOND: usize = 2 * MAX_PER_SECOND_ALL;

/// The questions about callers asked in the last second: one more is allowed, or the call is
/// refused (`TooFast`) without a question.
#[derive(Default)]
pub struct Questions {
    asked: VecDeque<Instant>,
}

impl Questions {
    pub fn allow(&mut self, now: Instant) -> Result<(), Refusal> {
        while self.asked.front().is_some_and(|t| now.saturating_duration_since(*t) >= Duration::from_secs(1)) {
            self.asked.pop_front();
        }
        if self.asked.len() >= MAX_QUESTIONS_PER_SECOND {
            return Err(Refusal::TooFast);
        }
        self.asked.push_back(now);
        Ok(())
    }
}

/// The most an `Activate`'s body may take: its platform data.
pub const MAX_ACTIVATE_BODY_BYTES: usize = MAX_PLATFORM_DATA_BYTES + 8;
/// The most an `ActivateAction`'s body may take: its name, one text and its platform data, with
/// their lengths, signature and padding.
pub const MAX_ACTION_BODY_BYTES: usize = MAX_ACTION_NAME_BYTES + MAX_INPUT_BYTES + MAX_PLATFORM_DATA_BYTES + 64;

/// Rule 5, first: a call's body, by its size as sent and the bound of its method (`member`),
/// before anything of it is decoded.
pub fn check_body(member: &str, bytes: usize) -> Result<(), Refusal> {
    let bound = match member {
        "Activate" => MAX_ACTIVATE_BODY_BYTES,
        "ActivateAction" => MAX_ACTION_BODY_BYTES,
        _ => MAX_BODY_BYTES,
    };
    if bytes > bound { Err(Refusal::TooLong) } else { Ok(()) }
}

/// Rule 5 for a call's platform data, by what is left of the body when it comes, before it is
/// decoded. It starts on a 4-byte boundary, so what is left may begin with up to 3 bytes of
/// padding after the argument before it: those are allowed beside its bound.
pub fn check_platform_data(bytes: usize) -> Result<(), Refusal> {
    if bytes > MAX_PLATFORM_DATA_BYTES + 3 { Err(Refusal::TooLong) } else { Ok(()) }
}

/// Rule 5 for an open: the paths of `uris`, each a local `file:` URI, its escapes decoded. An
/// open with no URI is an activate.
pub fn check_open(uris: &[String]) -> Result<Launch, Refusal> {
    check_open_each(uris, |_| Ok(()))
}

/// An open's count of URIs and each one's length: checked before anything of it is judged, so
/// that what a judging holds is at most [`MAX_URIS`] of [`MAX_URI_BYTES`].
pub fn check_uri_bounds(uris: &[String]) -> Result<(), Refusal> {
    if uris.len() > MAX_URIS {
        return Err(Refusal::TooMany);
    }
    if uris.iter().any(|u| u.len() > MAX_URI_BYTES) {
        return Err(Refusal::TooLong);
    }
    Ok(())
}

/// [`check_open`], with `each` judging each path once its name has passed, before the next URI is
/// read: a request is judged path by path in the order given, each its name and then `each`
/// (its kind, crate::opens), and the refusal is the first path's that fails. The bound on the
/// number of URIs comes before any of them.
pub fn check_open_each(uris: &[String], mut each: impl FnMut(&Path) -> Result<(), Refusal>) -> Result<Launch, Refusal> {
    if uris.is_empty() {
        return Ok(Launch::Activate);
    }
    check_uri_bounds(uris)?;
    let mut paths = Vec::with_capacity(uris.len());
    for uri in uris {
        let path = file_path(uri)?;
        each(Path::new(&path))?;
        paths.push(path);
    }
    Ok(Launch::Open { paths, is_in_new_window: false })
}

/// Whether `s` is a scheme an app may declare it takes links of (declaration.mjs has the few that
/// are): a lowercase letter, then at most 62 of lowercase letters, digits and `+.-`. Never `file`,
/// whose addresses are the files an app opens.
pub fn is_link_scheme(s: &str) -> bool {
    let b = s.as_bytes();
    s != "file" && b.len() <= 63 && b.first().is_some_and(u8::is_ascii_lowercase) && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"+.-".contains(c))
}

/// An open for an app that takes links of `schemes` (lowercase): None when none of `uris` is such
/// a link, and it is judged as an open of files. One is taken alone, of at most [`MAX_LINK_BYTES`],
/// each a visible ASCII character. The text is passed on as it came: what it names is the app's
/// to read, and to distrust. Nothing on disk is read for it.
pub fn check_link(uris: &[String], schemes: &[String]) -> Option<Result<Launch, Refusal>> {
    let is_link = |uri: &String| uri.split_once(':').is_some_and(|(scheme, _)| schemes.iter().any(|s| s.eq_ignore_ascii_case(scheme)));
    if !uris.iter().any(is_link) {
        return None;
    }
    Some(match uris {
        [uri] if uri.len() <= MAX_LINK_BYTES && uri.bytes().all(|b| b.is_ascii_graphic()) => Ok(Launch::Link { uri: uri.clone() }),
        _ => Err(Refusal::BadLink),
    })
}

/// This start's own open, from its command line (`kit-react start --open PATH`, made absolute by
/// the launcher): the same bounds as an open that comes on the bus, so that what a first start
/// takes, a second one can hand over. None is an activate, as there.
pub fn check_own_open(paths: &[OsString]) -> Result<Launch, Refusal> {
    check_own_open_each(paths, |_| Ok(()))
}

/// [`check_own_open`], path by path as [`check_open_each`]: each path's bounds, then `each`.
pub fn check_own_open_each(paths: &[OsString], mut each: impl FnMut(&Path) -> Result<(), Refusal>) -> Result<Launch, Refusal> {
    if paths.is_empty() {
        return Ok(Launch::Activate);
    }
    if paths.len() > MAX_URIS {
        return Err(Refusal::TooMany);
    }
    for p in paths {
        check_path(p)?;
        each(Path::new(p))?;
    }
    Ok(Launch::Open { paths: paths.to_vec(), is_in_new_window: false })
}

/// A path as an open passes it on: absolute, without a NUL, at most [`MAX_PATH_BYTES`].
fn check_path(path: &OsStr) -> Result<(), Refusal> {
    let bytes = path.as_encoded_bytes();
    if bytes.len() > MAX_PATH_BYTES {
        return Err(Refusal::TooLong);
    }
    if !bytes.starts_with(b"/") || bytes.contains(&0) {
        return Err(Refusal::BadPath);
    }
    Ok(())
}

/// The absolute path a local `file:` URI names, its escapes decoded: `file:///PATH` or
/// `file://localhost/PATH` (the scheme and the host in any case). A query or a fragment is
/// refused, not dropped. Raw characters beyond ASCII are taken as their UTF-8 (an IRI's); escapes
/// may stand for any bytes, UTF-8 or not.
pub fn file_path(uri: &str) -> Result<OsString, Refusal> {
    let rest = uri.get(..7).filter(|s| s.eq_ignore_ascii_case("file://")).map(|_| &uri[7..]).ok_or(Refusal::NotAFile)?;
    let path = if rest.starts_with('/') {
        rest
    } else if rest.get(..10).is_some_and(|h| h.eq_ignore_ascii_case("localhost/")) {
        &rest[9..]
    } else {
        return Err(Refusal::NotAFile);
    };
    if path.contains(['?', '#']) {
        return Err(Refusal::NotAFile);
    }
    if path.bytes().any(|b| b <= b' ' || b == 0x7f || b"\"<>\\^`{|}".contains(&b)) {
        return Err(Refusal::BadPath);
    }
    let decoded = OsString::from_vec(decode_escapes(path)?);
    check_path(&decoded)?;
    Ok(decoded)
}

/// A URI's `%XX` escapes decoded: two hexadecimal digits exactly; an escaped slash (which would
/// make two names of one) or NUL refused.
fn decode_escapes(s: &str) -> Result<Vec<u8>, Refusal> {
    let hex = |b: u8| (b as char).to_digit(16).map(|d| d as u8);
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let (Some(hi), Some(lo)) = (b.get(i + 1).copied().and_then(hex), b.get(i + 2).copied().and_then(hex)) else {
                return Err(Refusal::BadPath);
            };
            let byte = hi << 4 | lo;
            if byte == b'/' || byte == 0 {
                return Err(Refusal::BadPath);
            }
            out.push(byte);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    Ok(out)
}

/// A `file:` URI for an absolute path: every byte but letters, digits, `/` and `-._~` escaped.
/// What [`check_own_open`] takes, [`check_open`] takes back as the same path.
pub fn file_uri(path: &OsStr) -> String {
    crate::entries::file_uri(path.as_encoded_bytes())
}

/// What an exported action takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionInput {
    /// Nothing.
    None,
    /// One text, at most [`MAX_INPUT_BYTES`].
    Text,
}

/// An action the app's declaration exports (`kit.actions`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub name: String,
    pub input: ActionInput,
}

/// One value of an action's parameter, as the bus module read it: a text, or anything else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Param {
    Text(String),
    Other,
}

/// Rule 5 for an action, by its name alone, before its parameter is decoded.
pub fn find_action<'a>(name: &str, exported: &'a [Action]) -> Result<&'a Action, Refusal> {
    if name.len() > MAX_ACTION_NAME_BYTES {
        return Err(Refusal::TooLong);
    }
    exported.iter().find(|a| a.name == name).ok_or(Refusal::UnknownAction)
}

/// Rule 5 for an action: `name` is one of `exported`, and `parameter` is what it takes (no value
/// for an action that takes nothing, one text for one that takes a text).
pub fn check_action(name: &str, parameter: &[Param], exported: &[Action]) -> Result<Launch, Refusal> {
    let action = find_action(name, exported)?;
    let input = match (action.input, parameter) {
        (ActionInput::None, []) => None,
        (ActionInput::Text, [Param::Text(t)]) => {
            if t.len() > MAX_INPUT_BYTES {
                return Err(Refusal::TooLong);
            }
            if t.contains('\0') {
                return Err(Refusal::BadInput);
            }
            Some(t.clone())
        }
        _ => return Err(Refusal::BadInput),
    };
    Ok(Launch::Action { name: name.to_string(), input })
}

/// Whether `name` may be an exported action's name: what a bus action name may be (letters,
/// digits, `-` and `.`), not empty, at most [`MAX_ACTION_NAME_BYTES`].
pub fn is_action_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= MAX_ACTION_NAME_BYTES && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
}

/// The exported actions as the launcher passes them (`KIT_ACTIONS`): `name` or `name:text`,
/// separated by commas; empty for none. A malformed entry (an empty one among others, a name
/// twice) is an error, not skipped.
pub fn parse_actions(s: &str) -> Result<Vec<Action>, String> {
    if s.is_empty() {
        return Ok(Vec::new());
    }
    let mut out: Vec<Action> = Vec::new();
    for e in s.split(',') {
        let (name, input) = match e.split_once(':') {
            None => (e, ActionInput::None),
            Some((n, "text")) => (n, ActionInput::Text),
            Some((_, other)) => return Err(format!("an action's input is `text` or nothing, not {:?}", printable(other))),
        };
        if !is_action_name(name) {
            return Err(format!("{:?} is not an action's name", printable(name)));
        }
        if out.iter().any(|a| a.name == name) {
            return Err(format!("the action {name} is named twice"));
        }
        out.push(Action { name: name.to_string(), input });
    }
    Ok(out)
}

/// The user unit the image ships for the app `id`: `app-<id>.service`, the id escaped as systemd
/// escapes a unit name (spec 32, section 1.1). At most [`MAX_UNIT_NAME_BYTES`]: the launcher
/// refuses, when an app is built, an id whose unit name would be longer.
pub fn unit_name(id: &str) -> String {
    format!("app-{}.service", systemd_escape(id))
}

/// The name of a unit for one start of the app `id`, `app-<id>@<number>.service` with the id escaped
/// as in [`unit_name`] (spec 32), so never the name of the image's own unit for it. An id too long
/// for a unit's name is cut, between two of its escaped characters: the number alone tells two
/// starts apart.
pub fn start_unit_name(id: &str, number: u64) -> String {
    let end = format!("@{number}.service");
    let mut name = String::from("app-");
    for (i, c) in id.char_indices() {
        // Whole, for the first character is escaped as no other is.
        let next = systemd_escape(&id[..i + c.len_utf8()]);
        if "app-".len() + next.len() + end.len() > MAX_UNIT_NAME_BYTES {
            break;
        }
        name = format!("app-{next}");
    }
    name + &end
}

/// A string escaped as `systemd-escape` escapes it: ASCII letters, digits, `:`, `_` and `.` kept
/// (but a `.` first), `/` written `-`, every other byte `\xNN`.
pub fn systemd_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, b) in s.bytes().enumerate() {
        match b {
            b'/' => out.push('-'),
            b'.' if i == 0 => out.push_str("\\x2e"),
            b if b.is_ascii_alphanumeric() || matches!(b, b':' | b'_' | b'.') => out.push(b as char),
            b => out.push_str(&format!("\\x{b:02x}")),
        }
    }
    out
}

/// The control group a process of the user manager's unit `unit` runs in, exactly.
pub fn unit_cgroup(uid: u32, unit: &str) -> String {
    format!("/user.slice/user-{uid}.slice/user@{uid}.service/app.slice/{unit}")
}

/// Why a second start does not hand its launch to the process that owns the app's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnerRefusal {
    /// The owner's process could not be read through a process descriptor.
    Unknown,
    /// The owner is another user.
    OtherUser,
    /// The owner runs in a sandbox: its control group.
    Sandboxed(String),
    /// The image ships the app's unit, and the owner does not run in it: its control group.
    NotTheUnit(String),
    /// This start is in a sandbox, and the owner is not listed as a copy of the app.
    NotACopy,
}

/// [`check_owner`] for what reading the owner came to; in a sandbox, whether it is a listed copy.
pub fn check_owner_read(owner: &Read, own_uid: u32, unit: Option<&str>) -> Result<(), OwnerRefusal> {
    match owner {
        Read::Copy => Ok(()),
        Read::NotListed => Err(OwnerRefusal::NotACopy),
        _ => check_owner(owner.caller(), own_uid, unit),
    }
}

/// Whether a second start may hand its launch, its paths and its token to the owner of the app's
/// name: never a sandbox's process; with `unit` (the app's unit, when the image ships it) a
/// process in exactly that unit's group ([`unit_cgroup`]); without (a development system, a
/// test), one of the same user.
pub fn check_owner(owner: Option<&Caller>, own_uid: u32, unit: Option<&str>) -> Result<(), OwnerRefusal> {
    let owner = owner.ok_or(OwnerRefusal::Unknown)?;
    if owner.uid != own_uid {
        return Err(OwnerRefusal::OtherUser);
    }
    if owner.is_sandboxed() {
        return Err(OwnerRefusal::Sandboxed(owner.cgroup.clone()));
    }
    if let Some(unit) = unit
        && owner.cgroup != unit_cgroup(own_uid, unit)
    {
        return Err(OwnerRefusal::NotTheUnit(owner.cgroup.clone()));
    }
    Ok(())
}

/// Whether a refused handover is one that a start of the app's own unit ends with status 0
/// ([`crate::backend::Claim::Yielded`]): the name held by a process outside the unit, another
/// user's or a sandbox's included. Under its unit (Type=dbus) a failing status would have the
/// manager start it again and again, for as long as that process lives. A start from a terminal
/// fails as before; an owner that could not be read is a fault, and fails.
pub fn is_held_elsewhere(route: Route, unit: Option<&str>, why: &OwnerRefusal) -> bool {
    route == Route::Claim && unit.is_some() && matches!(why, OwnerRefusal::OtherUser | OwnerRefusal::Sandboxed(_) | OwnerRefusal::NotTheUnit(_))
}

/// How a start of an app with an id goes about its launch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// Ask for the name: become the app, or hand the launch to the one that owns it.
    Claim,
    /// The image ships the app's unit and this start is not in it (a start from a terminal):
    /// have the user manager start the unit (or find it running), and hand the launch to it.
    ThroughUnit,
    /// The image ships the app's unit and this start's own group could not be read: refused.
    Unknown,
}

/// How this start goes about its launch: `own_cgroup`, its own control group (None when it could
/// not be read); `unit`, the app's unit when the image ships it.
pub fn route(own_cgroup: Option<&str>, own_uid: u32, unit: Option<&str>) -> Route {
    match (unit, own_cgroup) {
        (None, _) => Route::Claim,
        // Not known to be outside the unit: sent through it, it could wait for itself.
        (Some(_), None) => Route::Unknown,
        (Some(unit), Some(own)) if own == unit_cgroup(own_uid, unit) => Route::Claim,
        (Some(_), Some(_)) => Route::ThroughUnit,
    }
}

/// How long a start through the app's unit waits before it asks the user manager to start the unit
/// once more, nobody holding the name yet: `asked`, how often it has been asked. The unit may have
/// been ending when it was asked first, so the second time comes soon; then the wait doubles. No
/// unit has a start limit (T693), and a start that is asked for does not wait as the manager's own
/// restarts do: at a fixed 200 ms, an app that dies before it owns its name would be started up to
/// fifty times in the 10 s one launch waits, where this asks six times.
pub fn unit_again_after(asked: u32) -> Duration {
    Duration::from_millis(200) * 2u32.saturating_pow(asked.saturating_sub(1)).min(1 << 10)
}

/// What the user manager says of the last run of an app's unit. Its moments are on the machine's
/// monotonic clock, in microseconds as it gives them, 0 for one that never was. All of it is read by one
/// question, so that it is of one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnitRun {
    /// It has ended, and no other has begun ([`is_run_over`]).
    pub is_over: bool,
    /// The unit left `inactive` or `failed` (`InactiveExitTimestampMonotonic`): at each start, and as
    /// it begins to wait for the manager's own restart (but with `RestartMode=direct`, which no unit
    /// of ours has).
    pub left_inactive: u64,
    /// The unit became `inactive` or `failed` (`InactiveEnterTimestampMonotonic`): the end of its last
    /// run that is over, what it runs as it stops included.
    pub became_inactive: u64,
    /// The unit became `active` (`ActiveEnterTimestampMonotonic`): for an app's, which is
    /// `Type=dbus`, the moment the manager saw its name owned.
    pub became_active: u64,
    /// The main process of the last run began (`ExecMainStartTimestampMonotonic`); 0 when it could not
    /// begin, which the manager forgets the one before for.
    pub main_began: u64,
}

/// Whether a unit's last run has ended and no other has begun, by its `ActiveState` and `SubState`:
/// it is down, or waits for the manager's own restart.
pub fn is_run_over(active: &str, sub: &str) -> bool {
    matches!(active, "inactive" | "failed") || sub.starts_with("auto-restart")
}

impl UnitRun {
    /// Whether the manager saw the last run start, which for an app's unit is seeing it own its name
    /// (T714). It decides whose a call is that the bus holds as the unit stops:
    /// - a run seen to start ended the start that was asked for. A call that came later has asked for
    ///   the next, which the manager keeps behind the stop: it must be left to it;
    /// - one that was not is that start's failure, shared by every call that has asked for the app
    ///   since, and nobody tells the bus.
    ///
    /// It is not quite whether the run owned its name. The manager reads that a process ended before
    /// it reads that a name changed hands (systemd's order of events, manager.h), so a run that died
    /// within moments of owning its name was not seen to start; the calls that wait then share its
    /// failure like the others, which is what they are told.
    pub fn did_start(&self) -> bool {
        self.became_active != 0 && self.became_active >= self.left_inactive && self.became_active >= self.main_began
    }

    /// Whether the last run has ended since `asked` and was never seen to start: a run that ended before
    /// the unit was asked for says nothing of the one that was. A run whose program could not even begin
    /// never was (`main_began` is 0): that it failed is said by the unit's state, and not by a time.
    ///
    /// Not told by [`Self::did_start`], which is asked while the unit stops: a unit that waits to be
    /// restarted has left `failed` again, and an app that crashed after it had started would be one that
    /// never did.
    pub fn failed_to_start_since(&self, asked: u64) -> bool {
        self.is_over && self.became_inactive > asked && (self.main_began == 0 || self.became_active < self.main_began)
    }
}

/// What a forwarding start does after a call to the name's owner failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterCall {
    /// The call is known not to have reached the app (the name had gone, or the app was ending
    /// and said so): ask for the name again.
    Retry,
    /// The app took nothing of the call while it judges another open ([`BUSY`]): send it again,
    /// to the same app, after [`BUSY_AGAIN_EVERY`].
    Again,
    /// The call may have reached the app (no answer, or the connection ended after it was sent):
    /// say so, and never send it again.
    Unknown,
    /// The app failed to start ([`DID_NOT_START`]): say so.
    DidNotStart,
    /// The app, or the bus, answered with a refusal.
    Refused,
}

/// `error`: the error's name, None when the call had no answer in time.
pub fn after_call(error: Option<&str>) -> AfterCall {
    match error {
        Some("org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner" | ENDING) => AfterCall::Retry,
        Some(BUSY) => AfterCall::Again,
        Some(DID_NOT_START) => AfterCall::DidNotStart,
        None | Some("org.freedesktop.DBus.Error.NoReply" | "org.freedesktop.DBus.Error.Disconnected" | "org.freedesktop.DBus.Error.Timeout" | "org.freedesktop.DBus.Error.TimedOut") => AfterCall::Unknown,
        Some(_) => AfterCall::Refused,
    }
}

/// Whether an error of the user manager's answer to `StartTransientUnit` proves that it starts nothing:
/// it did not get the call, or refused it before there was a job. An error with no name of its own (no
/// memory) can come after that, with the job in place, so any other is no proof. `error` as for
/// [`after_call`].
pub fn proves_no_start(error: Option<&str>) -> bool {
    const DBUS: [&str; 8] = ["ServiceUnknown", "NameHasNoOwner", "AccessDenied", "InvalidArgs", "PropertyReadOnly", "UnknownMethod", "UnknownInterface", "UnknownObject"];
    error.is_some_and(|e| e.starts_with("org.freedesktop.systemd1.") || e.strip_prefix("org.freedesktop.DBus.Error.").is_some_and(|e| DBUS.contains(&e)))
}

/// Whether a start job of the user manager's that ended as `result` proves that its program never ran
/// and will not. A job that was canceled or ran out of time does not: its unit may go on starting.
pub fn never_ran(result: &str) -> bool {
    matches!(result, "failed" | "dependency" | "skipped" | "assert" | "unsupported")
}

/// When a refusal is written to the app's log: once a second for each reason, the next line
/// saying how many were not written, so that no caller can write to the log without bound.
#[derive(Default)]
pub struct Said {
    last: HashMap<&'static str, (Instant, usize)>,
}

impl Said {
    /// Whether to write a line for this refusal now: Some(the lines not written since the last).
    pub fn allow(&mut self, why: &Refusal, now: Instant) -> Option<usize> {
        match self.last.get_mut(why.name()) {
            Some((t, skipped)) if now.saturating_duration_since(*t) < Duration::from_secs(1) => {
                *skipped += 1;
                None
            }
            Some((t, skipped)) => {
                let n = *skipped;
                (*t, *skipped) = (now, 0);
                Some(n)
            }
            None => {
                self.last.insert(why.name(), (now, 0));
                Some(0)
            }
        }
    }
}

/// What is known of a caller by its unique name on the bus, which the bus never gives to another
/// connection (T584): a caller allowed before is allowed again, and one refused before refused
/// again, without its process being read or the bus asked. A caller refused without being
/// remembered (its process could not be read, our question failed) is refused again, with the
/// same refusal, for [`ASK_AGAIN_AFTER`]: so one connection costs at most one question a second,
/// whatever it sends.
///
/// Each of the three is at most [`MAX_VERDICTS`] names, the oldest forgotten first, with no watch
/// on the bus for names that leave: a name is never given again, so what is kept of it stays true
/// while it lives, and costs only its place once it has gone. A name forgotten, from any of the
/// three, is asked about again on its next call: being full never turns a refusal into an
/// allowance, nor an allowance into a refusal.
///
/// What an allowance trusts: that the connection's process stays the one that was read. A process
/// that hands its open connection to another could as well pass that one's calls on itself. Its
/// control group, the key of the rate, is the one read at its first call: a process that moves
/// itself to another group keeps its first key, and can't get past the rate by connecting again.
#[derive(Default)]
pub struct Verdicts {
    allowed: Kept<String>,
    refused: Kept<Refusal>,
    recent: Kept<(Instant, Refusal)>,
}

/// What [`Verdicts`] knows of a caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Known {
    /// Allowed by rules 1 to 3 before: its control group, or [`COPIES`].
    Allowed(String),
    /// Refused before: remembered, or refused less than [`ASK_AGAIN_AFTER`] ago.
    Refused(Refusal),
    /// Not known: its process is to be read.
    Ask,
}

impl Verdicts {
    /// What is known of `unique` at `now`.
    pub fn known(&self, unique: &str, now: Instant) -> Known {
        if let Some(cgroup) = self.allowed.get(unique) {
            return Known::Allowed(cgroup.clone());
        }
        if let Some(why) = self.refused.get(unique) {
            return Known::Refused(why.clone());
        }
        match self.recent.get(unique) {
            Some((at, why)) if now.saturating_duration_since(*at) < ASK_AGAIN_AFTER => Known::Refused(why.clone()),
            _ => Known::Ask,
        }
    }

    /// Keeps what a question about `unique` came to: `read`, and `verdict`, rules 1 to 3 applied
    /// to it ([`check_read`]).
    pub fn note(&mut self, unique: &str, read: &Read, verdict: &Result<(), Refusal>, now: Instant) {
        match (read, verdict) {
            (Read::Known(_) | Read::Copy, Ok(())) => self.allowed.insert(unique, read.group().to_string()),
            (read, Err(why)) if is_remembered(read) => self.refused.insert(unique, why.clone()),
            (_, Err(why)) => self.recent.insert(unique, (now, why.clone())),
            // Rules 1 to 3 never allow a caller that was not read.
            (_, Ok(())) => {}
        }
    }
}

/// At most [`MAX_VERDICTS`] values by unique name, the oldest put in forgotten first.
struct Kept<V> {
    values: HashMap<String, V>,
    order: VecDeque<String>,
}

impl<V> Default for Kept<V> {
    fn default() -> Self {
        Kept { values: HashMap::new(), order: VecDeque::new() }
    }
}

impl<V> Kept<V> {
    fn get(&self, unique: &str) -> Option<&V> {
        self.values.get(unique)
    }

    fn insert(&mut self, unique: &str, value: V) {
        if self.values.insert(unique.to_string(), value).is_none() {
            self.order.push_back(unique.to_string());
        }
        while self.order.len() > MAX_VERDICTS {
            if let Some(old) = self.order.pop_front() {
                self.values.remove(&old);
            }
        }
    }
}

/// Text from outside (a group's name, a bus error's text) as a log line or a message may hold it:
/// its control characters, the line and paragraph separators and the controls that turn text
/// around escaped, at most [`MAX_PRINTED`] bytes of it.
pub fn printable(s: &str) -> String {
    let mut out = String::with_capacity(s.len().min(MAX_PRINTED));
    for c in s.chars() {
        if out.len() >= MAX_PRINTED {
            out.push('\u{2026}');
            break;
        }
        if c.is_ascii_control() {
            out.push_str(&format!("\\x{:02x}", c as u32));
        } else if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
            out.push_str(&format!("\\u{{{:x}}}", c as u32));
        } else {
            out.push(c);
        }
    }
    out
}

/// An activation token as a launch may carry it, sent or received: visible ASCII (no blank, no
/// control character), at most [`MAX_TOKEN_BYTES`].
pub fn token(s: &str) -> Option<&str> {
    (!s.is_empty() && s.len() <= MAX_TOKEN_BYTES && s.bytes().all(|b| b.is_ascii_graphic())).then_some(s)
}

/// The environment variables in which a program started for a person's press is given its token.
/// Toolkits differ in which one they read, and GTK 3 reads the second alone
/// (desktop/compositor/docs/activation.md, "Other toolkits"), so a start gives both. Our own apps
/// read the first alone: the second may have been left to them by a program that does not know it.
pub const TOKEN_VARIABLES: [&str; 2] = ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"];

/// The names of the same in the platform data of a call on the session bus.
pub const TOKENS_IN_CALL: [&str; 2] = ["activation-token", "desktop-startup-id"];

/// In a call's platform data, `true`: nobody pressed for it, the desktop starts the app again as it
/// was (T1806). An app of ours that was not started for this very call is given no launch for it
/// (backend-rune's launches.rs, `ask_for_windows`). Any other app does not know the word.
pub const WITHOUT_PRESS_IN_CALL: &str = "x-rouge-without-press";

/// In an open's platform data, `true`: in a new window, as the dock's Open Folder asks (T2760). Any other app
/// does not know the word.
pub const NEW_WINDOW_IN_CALL: &str = "x-rouge-new-window";

/// What a program started now is given for its window to come forward with the keyboard: `token`
/// under each of its names, or nothing without one.
pub fn token_environment(token: Option<&str>) -> BTreeMap<&'static str, String> {
    token.into_iter().flat_map(|t| TOKEN_VARIABLES.map(|name| (name, t.to_string()))).collect()
}

/// What `flatpak run` reads and removes: the start must not put a question of the system to the
/// person, who did not ask for it (T1734).
pub const WITHOUT_QUESTIONS_VARIABLE: &str = "ROUGE_START_WITHOUT_QUESTIONS";

/// What a start of `command` adds to its environment: the token of the person's press, and, for
/// `flatpak run` of a start that nobody pressed for, that it must not ask.
pub fn start_environment(command: &crate::apps::Command, token: Option<&str>, is_without_press: bool) -> BTreeMap<&'static str, String> {
    let mut given = token_environment(token);
    let is_flatpak_run = command.program.file_name().is_some_and(|name| name == "flatpak") && command.args.get(1).is_some_and(|a| a == b"run");
    if is_without_press && is_flatpak_run {
        given.insert(WITHOUT_QUESTIONS_VARIABLE, "1".to_string());
    }
    given
}

/// The token this process was started with.
pub fn own_token() -> Option<String> {
    std::env::var(TOKEN_VARIABLES[0]).ok().as_deref().and_then(token).map(str::to_string)
}

/// How long a launch's token waits for the window it is for: as long as the compositor counts the
/// press it stands for (desktop/compositor/docs/activation.md). A window shown later was not asked
/// for by that press.
pub const TOKEN_WAITS: Duration = Duration::from_secs(10);

/// A launch's activation token, kept for the next window shown. It has no `Debug`: its text is
/// never written to a log.
pub struct WaitingToken {
    text: String,
    since: Instant,
}

impl WaitingToken {
    pub fn new(text: String, now: Instant) -> Self {
        WaitingToken { text, since: now }
    }

    /// The token, unless it has waited too long.
    pub fn take(self, now: Instant) -> Option<String> {
        (now.saturating_duration_since(self.since) <= TOKEN_WAITS).then_some(self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caller(uid: u32, cgroup: &str) -> Caller {
        Caller { uid, cgroup: cgroup.into(), has_flatpak_info: false }
    }

    fn sandboxed(uid: u32, cgroup: &str) -> Caller {
        Caller { uid, cgroup: cgroup.into(), has_flatpak_info: true }
    }

    const TERMINAL: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice/app-org.gnome.Terminal-1234.scope";
    const FLATPAK: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-org.example.App-5678.scope";

    #[test]
    fn a_peer_is_the_expected_one_only_by_user_sandbox_and_exact_group() {
        let files = unit_cgroup(1000, &unit_name("com.rougeos.Files"));
        let read = |uid, cgroup: &str, has_flatpak_info| Read::Known(Caller { uid, cgroup: cgroup.into(), has_flatpak_info });
        assert!(is_peer(&read(1000, &files, false), 1000, Some(&files)));
        // Another user, a sandbox by its root, and any other group: a part of it, one below it, another app's.
        assert!(!is_peer(&read(1001, &files, false), 1000, Some(&files)));
        assert!(!is_peer(&read(1000, &files, true), 1000, Some(&files)));
        for other in [format!("{files}/below"), unit_cgroup(1000, &unit_name("com.rougeos.Settings")), "/".to_string()] {
            assert!(!is_peer(&read(1000, &other, false), 1000, Some(&files)), "{other}");
        }
        // A Flatpak's group is not taken, even where it is the group expected.
        let sandbox = "/user.slice/app-flatpak-org.example.A-1.scope";
        assert!(!is_peer(&read(1000, sandbox, false), 1000, Some(sandbox)));
        // Not known, on either side.
        assert!(!is_peer(&read(1000, &files, false), 1000, None));
        for unknown in [Read::Unreadable, Read::Ended, Read::Gone, Read::Transport, Read::Stalled, Read::Copy, Read::NotListed] {
            assert!(!is_peer(&unknown, 1000, Some(&files)), "{}", unknown.kind());
        }
    }

    #[test]
    fn a_caller_is_refused_unless_known_the_same_user_and_unsandboxed() {
        assert_eq!(check_caller(Some(&caller(1000, TERMINAL)), 1000), Ok(()));
        assert_eq!(check_caller(None, 1000), Err(Refusal::UnknownCaller));
        assert_eq!(check_caller(Some(&caller(1001, TERMINAL)), 1000), Err(Refusal::OtherUser));
        assert_eq!(check_caller(Some(&caller(1000, FLATPAK)), 1000), Err(Refusal::Sandboxed));
        // Below the scope too: a sandbox's helper in a group of its own under it.
        assert_eq!(check_caller(Some(&caller(1000, &format!("{FLATPAK}/helper"))), 1000), Err(Refusal::Sandboxed));
        // A name that only contains it is not a sandbox's.
        assert_eq!(check_caller(Some(&caller(1000, "/user.slice/app.slice/app-not-app-flatpak-x.scope")), 1000), Ok(()));
    }

    #[test]
    fn the_cgroup_is_the_unified_line() {
        assert_eq!(cgroup_of("0::/user.slice/a.scope\n").as_deref(), Some("/user.slice/a.scope"));
        // Control groups v2 only: a file of more than its one line is not read.
        assert_eq!(cgroup_of("1:name=systemd:/x\n0::/y\n"), None);
        assert_eq!(cgroup_of("1:cpu:/x\n"), None);
        assert_eq!(cgroup_of("0::relative\n"), None);
    }

    #[test]
    fn a_caller_gets_ten_calls_a_second() {
        let mut r = Rate::default();
        let t = Instant::now();
        for i in 0..MAX_PER_SECOND {
            assert_eq!(r.allow("/a", t + Duration::from_millis(i as u64)), Ok(()));
        }
        assert_eq!(r.allow("/a", t + Duration::from_millis(500)), Err(Refusal::TooFast));
        // Another caller has its own.
        assert_eq!(r.allow("/b", t + Duration::from_millis(500)), Ok(()));
        // A second after the first call, one more, and no other.
        assert_eq!(r.allow("/a", t + Duration::from_millis(1000)), Ok(()));
        assert_eq!(r.allow("/a", t + Duration::from_millis(1000)), Err(Refusal::TooFast));
        // The callers of the last second only are held.
        let _ = r.allow("/c", t + Duration::from_secs(10));
        assert_eq!(r.calls.len(), 1);
    }

    #[test]
    fn an_open_takes_local_file_uris_within_bounds() {
        let open = |u: &[&str]| check_open(&u.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(open(&[]), Ok(Launch::Activate));
        assert_eq!(open(&["file:///home/a/Documents"]), Ok(Launch::Open { paths: vec!["/home/a/Documents".into()], is_in_new_window: false }));
        // The path as given: `..` and `.` are the file system's to resolve (a link on the way
        // makes `/a/link/../x` another file than `/a/x`), and so is a trailing slash.
        assert_eq!(open(&["FILE://localhost/home/a%20b/./c/../d"]), Ok(Launch::Open { paths: vec!["/home/a b/./c/../d".into()], is_in_new_window: false }));
        assert_eq!(open(&["file:///a/link/../x"]), Ok(Launch::Open { paths: vec!["/a/link/../x".into()], is_in_new_window: false }));
        assert_eq!(open(&["file:////a//b/"]), Ok(Launch::Open { paths: vec!["//a//b/".into()], is_in_new_window: false }));
        let many: Vec<String> = (0..=MAX_URIS).map(|i| format!("file:///f{i}")).collect();
        assert_eq!(check_open(&many), Err(Refusal::TooMany));
        assert!(check_open(&many[..MAX_URIS]).is_ok());
        // The bound is the path's, its escapes decoded; the URI's is what that path can take
        // escaped, every byte as three.
        let longest = format!("/{}", "a".repeat(MAX_PATH_BYTES - 1));
        assert!(open(&[&format!("file://{longest}")]).is_ok());
        assert_eq!(open(&[&format!("file://{longest}a")]), Err(Refusal::TooLong));
        assert_eq!(open(&[&format!("file:///{}", "%61".repeat(MAX_PATH_BYTES))]), Err(Refusal::TooLong));
        assert_eq!(open(&[&format!("file:///{}", "a".repeat(MAX_URI_BYTES))]), Err(Refusal::TooLong));
        for bad in ["https://example.com/", "file://otherhost/etc", "file:relative", "smb://h/s", "/home/a", "file://"] {
            assert_eq!(open(&[bad]), Err(Refusal::NotAFile), "{bad}");
        }
        // Two hexadecimal digits exactly after a `%`; a NUL; a character a URI must escape, raw
        // (a space, a control character, `"<>\\^`{|}`).
        for bad in ["file:///a%00b", "file:///a%zz", "file:///a%2", "file:///a%+f", "file:///a%-1", "file:///a% f",
                    "file:///my report", "file:///a\tb", "file:///a\nb", "file:///a<b", "file:///a\\b", "file:///a{b}", "file:///a|b", "file:///a^b", "file:///a`b", "file:///a\"b"] {
            assert_eq!(open(&[bad]), Err(Refusal::BadPath), "{bad}");
        }
        // Bytes that are not UTF-8 once decoded are passed on as they are: a lone byte, a
        // sequence cut short, an overlong one (no slash of it), a surrogate's.
        let bytes = |b: &[u8]| OsString::from_vec(b.to_vec());
        for (uri, path) in [("file:///%FF", &b"/\xff"[..]), ("file:///a/%ff%fe", b"/a/\xff\xfe"), ("file:///caf%C3", b"/caf\xc3"), ("file:///%C0%AF", b"/\xc0\xaf"), ("file:///%ED%A0%80", b"/\xed\xa0\x80")] {
            assert_eq!(open(&[uri]), Ok(Launch::Open { paths: vec![bytes(path)], is_in_new_window: false }), "{uri}");
        }
        // The bounds and the refused bytes are the same for them.
        for bad in ["file:///%FF%00", "file:///%FF%2F", "file:///%FF b"] {
            assert_eq!(open(&[bad]), Err(Refusal::BadPath), "{bad}");
        }
        assert_eq!(open(&[&format!("file:///{}", "%FF".repeat(MAX_PATH_BYTES))]), Err(Refusal::TooLong));
        // A real U+FFFD is text: passed on as it is, escaped or raw.
        assert_eq!(open(&["file:///a/%EF%BF%BD"]), Ok(Launch::Open { paths: vec!["/a/\u{fffd}".into()], is_in_new_window: false }));
        assert_eq!(open(&["file:///a/\u{fffd}"]), Ok(Launch::Open { paths: vec!["/a/\u{fffd}".into()], is_in_new_window: false }));
        // One name that is not text keeps no other from opening, and their order is kept.
        assert_eq!(open(&["file:///ok", "file:///%FF", "file:///b"]), Ok(Launch::Open { paths: vec!["/ok".into(), bytes(b"/\xff"), "/b".into()], is_in_new_window: false }));
        // Raw characters beyond ASCII are taken as their UTF-8 (an IRI's).
        assert_eq!(open(&["file:///caf\u{e9}"]), Ok(Launch::Open { paths: vec!["/caf\u{e9}".into()], is_in_new_window: false }));
        assert_eq!(open(&["file:///a?x=1"]), Err(Refusal::NotAFile));
        assert_eq!(open(&["file:///a#b"]), Err(Refusal::NotAFile));
        // One bad URI refuses the whole call.
        assert_eq!(open(&["file:///ok", "https://x"]), Err(Refusal::NotAFile));
    }

    #[test]
    fn a_link_is_opened_alone_and_within_its_bounds() {
        let schemes = ["one".to_string(), "x-two.b+c".to_string()];
        let check = |u: &[&str]| check_link(&u.iter().map(|s| s.to_string()).collect::<Vec<_>>(), &schemes);
        let taken = |uri: &str| Some(Ok(Launch::Link { uri: uri.into() }));
        for uri in ["one:page?a=b", "one:", "ONE:Page", "x-two.b+c://h/p#f"] {
            assert_eq!(check(&[uri]), taken(uri));
        }
        // Another scheme, or none: judged as an open of files, as if no link could be opened.
        for other in ["file:///one:", "https://one:1/", "one", "/one:page", "xone:a", ""] {
            assert_eq!(check(&[other]), None, "{other}");
        }
        assert_eq!(check(&[]), None);
        assert_eq!(check_link(&["one:a".into()], &[]), None);
        // Beside another link, or a file: neither is opened.
        for several in [&["one:a", "one:b"][..], &["file:///a", "one:b"], &["one:a", "file:///b"]] {
            assert_eq!(check(several), Some(Err(Refusal::BadLink)), "{several:?}");
        }
        let longest = format!("one:{}", "a".repeat(MAX_LINK_BYTES - 4));
        assert_eq!(check(&[&longest]), taken(&longest));
        for bad in [format!("{longest}a").as_str(), "one:a b", "one:a\nb", "one:\0", "one:\u{7f}", "one:caf\u{e9}", "one:\u{202e}"] {
            assert_eq!(check(&[bad]), Some(Err(Refusal::BadLink)), "{bad:?}");
        }
        for scheme in ["one", "x-two.b+c", "a"] {
            assert!(is_link_scheme(scheme), "{scheme}");
        }
        for bad in ["", "file", "1a", "-a", "Ab", "a b", "a:", "a/b", "\u{e9}", "a".repeat(64).as_str()] {
            assert!(!is_link_scheme(bad), "{bad}");
        }
    }

    #[test]
    fn a_starts_own_open_has_the_same_bounds() {
        let own = |p: &[&str]| check_own_open(&p.iter().map(OsString::from).collect::<Vec<_>>());
        assert_eq!(own(&["/a/./b/../c"]), Ok(Launch::Open { paths: vec!["/a/./b/../c".into()], is_in_new_window: false }));
        assert_eq!(own(&["relative"]), Err(Refusal::BadPath));
        assert_eq!(own(&["/a\0b"]), Err(Refusal::BadPath));
        assert_eq!(own(&[]), Ok(Launch::Activate));
        assert_eq!(check_own_open(&vec!["/a".into(); MAX_URIS + 1]), Err(Refusal::TooMany));
        assert_eq!(own(&[&format!("/{}", "a".repeat(MAX_PATH_BYTES))]), Err(Refusal::TooLong));
        // What a start takes, its handing over takes: the path as a URI, every byte escaped
        // that must be, passes the open's bounds and comes back the same.
        let wide = format!("/{}", vec!["\u{e9}".repeat(100); 7].join("/"));
        let longest = format!("/{}", "\u{e9}".repeat((MAX_PATH_BYTES - 1) / 2));
        for p in [wide.as_str(), longest.as_str(), "/a b/%/?#/\u{1F600}"] {
            assert_eq!(own(&[p]), Ok(Launch::Open { paths: vec![p.into()], is_in_new_window: false }), "{p}");
            assert_eq!(check_open(&[file_uri(p.as_ref())]), Ok(Launch::Open { paths: vec![p.into()], is_in_new_window: false }), "{p}");
        }
        let odd = OsString::from_vec(b"/caf\xe9 %/\xff".to_vec());
        for taken in [check_own_open(std::slice::from_ref(&odd)), check_open(&[file_uri(&odd)])] {
            assert_eq!(taken, Ok(Launch::Open { paths: vec![odd.clone()], is_in_new_window: false }));
        }
    }

    #[test]
    fn an_action_is_exported_with_its_input() {
        let exported = parse_actions("new-window,go-to:text").unwrap();
        assert_eq!(check_action("new-window", &[], &exported), Ok(Launch::Action { name: "new-window".into(), input: None }));
        assert_eq!(check_action("go-to", &[Param::Text("/a".into())], &exported), Ok(Launch::Action { name: "go-to".into(), input: Some("/a".into()) }));
        assert_eq!(check_action("delete-all", &[], &exported), Err(Refusal::UnknownAction));
        assert_eq!(check_action("new-window", &[Param::Text("x".into())], &exported), Err(Refusal::BadInput));
        assert_eq!(check_action("go-to", &[], &exported), Err(Refusal::BadInput));
        assert_eq!(check_action("go-to", &[Param::Other], &exported), Err(Refusal::BadInput));
        assert_eq!(check_action("go-to", &[Param::Text("a".into()), Param::Text("b".into())], &exported), Err(Refusal::BadInput));
        assert_eq!(check_action("go-to", &[Param::Text("a\0b".into())], &exported), Err(Refusal::BadInput));
        assert_eq!(check_action("go-to", &[Param::Text("a".repeat(MAX_INPUT_BYTES + 1))], &exported), Err(Refusal::TooLong));
        assert_eq!(check_action(&"a".repeat(MAX_ACTION_NAME_BYTES + 1), &[], &exported), Err(Refusal::TooLong));
        assert!(parse_actions("bad name").is_err());
        assert!(parse_actions("a:number").is_err());
        assert_eq!(parse_actions("").unwrap(), vec![]);
        // An empty entry, and a name twice, are malformed.
        for bad in ["new-window,,go-to:text", "new-window,", ",new-window", ",", "go,go:text", "go,go"] {
            assert!(parse_actions(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_what_proves_it_is_taken_for_a_program_that_never_ran() {
        for name in ["org.freedesktop.systemd1.UnitExists", "org.freedesktop.DBus.Error.InvalidArgs", "org.freedesktop.DBus.Error.NameHasNoOwner"] {
            assert!(proves_no_start(Some(name)), "{name}");
        }
        for name in [None, Some("org.freedesktop.DBus.Error.NoMemory"), Some("org.freedesktop.DBus.Error.NoReply"), Some("org.freedesktop.DBus.Error.Disconnected"), Some("System.Error.EIO"), Some("InvalidArgs")] {
            assert!(!proves_no_start(name), "{name:?}");
        }
        assert!(["failed", "dependency", "skipped"].into_iter().all(never_ran));
        assert!(!["done", "canceled", "timeout", "collected", "", "a new one"].into_iter().any(never_ran));
    }

    #[test]
    fn the_unit_is_named_as_systemd_escapes() {
        assert_eq!(unit_name("com.rougeos.Files"), "app-com.rougeos.Files.service");
        assert_eq!(unit_name("com.rougeos.my-app"), "app-com.rougeos.my\\x2dapp.service");
        assert_eq!(systemd_escape(".x/y z"), "\\x2ex-y\\x20z");
        assert_eq!(start_unit_name("com.rougeos.my-app", 7), "app-com.rougeos.my\\x2dapp@7.service");
        assert_eq!(start_unit_name(".é@", 7), "app-\\x2e\\xc3\\xa9\\x40@7.service");
        // Cut between characters, never within one's escape.
        let long = start_unit_name(&"-".repeat(200), u64::MAX);
        assert!(long.len() <= MAX_UNIT_NAME_BYTES && long.len() > MAX_UNIT_NAME_BYTES - 4);
        assert_eq!(long.replace("\\x2d", ""), format!("app-@{}.service", u64::MAX));
    }

    #[test]
    fn a_second_start_hands_its_launch_only_to_the_apps_own_process() {
        let unit = unit_name("com.rougeos.Files");
        let in_unit = format!("/user.slice/user-1000.slice/user@1000.service/app.slice/{unit}");
        assert_eq!(check_owner(Some(&caller(1000, &in_unit)), 1000, Some(&unit)), Ok(()));
        assert_eq!(check_owner(None, 1000, Some(&unit)), Err(OwnerRefusal::Unknown));
        assert_eq!(check_owner(Some(&caller(1001, &in_unit)), 1000, Some(&unit)), Err(OwnerRefusal::OtherUser));
        // A program that took the name first: a terminal's scope, a unit of the same name in
        // another slice (a sandbox with the same id is below).
        for other in [TERMINAL, &format!("/user.slice/user-1000.slice/user@1000.service/session.slice/{unit}")] {
            assert_eq!(check_owner(Some(&caller(1000, other)), 1000, Some(&unit)), Err(OwnerRefusal::NotTheUnit(other.to_string())), "{other}");
        }
        // The unit's own group, whole: the same two last parts under another group are not it.
        for other in [format!("/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-x-1.scope/app.slice/{unit}"),
                      format!("/x/app.slice/{unit}"), format!("/user.slice/user-1001.slice/user@1001.service/app.slice/{unit}")] {
            assert!(check_owner(Some(&caller(1000, &other)), 1000, Some(&unit)).is_err(), "{other}");
        }
        // A sandboxed owner, with the unit or without.
        assert_eq!(check_owner(Some(&caller(1000, FLATPAK)), 1000, None), Err(OwnerRefusal::Sandboxed(FLATPAK.into())));
        assert_eq!(check_owner(Some(&sandboxed(1000, &in_unit)), 1000, Some(&unit)), Err(OwnerRefusal::Sandboxed(in_unit.clone())));
        assert_eq!(check_owner(Some(&sandboxed(1000, TERMINAL)), 1000, None), Err(OwnerRefusal::Sandboxed(TERMINAL.into())));
        // Off the image, the same user.
        assert_eq!(check_owner(Some(&caller(1000, TERMINAL)), 1000, None), Ok(()));
        assert_eq!(check_owner(Some(&caller(1001, TERMINAL)), 1000, None), Err(OwnerRefusal::OtherUser));
    }

    #[test]
    fn a_sandbox_is_told_by_its_flatpak_info_and_by_any_part_of_its_group() {
        assert_eq!(check_caller(Some(&sandboxed(1000, TERMINAL)), 1000), Err(Refusal::Sandboxed));
        // An older Flatpak's scope, without `app-`.
        assert_eq!(check_caller(Some(&caller(1000, "/user.slice/user-1000.slice/user@1000.service/app.slice/flatpak-org.example.App-7.scope")), 1000), Err(Refusal::Sandboxed));
        assert_eq!(check_caller(Some(&caller(1000, "/user.slice/app.slice/app-not-flatpak-x.scope")), 1000), Ok(()));
    }

    #[test]
    fn a_group_is_its_one_line_exactly() {
        // A name with a line break in it can't pass for another group, or for a unit's.
        for bad in ["0::/a/app-x.service\nx\n", "0::/a\n0::/b\n", "0::/a", "", "\n", "0::/a\n\n"] {
            assert_eq!(cgroup_of(bad), None, "{bad:?}");
        }
        assert_eq!(cgroup_of("0::/a\n").as_deref(), Some("/a"));
    }

    #[test]
    fn the_questions_about_callers_have_a_bound_for_all_of_them() {
        let mut q = Questions::default();
        let t = Instant::now();
        let asked = (0..MAX_QUESTIONS_PER_SECOND + 30).filter(|_| q.allow(t).is_ok()).count();
        assert_eq!(asked, MAX_QUESTIONS_PER_SECOND);
        assert_eq!(q.allow(t), Err(Refusal::TooFast));
        assert_eq!(q.allow(t + Duration::from_secs(1)), Ok(()));
        // A time before the last is no panic.
        assert!(q.allow(t).is_ok());
    }

    #[test]
    fn each_method_has_its_body_bound_before_anything_is_decoded() {
        assert_eq!(check_body("Activate", MAX_PLATFORM_DATA_BYTES + 8), Ok(()));
        assert_eq!(check_body("Activate", MAX_PLATFORM_DATA_BYTES + 9), Err(Refusal::TooLong));
        let action = MAX_ACTION_NAME_BYTES + MAX_INPUT_BYTES + MAX_PLATFORM_DATA_BYTES + 64;
        assert_eq!(check_body("ActivateAction", action), Ok(()));
        assert_eq!(check_body("ActivateAction", action + 1), Err(Refusal::TooLong));
        assert_eq!(check_body("Open", MAX_BODY_BYTES), Ok(()));
        assert_eq!(check_body("Open", MAX_BODY_BYTES + 1), Err(Refusal::TooLong));
        // The platform data may start up to 3 bytes of padding after what comes before it.
        assert_eq!(check_platform_data(MAX_PLATFORM_DATA_BYTES + 3), Ok(()));
        assert_eq!(check_platform_data(MAX_PLATFORM_DATA_BYTES + 4), Err(Refusal::TooLong));
    }

    #[test]
    fn an_action_is_found_by_its_name_before_its_input_is_read() {
        let exported = parse_actions("new-window,go-to:text").unwrap();
        assert_eq!(find_action("go-to", &exported).map(|a| a.input), Ok(ActionInput::Text));
        assert_eq!(find_action("delete-all", &exported).err(), Some(Refusal::UnknownAction));
        assert_eq!(find_action(&"a".repeat(MAX_ACTION_NAME_BYTES + 1), &exported).err(), Some(Refusal::TooLong));
        assert_eq!(find_action("x", &[]).err(), Some(Refusal::UnknownAction));
    }

    #[test]
    fn a_group_is_read_as_written() {
        // A trailing blank is part of the name: no two groups read as one.
        assert_eq!(cgroup_of("0::/a/app-x.service \n").as_deref(), Some("/a/app-x.service "));
    }

    #[test]
    fn the_rate_has_a_bound_for_all_callers_and_for_its_table() {
        let mut r = Rate::default();
        let t = Instant::now();
        let mut accepted = 0;
        for i in 0..(MAX_PER_SECOND_ALL + 20) {
            if r.allow(&format!("/c{i}"), t).is_ok() {
                accepted += 1;
            }
        }
        assert_eq!(accepted, MAX_PER_SECOND_ALL);
        // A second later, the table holds only that second's callers, never more than its bound.
        assert_eq!(r.allow("/later", t + Duration::from_secs(1)), Ok(()));
        assert!(r.calls.len() <= MAX_PER_SECOND_ALL);
        // A time before the last is no panic.
        assert_eq!(r.allow("/later", t), Ok(()));
    }

    #[test]
    fn an_encoded_slash_is_refused() {
        for bad in ["file:///home/a%2Fb", "file:///home/a%2fb"] {
            assert_eq!(check_open(&[bad.to_string()]), Err(Refusal::BadPath), "{bad}");
        }
        // `..` written escaped is passed on as `..`, like `..` itself.
        assert_eq!(check_open(&["file:///home/a/%2e%2e/b".to_string()]), Ok(Launch::Open { paths: vec!["/home/a/../b".into()], is_in_new_window: false }));
    }

    #[test]
    fn a_refusal_is_remembered_only_from_an_answer_about_the_caller() {
        let sandboxed = Read::Known(caller(1000, FLATPAK));
        let other = Read::Known(caller(1001, TERMINAL));
        for read in [&sandboxed, &other] {
            assert!(check_caller(read.caller(), 1000).is_err(), "{read:?}");
            assert!(is_remembered(read), "{read:?}");
        }
        // Our own connection failed, the caller had gone, or its process could not be read (which
        // may pass): refused this time, never remembered, so that the caller is taken on its next
        // call once it can be read.
        for read in [&Read::Transport, &Read::Gone, &Read::Unreadable, &Read::Ended] {
            assert_eq!(check_caller(read.caller(), 1000), Err(Refusal::UnknownCaller));
            assert!(!is_remembered(read), "{read:?}");
        }
    }

    #[test]
    fn a_caller_is_known_by_its_unique_name_allowed_refused_or_refused_a_while() {
        let t = Instant::now();
        let mut v = Verdicts::default();
        let ok = Read::Known(caller(1000, TERMINAL));
        let sandboxed = Read::Known(caller(1000, FLATPAK));
        v.note(":1.4", &ok, &check_read(&ok, 1000), t);
        v.note(":1.5", &sandboxed, &check_read(&sandboxed, 1000), t);
        v.note(":1.6", &Read::Unreadable, &check_read(&Read::Unreadable, 1000), t);
        v.note(":1.7", &Read::Stalled, &check_read(&Read::Stalled, 1000), t);
        assert_eq!(v.known(":1.4", t), Known::Allowed(TERMINAL.into()));
        assert_eq!(v.known(":1.5", t), Known::Refused(Refusal::Sandboxed));
        assert_eq!(v.known(":1.6", t), Known::Refused(Refusal::UnknownCaller));
        assert_eq!(v.known(":1.7", t), Known::Refused(Refusal::CallerStalled));
        assert_eq!(v.known(":1.8", t), Known::Ask);
        // A second on, the two that were not read are asked about again; the others never are.
        let later = t + ASK_AGAIN_AFTER;
        assert_eq!(v.known(":1.6", later), Known::Ask);
        assert_eq!(v.known(":1.7", later), Known::Ask);
        assert_eq!(v.known(":1.4", later + Duration::from_secs(3600)), Known::Allowed(TERMINAL.into()));
        assert_eq!(v.known(":1.5", later + Duration::from_secs(3600)), Known::Refused(Refusal::Sandboxed));
        // Read at last, the caller is known by that read from then on.
        v.note(":1.6", &ok, &check_read(&ok, 1000), later);
        assert_eq!(v.known(":1.6", later), Known::Allowed(TERMINAL.into()));
    }

    #[test]
    fn a_caller_sees_our_root_only_in_our_mount_namespace_at_its_root() {
        use std::path::Path;
        let ours = Path::new("mnt:[4026531841]");
        assert!(is_our_root(ours, Path::new("/"), Some(ours)));
        // A chroot in our namespace.
        assert!(!is_our_root(ours, Path::new("/home/u/jail"), Some(ours)));
        // A namespace of its own, whose root reads as `/` from ours.
        assert!(!is_our_root(Path::new("mnt:[4026532999]"), Path::new("/"), Some(ours)));
        // Ours not read: every caller's root is looked under.
        assert!(!is_our_root(ours, Path::new("/"), None));
    }

    #[test]
    fn a_user_namespace_of_our_own_maps_our_user_alone() {
        // As systemd makes it for a person's program with a private /tmp.
        assert!(is_in_own_user_namespace("       501        501          1\n", 501, false));
        // The same map in a Flatpak's sandbox, or where our own root could not be read.
        assert!(!is_in_own_user_namespace("       501        501          1\n", 501, true));
        // The system's own, another user's, root's in a container, a range, two lines, nothing.
        for other in ["         0          0 4294967295\n", "1000 1000 1\n", "0 501 1\n", "501 501 2\n", "501 501 1\n502 502 1\n", "0 0 1\n501 501 1\n", "501 501\n", ""] {
            assert!(!is_in_own_user_namespace(other, 501, false), "{other:?}");
        }
    }

    #[test]
    fn a_sandboxed_app_takes_its_copies_and_nobody_else() {
        assert_eq!(check_read(&Read::Copy, 1000), Ok(()));
        assert_eq!(check_read(&Read::NotListed, 1000), Err(Refusal::NotACopy));
        assert_eq!(check_read(&Read::Unreadable, 1000), Err(Refusal::UnknownCaller));
        assert_eq!(check_owner_read(&Read::Copy, 1000, None), Ok(()));
        assert_eq!(check_owner_read(&Read::NotListed, 1000, None), Err(OwnerRefusal::NotACopy));
        assert_eq!(check_owner_read(&Read::Unreadable, 1000, None), Err(OwnerRefusal::Unknown));
        // Outside a sandbox the owner is judged as before.
        assert_eq!(check_owner_read(&Read::Known(caller(1000, TERMINAL)), 1000, None), Ok(()));
        assert!(matches!(check_owner_read(&Read::Known(caller(1000, FLATPAK)), 1000, None), Err(OwnerRefusal::Sandboxed(_))));
    }

    #[test]
    fn a_copy_and_one_not_listed_are_remembered_and_a_failed_look_is_not() {
        let (mut v, t) = (Verdicts::default(), Instant::now());
        for (name, read) in [(":1.1", Read::Copy), (":1.2", Read::NotListed), (":1.3", Read::Unreadable)] {
            v.note(name, &read, &check_read(&read, 1000), t);
        }
        let later = t + ASK_AGAIN_AFTER;
        assert_eq!(v.known(":1.1", later), Known::Allowed(COPIES.into()));
        assert_eq!(v.known(":1.2", later), Known::Refused(Refusal::NotACopy));
        assert_eq!(v.known(":1.3", t), Known::Refused(Refusal::UnknownCaller));
        assert_eq!(v.known(":1.3", later), Known::Ask);
    }

    #[test]
    fn copies_are_counted_one_by_one_and_all_together() {
        let (mut rate, t) = (Rate::default(), Instant::now());
        let mut call = |n: usize| rate.allow(rate_key(COPIES, &format!(":1.{n}")), t);
        for n in 0..MAX_PER_SECOND_ALL {
            assert_eq!(call(n), Ok(()), "copy {n}");
        }
        assert_eq!(call(MAX_PER_SECOND_ALL), Err(Refusal::TooFast));
        assert_eq!(rate_key(TERMINAL, ":1.7"), TERMINAL);
    }

    #[test]
    fn a_sandbox_is_named_by_its_application_part() {
        assert_eq!(flatpak_app_id("[Application]\nname=com.example.App\nruntime=x\n\n[Instance]\nname=no\n"), Some("com.example.App"));
        for other in ["", "name=com.example.App\n", "[Instance]\nname=no\n", "[Application]\nname=\n", "[Runtime]\nname=no\n[Application]\nruntime=x\n"] {
            assert_eq!(flatpak_app_id(other), None, "{other:?}");
        }
    }

    #[test]
    fn a_unique_name_and_a_bus_id_can_name_no_path() {
        assert!(is_unique_name(":1.42") && is_unique_name(":12.0"));
        for other in ["", ":", ":1", ":1.", ":.1", "1.42", ":1.4.2", ":1.4/2", ":1../x", "../:1.2", ":1.a", ":1.2\0", "com.example.App", ":1.2 "] {
            assert!(!is_unique_name(other), "{other:?}");
        }
        assert!(!is_unique_name(&format!(":1.{}", "2".repeat(64))));
        assert!(is_bus_id("a65526880f3f0dbf1982520b6b2b7ec4"));
        for other in ["", "a65526880f3f0dbf1982520b6b2b7ec", "a65526880f3f0dbf1982520b6b2b7ec/", "../26880f3f0dbf1982520b6b2b7ec4aa"] {
            assert!(!is_bus_id(other), "{other:?}");
        }
    }

    #[test]
    fn a_bus_proxy_is_told_by_its_whole_name() {
        assert!(is_bus_proxy("xdg-dbus-proxy\n"));
        for other in ["xdg-dbus-prox\n", "xdg-dbus-proxy2\n", " xdg-dbus-proxy\n", "bash\n", ""] {
            assert!(!is_bus_proxy(other), "{other:?}");
        }
    }

    #[test]
    fn being_full_forgets_the_oldest_and_never_turns_a_refusal_into_an_allowance() {
        let t = Instant::now();
        let mut v = Verdicts::default();
        let ok = Read::Known(caller(1000, TERMINAL));
        let other = Read::Known(caller(1001, TERMINAL));
        v.note(":1.1", &other, &check_read(&other, 1000), t);
        v.note(":1.2", &Read::Unreadable, &check_read(&Read::Unreadable, 1000), t);
        v.note(":1.3", &ok, &check_read(&ok, 1000), t);
        for i in 0..(MAX_VERDICTS + 10) {
            let name = format!(":2.{i}");
            v.note(&name, &other, &check_read(&other, 1000), t);
            v.note(&name, &Read::Gone, &check_read(&Read::Gone, 1000), t);
            v.note(&format!(":3.{i}"), &ok, &check_read(&ok, 1000), t);
        }
        for kept in [&v.allowed.values.len(), &v.refused.values.len(), &v.recent.values.len()] {
            assert!(*kept <= MAX_VERDICTS);
        }
        // Forgotten, each is asked about again: none is allowed without a read.
        for name in [":1.1", ":1.2", ":1.3"] {
            assert_eq!(v.known(name, t), Known::Ask, "{name}");
        }
        assert_eq!(v.known(&format!(":2.{}", MAX_VERDICTS + 9), t), Known::Refused(Refusal::OtherUser));
        assert_eq!(v.known(&format!(":3.{}", MAX_VERDICTS + 9), t), Known::Allowed(TERMINAL.into()));
    }

    #[test]
    fn a_start_nobody_pressed_for_tells_flatpak_run_alone_that_it_must_not_ask() {
        let command = |program: &str, args: &[&str]| crate::apps::Command {
            program: program.into(),
            args: args.iter().map(|a| a.as_bytes().to_vec()).collect(),
            is_name_text: true,
            dir: "/".into(),
            env: Vec::new(),
        };
        let flatpak = command("/usr/bin/flatpak", &["/usr/bin/flatpak", "run", "org.example.App"]);
        let asks_not = BTreeMap::from([(WITHOUT_QUESTIONS_VARIABLE, "1".to_string())]);
        assert_eq!(start_environment(&flatpak, None, true), asks_not);
        assert!(start_environment(&flatpak, None, false).is_empty());
        for other in [command("/usr/bin/rouge-files", &["rouge-files", "run"]), command("/usr/bin/flatpak", &["flatpak", "info", "org.example.App"])] {
            assert!(start_environment(&other, None, true).is_empty(), "{other:?}");
        }
    }

    #[test]
    fn a_token_is_visible_ascii_of_at_most_4096_bytes_both_ways() {
        assert_eq!(token("abc-123_x.Y"), Some("abc-123_x.Y"));
        assert_eq!(token(&"a".repeat(4096)).map(str::len), Some(4096));
        for bad in ["", &"a".repeat(4097), "a b", "a\nb", "a\0b", "caf\u{e9}"] {
            assert_eq!(token(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_program_is_given_the_token_under_each_name_or_none() {
        let both = [("DESKTOP_STARTUP_ID", "t".to_string()), ("XDG_ACTIVATION_TOKEN", "t".to_string())];
        assert_eq!(token_environment(Some("t")), BTreeMap::from(both));
        assert!(token_environment(None).is_empty());
    }

    #[test]
    fn a_units_run_that_started_is_told_from_one_that_never_did() {
        // As it stops: what decides whose a held call is.
        let stops = |left_inactive, became_active, main_began| UnitRun { is_over: false, left_inactive, became_inactive: 50, became_active, main_began };
        // Its first run, or one after a run that had its name.
        assert!(!stops(100, 0, 110).did_start() && !stops(300, 150, 310).did_start());
        // It had its name, and ended: closed, or crashed later.
        assert!(stops(100, 150, 110).did_start());
        // No process could be begun this time: the manager forgets the one before as it starts the unit.
        assert!(!stops(300, 150, 0).did_start());
        assert!(!UnitRun::default().did_start());
        // Not over yet: a terminal is told nothing.
        assert!(!stops(100, 0, 110).failed_to_start_since(40));

        // Over, asked for at 90.
        let over = |left_inactive, became_inactive, became_active, main_began| UnitRun { is_over: true, left_inactive, became_inactive, became_active, main_began }.failed_to_start_since(90);
        assert!(over(100, 200, 0, 110) && over(100, 200, 50, 110));
        // Its program could not begin.
        assert!(over(100, 120, 0, 0) && over(100, 120, 50, 0));
        // It had started, and closed; or crashed, and waits to be restarted.
        assert!(!over(100, 200, 150, 110) && !over(250, 200, 150, 110));
        // It never started, and waits to be restarted.
        assert!(over(250, 200, 50, 110));
        // It ended before the unit was asked for.
        assert!(!over(70, 90, 0, 75) && !over(70, 80, 0, 0));
        assert!(!UnitRun { is_over: true, ..UnitRun::default() }.failed_to_start_since(0));
    }

    #[test]
    fn a_run_is_over_when_its_unit_is_down_or_waits_to_be_restarted() {
        for (active, sub) in [("inactive", "dead"), ("failed", "failed"), ("activating", "auto-restart"), ("activating", "auto-restart-queued")] {
            assert!(is_run_over(active, sub), "{active} {sub}");
        }
        for (active, sub) in [("activating", "start"), ("active", "running"), ("deactivating", "stop-post"), ("deactivating", "stop-sigterm"), ("", "")] {
            assert!(!is_run_over(active, sub), "{active} {sub}");
        }
    }

    #[test]
    fn a_unit_whose_app_never_owns_its_name_is_asked_for_six_times_in_ten_seconds() {
        assert_eq!(unit_again_after(1), Duration::from_millis(200));
        assert_eq!(unit_again_after(2), Duration::from_millis(400));
        let (mut at, mut asked) = (Duration::ZERO, 1);
        while at + unit_again_after(asked) < Duration::from_secs(10) {
            at += unit_again_after(asked);
            asked += 1;
        }
        assert_eq!(asked, 6);
        // However often: a wait, never an overflow.
        assert!(unit_again_after(u32::MAX) >= Duration::from_secs(10) && unit_again_after(0) == unit_again_after(1));
    }

    #[test]
    fn a_start_on_the_image_from_outside_the_unit_goes_through_the_unit() {
        let unit = unit_name("com.rougeos.Files");
        let in_unit = format!("/user.slice/user-1000.slice/user@1000.service/app.slice/{unit}");
        assert_eq!(route(Some(&in_unit), 1000, Some(&unit)), Route::Claim);
        assert_eq!(route(Some(TERMINAL), 1000, Some(&unit)), Route::ThroughUnit);
        // Its own group not read: refused at once, never sent through the unit to wait for itself.
        assert_eq!(route(None, 1000, Some(&unit)), Route::Unknown);
        assert_eq!(route(Some(TERMINAL), 1000, None), Route::Claim);
        assert_eq!(route(None, 1000, None), Route::Claim);
    }

    #[test]
    fn a_process_that_crashed_or_was_killed_is_dying_until_it_is_gone() {
        let thread = |state: &str, dumping: Option<u32>| {
            let memory = dumping.map(|n| format!("VmPeak:\t  900 kB\nVmSize:\t  800 kB\nCoreDumping:\t{n}\n")).unwrap_or_default();
            format!("Name:\tVmSize: 1\nState:\t{state}\nPid:\t7\n{memory}Threads:\t2\n")
        };
        let (runs, sleeps) = (thread("R (running)", Some(0)), thread("S (sleeping)", Some(0)));
        let (dumped, freed, ended) = (thread("D (disk sleep)", Some(1)), thread("R (running)", None), thread("Z (zombie)", None));
        assert!(!is_dying([runs.clone(), sleeps.clone()], [], false));
        assert!(is_dying([dumped.clone(), dumped.clone()], [], false), "its memory is being written out");
        assert!(is_dying([freed.clone()], [], false), "its memory is being let go");
        assert!(is_dying([ended.clone(), freed], [], false), "the same, its first thread gone before");
        assert!(!is_dying([ended.clone(), sleeps.clone()], [], false), "its first thread ended alone");
        assert!(is_dying([ended.clone(), sleeps.clone()], [], true), "it cannot be read, its first thread's memory gone");
        assert!(!is_dying([sleeps, ended.clone()], [], true), "it cannot be read, and its first thread has its memory");
        assert!(is_dying([ended, dumped], [], false));
        assert!(!is_dying([], [], false) && !is_dying([], [], true), "nothing was read");
    }

    /// The flags by the text of `stat`: what a name holds does not move them, and a short line says nothing.
    #[test]
    fn a_thread_that_a_signal_killed_is_dying() {
        let runs = || ["VmSize:\t  800 kB\nCoreDumping:\t0\n".to_string()];
        let stat = |flags: u32| [format!("7 (a) name (x) R 1 7 7 0 -1 {flags} 12 0")];
        assert!(is_dying(runs(), stat(0x40_0400), false));
        assert!(!is_dying(runs(), stat(0x40_0040), false));
        assert!(!is_dying(runs(), ["7 (short) R 1 7".to_string(), String::new()], false));
    }

    /// Asked of the running kernel: many threads that run, then a program that a real crash has ended and that
    /// nothing has waited for yet. It is asked with the status of one that runs, so the flag alone says it.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_kernel_says_which_process_a_signal_killed() {
        use std::os::unix::process::ExitStatusExt;
        let (end, until) = std::sync::mpsc::channel::<()>();
        let until = std::sync::Arc::new(std::sync::Mutex::new(until));
        let threads: Vec<_> = (0..12)
            .map(|_| {
                let until = std::sync::Arc::clone(&until);
                std::thread::spawn(move || _ = until.lock().map(|until| until.recv()))
            })
            .collect();
        let read = |name: &str| -> Vec<String> {
            let threads = std::fs::read_dir("/proc/self/task").expect("our threads");
            threads.filter_map(|thread| std::fs::read_to_string(thread.ok()?.path().join(name)).ok()).collect()
        };
        let stats = read("stat");
        assert!(stats.len() > 12 && !is_dying(read("status"), stats, false), "a process that runs");
        drop(end);
        threads.into_iter().for_each(|thread| thread.join().expect("a thread"));

        let mut child = std::process::Command::new("sleep").arg("60").current_dir(std::env::temp_dir()).spawn().expect("sleep");
        let pid = child.id();
        // SAFETY: `pid` is our child's, not waited for yet, so the number is its own. WNOWAIT leaves it so.
        unsafe {
            assert_eq!(libc::kill(pid as libc::pid_t, libc::SIGSEGV), 0);
            let mut how: libc::siginfo_t = std::mem::zeroed();
            assert_eq!(libc::waitid(libc::P_PID, pid, &mut how, libc::WEXITED | libc::WNOWAIT), 0);
        }
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).expect("it is not waited for");
        assert_eq!(child.wait().expect("our child").signal(), Some(libc::SIGSEGV));
        let as_if_running = "VmSize:\t  800 kB\nCoreDumping:\t0\n".to_string();
        assert!(is_dying([as_if_running], [stat.clone()], false), "killed by a signal: {stat}");
    }

    #[test]
    fn a_call_is_sent_again_only_when_it_is_known_not_to_have_reached_the_app() {
        for gone in ["org.freedesktop.DBus.Error.ServiceUnknown", "org.freedesktop.DBus.Error.NameHasNoOwner", ENDING] {
            assert_eq!(after_call(Some(gone)), AfterCall::Retry, "{gone}");
        }
        // Busy judging another open: sent again to the same app.
        assert_eq!(after_call(Some(BUSY)), AfterCall::Again);
        assert_eq!(after_call(Some(DID_NOT_START)), AfterCall::DidNotStart);
        assert_eq!(Refusal::Busy.name(), BUSY);
        assert!(BUSY_AGAIN_EVERY * MAX_PER_SECOND as u32 <= Duration::from_secs(3), "the retries stay well under the rate");
        // No answer: it may have been acted on.
        assert_eq!(after_call(None), AfterCall::Unknown);
        assert_eq!(after_call(Some("org.freedesktop.DBus.Error.NoReply")), AfterCall::Unknown);
        assert_eq!(after_call(Some("org.freedesktop.DBus.Error.Disconnected")), AfterCall::Unknown);
        // An answer: a refusal.
        for refused in ["org.freedesktop.DBus.Error.UnknownMethod", "org.freedesktop.DBus.Error.UnknownObject", "com.rougeos.Launch.TooMany", "org.example.Other"] {
            assert_eq!(after_call(Some(refused)), AfterCall::Refused, "{refused}");
        }
    }

    #[test]
    fn a_refusal_is_written_once_a_second_for_each_reason() {
        let mut said = Said::default();
        let t = Instant::now();
        assert_eq!(said.allow(&Refusal::OtherUser, t), Some(0));
        assert_eq!(said.allow(&Refusal::OtherUser, t + Duration::from_millis(10)), None);
        assert_eq!(said.allow(&Refusal::OtherUser, t + Duration::from_millis(20)), None);
        // Another reason has its own.
        assert_eq!(said.allow(&Refusal::Sandboxed, t + Duration::from_millis(30)), Some(0));
        // A second on, with how many were not written.
        assert_eq!(said.allow(&Refusal::OtherUser, t + Duration::from_millis(1000)), Some(2));
        assert_eq!(said.allow(&Refusal::OtherUser, t + Duration::from_millis(1001)), None);
        for r in [Refusal::UnknownCaller, Refusal::TooFast, Refusal::TooMany, Refusal::BadPath, Refusal::NotAFile] {
            assert_eq!(said.allow(&r, t), Some(0));
            assert_eq!(said.allow(&r, t), None);
        }
    }

    #[test]
    fn text_from_outside_is_written_on_one_line() {
        assert_eq!(printable("/user.slice/app.slice/a.scope"), "/user.slice/app.slice/a.scope");
        assert_eq!(printable("a\nb\x1b[2Jc\u{7f}"), "a\\x0ab\\x1b[2Jc\\x7f");
        assert_eq!(printable(&"a".repeat(1000)).len(), 256 + "\u{2026}".len());
        // The line and paragraph separators, and the controls that turn text around.
        assert_eq!(printable("a\u{2028}b\u{2029}c\u{202e}d\u{2066}e\u{200f}f\u{61c}g"),
                   "a\\u{2028}b\\u{2029}c\\u{202e}d\\u{2066}e\\u{200f}f\\u{61c}g");
    }

    #[test]
    fn a_path_that_is_not_text_is_named_with_its_odd_bytes_escaped() {
        let named = |b: &[u8]| shown(Path::new(&OsString::from_vec(b.to_vec())));
        assert_eq!(named("/a/é\u{fffd}.png".as_bytes()), "/a/é\u{fffd}.png");
        assert_eq!(named(b"/caf\xe9.png"), "/caf\\xE9.png");
        assert_eq!(named(b"/\xe2\x82/\xff\xfe"), "/\\xE2\\x82/\\xFF\\xFE");
    }

    #[test]
    fn a_launch_is_encoded_as_the_app_reads_it() {
        let v = |l: Launch| serde_json::to_value(l).unwrap();
        assert_eq!(v(Launch::Activate), serde_json::json!({"kind": "activate"}));
        assert_eq!(v(Launch::Open { paths: vec!["/a".into()], is_in_new_window: false }), serde_json::json!({"kind": "open", "paths": ["/a"]}));
        let new = Launch::Open { paths: vec!["/a".into()], is_in_new_window: false }.as_called(true);
        assert_eq!(v(new), serde_json::json!({"kind": "open", "paths": ["/a"], "isInNewWindow": true}));
        assert_eq!(Launch::Activate.as_called(true), Launch::Activate);
        // Text is a string, a real U+FFFD in it too; only what is not UTF-8 is its bytes.
        assert_eq!(v(Launch::Open { paths: vec!["/\u{fffd}".into(), OsString::from_vec(b"/a\xff".to_vec())], is_in_new_window: false }),
                   serde_json::json!({"kind": "open", "paths": ["/\u{fffd}", {"bytes": "2f61ff"}]}));
        assert_eq!(v(Launch::Action { name: "n".into(), input: None }), serde_json::json!({"kind": "action", "name": "n"}));
    }

    #[test]
    fn a_token_waits_ten_seconds_for_its_window() {
        let t = Instant::now();
        let after = |ms| WaitingToken::new("tok".into(), t).take(t + Duration::from_millis(ms));
        assert_eq!(after(0).as_deref(), Some("tok"));
        assert_eq!(after(10_000).as_deref(), Some("tok"));
        assert_eq!(after(10_001), None);
    }

    #[test]
    fn a_start_of_its_own_unit_that_finds_its_name_held_elsewhere_ends_with_status_0() {
        let unit = "app-com.rougeos.Files.service";
        let elsewhere = [OwnerRefusal::OtherUser, OwnerRefusal::Sandboxed("/x".into()), OwnerRefusal::NotTheUnit("/y".into())];
        for why in &elsewhere {
            // The app's own unit (its group is the unit's, so its route is Claim, on an image).
            assert!(is_held_elsewhere(Route::Claim, Some(unit), why), "{why:?}");
            // A start from a terminal, through the unit: fails, as before.
            assert!(!is_held_elsewhere(Route::ThroughUnit, Some(unit), why), "{why:?}");
            // Off the image: fails, as before.
            assert!(!is_held_elsewhere(Route::Claim, None, why), "{why:?}");
        }
        // An owner that could not be read is a fault, which fails.
        assert!(!is_held_elsewhere(Route::Claim, Some(unit), &OwnerRefusal::Unknown));
        // And the route that decides it: inside the unit's own group, Claim.
        assert_eq!(route(Some(&unit_cgroup(1000, unit)), 1000, Some(unit)), Route::Claim);
    }
}
