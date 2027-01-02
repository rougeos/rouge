//! The messages, in both directions. On the line each is one JSON object whose `is` names it.
//!
//! Pages have numbers: the framework gives odd ones to the pages it asks for, the engine even ones
//! to the pages that a page opened. No number is used twice.
//!
//! No message can be printed outside a test (there is no `Debug`): addresses, titles and typed text
//! are the person's.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use kit_core::surface::{Cursor, CursorPicture, Input, Key, SurfaceSize, WheelPhase};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::{End, MESSAGE_BYTES, PAGES, Picture, WAITING, WAITING_BYTES};

// Every text's limit counts it as the line writes it ([`written`]).

/// The longest address, script and folder, in bytes.
pub const ADDRESS: usize = 32 * 1024;
/// With this in the app's hello, it can accept or cancel downloads, and hear those and nested
/// offers while their page itself is still on offer.
pub const DOWNLOADS: &str = "downloads";
/// The longest text that a person types or an input method gives at once.
pub const TYPED: usize = 16 * 1024;
/// The most that is copied out of a page, or pasted into one, at once, as the line writes it. Its parts of
/// [`TYPED`] are fewer than the most of one text.
pub const CLIPPED: usize = 1_000_000;
/// The longest title, origin and reason.
pub const WORDS: usize = 1024;
/// The longest name of a file, in bytes as they are: what a file system takes.
pub const NAME: usize = 255;
/// The most bytes of a pointer picture in one message: the largest is sent in six ([`ToApp::CursorPicture`]). In the
/// line's words they are four for each three.
pub const CURSOR_PART: usize = 45_000;
/// The most things that a side says it can do, or that a question asks for.
pub const LIST: usize = 64;
/// The farthest that anything lies from a page's corner, in points.
const FAR: f32 = 1_000_000.0;
/// The longest side of a view, in points.
const SIDE: f32 = 32_768.0;
/// The longest name of a profile, in bytes.
pub const PROFILE: usize = 64;
const MISCOUNTED: End = End::Broken("a number of descriptors that the message does not say");

/// Which of the app's stores of cookies and site data a page uses: one with a name, which the engine keeps on
/// the disk under that name, or a private one, in memory only. Two profiles share nothing.
///
/// A name becomes a part of a path, so it is 1 to [`PROFILE`] bytes of `a` to `z`, `0` to `9`, `-` and `_`, and
/// begins with a letter or a digit. No capital letter: a file system may take two names that differ only by
/// that for one folder. A private one is `:` and a number of the app's, which no name can be.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[serde(try_from = "String", into = "String")]
pub struct Profile(String);

impl Profile {
    /// `None` for what is neither a name nor a private one.
    pub fn parse(said: &str) -> Option<Profile> {
        let is_ok = match said.strip_prefix(':') {
            // In one form only, so that one number is one store.
            Some(number) => number.parse::<u32>().is_ok_and(|n| n.to_string() == number),
            None => {
                let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
                said.len() <= PROFILE && said.bytes().next().is_some_and(plain) && said.bytes().all(|b| plain(b) || b == b'-' || b == b'_')
            }
        };
        is_ok.then(|| Profile(said.into()))
    }

    /// The name of its folder; `None` for a private one, which has none.
    pub fn name(&self) -> Option<&str> {
        (!self.0.starts_with(':')).then_some(&self.0)
    }

    /// As it goes on the line.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn is_default(&self) -> bool {
        self.0 == "default"
    }
}

impl Default for Profile {
    fn default() -> Profile {
        Profile("default".into())
    }
}

impl TryFrom<String> for Profile {
    type Error = &'static str;
    fn try_from(said: String) -> Result<Profile, &'static str> {
        Profile::parse(&said).ok_or("no profile")
    }
}

impl From<Profile> for String {
    fn from(profile: Profile) -> String {
        profile.0
    }
}

