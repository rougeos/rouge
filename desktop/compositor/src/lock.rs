//! The lock (T1360; docs/proposals/lock-and-sign-in.md, section 4). Whether
//! the screen is locked is a state of the compositor, and of nobody else.
//!
//! - **The order settles it.** From the moment of the order on no client has
//!   the keyboard or the pointer (`Lock::is_shut`). The drawing follows, on the
//!   compositor's own clock, whatever the clients do.
//! - **The cover** is a plain color and a padlock, drawn here from no client's
//!   picture. While locked the desktop is not drawn at all (render.rs,
//!   `covered`), so that nothing of it can be seen through anything.
//! - **"Locked" is said** once a frame with the cover alone was on the screen
//!   (`Lock::is_said`), or with no screen of ours to show one on.
//! - **The login service is told** (`Lock::hint`; login.rs) as it is said, and
//!   it is taken back as the lock opens, before the first frame of the desktop
//!   is made. Nothing waits for the bus, so the word may arrive after that frame.
//! - **Every start is a locked one**, after a crash too, with nothing written
//!   down about it. It opens once as it comes to the front after a sign-in, by
//!   the account service's word (between.rs, `is_told_open`), or at the first time by the
//!   permission that a service leaves which does not say that word (`Permit`: it
//!   stays until no image has the change between people switched off, T2507).
//! - **Who had the keyboard** is kept as it is while a layer surface holds it
//!   exclusively (`Comp::focus_return`), and has it again as the lock opens.
//!
//! - **The password** is typed on the cover, into a field that shows a dot for
//!   each character and a sign for how it stands (`Sign`). It is kept by
//!   password.rs, and checked by the account service (check.rs; at the sign-in
//!   screen greet.rs).
//! - **A person's order needs a check** (`Comp::lock_order`): the screen is not
//!   locked by hand where nothing could open it again.
//! - **A sleep** (`Comp::sleep_coming`; login.rs) locks at once. Once nothing of the
//!   desktop is on a screen (`Lock::is_said`) the screens are put out (unused.rs,
//!   `unused_for_sleep`) and our line on the sleep is let go, in that order
//!   (`Comp::sleep_turn`); after `HELD` all the same, shown or not. A screen that is
//!   dark as the computer sleeps is dark as it wakes, so that a wake by its own clock
//!   shows nothing (T2683). What a program draws over the cover (lock_program.rs) is
//!   to be at rest before that (`Lock::is_calm`).
//!
//! - **A sign-in's desktop arrives** (T2765; between.rs, `arrival_starts`): where this session opens
//!   as it comes to the front, its program draws the sign-in screen's last picture behind, and if that
//!   is there the lock's own opening takes it away (`Lock::is_arriving`). No app hears a key until it
//!   is over. With no picture it opens at once, as ever.
//!
//! Nothing here opens the lock but `Event::Right`: the service's answer to a
//! check of this very stretch, or the test tool where there is no other way
//! (control.rs). What is typed while locked is written nowhere, not even how
//! many keys.

use std::{
    io::Read,
    os::unix::fs::OpenOptionsExt,
    path::Path,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        input::{ButtonState, InputTime, KeyState},
        renderer::{
            element::{Id, memory::MemoryRenderBuffer},
            utils::CommitCounter,
        },
    },
    input::{
        keyboard::{Keysym, ModifiersState, keysyms},
        pointer::{ButtonEvent, CursorImageStatus},
    },
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{IsAlive, Logical, Physical, Point, Rectangle, SERIAL_COUNTER, Size, Transform},
};
use tokio::sync::mpsc::UnboundedSender;
use zbus::zvariant::OwnedFd;

use crate::{
    letters,
    lock_move::{Look, Moved, Way},
    lock_program::{BACKTAB, SETTLES, TAB, named},
    login::Say,
    password::{Did, For},
    screens::{SCREENS_MAX, ScreenId},
    keys::KeyFate,
    state::Comp,
};

/// The cover's color.
pub const COLOR: [f32; 4] = [0.06, 0.06, 0.07, 1.0];
/// The padlock's: white, this strong. And its side, in points.
const PADLOCK: f64 = 0.7;
const SIDE: f64 = 48.0;
/// The password's field, in points: its size, and from the middle of the screen
/// down to its top. How strong its ground is, and what is on it.
const FIELD: (f64, f64) = (240.0, 36.0);
const FIELD_DOWN: f64 = 56.0;
const GROUND: f64 = 0.12;
/// And down to the top of the name over it, at the sign-in screen (letters.rs).
const NAME_DOWN: f64 = 29.0;
const MARK: f64 = 0.85;
/// The sign for somebody else: its side, and from the middle of the screen down to its
/// top, 24 under the field, whether that is there or not.
const OTHERS: f64 = 36.0;
const OTHERS_DOWN: f64 = FIELD_DOWN + FIELD.1 + 24.0;
/// A dot's radius, from the field's edge to the first, and from one to the next.
/// As many are drawn as leave room for the sign.
const DOT: f64 = 4.0;
const DOTS_IN: f64 = 22.0;
const DOTS_APART: f64 = 14.0;
pub const DOTS_MAX: usize = 13;

/// How long what was typed is kept with no key after it.
pub const TYPED_LIFE: Duration = Duration::from_secs(60);

/// How long the line on a sleep is held for the locked screen: the login
/// service gives 5 s for all lines together.
const HELD: Duration = Duration::from_secs(2);
/// How long a right password waits, after a sleep, for the next line.
const OPENS_AFTER: Duration = Duration::from_secs(1);

/// A permission further ahead than this is a mistake of whoever wrote it.
const PERMIT_MAX: Duration = Duration::from_secs(60);

/// Where the lock stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Open,
    /// The cover comes over the desktop. It is locked already.
    Locking,
    Locked,
    /// The cover goes. It is open already.
    Opening,
}

/// What happens to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    /// Somebody asks for the lock.
    Order,
    /// The machine is about to sleep.
    Sleep,
    /// Nobody used it for the person's time (unused.rs).
    Unused,
    /// Another session comes to the front.
    Away,
    /// Ours comes to the front, at its start or again: the next frame is the
    /// screen's first.
    Front,
    /// The right password was given.
    Right,
    /// The time of the move is over.
    MoveOver,
}

impl Stage {
    /// The table of the page. (The permission to open is not in it: `Lock::on`.)
    fn after(self, event: Event) -> Stage {
        use {Event::*, Stage::*};
        match (self, event) {
            (Open, Order) => Locking,
            // It turns round. (Nothing is seen that the person was not let in to a moment ago.)
            (Opening, Order) => Locking,
            (Locking | Locked, Order) => self,
            (_, Sleep | Away | Unused) => Locked,
            // The screen's first frame is the cover.
            (Locking, Front) => Locked,
            (Open | Locked | Opening, Front) => self,
            (Locking | Locked, Right) => Opening,
            (Open | Opening, Right) => self,
            (Locking, MoveOver) => Locked,
            (Opening, MoveOver) => Open,
            (Open | Locked, MoveOver) => self,
        }
    }

    fn is_shut(self) -> bool {
        matches!(self, Stage::Locking | Stage::Locked)
    }

    pub fn name(self) -> &'static str {
        match self {
            Stage::Open => "open",
            Stage::Locking => "locking",
            Stage::Locked => "locked",
            Stage::Opening => "opening",
        }
    }
}

/// How the password stands: the sign in its field.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sign {
    /// It was not the right one.
    Wrong,
    /// It is being checked, or cannot be yet: a little later.
    Wait,
    /// Nothing can check it now.
    Cannot,
}

/// The key that locks: Control-Command-Q. `letter` is the Latin letter that the
/// key stands for (layout.rs), asked only with those held: it reads the whole
/// keymap.
pub fn is_key(letter: impl FnOnce() -> Option<char>, held: &ModifiersState) -> bool {
    held.ctrl && held.logo && !(held.alt || held.shift) && letter() == Some('q')
}

/// How the compositor starts (`--start`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Start {
    /// Locked, but for the permission. The rule on a screen.
    Locked,
    /// Open, and locked by an order, or by a sleep where the password can be
    /// checked then: never by another session in front. For the checks, and for a session that nobody signed in
    /// to: nothing writes the permission yet (T1306), so a locked start would
    /// ask for a password at once.
    Open,
}

impl Start {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "locked" => Some(Start::Locked),
            "open" => Some(Start::Open),
            _ => None,
        }
    }
}

/// The permission to open once, without a password: until when, on the clock
/// that goes on in a sleep.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Permit(Duration);

impl Permit {
    /// From what the sign-in wrote: the word `none`, or the moment in
    /// microseconds of CLOCK_BOOTTIME.
    pub fn parse(text: &[u8], now: Duration) -> Result<Option<Permit>, &'static str> {
        let text = text.strip_suffix(b"\n").unwrap_or(text);
        if text == b"none" {
            return Ok(None);
        }
        if text.is_empty() || text.len() > 20 || !text.iter().all(u8::is_ascii_digit) {
            return Err("it is neither `none` nor a time");
        }
        let until = std::str::from_utf8(text).ok().and_then(|t| t.parse().ok()).map(Duration::from_micros).ok_or("its time is too large")?;
        if until > now.saturating_add(PERMIT_MAX) {
            return Err("its time is too far ahead");
        }
        Ok(Some(Permit(until)))
    }

    pub fn is_good(self, now: Duration) -> bool {
        now < self.0
    }
}

/// The permission in the folder that systemd gave this start, if there is one.
/// It is read once, here: what the file says later is worth nothing.
pub fn permit_in(dir: &Path) -> Option<Permit> {
    let read = || -> std::io::Result<Vec<u8>> {
        // (Never waited for, whatever stands there.)
        let file = std::fs::File::options().read(true).custom_flags(libc::O_NONBLOCK).open(dir.join("permit"))?;
        let mut text = Vec::new();
        file.take(64).read_to_end(&mut text)?;
        Ok(text)
    };
    let refused = |why: &str| tracing::warn!("the permission to open is left aside, and the session starts locked: {why}");
    match read() {
        Ok(text) => Permit::parse(&text, since_boot()).unwrap_or_else(|why| {
            refused(why);
            None
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            refused(&e.to_string());
            None
        }
    }
}

/// The time since the machine started, its sleeps included.
pub fn since_boot() -> Duration {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: writes one timespec of ours. The clock is there since Linux 2.6.39.
    let read = unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut t) };
    // With no clock no permission is good.
    if read == 0 { Duration::new(t.tv_sec as u64, t.tv_nsec as u32) } else { Duration::MAX }
}

pub struct Lock {
    stage: Stage,
    /// When this stage began, and the move that it is.
    since: Instant,
    way: Option<Way>,
    /// The check's: a move stands where so much of the lock is there, and does not end.
    stands: Option<f64>,
    /// The check's: there is no memory for the picture of a move.
    is_refused: bool,
    /// The person wants less motion.
    is_motion_reduced: bool,
    start: Start,
    permit: Option<Permit>,
    /// The account service has said that it opens as it comes to the front, once.
    pub is_told_open: bool,
    /// The person is signing in to this session, as restore.rs asks for Shift: by the permission of its
    /// start, or because it may open, by either, the first time that it comes to the front. It opens
    /// nothing.
    pub is_sign_in: bool,
    /// It comes to the front next: the program that draws the screen draws a new
    /// picture for that, still behind another session (between.rs).
    pub gets_ready: bool,
    /// The opening that is under way is a sign-in's desktop arriving.
    is_arriving: bool,
    /// Whether this session has been in front, and whether it is.
    was_in_front: bool,
    is_in_front: bool,
    /// Whether a frame of ours is on a screen since it came to the front.
    has_frame: bool,
    /// The end of the move.
    clock: Option<RegistrationToken>,
    /// The screens there are, a bit for each (`ScreenId::bit`).
    there: u8,
    /// Those of them that have left and are kept (held_screens.rs).
    away: u8,
    /// Whether a frame has the whole cover, and nothing of the desktop.
    covered: Frames,
    /// And whether the question for an administrator is in it (administrator.rs).
    question: Frames,
    /// Whether what is over the cover in it may stay on the screen while nobody
    /// draws (lock_program.rs).
    calm: Frames,
    /// Whether it is the cover alone, with no program's picture over it. That may stay, but where the
    /// program is still waited for.
    bare: Frames,
    /// Whether the log has it that this lock was seen.
    was_said: bool,
    /// Whether the login service is to think that we are locked, and who tells
    /// it. None: nobody is told.
    is_hinted: bool,
    tell: Option<UnboundedSender<Say>>,
    cover: Cover,
    /// What the password's field shows.
    field: Field,
    /// The name over it (greet.rs, `shows`).
    name: Option<String>,
    /// And the sign for somebody else.
    others: Option<Others>,
    /// The last answer's sign, until something is typed.
    pub said: Option<Sign>,
    /// When it takes the next password, if it said so (`since_boot`, in seconds).
    pub until: Option<u64>,
    /// The session is the sign-in screen's (main.rs).
    pub is_greeter: bool,
    /// `TYPED_LIFE`, or the check's (main.rs), and its end.
    pub typed_life: Duration,
    typed_clock: Option<RegistrationToken>,
    /// A sleep was told, and neither that the machine is awake nor anything of
    /// the person's since.
    is_sleeping: bool,
    /// From the word of a sleep to the word that it is over, whatever the person does between.
    pub is_sleep_near: bool,
    /// Our line on that sleep, and the end of the time it is held.
    held: Option<OwnedFd>,
    held_clock: Option<RegistrationToken>,
    /// That line once nothing holds it: let go after the screens are put out (`Comp::sleep_turn`).
    let_go: Option<OwnedFd>,
    /// Until then the program that draws the screen has to be at rest, for that
    /// sleep or for the dark (unused.rs).
    settle_clock: Option<RegistrationToken>,
    /// A sleep was told and no line for the next one is held yet; and the right
    /// password that waits for that.
    is_unheld: bool,
    opens: Option<RegistrationToken>,
}

/// Whether something is so of a frame: of the scene made last, of the one handed
/// to a screen, and of the one that is seen, the last two a bit for each screen.
#[derive(Clone, Copy, Default)]
struct Frames {
    made: bool,
    queued: u8,
    seen: u8,
}

impl Frames {
    /// The scene made last is handed to a screen. One of which it is not so ends
    /// what was seen there now.
    fn queued(&mut self, screen: ScreenId) {
        self.queued = (self.queued & !screen.bit()) | if self.made { screen.bit() } else { 0 };
        self.seen &= self.queued | !screen.bit();
    }

    /// The frame handed over last is on the screen.
    fn on_screen(&mut self, screen: ScreenId) {
        self.seen = (self.seen & !screen.bit()) | (self.queued & screen.bit());
    }

    fn forgets(&mut self, screens: u8) {
        self.queued &= !screens;
        self.seen &= !screens;
    }
}

/// What the password's field shows: so many characters, and the sign.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Field {
    place: Place,
    dots: usize,
    sign: Option<Sign>,
}

/// What stands in the field's place.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Place {
    #[default]
    Field,
    /// The sign alone, in the middle: of a change to another person (between.rs).
    Sign,
    Nothing,
}

/// The sign for somebody else, under the field (between.rs): whether Return is for it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Others {
    pub has_keys: bool,
}

/// The cover as the next frame has it.
struct Cover {
    /// Its color's: alone, and under a picture that nothing is seen through. Each has a strength of its
    /// own (`CoverDraw::color`), so that where one takes the other's place it is drawn again.
    ids: [Id; 2],
    /// Another one for each strength: the renderer draws it again.
    commit: CommitCounter,
    strength: f32,
    /// The padlock, for each number of pixels to a point it was made for: the
    /// screens may differ, and a new picture is drawn again.
    padlocks: Vec<(f64, MemoryRenderBuffer)>,
    /// The field, for each of those too. All of them show the same.
    fields: Vec<((f64, Field), MemoryRenderBuffer)>,
    /// And the name.
    names: Vec<((f64, String), MemoryRenderBuffer)>,
    /// And the sign for somebody else.
    others: Vec<((f64, Others), MemoryRenderBuffer)>,
}

/// The cover over a pass, for the scene (render.rs).
#[derive(Clone)]
pub struct CoverDraw<'a> {
    ids: &'a [Id; 2],
    pub commit: CommitCounter,
    /// More than 0; 1: nothing is seen through it.
    pub strength: f32,
    /// `Way`'s.
    is_dark: bool,
    padlock: Option<&'a (f64, MemoryRenderBuffer)>,
    field: Option<&'a ((f64, Field), MemoryRenderBuffer)>,
    name: Option<&'a ((f64, String), MemoryRenderBuffer)>,
    others: Option<&'a ((f64, Others), MemoryRenderBuffer)>,
}

impl CoverDraw<'_> {
    /// Nothing under it is to be drawn.
    pub fn is_whole(&self) -> bool {
        self.strength >= 1.0
    }

    /// How strong its plain color is, and its element. `is_under`: the program's picture is over it, as
    /// strong as the lock is there, and by itself hides what is under it (`lock_program::is_opaque`). As
    /// much of the desktop is seen with that as without: a program that ends in the middle of a move
    /// uncovers nothing. Under any other picture it is as strong as alone.
    pub fn color(&self, is_under: bool) -> (f32, &Id) {
        let s = self.strength;
        let strength = match (self.is_whole(), self.is_dark, is_under) {
            (true, ..) => 1.0,
            (_, true, false) => 1.0 - (1.0 - s) * (1.0 - s),
            (_, false, true) => 0.0,
            _ => s,
        };
        (strength, &self.ids[usize::from(is_under)])
    }

    /// The pictures on it, and where each is in a pass of `size`: the padlock in
    /// its middle, and under that the name, the password's field and the sign for
    /// somebody else.
    pub fn pictures(&self, size: Size<i32, Physical>) -> impl Iterator<Item = (&MemoryRenderBuffer, Rectangle<i32, Physical>)> {
        let padlock = self.padlock.map(|(scale, buf)| {
            let n = pixels(SIDE, *scale);
            (buf, Rectangle::new(Point::from(((size.w - n) / 2, (size.h - n) / 2)), (n, n).into()))
        });
        let under = move |(w, h): (f64, f64), down: f64, scale: f64| {
            let (w, h) = (pixels(w, scale), pixels(h, scale));
            Rectangle::new(Point::from(((size.w - w) / 2, size.h / 2 + pixels(down, scale))), (w, h).into())
        };
        let field = self.field.map(|((scale, _), buf)| (buf, under(FIELD, FIELD_DOWN, *scale)));
        let name = self.name.map(|((scale, text), buf)| (buf, under((letters::width(text), letters::HEIGHT), NAME_DOWN, *scale)));
        let others = self.others.map(|((scale, _), buf)| (buf, under((OTHERS, OTHERS), OTHERS_DOWN, *scale)));
        padlock.into_iter().chain(field).chain(name).chain(others)
    }
}

impl Lock {
    pub fn new(start: Start, permit: Option<Permit>) -> Self {
        Lock {
            stage: match start {
                Start::Locked => Stage::Locked,
                Start::Open => Stage::Open,
            },
            since: Instant::now(),
            way: None,
            stands: None,
            is_refused: false,
            is_motion_reduced: false,
            start,
            permit,
            is_told_open: false,
            is_sign_in: false,
            gets_ready: false,
            is_arriving: false,
            was_in_front: false,
            is_in_front: false,
            has_frame: false,
            clock: None,
            there: ScreenId::FIRST.bit(),
            away: 0,
            covered: Frames::default(),
            question: Frames::default(),
            calm: Frames::default(),
            bare: Frames::default(),
            was_said: false,
            is_hinted: false,
            tell: None,
            cover: Cover { ids: [Id::new(), Id::new()], commit: CommitCounter::default(), strength: 0.0, padlocks: Vec::new(), fields: Vec::new(), names: Vec::new(), others: Vec::new() },
            field: Field::default(),
            name: None,
            others: None,
            said: None,
            until: None,
            is_greeter: false,
            typed_life: TYPED_LIFE,
            typed_clock: None,
            is_sleeping: false,
            is_sleep_near: false,
            held: None,
            held_clock: None,
            let_go: None,
            settle_clock: None,
            is_unheld: false,
            opens: None,
        }
    }