/// From the framework to the engine.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
#[serde(tag = "is", rename_all = "kebab-case")]
pub enum ToEngine {
    /// The first message, once. `can`: what this side takes beyond the number's own messages.
    /// `folder`: where the engine keeps its files. `is_new`: made for this run of it, which removes it at
    /// its end.
    Hello {
        number: u32,
        can: Vec<String>,
        folder: String,
        is_new: bool,
        /// The computer draws in software: a page's pictures come without shared textures.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        software: bool,
        /// The program before this one ended by itself soon after its start: this one draws without the
        /// graphics card.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        again: bool,
    },
    /// `rate`: the pictures a second at most, 0 for the engine's own.
    NewPage {
        page: u32,
        address: String,
        transparent: bool,
        rate: u32,
        size: SurfaceSize,
        /// The page's for its life. A page that it opens has the same.
        #[serde(default, skip_serializing_if = "Profile::is_default")]
        profile: Profile,
    },
    /// Takes a page that was offered. What it did meanwhile is told after this, in order.
    Adopt { page: u32, size: SurfaceSize },
    /// Ends a page, or refuses an offered one. Answered by `closed`.
    Close { page: u32 },
    Go { page: u32, address: String },
    Do { page: u32, what: Command },
    /// Runs a script in the page: tests and measurements.
    Script { page: u32, script: String },
    Resize { page: u32, size: SurfaceSize },
    /// Whether a view shows the page. One that no view shows keeps running and draws nothing. A new page
    /// is shown.
    Show { page: u32, on: bool },
    Input { page: u32, input: Input },
    /// The picture is the engine's again.
    PictureDone { page: u32, picture: u64 },
    Answer { question: u64, answer: Answer },
    /// Continue the download into a fresh file named by the app. Answered by `Downloaded`.
    Save { download: u64, path: String },
    /// Refuse it, or stop one that was started.
    Cancel { download: u64 },
    /// What the person asked of the page's text, by a key or from a menu. Paste is not here: its text comes as
    /// input.
    Edit { page: u32, edit: Editing },
    /// The app has heard so many more of the page's events ([`ToApp::is_event`]).
    Heard { page: u32, count: u32 },
    /// Answered with `here` by the thread that does the engine's work, not by the one that reads.
    StillThere { mark: u64 },
    /// The program is to end by itself.
    End,
    /// From now on, say whether the page has a use for the strokes that it is asked about.
    Watch { page: u32 },
    /// The first movement of a sideways stroke: given to the page as an [`Input`], and answered with
    /// [`ToApp::Stroke`] once it is known whether anything there can use the stroke, or not at all.
    Stroke { page: u32, stroke: u32, input: Input },
    /// A key's press: given to the page as an [`Input`], and answered with [`ToApp::Unused`] if the page had no use
    /// for it. Sent only to an engine that said [`crate::serve::PRESSES`] in its hello.
    Press { page: u32, press: u32, input: Input },
    #[serde(other, skip_serializing)]
    Unknown,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
#[serde(rename_all = "kebab-case")]
pub enum Command {
    Back,
    Forward,
    Reload,
    Stop,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
#[serde(rename_all = "kebab-case")]
pub enum Answer {
    Allow,
    Refuse,
}

/// Of [`ToEngine::Edit`].
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
#[serde(tag = "do", rename_all = "kebab-case")]
pub enum Editing {
    /// Answered with `copied` of this ticket, or not at all.
    Copy { ticket: u64 },
    /// The same, of text that can be removed only.
    Cut { ticket: u64 },
    /// Removes what the cut of this ticket gave: the clipboard has it now.
    Delete { ticket: u64 },
    SelectAll,
    Undo,
    Redo,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// From the engine to the framework.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
#[serde(tag = "is", rename_all = "kebab-case")]
pub enum ToApp {
    /// The first message, once.
    Hello { number: u32, can: Vec<String> },
    Here { mark: u64 },
    /// How a page is now, whole: a newer one replaces an older. Told at once, also of a page that is
    /// offered and not yet taken, so that whoever takes it knows that it has closed meanwhile.
    ///
    /// `address`: absent until the page shows its first document, and never again after that. An empty one
    /// is one that nobody can say.
    State {
        page: u32,
        life: Life,
        #[serde(skip_serializing_if = "Option::is_none")]
        address: Option<String>,
        title: String,
        loading: bool,
        can_back: bool,
        can_forward: bool,
        /// Why the page's process is gone, with [`Life::Crashed`] only. An older engine does not say.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ended: Option<Ended>,
        /// What the page shows is the engine's own page about the newest [`ToApp::LoadFailed`]: from when
        /// that one is there until another document is. `address` stays the last document's meanwhile. Said too
        /// of a page that is never opened, which shows nothing: its state holds what was refused.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        shows_error: bool,
    },
    LoadFailed { page: u32, address: String, reason: String },
    Picture(Picture),
    /// Where the page's own list lies, in points: left, top, width, height.
    Popup { page: u32, place: Option<[f32; 4]> },
    Cursor { page: u32, cursor: Cursor },
    /// A page's own pointer picture ([`CursorPicture`]), in parts of [`CURSOR_PART`] bytes: `from` is the first
    /// byte of `pixels` (base64) in the picture. Until the last one has come, what is shown stays. One with `from`
    /// 0 begins anew; a [`ToApp::Cursor`] of the page ends it.
    CursorPicture { page: u32, width: u32, height: u32, hot: [i32; 2], scale: f32, from: u32, pixels: String },
    /// What the page had selected, for the copy or cut of this ticket, in parts: `more` says that another
    /// follows. `too_long`: it is more than [`CLIPPED`], and none of it comes.
    Copied {
        page: u32,
        ticket: u64,
        text: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        more: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        too_long: bool,
    },
    /// Where text goes now, for an input method's list. No place while nothing in the page takes text.
    Caret {
        page: u32,
        place: Option<[f32; 4]>,
        /// A password's.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        is_secret: bool,
    },
    /// Tab went past the page's last control, or before its first.
    FocusLeaves { page: u32, forward: bool },
    /// Something only the person or the app may decide. The answer may come later, or never.
    Question { page: u32, question: u64, asks: Asks },
    /// `opener` opened `page`. Until adoption the framework holds its downloads and nested
    /// offers. Other than those only its state may be told.
    Offered { page: u32, opener: u32, address: String, from_press: bool },
    /// The page shows a document.
    Visit { page: u32, address: String },
    /// A download has a life of its own: it goes on when its page closes.
    Download { page: u32, download: u64, address: String, name: String },
    /// The one answer to a Save, even after the page has closed. No path comes from the engine.
    Downloaded { download: u64, saved: bool },
    /// The answer to [`ToEngine::Stroke`]. `free`: nothing in the page can use the stroke, and it does not handle
    /// the wheel itself. One that is late, or that nobody waits for, is left alone.
    Stroke { page: u32, stroke: u32, free: bool },
    /// Of [`ToEngine::Press`]: nothing in the page used the key. One that it used is not answered.
    Unused { page: u32, press: u32 },
    /// The page's own process has not answered a key press for [`PAGE_ANSWER`](crate::press::PAGE_ANSWER), or
    /// answers again. `since`: the press after which it stopped answering; what came before it was dealt with.
    Answering { page: u32, answering: bool, since: u32 },
    /// The last word of a page, once, whoever closed it.
    Closed { page: u32 },
    #[serde(other, skip_serializing)]
    Unknown,
}

impl ToApp {
    /// The page whose doing it is: an offer is its opener's.
    pub fn page(&self) -> Option<u32> {
        match self {
            ToApp::State { page, .. } | ToApp::LoadFailed { page, .. } | ToApp::Popup { page, .. } | ToApp::Cursor { page, .. } => Some(*page),
            ToApp::CursorPicture { page, .. } => Some(*page),
            ToApp::Caret { page, .. } | ToApp::FocusLeaves { page, .. } | ToApp::Question { page, .. } => Some(*page),
            ToApp::Copied { page, .. } => Some(*page),
            ToApp::Visit { page, .. } | ToApp::Download { page, .. } | ToApp::Closed { page } => Some(*page),
            ToApp::Offered { opener, .. } => Some(*opener),
            ToApp::Unused { page, .. } | ToApp::Answering { page, .. } => Some(*page),
            ToApp::Stroke { page, .. } => Some(*page),
            ToApp::Picture(p) => Some(p.page),
            ToApp::Hello { .. } | ToApp::Here { .. } | ToApp::Downloaded { .. } | ToApp::Unknown => None,
        }
    }