    /// **Whether it is locked:** no client gets a key, the pointer or a
    /// gesture, and the keyboard is nobody's.
    pub fn is_shut(&self) -> bool {
        self.stage.is_shut()
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// Whether nobody sees it, or nothing on it may move or grow old: open, a
    /// sleep that comes, another session in front, or no screen.
    pub fn rests(&self) -> bool {
        self.stage == Stage::Open || self.is_sleep_near || !(self.is_in_front || self.gets_ready) || self.there == 0
    }

    /// Whether this session is behind and will open as it comes to the front: by the service's `open`, or,
    /// at the first time, by a permission that is still good.
    pub fn arrives(&self, boot: Duration) -> bool {
        let may = self.is_told_open || !self.was_in_front && self.permit.is_some_and(|p| p.is_good(boot));
        self.stage == Stage::Locked && !self.is_in_front && !self.is_greeter && !self.is_sleep_near && may
    }

    /// Whether the desktop is arriving, and no key is an app's yet.
    pub fn is_arriving(&self) -> bool {
        self.is_arriving
    }

    /// Whether the screens are this session's now.
    pub fn is_in_front(&self) -> bool {
        self.is_in_front
    }

    /// Whether its first frame since is on a screen, or no screen is lit. (On one that is away, none
    /// may ever be.)
    pub fn has_frame(&self) -> bool {
        self.is_in_front && (self.has_frame || self.there & !self.away == 0)
    }

    /// Whether the right password was typed, and only waits for the next line on a sleep.
    pub fn opens_soon(&self) -> bool {
        self.opens.is_some()
    }

    /// The first start's permission is not good any more.
    pub fn permit_ends(&mut self) {
        self.permit = None;
    }

    /// The name over the field, where the cover has one.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// How many characters the field shows, and its sign.
    pub fn typed(&self) -> (usize, Option<Sign>) {
        (self.field.dots, self.field.sign)
    }

    /// Whether the next frame differs from this one by the cover.
    pub fn moves(&self) -> bool {
        self.way.is_some() && self.stands.is_none()
    }

    /// How the desktop looks behind a move. None: as ever.
    pub fn moved(&self) -> Option<Moved> {
        self.way.filter(|w| !w.is_fade())?;
        Some(Moved { look: Look::at(f64::from(self.cover.strength)), is_refused: self.is_refused })
    }

    /// Whether nothing is to be drawn: the machine may be asleep, and what is
    /// on the screens stays as it is.
    pub fn is_quiet(&self) -> bool {
        self.is_sleeping && self.held.is_none() && self.is_said() && self.is_calm()
    }

    /// Whether it may be said that the screen is locked: nothing of the desktop
    /// is on any screen. With no screen of ours, there is none to wait for.
    pub fn is_said(&self) -> bool {
        self.stage == Stage::Locked && (self.is_seen() || !self.is_in_front)
    }

    fn is_seen(&self) -> bool {
        self.covered.seen & self.there == self.there
    }

    /// Whether what is on the screens may stay there through a sleep. (One that is away shows nothing,
    /// and its card may refuse every frame.)
    pub fn is_calm(&self) -> bool {
        let there = self.there & !self.away;
        self.calm.seen & there == there || !self.is_in_front
    }

    /// The screens that are away now, a bit for each.
    pub fn screens_away(&mut self, away: u8) {
        self.away = away;
        self.say();
    }

    /// A screen is gone, or dark: there is nothing on it to wait for.
    pub fn screen_goes(&mut self, screen: ScreenId) {
        self.there &= !screen.bit();
        self.forgets(screen.bit());
        self.say();
    }

    /// A screen is added: it has shown nothing yet.
    pub fn screen_comes(&mut self, screen: ScreenId) {
        self.there |= screen.bit();
        self.forgets(screen.bit());
    }

    /// Nothing of ours is seen there.
    fn forgets(&mut self, screens: u8) {
        for f in [&mut self.covered, &mut self.calm, &mut self.bare] {
            f.forgets(screens);
        }
    }

    /// Whether the test tool may open it: only where nothing else could.
    pub fn opens_by_tool(&self) -> bool {
        self.start == Start::Open
    }

    /// What `event` makes of it: the stage before, and the one now.
    /// `is_drawn`: at `Front`, the picture that a sign-in's desktop arrives with is there.
    fn on(&mut self, event: Event, now: Instant, boot: Duration, is_drawn: bool) -> (Stage, Stage, bool) {
        let was = self.stage;
        // Another session in front counts once ours has been there: one that
        // starts behind the sign-in screen keeps its permission.
        let counts = match event {
            Event::Away => self.start == Start::Locked && self.was_in_front,
            _ => true,
        };
        let mut may_open = false;
        match event {
            Event::Order | Event::Sleep | Event::Unused => (self.permit, self.is_told_open) = (None, false),
            Event::Front => {
                let is_permitted = !self.was_in_front && self.permit.take().is_some_and(|p| p.is_good(boot));
                may_open = std::mem::take(&mut self.is_told_open) || is_permitted;
                // (Before it counts as having been there.)
                self.is_sign_in |= !self.was_in_front && may_open;
                (self.was_in_front, self.is_in_front) = (true, true);
            }
            Event::Away => self.is_in_front = false,
            Event::Right | Event::MoveOver => {}
        }
        let is = match (counts, may_open) {
            (false, _) => was,
            // What it shows is taken away as at an unlock. (Only from the plain locked screen.)
            (true, true) if is_drawn && was == Stage::Locked => Stage::Opening,
            (true, true) => Stage::Open,
            (true, false) => was.after(event),
        };
        let arrives_now = may_open && is == Stage::Opening && is_drawn;
        // The first frame of a screen has the whole cover, and then it goes.
        let starts_again = event == Event::Front && is == Stage::Opening;
        let is_anew = is != was || starts_again;
        if is_anew {
            let is_reduced = self.is_motion_reduced;
            self.way = match (is, self.way) {
                (Stage::Open | Stage::Locked, _) => None,
                // It turns round where it is.
                (_, Some(way)) if !starts_again => Some(way.turned(now.saturating_duration_since(self.since), is_reduced)),
                _ => Some(Way::new(is == Stage::Locking, is_reduced)),
            };
            (self.since, self.stage) = (now, is);
        }
        self.is_arriving = arrives_now || self.is_arriving && is == Stage::Opening;
        if is != Stage::Locked {
            self.was_said = false;
        }
        if !self.is_shut() {
            self.hint(false);
        }
        (was, is, is_anew)
    }

    /// How much of the cover is seen, from 0 to 1. By the clock alone. (A first picture that is late
    /// for all that is made for it loses nothing that could be seen: both ways begin slowly.)
    fn strength(&self, now: Instant) -> f64 {
        match (self.way, self.stage) {
            (Some(way), _) => self.stands.unwrap_or_else(|| way.at(now.saturating_duration_since(self.since))),
            (None, Stage::Open) => 0.0,
            (None, _) => 1.0,
        }
    }

    /// The scene is made: the cover as it is now, for `scale` pixels to a point.
    /// `is_bare`: nothing is over it; `is_calm`: what is may stay on the screen while nobody draws.
    pub fn prepare(&mut self, scale: f64, is_bare: bool, is_calm: bool) {
        let strength = self.strength(Instant::now()) as f32;
        let c = &mut self.cover;
        if c.strength != strength {
            c.strength = strength;
            c.commit.increment();
        }
        if strength > 0.0 && !c.padlocks.iter().any(|(at, _)| *at == scale) {
            // Scales that were set and left do not pile up.
            if c.padlocks.len() >= SCREENS_MAX {
                c.padlocks.clear();
            }
            c.padlocks.push((scale, padlock(scale)));
        }
        let shows = (scale, self.field);
        if strength > 0.0 && self.field.place != Place::Nothing && !c.fields.iter().any(|(of, _)| *of == shows) {
            // What it showed before goes, at every scale: also at that of a screen that has gone.
            c.fields.retain(|((_, was), _)| *was == self.field);
            if c.fields.len() >= SCREENS_MAX {
                c.fields.clear();
            }
            c.fields.push((shows, field(scale, self.field)));
        }
        if let Some(text) = self.name.as_ref().filter(|n| strength > 0.0 && !c.names.iter().any(|((at, of), _)| (*at, of) == (scale, *n))) {
            // As the field's.
            c.names.retain(|((_, was), _)| was == text);
            if c.names.len() >= SCREENS_MAX {
                c.names.clear();
            }
            c.names.push(((scale, text.clone()), name(scale, text)));
        }
        if let Some(shows) = self.others.filter(|o| strength > 0.0 && !c.others.iter().any(|(of, _)| *of == (scale, *o))) {
            c.others.retain(|((_, was), _)| *was == shows);
            if c.others.len() >= SCREENS_MAX {
                c.others.clear();
            }
            c.others.push(((scale, shows), others(scale, shows)));
        }
        self.covered.made = strength >= 1.0;
        self.calm.made = self.covered.made && is_calm;
        self.bare.made = self.covered.made && is_bare;
    }

    pub fn cover(&self, scale: f64) -> Option<CoverDraw<'_>> {
        (self.cover.strength > 0.0).then(|| self.cover_of(scale))
    }

    /// The cover as a picture, a recording or a shared screen has it: whole, from the order to lock until
    /// the screen is open again. A move is for nobody but who is in front of the screen.
    pub fn cover_captured(&self, scale: f64) -> Option<CoverDraw<'_>> {
        (self.stage != Stage::Open).then(|| CoverDraw { strength: 1.0, ..self.cover_of(scale) })
    }

    fn cover_of(&self, scale: f64) -> CoverDraw<'_> {
        let c = &self.cover;
        CoverDraw {
            ids: &c.ids,
            commit: c.commit,
            strength: c.strength,
            is_dark: self.way.is_none_or(|w| w.is_dark),
            padlock: c.padlocks.iter().find(|(at, _)| *at == scale),
            field: c.fields.iter().find(|((at, _), _)| *at == scale && self.field.place != Place::Nothing),
            name: c.names.iter().find(|((at, of), _)| *at == scale && Some(of) == self.name.as_ref()),
            others: c.others.iter().find(|((at, of), _)| *at == scale && Some(*of) == self.others),
        }
    }

    /// The frame of the scene made last is handed to `screen`. One with
    /// anything of the desktop ends what was seen there now: an order that comes
    /// before it is on the screen is not yet a locked screen.
    pub fn queued(&mut self, screen: ScreenId) {
        for f in [&mut self.covered, &mut self.calm, &mut self.bare, &mut self.question] {
            f.queued(screen);
        }
    }

    /// Whether the scene that is made now has the question for an administrator in it.
    pub fn question_is_made(&mut self, is_made: bool) {
        self.question.made = is_made;
    }

    /// Whether the question for an administrator is on that screen.
    pub fn question_is_seen(&self, screen: ScreenId) -> bool {
        self.question.seen & screen.bit() != 0
    }

    /// Another one: no frame has it yet.
    pub fn question_comes(&mut self) {
        self.question = Frames::default();
    }

    /// The scene made last is what `screen` shows already. A frame before it may
    /// still be on its way: for these few milliseconds what is seen can have an
    /// older time on it, and nothing of the desktop.
    pub fn unchanged(&mut self, screen: ScreenId) {
        for f in [&mut self.calm, &mut self.bare] {
            f.queued(screen);
            f.on_screen(screen);
        }
        // (That one says so itself, where it has the question.)
        if !self.question.made || self.question.queued & screen.bit() == 0 {
            self.question.queued(screen);
            self.question.on_screen(screen);
        }
        self.say();
    }

    /// The frame handed over last to `screen` is on it.
    pub fn on_screen(&mut self, screen: ScreenId) {
        for f in [&mut self.covered, &mut self.calm, &mut self.bare, &mut self.question] {
            f.on_screen(screen);
        }
        self.has_frame = true;
        self.say();
    }

    /// The program is waited for no more: where the cover alone is on a screen it may stay there, and no
    /// other frame is waited for.
    pub fn bare_may_stay(&mut self) {
        self.calm.queued |= self.bare.queued;
        self.calm.seen |= self.bare.seen;
        self.say();
    }

    /// The screens are not ours any more.
    fn off_screen(&mut self) {
        self.forgets(u8::MAX);
        self.has_frame = false;
    }

    /// The log's line, once for each lock; and the line on a sleep is let go.
    fn say(&mut self) {
        if !self.is_said() {
            return;
        }
        self.hint(true);
        if !std::mem::replace(&mut self.was_said, true) {
            tracing::info!("locked: {}", if self.is_seen() { "the cover is on the screen" } else { "the session has no screen now" });
        }
        if self.is_calm() && self.held.is_some() {
            self.let_go = self.held.take();
        }
    }

    /// From now on the login service is told, and first what holds now.
    pub fn tells(&mut self, login: UnboundedSender<Say>) {
        // (A session that starts behind is locked, and nothing has happened to it yet.)
        self.is_hinted |= self.is_said();
        _ = login.send(Say::Locked(self.is_hinted));
        self.tell = Some(login);
    }

    /// What the login service is to think of us. A screen that comes while it is
    /// locked changes nothing: its first frame is the cover.
    fn hint(&mut self, is_locked: bool) {
        if std::mem::replace(&mut self.is_hinted, is_locked) != is_locked
            && let Some(login) = &self.tell
        {
            // (Its thread has ended, and said why in the log.)
            _ = login.send(Say::Locked(is_locked));
        }
    }

    /// The control socket's `lock_state`.
    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "stage": self.stage.name(), "shown": self.is_said(), "in_front": self.is_in_front, "seen": self.cover.strength,
            "may_open": self.permit.is_some_and(|p| p.is_good(since_boot())),
        })
    }
}

impl Comp {
    /// Whether a person could open the screen again once it is locked.
    pub fn can_lock(&self) -> bool {
        self.password.is_there() && self.check.is_ready()
    }

    /// A sign-in screen where nobody could sign in shows the padlock alone: a field
    /// that nothing checks would read as a fault. And so does a screen that came to the
    /// front without being picked, one that waits for another person's (between.rs), and
    /// the sign-in screen for somebody who is signed in, or whose account cannot be opened.
    pub fn has_no_field(&self) -> bool {
        let is_nobodys = self.lock.is_greeter && (!self.check.greet.has_field() || self.check.greet.is_old() || self.greet_signed_in().is_some());
        is_nobodys || self.between.changes() || !self.between.takes_keys()
    }

    /// A person's order to lock, by the key or the menu. Err: it is refused, as
    /// nothing could open the screen again. While it is locked this does nothing, but
    /// to a right password that waits for the next line on a sleep, which came before it:
    /// it must not end a check, or a piece that says it again and again would shut
    /// the person out.
    pub fn lock_order(&mut self, by: &str) -> Result<(), &'static str> {
        if self.lock.is_shut() {
            if self.lock.opens.is_some() {
                self.lock_on(Event::Order, by);
            }
            return Ok(());
        }
        if !self.can_lock() {
            let why = "the password cannot be checked now, so nothing could open it again";
            tracing::warn!("the screen is not locked ({by}): {why}");
            return Err(why);
        }
        self.lock_on(Event::Order, by);
        Ok(())
    }

    /// Something happens to the lock. Never from inside a grab, or while a key is
    /// looked at (keys.rs, `key_input`).
    pub fn lock_on(&mut self, event: Event, by: &str) {
        // A session that started open locks at a sleep where it could be opened again.
        if event == Event::Sleep && self.lock.start == Start::Open && !self.lock.is_shut() && !self.can_lock() {
            tracing::warn!("the screen stays open at a sleep: the password cannot be checked now, so nothing could open it again");
            return;
        }
        // Whatever locks it: before anything else, as a question for an administrator does not outlast that.
        if self.lock.stage.after(event).is_shut() {
            self.asking_locks(by);
        }
        // After a sleep it opens once the next one cannot pass it by.
        if event == Event::Right && self.lock.is_unheld && self.lock.is_shut() {
            if self.lock.opens.is_none() {
                self.lock.opens = self.after(OPENS_AFTER, |state| {
                    state.lock.opens = None;
                    state.lock.is_unheld = false;
                    tracing::warn!("opened with no line for the next sleep");
                    state.lock_on(Event::Right, "the right password");
                });
                if self.lock.opens.is_some() {
                    return;
                }
            } else {
                return;
            }
        }
        let taken_back = self.lock.opens.take_if(|_| matches!(event, Event::Sleep | Event::Away | Event::Order));
        let is_taken_back = taken_back.is_some();
        if let Some(t) = taken_back {
            self.handle.remove(t);
        }
        // It shuts: what was typed goes to its app, and not into the password. (What waits behind the key
        // that locks was typed after it.)
        if !self.lock.is_shut() && self.lock.stage.after(event).is_shut() && !self.typing.is_going_on {
            self.typing_settles();
        }
        self.release_comes();
        // Before anything is taken: who has the keyboard now has it again after.
        let had = self.keyboard_had();
        let was_shut = self.lock.is_shut();
        self.lock.is_motion_reduced = self.reduced_motion;
        // (Asked before the permission is used up.)
        let is_drawn = event == Event::Front && self.lock.arrives(since_boot()) && self.arrival_is_drawn();
        let (was, is, is_anew) = self.lock.on(event, Instant::now(), since_boot(), is_drawn);
        match event {
            Event::Away => {
                self.lock.off_screen();
                self.lock_program_forgets();
                self.between_goes();
            }
            Event::Front => {
                // (What it has drawn to come to the front with is new.)
                if !std::mem::take(&mut self.lock.gets_ready) && !self.lock.is_arriving {
                    self.lock_program_rested();
                }
                self.between_comes();
            }
            Event::Sleep => {
                self.lock_program_forgets();
                self.between_sleeps();
            }
            _ => {}
        }
        if was != is {
            tracing::info!("the lock: {} to {} ({by})", was.name(), is.name());
            match (was, is) {
                (_, Stage::Open) => self.lock_program_opened(),
                (_, Stage::Locked) => self.lock_program_in_place(),
                _ => {}
            }
        }
        // Also for a move that starts again.
        if is_anew {
            self.lock_clock();
            if self.lock.way.is_none() {
                self.lock_move_lets_go();
            }
        }
        match (was_shut, self.lock.is_shut()) {
            (false, true) => {
                self.lock_program_shuts();
                self.take_from_all(had);
            }
            (true, false) => {
                self.leave_over();
                self.join_over();
                self.give_back_to_all();
                self.between_opened();
            }
            _ => {}
        }
        // What was typed, and a check of it, belong to one stretch of the lock.
        // It ends as the screen opens, and each of these begins another, an order too that takes a right
        // password back.
        if matches!(event, Event::Sleep | Event::Away) || is_taken_back || (was_shut && !self.lock.is_shut()) {
            // A sign-in that the service has goes on behind the session it brings.
            if event != Event::Away || !self.check.greet.is_asked() {
                self.check_ends(by);
            }
            self.password.wipe();
            self.lock.said = None;
            self.lock_field();
        }
        self.lock.say();
        // (The piece that draws the system's questions is told whether it may show one.)
        if matches!(event, Event::Away | Event::Front) {
            self.feed_area();
            self.unseen_moved();
            self.typing_runs();
        }
        if was_shut != self.lock.is_shut() || is_taken_back || matches!(event, Event::Sleep | Event::Away) {
            self.typing_at_lock_forgets();
        }
        if was_shut != self.lock.is_shut() {
            self.unused_lock_moved();
            // The screen reader is stopped while it is locked (reader_switch.rs).
            self.reader_switch_settle();
        }
        // What the locked screen says stops as it opens, at a sleep and behind another session (voice.rs).
        if was_shut != self.lock.is_shut() || is_taken_back || matches!(event, Event::Sleep | Event::Away) {
            self.spoken_hushes();
        }
        if was_shut && !self.lock.is_shut() {
            self.voice_close();
        } else if is_taken_back || matches!(event, Event::Sleep | Event::Away) {
            self.voice_cancel();
        }
        if was_shut != self.lock.is_shut() || event == Event::Away {
            self.keep_awake_look();
        }
        if was != is || self.lock.moves() {
            self.schedule_redraw();
        }
    }

    /// `work` once, `after` from now. None: there is no such timer.
    pub fn after(&mut self, after: Duration, work: fn(&mut Comp)) -> Option<RegistrationToken> {
        let timer = self.handle.insert_source(Timer::from_duration(after), move |_, _, state| {
            work(state);
            TimeoutAction::Drop
        });
        timer.inspect_err(|e| tracing::warn!("no timer for the lock: {e}")).ok()
    }

    /// The clocks of the last sleep, which are not for the next one.
    fn sleep_clocks_stop(&mut self) {
        for t in [self.lock.held_clock.take(), self.lock.settle_clock.take()].into_iter().flatten() {
            self.handle.remove(t);
        }
    }

    /// The machine is about to sleep, and `line` holds it up.
    pub fn sleep_coming(&mut self, line: Option<OwnedFd>) {
        self.pads_sleep();
        self.sleep_clocks_stop();
        (self.lock.is_sleeping, self.lock.is_sleep_near, self.lock.is_unheld) = (true, true, true);
        (self.lock.held, self.lock.let_go) = (line, None);
        self.away.sleep_told(self.start.elapsed());
        self.unused_sleep_told();
        self.lock_on(Event::Sleep, "the computer is about to sleep");
        if self.lock.let_go.is_some() {
            return;
        }
        // Where it stays open there is nothing to wait for, and with no line nothing waits for us:
        // the screens go out now.
        if !self.lock.is_shut() || self.lock.held.is_none() {
            self.unused_for_sleep();
            self.lock.held = None;
            return;
        }
        self.lock.held_clock = self.after(HELD, |state| {
            state.lock.held_clock = None;
            if let Some(line) = state.lock.held.take() {
                tracing::warn!("the computer may sleep, though the locked screen has not been shown: the screens are put out all the same");
                state.unused_for_sleep();
                drop(line);
            }
        });
        if self.lock.held_clock.is_none() {
            self.unused_for_sleep();
            self.lock.held = None;
        }
        self.lock_settles_soon();
    }

    /// At the end of a turn of the loop (main.rs): where nothing holds our line on a sleep any more,
    /// the screens are put out, and then it is let go.
    pub fn sleep_turn(&mut self) {
        if let Some(line) = self.lock.let_go.take() {
            self.unused_for_sleep();
            tracing::info!("the computer may sleep: nothing of the desktop is on a screen");
            drop(line);
        }
    }

    /// The program that draws the screen has `SETTLES` to come to rest. (With no
    /// timer the sleep, or the dark, waits as long as it does for the cover.) A time that runs already ends
    /// sooner, and stays: the dark that comes on a sleep's way gives it no more. (`sleep_coming` has a new one.)
    pub fn lock_settles_soon(&mut self) {
        if self.lock.settle_clock.is_some() {
            return;
        }
        self.lock.settle_clock = self.after(SETTLES, |state| {
            state.lock.settle_clock = None;
            if state.lock.held.is_some() || state.unused.is_due() {
                state.lock_program_settles();
            }
        });
    }

    /// The machine is awake again, or its sleep was called off. `is_by_clock`: it woke by its own
    /// clock (login.rs).
    pub fn sleep_over(&mut self, is_by_clock: bool) {
        self.pads_wake();
        // Then nobody asked for the screens, and nobody is there: where the machine slept and
        // nothing of the person's was read since.
        let is_unattended = is_by_clock && self.lock.is_sleep_near && self.away.is_unattended(self.start.elapsed());
        self.sleep_ends();
        self.feed_woke();
        if is_unattended {
            self.unused_for_sleep();
            self.idle_system_stays();
        } else {
            self.unused_wake();
            if self.away.is_unattended(self.start.elapsed()) {
                self.unused_owes_key();
            }
            self.away_woke();
        }
    }

    /// The login service is heard no more. A sleep that was coming is taken to be over: no word of that
    /// comes. (Screens that were dark before it stay so.)
    pub fn sleep_unheard(&mut self) {
        if self.lock.is_sleep_near {
            self.sleep_ends();
            self.unused_sleep_unheard();
            self.lock_program_is_back();
        }
    }

    fn sleep_ends(&mut self) {
        // (The timer stood still in the sleep, and is for that one.)
        self.sleep_clocks_stop();
        (self.lock.held, self.lock.let_go) = (None, None);
        // Also where the person's input ended the quiet before: what was drawn
        // then may be gone from the card after the sleep.
        (self.lock.is_sleeping, self.lock.is_sleep_near) = (false, false);
        self.lock_program_rested();
        self.backend.redraw_all();
        self.schedule_redraw();
    }

    /// Drawing again, if a sleep was coming, at the first thing the person does:
    /// it may come before the word that the machine is awake (`sleep_over`). So
    /// a sleep that was called off leaves no still picture.
    pub fn sleep_draws(&mut self) {
        if std::mem::take(&mut self.lock.is_sleeping) {
            self.backend.redraw_all();
            self.schedule_redraw();
        }
    }

    /// A line for the next sleep is held.
    pub fn sleep_held(&mut self) {
        self.lock.is_unheld = false;
        if let Some(t) = self.lock.opens.take() {
            self.handle.remove(t);
            self.lock_on(Event::Right, "the right password");
        }
    }

    /// What a key pressed at the lock is, for the password (keys.rs,
    /// `key_input`; `lock_typed` follows): `syms`, as a rule one. While a check
    /// runs, only Escape is taken.
    pub fn lock_key(&mut self, syms: &[Keysym], held: &ModifiersState) -> Did {
        let is = |key: u32| syms == [Keysym::new(key)] && !(held.ctrl || held.alt || held.logo);
        // (The computer is about to go: leave_service.rs.)
        self.leave_ends_late();
        if self.leave_is_sent() {
            return Did::Nothing;
        }
        let name = named(syms, held);
        self.lock_program.any_key(name);
        if self.leave_key(syms, held) {
            return Did::Nothing;
        }
        // (On a dark screen it only lights it.)
        if matches!(name, Some(TAB | BACKTAB)) && self.lock_program_is_free() {
            self.lock_program.bar_opens();
        }
        if name.is_some_and(|name| self.lock_program.key(name)) {
            return Did::Nothing;
        }
        if self.between.changes() {
            return if is(keysyms::KEY_Escape) { Did::Emptied } else { Did::Nothing };
        }
        // Where only Escape makes a field, it does nothing else.
        if !self.between.takes_keys() {
            if is(keysyms::KEY_Escape) {
                self.between_wakes();
            }
            return Did::Nothing;
        }
        // A sign that stands alone goes, and nothing else.
        if is(keysyms::KEY_Escape) && self.has_no_field() && self.lock.said.is_some() {
            return Did::Emptied;
        }
        if self.lock.is_greeter
            && let Some(way) = self.greet_key(syms, held)
        {
            return Did::Chooses(way);
        }
        let is_return = is(keysyms::KEY_Return) || is(keysyms::KEY_KP_Enter);
        if self.greet_signed_in().is_some() && is_return {
            return Did::Ask;
        }
        if self.between_has_sign() && !self.lock_program.is_seen() {
            if is(keysyms::KEY_Tab) {
                return Did::Turns;
            }
            // Any other key is for the field again.
            if std::mem::take(&mut self.between.has_keys) {
                if is_return {
                    return Did::Others;
                }
                self.lock_field();
            }
        }
        // With no field nothing typed is kept.
        if self.has_no_field() {
            return Did::Nothing;
        }
        if self.check.runs() && syms != [Keysym::new(keysyms::KEY_Escape)] {
            return Did::Nothing;
        }
        let before = self.password.dots(For::Lock);
        let did = self.password.key(For::Lock, syms, held);
        self.spoken_mark(before);
        self.lock_program.typed(&did);
        if did != Did::Nothing {
            self.leave_asks_no_more();
        }
        did
    }

    /// And what follows from it.
    pub fn lock_typed(&mut self, did: Did) {
        if did == Did::Nothing {
            return;
        }
        if let Did::Chooses(way) = did {
            return self.greet_choose(way);
        }
        if did == Did::Others {
            return self.between_asks(None);
        }
        if did == Did::Turns {
            self.between.has_keys = !self.between.has_keys;
            return self.lock_field();
        }
        self.lock.said = None;
        if self.typed_clock() {
            match did {
                Did::Emptied if self.between_gives_up("Escape") => {}
                Did::Emptied => self.check_ends("Escape"),
                Did::Ask => self.check_ask(),
                Did::Changed | Did::Chooses(_) | Did::Turns | Did::Others | Did::Nothing => {}
            }
        }
        self.lock_field();
    }

    /// What was typed goes `TYPED_LIFE` after the last key. A check that runs has
    /// a limit of its own. False: there is no such clock, and nothing typed.
    pub fn typed_clock(&mut self) -> bool {
        if let Some(t) = self.lock.typed_clock.take() {
            self.handle.remove(t);
        }
        let timer = self.handle.insert_source(Timer::from_duration(self.lock.typed_life), |_, _, state| {
            state.lock.typed_clock = None;
            if !state.check.is_busy() {
                let before = state.password.dots(For::Lock);
                state.password.wipe();
                state.spoken_mark(before);
                state.lock_field();
            }
            TimeoutAction::Drop
        });
        match timer {
            Ok(t) => self.lock.typed_clock = Some(t),
            Err(e) => {
                tracing::warn!("what is typed at the lock has no limit to its time, and is not kept: {e}");
                self.check_ends("no limit to its time");
                self.password.wipe();
            }
        }
        self.lock.typed_clock.is_some()
    }

    /// What came of a check that did not open.
    pub fn lock_says(&mut self, sign: Sign) {
        self.lock.said = Some(sign);
        self.lock_field();
    }

    /// The field shows how the password stands now.
    pub fn lock_field(&mut self) {
        let place = match self.has_no_field() {
            false => Place::Field,
            true if self.between.is_long() || self.lock.said.is_some() => Place::Sign,
            true => Place::Nothing,
        };
        let sign = match () {
            _ if self.check.runs() => Some(Sign::Wait),
            // One that is quick goes by without a sign.
            _ if self.between.changes() => self.between.is_long().then_some(Sign::Wait),
            _ if self.check.is_lost() || !self.password.is_there() => Some(Sign::Cannot),
            _ => self.lock.said,
        };
        // While it is checked there is nothing left to count: the dots stay.
        let dots = if self.check.runs() { self.lock.field.dots } else { self.password.dots(For::Lock).min(DOTS_MAX) };
        let now = Field { place, dots, sign };
        let name = self.check.greet.shows();
        let others = self.between_has_sign().then_some(Others { has_keys: self.between.has_keys });
        let is_other = self.lock.field != now || self.lock.name != name || self.lock.others != others;
        (self.lock.field, self.lock.name, self.lock.others) = (now, name, others);
        if is_other && self.lock.stage != Stage::Open {
            self.schedule_redraw();
        }
    }

    /// The end of the move that began, by a clock of our own: no client, no
    /// frame and no screen is waited for.
    fn lock_clock(&mut self) {
        if let Some(t) = self.lock.clock.take() {
            self.handle.remove(t);
        }
        let Some(way) = self.lock.way.filter(|_| self.lock.stands.is_none()) else { return };
        let timer = self.handle.insert_source(Timer::from_duration(way.length()), |_, _, state| {
            state.lock.clock = None;
            state.lock_on(Event::MoveOver, "the move is over");
            TimeoutAction::Drop
        });
        match timer {
            Ok(t) => self.lock.clock = Some(t),
            // Without a clock there is no move.
            Err(e) => {
                tracing::warn!("the lock's move has no timer, and is left out: {e}");
                self.lock_on(Event::MoveOver, "no move");
            }
        }
    }

    /// The move is over, or cut short: nothing is held of the desktop to draw it from. At once, and not
    /// with the next frame: a screen that sleeps or is away has none.
    fn lock_move_lets_go(&mut self) {
        // (Open, a screen in the shrink way is drawn from its picture.)
        let is_drawn_from = |s: &ScreenId| self.lock.stage == Stage::Open && self.draw_scale(*s) != self.scale(*s);
        let kept: Vec<_> = self.screens.ids().filter(is_drawn_from).collect();
        self.backend.move_lets_go(&kept);
    }

    /// The check's: a move stands with so much of the lock there, or goes on from its start (None).
    /// `is_refused`: no picture can be had for one.
    pub fn hold_lock(&mut self, at: Option<f64>, is_refused: bool) {
        (self.lock.stands, self.lock.is_refused) = (at.map(|v| v.clamp(0.0, 1.0)), is_refused);
        self.lock.since = Instant::now();
        self.lock_clock();
        self.schedule_redraw();
    }

    /// It is locked: the keyboard, the pointer and all that a client holds of
    /// the person's input are taken, and what a press gave counts no more. The
    /// keyboard's way is shut by now (`Comp::give_keyboard`), so that what ends
    /// here gives it to nobody. (The same as a question for an administrator comes.)
    pub fn take_from_all(&mut self, had: Option<WlSurface>) {
        let (by, edge) = match self.lock.is_shut() {
            true => ("the screen is locked", crate::edge::Why::Lock),
            false => ("a question for a password stands", crate::edge::Why::Keyboard),
        };
        // Who had the keyboard, before anything is closed (`keyboard_stays`).
        let stays = self.keyboard_may_stay();
        self.app_menu_over(false);
        self.switcher_cancel();
        self.copy_late_ends();
        self.opening_ends();
        self.launcher_forget();
        self.launcher_close(by);
        self.edge_back(edge);
        self.rows_rest();
        // The keyboard's part of a menu before the pointer's, whose own end
        // would put the keyboard on the menu's window (`end_menus`).
        if let Some((serial, grab)) = self.client_grab.as_ref().and_then(|g| Some((g.serial, g.popup.clone()?))) {
            self.end_menus(serial, grab);
        }
        self.dismiss_popups(None, by);
        self.release_input(&[], None);
        self.cancel_hold();
        self.key_repeat_stop();
        (self.activating, self.bar_held, self.bar_last) = (None, None, None);
        // The releases of the buttons held go to nobody.
        for b in self.buttons_down.clone() {
            self.press_kept(b);
        }
        self.menu_presses.clear();
        self.held_press = None;
        // Nothing pressed before opens or asks for anything, also after it.
        self.recent_input.clear();
        self.activation.forget();
        self.leaving.forget();
        self.entering.forget();
        self.ways.forget();
        // The keyboard and the pointer. One whether it is the person may leave the keyboard where it is.
        let keys_go = self.keys_are_taken();
        if keys_go {
            self.keyboard_to_nobody();
            self.focus_return = had;
        } else {
            self.keyboard_stays(stays, had);
        }
        // Nobody may have had it, as an app was opening: the feed went on
        // naming the last window then.
        self.feed_sync();
        // (The column's piece is told of the lock itself.)
        self.feed_area();
        // The dock has the windows no more, also where nobody had the keyboard.
        self.feed_dock();
        self.pointer_to_nobody();
        self.held_buttons_end();
        if keys_go {
            self.held_keys_end();
        }
        self.cursor_status = CursorImageStatus::default_named();
        // (The program that draws the locked screen may have it at once.)
        self.refresh_pointer_focus();
    }

    /// What the keys may stay with beside a question that does not take them: the window they are in, or a
    /// surface of the shell's that stands on. Not what the desktop's own had them for (the launcher, the dock, a
    /// list to choose from, an app that opens): those are closed, and the keys meant for them are nobody's.
    fn keyboard_may_stay(&self) -> Stays {
        let focus = self.seat.get_keyboard().unwrap().current_focus().filter(|f| f.alive());
        let is_desktops = self.switching().is_some() || self.is_opening() || self.dock_keys_in_front();
        match focus.filter(|f| !is_desktops && !self.launcher_holds(f)) {
            Some(f) if self.window_of(&f).is_some() => Stays::Window,
            Some(f) if self.layer_takes_keyboard(&f) => Stays::Layer(f),
            _ => Stays::Nobody,
        }
    }

    /// The keyboard beside a question that does not take it: with what it may stay with, else with nobody until
    /// the question ends.
    fn keyboard_stays(&mut self, stays: Stays, had: Option<WlSurface>) {
        if matches!(stays, Stays::Layer(_)) {
            self.asking_leaves_beneath(had.clone());
        }
        let to = match stays {
            Stays::Window => had.clone(),
            Stays::Layer(surface) => Some(surface),
            Stays::Nobody => None,
        };
        let keyboard = self.seat.get_keyboard().unwrap();
        // (What closed just before may have left the keys with nobody already, with one of them held.)
        if to.is_none() || keyboard.current_focus() != to {
            // What is held is let go where it was pressed: whoever has the keyboard next is told of none of it.
            self.held_keys_end();
            self.typing_breaks_off();
        }
        match to.clone() {
            None => self.keyboard_to_nobody(),
            // (Past `give_keyboard`, which gives nobody the keyboard while a question stands.)
            Some(to) if keyboard.current_focus().as_ref() != Some(&to) => keyboard.set_focus(self, Some(to), SERIAL_COUNTER.next_serial()),
            Some(_) => {}
        }
        // Back to the window at the end, where it is not the one that has it: after a layer surface that holds it
        // alone too, when that goes.
        self.focus_return = had.filter(|_| to.is_none() || to == self.exclusive_layer());
    }

    /// What is held down as the screen is locked is let go now, for nobody,
    /// and its own release is kept when it comes, also after the lock. Else the
    /// library goes on counting it as down: a later click would hold the
    /// pointer after its end, and the next window with the keyboard would be
    /// told of a key it never got.
    fn held_buttons_end(&mut self) {
        let time = InputTime::now();
        let pointer = self.seat.get_pointer().unwrap();
        for button in self.buttons_down.clone() {
            let serial = SERIAL_COUNTER.next_serial();
            pointer.button(self, &ButtonEvent { button, state: ButtonState::Released, serial, time });
        }
        pointer.frame(self);
    }

    /// The same for the keys.
    pub fn held_keys_end(&mut self) {
        let time = InputTime::now();
        let keyboard = self.seat.get_keyboard().unwrap();
        let held: Vec<_> = self.key_fates.iter().filter(|(_, fate)| **fate == KeyFate::Forwarded).map(|(code, _)| *code).collect();
        for code in held {
            keyboard.input_forward(self, code, KeyState::Released, SERIAL_COUNTER.next_serial(), time, false);
            self.key_fates.insert(code, KeyFate::Locked);
        }
    }

    /// It is open: the keyboard to the surface that takes it exclusively, else
    /// to the window that had it, and the pointer to what is under it.
    pub fn give_back_to_all(&mut self) {
        self.lock_program_leaves();
        if let Some(l) = self.exclusive_layer() {
            self.focus_layer(&l);
        } else {
            let had = self.focus_return.take();
            self.give_back(had.as_ref());
        }
        self.feed_sync();
        self.feed_area();
        self.dock_changed();
        // Held back until now: it may be a key of the password's.
        let caps = self.seat.get_keyboard().unwrap().modifier_state().caps_lock;
        self.feed_caps_lock(caps);
        // At once: a scroll may come in the same turn of the loop.
        self.refresh_pointer_focus();
    }
}