    /// How long an event is on the line, and 0 for everything else.
    pub fn event_bytes(&self) -> usize {
        if self.is_event() { write(self, 0).map_or(0, |bytes| bytes.len()) } else { 0 }
    }

    /// Something that happened: the app hears each one, in order, when it gets to it.
    pub fn is_event(&self) -> bool {
        matches!(self, ToApp::LoadFailed { .. } | ToApp::Question { .. } | ToApp::Offered { .. } | ToApp::Visit { .. } | ToApp::Download { .. })
    }
}

/// The messages that say one picture.
pub fn cursor_parts(page: u32, picture: &CursorPicture) -> impl Iterator<Item = ToApp> {
    let (width, height, scale) = (picture.width(), picture.height(), picture.scale());
    let hot = picture.hot().map(|at| at as i32);
    picture.bgra().chunks(CURSOR_PART).enumerate().map(move |(n, part)| ToApp::CursorPicture { page, width, height, hot, scale, from: (n * CURSOR_PART) as u32, pixels: BASE64.encode(part) })
}

/// A picture as its parts come. The app makes it: nothing of a part is believed that the ones before did not say.
#[derive(Default)]
pub struct CursorParts(Option<Gathering>);

struct Gathering {
    width: u32,
    height: u32,
    hot: [i32; 2],
    scale: f32,
    bytes: Vec<u8>,
}

impl CursorParts {
    /// The picture, when this message was its last part. One that does not go on from what came before, or is none,
    /// is dropped with all of that picture.
    pub fn take(&mut self, part: &ToApp) -> Option<CursorPicture> {
        let ToApp::CursorPicture { width, height, hot, scale, from, pixels, .. } = part else {
            self.0 = None;
            return None;
        };
        let (width, height, hot, scale) = (*width, *height, *hot, *scale);
        // A new one: what there was of another is given up, whatever this one turns out to be.
        if *from == 0 {
            self.0 = None;
        }
        let all = CursorPicture::bytes(width, height, scale)?;
        if *from == 0 {
            self.0 = Some(Gathering { width, height, hot, scale, bytes: Vec::with_capacity(all) });
        }
        let mut gathering = self.0.take()?;
        let is_next = (gathering.width, gathering.height, gathering.hot, gathering.scale) == (width, height, hot, scale) && gathering.bytes.len() == *from as usize;
        let bytes = BASE64.decode(pixels).ok().filter(|bytes| is_next && bytes.len() == CURSOR_PART.min(all - gathering.bytes.len()))?;
        gathering.bytes.extend_from_slice(&bytes);
        if gathering.bytes.len() < all {
            self.0 = Some(gathering);
            return None;
        }
        CursorPicture::new(width, height, hot.map(i64::from), scale, gathering.bytes)
    }
}

/// Whether the page would think a button or a key held for good, or the pointer still there, were it not told.
pub fn lets_go(input: &Input) -> bool {
    matches!(input, Input::PointerLeave | Input::Focus { .. } | Input::Button { down: false, .. } | Input::Key { down: false, .. })
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
#[serde(rename_all = "kebab-case")]
pub enum Life {
    Live,
    /// The page's own process is gone; the engine is not. A reload brings it back.
    Crashed,
    Closed,
}

/// How a page's process ended, as the engine's system says it. A number and one of a few words, so that
/// nothing of the page can come with it to the app's journal.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Ended {
    pub cause: Cause,
    pub code: i32,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
#[serde(rename_all = "kebab-case")]
pub enum Cause {
    Crashed,
    Killed,
    OutOfMemory,
    DidNotStart,
    Abnormal,
    #[serde(other)]
    Unknown,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Asks {
    /// `origin`: who asks. `top`: the site of the page it is in, which may be another.
    Permission { wants: Vec<Want>, origin: String, top: String },
    /// Refused, as nobody here can put it to the person.
    #[serde(other, skip_serializing)]
    Unknown,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
#[serde(rename_all = "kebab-case")]
pub enum Want {
    Camera,
    Microphone,
    Location,
    Notifications,
    Screen,
    #[serde(other)]
    Other,
}

/// One direction's messages.
pub trait Message: Serialize + DeserializeOwned {
    /// How many of them may wait to be sent, and how long they may be together.
    const WAITING: (usize, usize);
    /// Whether one takes the place of the older one that it [replaces](Message::replaces), or its own.
    const KEEPS_PLACE: bool;
    /// The limits of what it holds, or the one it breaks.
    fn check(&self) -> Result<(), End>;
    /// How many descriptors come with it; `None` for a message this side does not know.
    fn handles(&self) -> Option<usize>;
    /// Takes `newer` into itself, where only the newer one counts or both add up. Asked only of the
    /// last message that waits, so nothing changes its place.
    fn merge(&mut self, _newer: &Self) -> bool {
        false
    }
    /// Whether `older` need not be said any more once this one is, whatever is said between them.
    fn replaces(&self, older: &Self) -> bool;
}

/// A message as it goes out, with `handles` descriptors. One that this side could not take itself is
/// not written.
pub fn write<M: Message>(message: &M, handles: usize) -> Result<Vec<u8>, End> {
    message.check()?;
    let bytes = serde_json::to_vec(message).map_err(|_| End::Broken("a message that cannot be written"))?;
    if bytes.len() > MESSAGE_BYTES {
        return Err(End::Broken("a message too long"));
    }
    if message.handles() == Some(handles) { Ok(bytes) } else { Err(MISCOUNTED) }
}

/// The message in `bytes`, which came with `handles` descriptors.
pub fn read<M: Message>(bytes: &[u8], handles: usize) -> Result<M, End> {
    if bytes.len() > MESSAGE_BYTES {
        return Err(End::Broken("a message too long"));
    }
    let message: M = serde_json::from_slice(bytes).map_err(|_| End::Broken("not a message"))?;
    message.check()?;
    match message.handles() {
        Some(n) if n != handles => Err(MISCOUNTED),
        _ => Ok(message),
    }
}

// ---------------------------------------------------------------------------------------------
// The limits

/// How long a text is on the line, in bytes: a quote takes two there, and some controls six.
pub fn written(s: &str) -> usize {
    s.bytes().map(|b| if matches!(b, b'"' | b'\\' | 8..=10 | 12 | 13) { 2 } else if b < 32 { 6 } else { 1 }).sum()
}

/// As much of a text, from its start, as a limit lets through. No half of a letter.
pub fn fitting(s: &str, most: usize) -> &str {
    let mut length = 0;
    let end = s.char_indices().find(|(at, c)| {
        length += written(&s[*at..at + c.len_utf8()]);
        length > most
    });
    &s[..end.map_or(s.len(), |(at, _)| at)]
}

fn text(s: &str, most: usize) -> Result<(), End> {
    if written(s) > most { Err(End::Broken("a text too long")) } else { Ok(()) }
}

fn list<T>(l: &[T]) -> Result<(), End> {
    if l.len() > LIST { Err(End::Broken("a list too long")) } else { Ok(()) }
}

/// Not NaN and not endless either: neither lies between two numbers.
fn near(numbers: &[f32]) -> Result<(), End> {
    if numbers.iter().all(|v| (-FAR..=FAR).contains(v)) { Ok(()) } else { Err(End::Broken("a place out of range")) }
}

/// Left, top, width, height.
fn place(p: &Option<[f32; 4]>) -> Result<(), End> {
    let p = p.unwrap_or_default();
    near(&p)?;
    if p[2] >= 0.0 && p[3] >= 0.0 { Ok(()) } else { Err(End::Broken("a place out of range")) }
}

/// A page can choose it, and an app may make a path of it: it is one name in a folder and no way out. A
/// person reads in it what they are about to open, so its end is where it seems to be.
fn file_name(n: &str) -> Result<(), End> {
    let is_way = n.len() > NAME || matches!(n, "" | "." | "..") || n.contains(|c| breaks(c) || is_unseen(c));
    if is_way { Err(End::Broken("a file's name that is none")) } else { Ok(()) }
}

/// Whether it ends a name, or a line of it.
pub fn breaks(c: char) -> bool {
    c == '/' || c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')
}

/// Whether nothing is drawn for it: Unicode's "default ignorable" characters. Among them are all that turn the
/// direction of writing, and with those `a\u{202e}gpj.exe` reads as `aexe.jpg`.
pub fn is_unseen(c: char) -> bool {
    matches!(
        c,
        '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}'..='\u{1160}' | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fff8}' | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e0fff}'
    )
}

fn size(s: &SurfaceSize) -> Result<(), End> {
    let sides = [s.width, s.height].iter().all(|v| (0.0..=SIDE).contains(v));
    if sides && (0.1..=16.0).contains(&s.scale) { Ok(()) } else { Err(End::Broken("a size out of range")) }
}

fn hello(can: &[String]) -> Result<(), End> {
    list(can)?;
    can.iter().try_for_each(|c| text(c, WORDS))
}

fn input(i: &Input) -> Result<(), End> {
    match i {
        Input::PointerMove { x, y, .. } | Input::Button { x, y, .. } => near(&[*x, *y]),
        Input::Wheel { x, y, dx, dy, .. } => near(&[*x, *y, *dx, *dy]),
        Input::Key { key, text: typed, .. } => {
            if let Key::Text(t) = key {
                text(t, WORDS)?;
            }
            text(typed.as_deref().unwrap_or_default(), WORDS)
        }
        Input::Commit { text: t } => text(t, TYPED),
        Input::Compose { text: t, cursor, parts } => {
            text(t, TYPED).and(list(parts))?;
            if *cursor > TYPED || parts.iter().any(|p| p.from > p.to || p.to > TYPED) { Err(End::Broken("a place out of range")) } else { Ok(()) }
        }
        Input::PointerLeave | Input::Focus { .. } => Ok(()),
    }
}

impl Message for ToEngine {
    const WAITING: (usize, usize) = (WAITING, WAITING_BYTES);
    // What a person did after the older size was for the newest one, as far as the engine can still know.
    const KEEPS_PLACE: bool = true;

    fn check(&self) -> Result<(), End> {
        match self {
            ToEngine::Hello { can, folder, .. } => hello(can).and(text(folder, ADDRESS)),
            ToEngine::NewPage { address, size: s, .. } => text(address, ADDRESS).and(size(s)),
            ToEngine::Adopt { size: s, .. } | ToEngine::Resize { size: s, .. } => size(s),
            ToEngine::Go { address: t, .. } | ToEngine::Script { script: t, .. } => text(t, ADDRESS),
            ToEngine::Input { input: i, .. } | ToEngine::Stroke { input: i, .. } | ToEngine::Press { input: i, .. } => input(i),
            ToEngine::Save { path, .. } => text(path, ADDRESS),
            ToEngine::Cancel { .. } | ToEngine::Watch { .. } => Ok(()),
            ToEngine::Close { .. } | ToEngine::Do { .. } | ToEngine::Edit { .. } | ToEngine::PictureDone { .. } | ToEngine::Show { .. } => Ok(()),
            ToEngine::Answer { .. } | ToEngine::Heard { .. } | ToEngine::StillThere { .. } | ToEngine::End | ToEngine::Unknown => Ok(()),
        }
    }

    fn handles(&self) -> Option<usize> {
        if matches!(self, ToEngine::Unknown) { None } else { Some(0) }
    }

    fn merge(&mut self, newer: &Self) -> bool {
        match (&mut *self, newer) {
            (ToEngine::Heard { page: a, count }, ToEngine::Heard { page: b, count: more }) if a == b => {
                *count = count.saturating_add(*more);
                return true;
            }
            (ToEngine::Input { page: a, input: Input::PointerMove { .. } }, ToEngine::Input { page: b, input: Input::PointerMove { .. } }) if a == b => {}
            (ToEngine::Input { page: a, input: Input::Wheel { dx, dy, phase: p, precise, mods, .. } }, ToEngine::Input { page: b, input: new }) if a == b => {
                let Input::Wheel { x, y, dx: more_x, dy: more_y, phase, precise: new_precise, mods: new_mods } = new else { return false };
                if (*p, *precise, *mods) != (*phase, *new_precise, *new_mods) || !matches!(phase, WheelPhase::Moved | WheelPhase::Momentum) {
                    return false;
                }
                let (dx, dy) = ((*dx + more_x).clamp(-FAR, FAR), (*dy + more_y).clamp(-FAR, FAR));
                *self = ToEngine::Input { page: *b, input: Input::Wheel { x: *x, y: *y, dx, dy, phase: *phase, precise: *new_precise, mods: *new_mods } };
                return true;
            }
            _ => return false,
        }
        *self = newer.clone();
        true
    }

    fn replaces(&self, older: &Self) -> bool {
        matches!((self, older), (ToEngine::Resize { page: a, .. }, ToEngine::Resize { page: b, .. }) if a == b)
    }
}

impl Message for ToApp {
    // An engine waits for its own app only, and holds its own words. So this is room for all that the rules
    // let it say of as many pages as there are: how each is now, with the longest address, and as much again
    // for what its pages did. Less would end the engine, with every page, for an app that is slow for a moment.
    const WAITING: (usize, usize) = (PAGES * 64, PAGES * MESSAGE_BYTES * 2);
    // How a page is comes after what led to it.
    const KEEPS_PLACE: bool = false;

    fn check(&self) -> Result<(), End> {
        match self {
            ToApp::Hello { can, .. } => hello(can),
            ToApp::State { address, title, .. } => text(address.as_deref().unwrap_or_default(), ADDRESS).and(text(title, WORDS)),
            ToApp::LoadFailed { address, reason, .. } => text(address, ADDRESS).and(text(reason, WORDS)),
            ToApp::Picture(p) => p.check(),
            ToApp::Popup { place: p, .. } | ToApp::Caret { place: p, .. } => place(p),
            // Before a byte of it is read, and before room is made for the picture.
            ToApp::CursorPicture { width, height, scale, from, pixels, .. } => {
                // Each part is exactly the one that its place makes it, so that no room is made for one that is none.
                let from = *from as usize;
                let part = CursorPicture::bytes(*width, *height, *scale).filter(|all| from < *all && from.is_multiple_of(CURSOR_PART)).map(|all| CURSOR_PART.min(all - from));
                if part.is_some_and(|part| pixels.len() == part.div_ceil(3) * 4) { Ok(()) } else { Err(End::Broken("a pointer's picture out of range")) }
            }
            ToApp::Question { asks: Asks::Permission { wants, origin, top }, .. } => list(wants).and(text(origin, WORDS)).and(text(top, WORDS)),
            ToApp::Offered { address, .. } | ToApp::Visit { address, .. } => text(address, ADDRESS),
            ToApp::Download { address, name, .. } => text(address, ADDRESS).and(file_name(name)),
            ToApp::Downloaded { .. } => Ok(()),
            ToApp::Copied { text: t, .. } => text(t, TYPED),
            ToApp::Question { asks: Asks::Unknown, .. } | ToApp::Here { .. } | ToApp::Cursor { .. } => Ok(()),
            ToApp::FocusLeaves { .. } | ToApp::Stroke { .. } | ToApp::Closed { .. } | ToApp::Unknown => Ok(()),
            ToApp::Unused { .. } | ToApp::Answering { .. } => Ok(()),
        }
    }

    fn handles(&self) -> Option<usize> {
        match self {
            ToApp::Picture(p) => Some(p.handles()),
            ToApp::Unknown => None,
            _ => Some(0),
        }
    }

    fn replaces(&self, older: &Self) -> bool {
        match (self, older) {
            (ToApp::State { page: a, .. }, ToApp::State { page: b, .. }) => a == b,
            (ToApp::Popup { page: a, .. }, ToApp::Popup { page: b, .. }) => a == b,
            (ToApp::Cursor { page: a, .. }, ToApp::Cursor { page: b, .. } | ToApp::CursorPicture { page: b, .. }) => a == b,
            // A picture's first part takes the place of all that waits of the pointer; its other parts of nothing.
            (ToApp::CursorPicture { page: a, from: 0, .. }, ToApp::Cursor { page: b, .. } | ToApp::CursorPicture { page: b, .. }) => a == b,
            (ToApp::Caret { page: a, .. }, ToApp::Caret { page: b, .. }) => a == b,
            (ToApp::FocusLeaves { page: a, .. }, ToApp::FocusLeaves { page: b, .. }) => a == b,
            (ToApp::Answering { page: a, .. }, ToApp::Answering { page: b, .. }) => a == b,
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "message_tests.rs"]
pub(crate) mod tests;