/// What the keyboard stays with beside a question (`Comp::keyboard_stays`).
enum Stays {
    Window,
    Layer(WlSurface),
    Nobody,
}

/// A length in points, in pixels.
fn pixels(points: f64, scale: f64) -> i32 {
    (points * scale).round().max(1.0) as i32
}

/// A picture of that size in points, at `scale` pixels to a point: white, as
/// strong at each place as `strength` says of it, premultiplied.
fn picture(size: (f64, f64), scale: f64, strength: impl Fn(f64, f64) -> f64) -> MemoryRenderBuffer {
    let (w, h) = (pixels(size.0, scale), pixels(size.1, scale));
    let mut px = vec![0u8; (w * h * 4) as usize];
    for (i, p) in px.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (i as i32 % w, i as i32 / w);
        let at = |v: i32| (f64::from(v) + 0.5) / scale;
        // White: every channel is the alpha.
        p.fill((strength(at(x), at(y)) * 255.0).round() as u8);
    }
    MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (w, h), 1, Transform::Normal, None)
}

/// The padlock at `scale` pixels to a point.
fn padlock(scale: f64) -> MemoryRenderBuffer {
    picture((SIDE, SIDE), scale, |x, y| ink(x, y, scale) * PADLOCK)
}

/// A sign-in name at `scale` pixels to a point.
fn name(scale: f64, text: &str) -> MemoryRenderBuffer {
    picture((letters::width(text), letters::HEIGHT), scale, |x, y| if letters::is_dot(text, x, y) { MARK } else { 0.0 })
}

/// The password's field at `scale` pixels to a point.
fn field(scale: f64, shows: Field) -> MemoryRenderBuffer {
    let on = |away: f64| (0.5 - away * scale).clamp(0.0, 1.0);
    picture(FIELD, scale, |x, y| {
        let r = FIELD.1 / 2.0;
        let ground = if shows.place == Place::Field { on(stroke((x, y), (r, r), (FIELD.0 - r, r), r)) * GROUND } else { 0.0 };
        let mark = on(marks(x, y, shows)) * MARK;
        mark + ground * (1.0 - mark)
    })
}

/// The sign for somebody else at `scale` pixels to a point: a head and shoulders on a round
/// ground, with a ring where Return is for it.
fn others(scale: f64, shows: Others) -> MemoryRenderBuffer {
    let on = |away: f64| (0.5 - away * scale).clamp(0.0, 1.0);
    picture((OTHERS, OTHERS), scale, |x, y| {
        let (dx, dy) = (x - OTHERS / 2.0, y - OTHERS / 2.0);
        let away = dx.hypot(dy);
        let head = dx.hypot(dy + 4.5) - 4.5;
        let shoulders = (dx.hypot(dy - 10.0) - 8.0).max(dy - 9.0);
        let ring = if shows.has_keys { (away - 16.5).abs() - 1.0 } else { f64::INFINITY };
        let mark = (on(head.min(shoulders)) * PADLOCK).max(on(ring) * MARK);
        let ground = on(away - OTHERS / 2.0) * GROUND;
        mark + ground * (1.0 - mark)
    })
}

/// Whether a point is on the sign for somebody else, on a screen of `size`; all in points.
pub fn is_on_others(at: Point<f64, Logical>, size: Size<i32, Logical>) -> bool {
    let (x, y) = (at.x - (f64::from(size.w) - OTHERS) / 2.0, at.y - f64::from(size.h) / 2.0 - OTHERS_DOWN);
    (0.0..OTHERS).contains(&x) && (0.0..OTHERS).contains(&y)
}

/// How far (`x`, `y`) is from the field's dots and its sign, in points; less than
/// 0 in them.
fn marks(x: f64, y: f64, shows: Field) -> f64 {
    let middle = FIELD.1 / 2.0;
    let dots = (0..shows.dots).map(|i| {
        let at = (DOTS_IN + i as f64 * DOTS_APART, middle);
        stroke((x, y), at, at, DOT)
    });
    // The sign has its middle in the round end at the right, or where there is no field, in the middle.
    let at = (x - if shows.place == Place::Field { FIELD.0 - middle } else { FIELD.0 / 2.0 }, y - middle);
    let line = |a, b| stroke(at, a, b, 1.0);
    let sign = match shows.sign {
        None => f64::INFINITY,
        // A cross.
        Some(Sign::Wrong) => line((-5.0, -5.0), (5.0, 5.0)).min(line((-5.0, 5.0), (5.0, -5.0))),
        // A clock.
        Some(Sign::Wait) => ((at.0.hypot(at.1) - 7.0).abs() - 1.0).min(line((0.0, 0.0), (0.0, -4.0))).min(line((0.0, 0.0), (3.0, 0.0))),
        // An exclamation mark.
        Some(Sign::Cannot) => line((0.0, -7.0), (0.0, 1.5)).min(line((0.0, 6.0), (0.0, 6.0))),
    };
    dots.fold(sign, f64::min)
}

/// How far `p` is from the line between `a` and `b`, drawn with round ends and
/// `half` its width; less than 0 in it.
fn stroke(p: (f64, f64), a: (f64, f64), b: (f64, f64), half: f64) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let long = dx * dx + dy * dy;
    let along = if long > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / long).clamp(0.0, 1.0) } else { 0.0 };
    (p.0 - a.0 - along * dx).hypot(p.1 - a.1 - along * dy) - half
}

/// How much of the pixel around (`x`, `y`), in points, is the padlock: a body
/// with round corners, and a bow over it.
fn ink(x: f64, y: f64, scale: f64) -> f64 {
    let dx = (x - SIDE / 2.0).abs();
    let body = {
        let (qx, qy) = (dx - 14.0 + 5.0, (y - 32.0).abs() - 11.0 + 5.0);
        qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - 5.0
    };
    // Half a ring on two legs, which end in the body.
    let bow = {
        let middle = if y < 15.0 { (dx.hypot(y - 15.0) - 7.75).abs() } else { (dx - 7.75).abs().hypot((y - 23.0).max(0.0)) };
        middle - 1.75
    };
    (0.5 - body.min(bow) * scale).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEC: Duration = Duration::from_secs(1);

    fn at(stage: Stage, start: Start) -> Lock {
        Lock { stage, was_in_front: true, is_in_front: true, ..Lock::new(start, None) }
    }

    #[test]
    fn every_cell_of_the_table() {
        use {Event::*, Stage::*};
        let table = [
            // The event, then what it makes of Open, Locking, Locked and Opening.
            (Order, [Locking, Locking, Locked, Locking]),
            (Sleep, [Locked, Locked, Locked, Locked]),
            (Away, [Locked, Locked, Locked, Locked]),
            (Front, [Open, Locked, Locked, Opening]),
            (Right, [Open, Opening, Opening, Opening]),
            (MoveOver, [Open, Locked, Locked, Open]),
        ];
        for (event, want) in table {
            for (was, want) in [Open, Locking, Locked, Opening].into_iter().zip(want) {
                let mut l = at(was, Start::Locked);
                let (from, to, _) = l.on(event, Instant::now(), SEC, false);
                assert_eq!((from, to), (was, want), "{event:?} in {was:?}");
                assert_eq!(l.is_shut(), matches!(want, Locking | Locked));
            }
        }
    }

    #[test]
    fn a_start_is_locked_but_for_the_permission() {
        let start = |permit: Option<Duration>, events: &[Event], boot: Duration| {
            let mut l = Lock::new(Start::Locked, permit.map(Permit));
            assert_eq!(l.stage, Stage::Locked);
            for e in events {
                l.on(*e, Instant::now(), boot, false);
            }
            l.stage
        };
        use {Event::*, Stage::*};
        assert_eq!(start(None, &[Front], SEC), Locked);
        assert_eq!(start(Some(2 * SEC), &[Front], SEC), Open);
        // Behind another session it keeps it: that one was there first.
        assert_eq!(start(Some(2 * SEC), &[Away, Front], SEC), Open);
        // It lapses at its time, at a sleep and at an order.
        assert_eq!(start(Some(2 * SEC), &[Front], 2 * SEC), Locked);
        assert_eq!(start(Some(2 * SEC), &[Sleep, Front], SEC), Locked);
        assert_eq!(start(Some(2 * SEC), &[Order, Front], SEC), Locked);
        // It opens once.
        assert_eq!(start(Some(2 * SEC), &[Front, Away, Front], SEC), Locked);
        assert_eq!(start(Some(2 * SEC), &[Front, Order, MoveOver, Front], SEC), Locked);
    }

    #[test]
    fn started_open_it_is_locked_by_an_order_alone() {
        let mut l = Lock::new(Start::Open, None);
        for e in [Event::Front, Event::Away, Event::Front] {
            assert_eq!(l.on(e, Instant::now(), SEC, false).1, Stage::Open, "{e:?}");
        }
        // (A sleep that nothing could open it from never gets here: `lock_on`.)
        assert_eq!(l.on(Event::Sleep, Instant::now(), SEC, false).1, Stage::Locked);
        l.on(Event::Right, Instant::now(), SEC, false);
        l.on(Event::MoveOver, Instant::now(), SEC, false);
        assert_eq!(l.on(Event::Order, Instant::now(), SEC, false).1, Stage::Locking);
        assert!(l.opens_by_tool());
        assert!(!Lock::new(Start::Locked, None).opens_by_tool());
    }

    #[test]
    fn what_the_permission_may_be() {
        let now = 100 * SEC;
        let read = |t: &str| Permit::parse(t.as_bytes(), now);
        assert_eq!(read("none"), Ok(None));
        assert_eq!(read("none\n"), Ok(None));
        assert_eq!(read("115000000\n"), Ok(Some(Permit(115 * SEC))));
        assert!(Permit(115 * SEC).is_good(now) && !Permit(115 * SEC).is_good(115 * SEC));
        assert!(!Permit(115 * SEC).is_good(Duration::MAX));
        // Past its time it is read, and not good.
        assert!(!read("99000000").unwrap().unwrap().is_good(now));
        // It is told of while it is good only.
        let told = |until| Lock::new(Start::Locked, Some(Permit(until))).report()["may_open"].clone();
        assert_eq!((told(Duration::MAX), told(Duration::ZERO)), (true.into(), false.into()));
        for bad in ["", "\n", "yes", "-1", "+115000000", " 115000000", "115000000\n\n", "115.5", "160000001", "99999999999999999999", "184467440737095516160"] {
            assert!(read(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn the_cover_follows_its_times() {
        let mut l = at(Stage::Open, Start::Locked);
        let t0 = Instant::now();
        let length = |l: &Lock| l.way.unwrap().length();
        l.on(Event::Order, t0, SEC, false);
        let locking = length(&l);
        assert_eq!((l.strength(t0), l.strength(t0 + locking)), (0.0, 1.0));
        // Turned round in the middle of it, twice: from what is seen, not from an end.
        let t1 = t0 + locking / 5;
        for event in [Event::Right, Event::Order] {
            let seen = l.strength(t1);
            l.on(event, t1, SEC, false);
            assert!(seen > 0.1 && seen < 0.9 && (l.strength(t1) - seen).abs() < 1e-9, "{event:?}: {seen}");
        }
        assert_eq!(l.strength(t1 + length(&l)), 1.0);
        // Each says that its move is another one, whose end needs a clock, also in the same instant.
        assert!(l.on(Event::Right, t1, SEC, false).2 && l.on(Event::Order, t1, SEC, false).2 && !l.on(Event::Order, t1, SEC, false).2);
        // What does not wait is whole at once, wherever a move is.
        for event in [Event::Sleep, Event::Away, Event::Unused] {
            for begins in [Event::Order, Event::Right] {
                let mut l = at(if begins == Event::Order { Stage::Open } else { Stage::Locked }, Start::Locked);
                l.on(begins, t0, SEC, false);
                assert!(l.strength(t1) > 0.0 && l.strength(t1) < 1.0);
                l.on(event, t1, SEC, false);
                assert_eq!((l.stage(), l.strength(t1)), (Stage::Locked, 1.0), "{event:?}");
            }
        }
        // A screen that comes while it opens has the whole cover first.
        let mut l = at(Stage::Locked, Start::Locked);
        l.on(Event::Right, t0, SEC, false);
        l.on(Event::Front, t1, SEC, false);
        assert_eq!(l.strength(t1), 1.0);
    }

    #[test]
    fn a_program_that_ends_uncovers_nothing() {
        let l = at(Stage::Open, Start::Locked);
        for (is_dark, i) in [true, false].into_iter().flat_map(|d| (1..=100).map(move |i| (d, i))) {
            let mut l = CoverDraw { is_dark, strength: i as f32 / 100.0, ..l_cover(&l) };
            let with = (1.0 - l.strength) * (1.0 - l.color(true).0);
            assert!((with - (1.0 - l.color(false).0)).abs() < 1e-6, "{is_dark} {i}");
            assert!(l.color(true).1 != l.color(false).1);
            // Whole, it is so whatever is over it.
            l.strength = 1.0;
            assert_eq!((l.color(true).0, l.color(false).0), (1.0, 1.0));
        }
    }

    fn l_cover(l: &Lock) -> CoverDraw<'_> {
        CoverDraw { ids: &l.cover.ids, commit: l.cover.commit, strength: 1.0, is_dark: true, padlock: None, field: None, name: None, others: None }
    }

    #[test]
    fn locked_is_said_once_the_cover_was_seen() {
        let mut l = at(Stage::Open, Start::Locked);
        // A frame of the desktop is on the screen.
        l.prepare(1.0, true, true);
        l.queued(ScreenId::FIRST);
        l.on_screen(ScreenId::FIRST);
        l.on(Event::Sleep, Instant::now(), SEC, false);
        assert!(!l.is_said());
        l.prepare(1.0, true, true);
        assert!(!l.is_said(), "it is only made");
        l.queued(ScreenId::FIRST);
        assert!(!l.is_said(), "it is only on its way");
        l.on_screen(ScreenId::FIRST);
        assert!(l.is_said());
        // With no screen there is none to wait for; the first frame back is.
        l.on(Event::Away, Instant::now(), SEC, false);
        l.off_screen();
        assert!(l.is_said());
        l.on(Event::Front, Instant::now(), SEC, false);
        assert!(!l.is_said());
    }

    #[test]
    fn a_question_is_seen_once_the_first_frame_with_it_is_on_the_screen() {
        let mut l = at(Stage::Open, Start::Locked);
        let screen = ScreenId::FIRST;
        l.question_is_made(true);
        l.queued(screen);
        // The next scene comes to the same while that frame is still on its way.
        l.unchanged(screen);
        assert!(!l.question_is_seen(screen));
        l.on_screen(screen);
        assert!(l.question_is_seen(screen));
        l.unchanged(screen);
        assert!(l.question_is_seen(screen));
        // One more, in the place of the same picture.
        l.question_comes();
        l.question_is_made(true);
        l.unchanged(screen);
        assert!(l.question_is_seen(screen));
        l.question_is_made(false);
        l.unchanged(screen);
        assert!(!l.question_is_seen(screen));
    }

    #[test]
    fn a_frame_of_the_desktop_on_its_way_is_no_locked_screen() {
        for event in [Event::Unused, Event::Sleep] {
            let mut l = at(Stage::Open, Start::Locked);
            let t0 = Instant::now();
            l.on(Event::Sleep, t0, SEC, false);
            l.prepare(1.0, true, true);
            l.queued(ScreenId::FIRST);
            l.on_screen(ScreenId::FIRST);
            assert!(l.is_said());
            // It opens, and a frame of that is handed over. (The stage began
            // half its time ago: the cover is not whole.)
            l.on(Event::Right, t0, SEC, false);
            l.since = t0.checked_sub(l.way.unwrap().length() / 2).unwrap();
            l.prepare(1.0, true, true);
            l.queued(ScreenId::FIRST);
            l.on(event, Instant::now(), SEC, false);
            assert!(!l.is_said(), "that frame is still to come: {event:?}");
            l.on_screen(ScreenId::FIRST);
            assert!(!l.is_said(), "and it is on the screen: {event:?}");
            l.prepare(1.0, true, true);
            l.queued(ScreenId::FIRST);
            assert!(!l.is_said(), "{event:?}");
            l.on_screen(ScreenId::FIRST);
            assert!(l.is_said(), "{event:?}");
        }
    }

    #[test]
    fn locked_is_said_once_every_screen_has_the_cover() {
        let (first, second) = (ScreenId::FIRST, ScreenId::SECOND);
        let mut l = at(Stage::Open, Start::Locked);
        l.on(Event::Sleep, Instant::now(), SEC, false);
        l.prepare(1.0, true, true);
        l.queued(first);
        l.on_screen(first);
        assert!(l.is_said());
        // One that comes while locked has shown nothing yet.
        l.screen_comes(second);
        assert!(!l.is_said());
        l.prepare(2.0, true, true);
        l.queued(second);
        assert!(!l.is_said(), "it is only on its way");
        l.on_screen(second);
        assert!(l.is_said());
        // Each is waited for, whichever is shown first.
        l.on(Event::Away, Instant::now(), SEC, false);
        l.off_screen();
        l.on(Event::Front, Instant::now(), SEC, false);
        l.on(Event::Sleep, Instant::now(), SEC, false);
        l.prepare(2.0, true, true);
        l.queued(second);
        l.on_screen(second);
        assert!(!l.is_said(), "the first has not");
        l.prepare(1.0, true, true);
        l.queued(first);
        l.on_screen(first);
        assert!(l.is_said());
    }

    #[test]
    fn a_sign_ins_desktop_arrives_only_where_it_would_open_and_has_its_picture() {
        let behind = |start, permit: Option<Duration>| Lock { is_in_front: false, ..Lock::new(start, permit.map(Permit)) };
        let told = || Lock { is_told_open: true, ..behind(Start::Locked, None) };
        // Only behind, locked, on a session's screen, awake, and with the word or a permission that is good.
        assert!(told().arrives(SEC) && behind(Start::Locked, Some(2 * SEC)).arrives(SEC));
        assert!(!behind(Start::Locked, None).arrives(SEC) && !behind(Start::Locked, Some(SEC)).arrives(2 * SEC));
        assert!(!Lock { is_greeter: true, ..told() }.arrives(SEC) && !Lock { is_sleep_near: true, ..told() }.arrives(SEC));
        assert!(!Lock { is_in_front: true, ..told() }.arrives(SEC) && !Lock { stage: Stage::Open, ..told() }.arrives(SEC));
        let front = |mut l: Lock, is_drawn| {
            let (_, is, _) = l.on(Event::Front, Instant::now(), SEC, is_drawn);
            (is, l.is_arriving(), l)
        };
        // With no picture it opens as ever; with one, by the lock's own opening.
        let (is, arriving, _) = front(told(), false);
        assert_eq!((is, arriving), (Stage::Open, false));
        // A picture alone opens nothing.
        let (is, arriving, _) = front(behind(Start::Locked, None), true);
        assert_eq!((is, arriving), (Stage::Locked, false));
        for (event, to) in [(Event::Order, Stage::Locking), (Event::Sleep, Stage::Locked), (Event::Away, Stage::Locked), (Event::MoveOver, Stage::Open)] {
            let (is, arriving, mut l) = front(told(), true);
            assert_eq!((is, arriving), (Stage::Opening, true));
            // Its move starts with the whole of the lock there: the picture the sign-in screen showed last.
            assert_eq!(l.strength(l.since), 1.0);
            assert_eq!(l.on(event, Instant::now(), SEC, false).1, to, "{event:?}");
            assert!(!l.is_arriving(), "{event:?}");
        }
    }

    #[test]
    fn it_opens_once_at_the_services_word_as_it_comes_to_the_front() {
        let comes = |events: &[Event]| {
            let mut l = Lock { is_in_front: false, is_told_open: true, ..at(Stage::Locked, Start::Locked) };
            for e in events {
                l.on(*e, Instant::now(), SEC, false);
            }
            (l.stage, l.is_told_open)
        };
        use {Event::*, Stage::*};
        assert_eq!(comes(&[]), (Locked, true));
        assert_eq!(comes(&[Front]), (Open, false));
        assert_eq!(comes(&[Front, Away, Front]), (Locked, false));
        for ends in [Order, Sleep, Unused] {
            assert_eq!(comes(&[ends, Front]), (Locked, false), "{ends:?}");
        }
        // The first word ends the permission of the start, so that it never opens by both.
        let mut l = Lock::new(Start::Locked, Some(Permit(2 * SEC)));
        l.permit_ends();
        l.on(Front, Instant::now(), SEC, false);
        assert_eq!(l.stage, Locked);
    }

    #[test]
    fn it_is_a_sign_in_where_it_may_open_as_it_first_comes_to_the_front() {
        use Event::*;
        let comes = |is_told_open, permit: Option<Duration>, events: &[Event]| {
            let mut l = Lock { is_in_front: false, is_told_open, ..Lock::new(Start::Locked, permit.map(Permit)) };
            for e in events {
                l.on(*e, Instant::now(), SEC, false);
            }
            l.is_sign_in
        };
        // By the word or the permission, and it stays one.
        assert!(comes(true, None, &[Front]) && comes(false, Some(2 * SEC), &[Front]));
        assert!(comes(true, None, &[Front, Away, Front, Sleep]));
        // Not before it is there, nor where neither lets it open.
        assert!(!comes(true, None, &[]) && !comes(false, None, &[Front]) && !comes(false, Some(SEC), &[Front]));
        assert!(!comes(true, None, &[Sleep, Front]) && !comes(true, None, &[Order, Front]));
        // Nor by a word for one that has been in front.
        let mut l = Lock::new(Start::Locked, None);
        l.on(Front, Instant::now(), SEC, false);
        l.on(Away, Instant::now(), SEC, false);
        l.is_told_open = true;
        l.on(Front, Instant::now(), SEC, false);
        assert!((l.stage, l.is_sign_in) == (Stage::Open, false));
    }

    #[test]
    fn a_frame_counts_from_when_it_comes_to_the_front() {
        let mut l = Lock::new(Start::Locked, None);
        assert!(!l.has_frame());
        l.on(Event::Front, Instant::now(), SEC, false);
        assert!(!l.has_frame());
        l.on_screen(ScreenId::FIRST);
        assert!(l.has_frame());
        l.on(Event::Away, Instant::now(), SEC, false);
        l.off_screen();
        assert!(!l.has_frame());
        l.on(Event::Front, Instant::now(), SEC, false);
        assert!(!l.has_frame());
        // With no screen lit there is none to wait for, nor with one that is away.
        l.screens_away(ScreenId::FIRST.bit());
        assert!(l.has_frame());
        l.screens_away(0);
        assert!(!l.has_frame());
        l.screen_goes(ScreenId::FIRST);
        assert!(l.has_frame());
    }

    #[test]
    fn it_draws_behind_only_to_come_to_the_front() {
        let mut l = Lock { is_in_front: false, ..at(Stage::Locked, Start::Locked) };
        assert!(l.rests());
        l.gets_ready = true;
        assert!(!l.rests());
        l.is_sleep_near = true;
        assert!(l.rests());
    }

    #[test]
    fn a_session_that_starts_behind_is_said_to_be_locked_from_the_first() {
        let told = |l: &mut Lock| {
            let (login, mut heard) = tokio::sync::mpsc::unbounded_channel();
            l.tells(login);
            matches!(heard.try_recv(), Ok(Say::Locked(true)))
        };
        // (`at` is in front; a new one has not been.)
        assert!(told(&mut Lock::new(Start::Locked, None)));
        assert!(!told(&mut at(Stage::Locked, Start::Locked)), "in front, and nothing is shown yet");
        assert!(!told(&mut Lock::new(Start::Open, None)));
    }

    #[test]
    fn a_screen_that_goes_is_not_waited_for_and_its_place_starts_anew() {
        let (first, second) = (ScreenId::FIRST, ScreenId::SECOND);
        let mut l = at(Stage::Open, Start::Locked);
        l.screen_comes(second);
        l.on(Event::Sleep, Instant::now(), SEC, false);
        l.prepare(1.0, true, true);
        l.queued(first);
        l.on_screen(first);
        assert!(!l.is_said(), "the second has not shown it");
        l.screen_goes(second);
        assert!(l.is_said());
        // Another in its place has shown nothing of what that one had.
        l.screen_comes(second);
        assert!(!l.is_said());
        // And with none at all it is locked all the same.
        l.screen_goes(second);
        l.screen_goes(first);
        assert!(l.is_said());
    }

    #[test]
    fn a_screen_that_is_away_is_not_waited_for_to_come_to_rest() {
        let (first, second) = (ScreenId::FIRST, ScreenId::SECOND);
        let mut l = at(Stage::Open, Start::Locked);
        l.screen_comes(second);
        l.on(Event::Sleep, Instant::now(), SEC, false);
        for (screen, is_calm) in [(first, false), (second, false), (first, true)] {
            l.prepare(1.0, false, is_calm);
            l.queued(screen);
            l.on_screen(screen);
        }
        l.held = Some(std::os::fd::OwnedFd::from(std::fs::File::open("/dev/null").unwrap()).into());
        assert!(l.is_said() && !l.is_calm(), "the second is not at rest");
        l.screens_away(second.bit());
        assert!(l.is_calm() && l.held.is_none(), "away, it holds no sleep up");
        l.screens_away(0);
        assert!(!l.is_calm(), "and back it is waited for again");
        // The second has the program's picture on it, which may not stay; and then the cover alone, which
        // may, once the program is not waited for: no other frame has to come.
        l.bare_may_stay();
        assert!(!l.is_calm(), "what is over the cover does not stay");
        l.prepare(1.0, true, false);
        l.queued(second);
        l.on_screen(second);
        assert!(!l.is_calm(), "the program is waited for");
        l.bare_may_stay();
        assert!(l.is_calm(), "and now it is not");
    }

    #[test]
    fn the_padlock_is_in_its_square() {
        for scale in [1.0, 1.5, 2.0] {
            // The body, the bow, the hole under it, and the corners.
            assert_eq!(ink(24.0, 32.0, scale), 1.0);
            assert_eq!(ink(24.0, 7.25, scale), 1.0);
            assert_eq!(ink(24.0, 16.0, scale), 0.0);
            assert_eq!(ink(31.75, 18.0, scale), 1.0);
            for (x, y) in [(0.5, 0.5), (47.5, 0.5), (0.5, 47.5), (47.5, 47.5)] {
                assert_eq!(ink(x, y, scale), 0.0);
            }
        }
        assert_eq!([1.0, 1.5, 2.0].map(|s| pixels(SIDE, s)), [48, 72, 96]);
    }

    #[test]
    fn the_field_shows_the_dots_and_the_sign() {
        let shows = |dots, sign| Field { dots, sign, ..Field::default() };
        let is_on = |x, y, f| marks(x, y, f) < 0.0;
        // A dot for each character, and none after them.
        for i in 0..DOTS_MAX {
            let x = DOTS_IN + i as f64 * DOTS_APART;
            assert!(is_on(x, 18.0, shows(i + 1, None)) && !is_on(x, 18.0, shows(i, None)));
            assert!(!is_on(x + DOTS_APART / 2.0, 18.0, shows(DOTS_MAX, None)));
        }
        // The signs are three, each with a place that the others leave free.
        let places = [(Sign::Wrong, (225.5, 21.5)), (Sign::Wait, (229.0, 18.0)), (Sign::Cannot, (222.0, 12.8))];
        for (sign, _) in places {
            for (other, (x, y)) in places {
                assert_eq!(is_on(x, y, shows(DOTS_MAX, Some(sign))), sign == other, "{sign:?} at {other:?}'s place");
            }
        }
        assert!(places.iter().all(|(_, (x, y))| !is_on(*x, *y, shows(DOTS_MAX, None))));
        // With no field it stands in the middle.
        for (sign, (x, y)) in places {
            let alone = Field { place: Place::Sign, dots: 0, sign: Some(sign) };
            assert!(is_on(x - 102.0, y, alone) && !is_on(x, y, alone), "{sign:?}");
        }
    }

    #[test]
    fn where_the_sign_for_somebody_else_is_pressed() {
        // As `CoverDraw::pictures` has it, on a screen of 800x600.
        let is = |x: f64, y: f64| is_on_others((x, y).into(), (800, 600).into());
        assert!(is(382.0, 416.0) && is(400.0, 434.0) && is(417.9, 451.9));
        // Beside it, over and under it, and on the field and the padlock.
        assert!(!is(381.9, 434.0) && !is(418.0, 434.0) && !is(400.0, 415.9) && !is(400.0, 452.0));
        assert!(!is(400.0, 391.0) && !is(400.0, 300.0));
    }

    #[test]
    fn the_key_that_locks() {
        let held = |ctrl, logo, alt, shift| ModifiersState { ctrl, logo, alt, shift, ..Default::default() };
        let q = Some('q');
        assert!(is_key(|| q, &held(true, true, false, false)));
        for not in [held(true, false, false, false), held(false, true, false, false), held(true, true, true, false), held(true, true, false, true)] {
            assert!(!is_key(|| q, &not));
        }
        assert!(!is_key(|| Some('w'), &held(true, true, false, false)) && !is_key(|| None, &held(true, true, false, false)));
    }
}
