//! What a renderer backend provides to a host (the Node-API module now, the Rust interface's
//! runtime later). `docs/backend.md` describes the whole contract; this trait is the part a host
//! calls. One backend exists, so the trait marks the line rather than generalising over many.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::protocol::{Batch, Event, Request};
use crate::surface::{PostUi, SurfaceHost};

/// Where a backend sends events. Called on the backend's drawing thread; must not block.
pub type EventSink = Arc<dyn Fn(Event) + Send + Sync>;

/// The person chose Control as the key for shortcuts (D257), as the desktop's settings said last.
static IS_CONTROL_CHOSEN: AtomicBool = AtomicBool::new(false);

/// The desktop's word on the key for shortcuts, where the logo key is Command.
pub fn choose_shortcut_key(is_control: bool) {
    IS_CONTROL_CHOSEN.store(is_control, Ordering::Relaxed);
}

/// Whether the person chose Control. False until the desktop has said it.
pub fn is_control_chosen() -> bool {
    IS_CONTROL_CHOSEN.load(Ordering::Relaxed)
}

/// Whether the desktop named by `XDG_CURRENT_DESKTOP` (a list with colons between) is ours, where
/// the logo key is Command (D63; docs/commands.md, "The platforms").
pub fn is_command_logo(desktop: Option<&str>) -> bool {
    desktop.is_some_and(|names| names.split(':').any(|name| name == "Rouge"))
}

/// The window to open.
#[derive(Clone, Debug, Default)]
pub struct WindowSpec {
    pub title: String,
    /// The logo key is Command, as on our desktop ([`is_command_logo`]).
    pub is_command_logo: bool,
    /// Logical size in points.
    pub width: f32,
    pub height: f32,
    /// The smallest size the app declares for its window, in points ([`min_size_from_env`]).
    /// None: [`window_min_size`] gives kit's default, lowered to the window's size.
    pub min_size: Option<(f32, f32)>,
    /// Serve the inspect interface ([`crate::inspect`]) on this Unix socket path.
    pub inspect: Option<String>,
    /// The fonts to draw with, when the app or the platform chooses them.
    pub fonts: Fonts,
    /// Backend-specific flags, passed through unchanged (diagnostics only; nothing in the
    /// framework or its tests depends on them).
    pub backend_args: Vec<String>,
    /// Whose behaviour the window follows where a platform has its own (text rasterisation,
    /// pop-up menus), and the physics of its scrolling. Our OS's behaviour by default, on every
    /// platform.
    pub platform: PlatformBehavior,
    /// Whether the window keeps the platform's title bar or the app draws its own bar there.
    pub title_bar: TitleBar,
    /// The app's id (reverse-DNS, `com.rougeos.Tasks`): what the display server knows the app's windows by, and the first
    /// part of its shell surfaces' names. None: the platform's default.
    pub app_id: Option<String>,
    /// The app has no window: its tree's top-level `shell_surface` elements are surfaces attached
    /// to the display ([`crate::shell`]). Where none can be had, the process exits with
    /// [`crate::shell::UNAVAILABLE_EXIT`].
    pub shell: bool,
    /// The app runs without a window (`kit.runsWithoutWindow` in its declaration;
    /// docs/app-structure.md, "An app that runs without a window"): the person's close of its
    /// window closes the window and leaves the process ([`crate::protocol::Event::WindowClosed`]),
    /// and the app opens and closes its window itself ([`crate::protocol::Request::Window`]).
    pub runs_without_window: bool,
    /// With `runs_without_window`, the process starts with no window (`kit-react start
    /// --windowless`): the app opens one when it wants it.
    pub starts_windowless: bool,
    /// A piece of the desktop that asked to be ended when it hangs (`kit.endsWhenHung`), in a
    /// process that the compositor handed its connection, and so starts again (backend-rune's
    /// hung.rs).
    pub ends_when_hung: bool,
    /// For our checks only (`KIT_TEST_SHOW_BEFORE_CONTENT`, docs/environment.md): no window's
    /// first present is held until its content (docs/proposals/first-content.md), so that the
    /// checks of a window shown before its content (T569's early close) still run, as on a
    /// platform that cannot hold one. Never an app's choice: no declaration or call sets it.
    pub test_shows_before_content: bool,
}

/// What [`Backend::claim`] found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Claim {
    /// This process is the app's: it goes on to open its window.
    First,
    /// The app already runs, and has this start's launch: the start ends, successfully.
    Forwarded,
    /// The app's name is held by a process that was not handed the launch, or that did not take
    /// it: the start ends with this line and a failing status.
    Refused(String),
    /// The same, for a start that is the app's own unit and finds its name held by a process
    /// outside it (a development copy; T579, [`crate::launch::is_held_elsewhere`]): the start
    /// ends with this line and status 0, so that the service manager does not start it again and
    /// again while that process lives.
    Yielded(String),
    /// Started by the bus (`--from-bus`), its first call was refused, and answered: the start
    /// ends, successfully, having shown nothing and run none of the app's code (T558).
    Answered,
}

/// What a start brings to [`Backend::claim`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Start {
    /// This start's own launch; none for a start with no window (`--windowless`).
    Own(Option<crate::launch::Launch>),
    /// Started by the session's bus for a call it holds (`--from-bus`, which the app's unit
    /// passes; docs/proposals/opens.md, option C): that call is the start's launch. With no call
    /// within the bound (a start by hand of the unit), `otherwise`: an activate for an app with a
    /// window to open, none for one started with no window.
    FromBus { otherwise: Option<crate::launch::Launch> },
}

/// The window's title bar (docs/protocol.md, "The window's title bar").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitleBar {
    /// The platform's own title bar, above the app's content: the default.
    #[default]
    Shown,
    /// No title bar: the app's content fills the window and the app draws its own bar at the
    /// top, which it marks as moving the window (`moves_window`). The window's own controls stay
    /// where the platform keeps them over the content (macOS's three buttons), placed where the
    /// app asks (`window_controls`), and the window's corners are as round as it says
    /// (`window_radius`) where the platform rounds them. On Linux, only our compositor has such
    /// a window (it draws the controls and moves the window itself); elsewhere on Linux nothing
    /// changes.
    Hidden,
}

impl TitleBar {
    /// `shown` or `hidden`.
    pub fn parse(v: &str) -> Option<TitleBar> {
        match v.trim() {
            "shown" => Some(TitleBar::Shown),
            "hidden" => Some(TitleBar::Hidden),
            _ => None,
        }
    }

    /// From `KIT_TITLE_BAR` (`shown`, the default, or `hidden`), which the launcher sets from
    /// its `titleBar` option.
    pub fn from_env() -> TitleBar {
        match std::env::var("KIT_TITLE_BAR") {
            Err(_) => TitleBar::Shown,
            Ok(v) if v.is_empty() => TitleBar::Shown,
            Ok(v) => TitleBar::parse(&v).unwrap_or_else(|| {
                eprintln!("kit: KIT_TITLE_BAR={v}: expected `shown` or `hidden`; using `shown`");
                TitleBar::Shown
            }),
        }
    }
}

/// A size in points written `WIDTHxHEIGHT` (`720x420`), both finite and above zero.
pub fn parse_size(v: &str) -> Option<(f32, f32)> {
    let (w, h) = v.trim().split_once('x')?;
    let (w, h) = (w.trim().parse::<f32>().ok()?, h.trim().parse::<f32>().ok()?);
    (w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0).then_some((w, h))
}

/// The window's smallest size from `KIT_MIN_SIZE` (`WIDTHxHEIGHT` in points), which the launcher
/// sets from the app's declaration (`kit.minSize` in its package.json). Unset or empty: none. A
/// value that is not a size is named on standard error and ignored.
pub fn min_size_from_env() -> Option<(f32, f32)> {
    let v = std::env::var("KIT_MIN_SIZE").ok().filter(|v| !v.trim().is_empty())?;
    let size = parse_size(&v);
    if size.is_none() {
        eprintln!("kit: KIT_MIN_SIZE={v}: expected WIDTHxHEIGHT in points; ignored");
    }
    size
}

/// The smallest a window may be made when its app declares no `minSize`, in points: room for a
/// sidebar and a content column.
pub const DEFAULT_MIN_SIZE: (f32, f32) = (420.0, 400.0);

/// How long the app has, from [`crate::protocol::Event::Closing`], to finish a write it holds
/// before its process ends (docs/app-structure.md, "When the process ends"). A write takes well
/// under a millisecond and the event's round trip a few; the bound is far above both and below
/// what a person closing a window, an update or the end of a session would notice. Agreed with
/// the apps' coordinator (T432): it stands until an app shows a write held longer than 100 ms.
pub const CLOSING_BOUND: Duration = Duration::from_millis(200);

/// The smallest size a window states to the platform: the app's declared `minSize` when it has
/// one; else [`DEFAULT_MIN_SIZE`] lowered, on each axis, to the size the window opens at, so a
/// small window opens as asked and cannot be made smaller than it opened. Always a size: a
/// backend never falls back on a minimum of its own.
pub fn window_min_size(declared: Option<(f32, f32)>, opens_at: (f32, f32)) -> (f32, f32) {
    declared.unwrap_or((DEFAULT_MIN_SIZE.0.min(opens_at.0), DEFAULT_MIN_SIZE.1.min(opens_at.1)))
}

/// The size a window's content asks to be first shown at (`<Window initialContentSize>`;
/// docs/proposals/window-content-size.md), in points: the content alone, without the title bar and
/// whatever else the window draws around it.
#[derive(serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct ContentSize {
    pub width: f32,
    pub height: f32,
    /// Too big for its screen, it is made smaller in proportion, as a picture is; else each side is
    /// cut on its own.
    #[serde(default)]
    pub is_proportional: bool,
}

/// The size of the window that shows `content`, in whole points: the content and what the window
/// draws `around` it, within the `room` its screen gives a window (None: not known), and at least
/// `min` ([`window_min_size`]), which wins over the room.
pub fn window_size_for(content: ContentSize, around: (f32, f32), min: (f32, f32), room: Option<(f32, f32)>) -> (f32, f32) {
    let (mut width, mut height) = (content.width, content.height);
    if let Some(room) = room {
        // A room smaller than the smallest window is that window's.
        let most = ((room.0.floor().max(min.0) - around.0).max(1.0), (room.1.floor().max(min.1) - around.1).max(1.0));
        if content.is_proportional {
            let by = (most.0 / width).min(most.1 / height).min(1.0);
            (width, height) = (width * by, height * by);
        } else {
            (width, height) = (width.min(most.0), height.min(most.1));
        }
    }
    // Up to a whole point, so that nothing of the content is cut; a hair over one is the
    // arithmetic's.
    let whole = |side: f32| (side - 0.01).ceil();
    (whole(width + around.0).max(min.0), whole(height + around.1).max(min.1))
}

/// Whose behaviour a window follows for one aspect: ours (what the framework does on our OS,
/// drawn and computed by the renderer) or the host platform's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Behavior {
    /// Ours: the same on every platform, as on our OS.
    #[default]
    Own,
    /// The host platform's (macOS's text rasterisation, native menus).
    Platform,
}

impl Behavior {
    fn parse(v: &str) -> Option<Behavior> {
        match v.trim() {
            "own" => Some(Behavior::Own),
            "platform" | "native" => Some(Behavior::Platform),
            _ => None,
        }
    }
}

/// Where a host platform (macOS today) would otherwise substitute its own behaviour for ours.
/// On our OS both choices are the same thing. Defaults: all [`Behavior::Own`], so a preview on
/// another platform shows what our OS shows. Scrolling is always ours: the glide after the
/// fingers lift and the stretch and return at the ends are computed from the finger deltas, and
/// a platform's own momentum events are ignored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlatformBehavior {
    /// How glyphs are rasterised. Own: our OS's rasteriser and weights. Platform: the
    /// platform's look (on macOS: CoreText's font smoothing, reproduced).
    pub text: Behavior,
    /// Pop-up and context menus the renderer would open by itself (a text field's menu).
    /// Own: none open, as on our OS until the framework draws its own. Platform: native menus.
    pub menus: Behavior,
    /// How touch and trackpad scrolling moves: the stretch past an end, the return to it, the
    /// glide.
    pub scroll_physics: ScrollPhysics,
}

/// The feel of the framework's own scrolling, the same on every platform.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollPhysics {
    /// As a native macOS list draws a trackpad flick, a pull past an end and its return: a
    /// cubic glide launched from an average of the finger's speed, a stretch that tends to the
    /// view's own length, and AppKit's return (kit/docs/scrolling.md, "As a native Mac list").
    /// The default, on every platform (D62, refined 2026-12-17).
    #[default]
    MacList,
    /// The renderer's own defaults (an iOS-like, looser feel), for comparison.
    Renderer,
}

/// How fast a trackpad flick's glide starts, from the finger's last movements. The default is
/// the launch fitted on a native list, the owner's choice (T080, 2026-12-18: "the same distance
/// as a Mac list"); the launch they first felt when choosing the native list's scrolling stays
/// a switch away in the canvas (kit/docs/scrolling.md, "As a native Mac list"). A process-wide
/// setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GlideLaunch {
    /// As the owner first felt it in the canvas (T020): a flick carries about 2.5 times as far
    /// as a native list's.
    Chosen,
    /// As a native list launches its glide, fitted on recordings of one under a real trackpad:
    /// the default.
    #[default]
    Native,
}

impl GlideLaunch {
    pub fn name(self) -> &'static str {
        match self {
            GlideLaunch::Chosen => "chosen",
            GlideLaunch::Native => "native",
        }
    }

    pub fn parse(s: &str) -> Option<GlideLaunch> {
        [GlideLaunch::Chosen, GlideLaunch::Native].into_iter().find(|l| l.name() == s)
    }
}

impl PlatformBehavior {
    /// From the environment: `KIT_PLATFORM_TEXT` and `KIT_PLATFORM_MENUS`, each `own` (the
    /// default) or `platform`, and `KIT_SCROLL_PHYSICS`, `mac-list` (the default) or `renderer`.
    pub fn from_env() -> PlatformBehavior {
        let get = |k: &str| match std::env::var(k) {
            Ok(v) => Behavior::parse(&v).unwrap_or_else(|| {
                eprintln!("kit: {k}={v}: expected `own` or `platform`; using `own`");
                Behavior::Own
            }),
            Err(_) => Behavior::Own,
        };
        let scroll_physics = match std::env::var("KIT_SCROLL_PHYSICS").as_deref() {
            Err(_) | Ok("mac-list") => ScrollPhysics::MacList,
            Ok("renderer") => ScrollPhysics::Renderer,
            Ok(v) => {
                eprintln!("kit: KIT_SCROLL_PHYSICS={v}: expected `mac-list` or `renderer`; using `mac-list`");
                ScrollPhysics::MacList
            }
        };
        PlatformBehavior {
            text: get("KIT_PLATFORM_TEXT"),
            menus: get("KIT_PLATFORM_MENUS"),
            scroll_physics,
        }
    }
}

/// The two font roles of the design language (kit/design/tokens.md, "Type"): the interface
/// font, for all text, and the code font, for monospace text (code, key caps, figures). Each
/// is a list of font files (TrueType, OpenType or collections; variable fonts included),
/// registered in order; the first family they declare takes the role. Empty: the backend's
/// default for that role. Monospace text is drawn with ligatures off.
///
/// `scripts` are the interface font's files for one script each, `(ISO 15924 tag, file)`: what
/// the interface font lacks of that script is drawn in it, before the system's fonts. A backend
/// opens one only when a text to draw holds the script.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fonts {
    pub interface: Vec<String>,
    pub code: Vec<String>,
    pub scripts: Vec<(String, String)>,
}

impl Fonts {
    /// From the environment: `KIT_FONT_INTERFACE` and `KIT_FONT_CODE`, each a list of font
    /// file paths separated by `:`, and `KIT_FONT_SCRIPTS`, a list of `TAG=PATH`.
    pub fn from_env() -> Fonts {
        let list = |k: &str| std::env::var(k).ok().map(|v| v.split(':').filter(|s| !s.is_empty()).map(str::to_string).collect()).unwrap_or_default();
        let script = |s: &String| s.split_once('=').map(|(tag, file)| (tag.to_string(), file.to_string()));
        Fonts { interface: list("KIT_FONT_INTERFACE"), code: list("KIT_FONT_CODE"), scripts: list("KIT_FONT_SCRIPTS").iter().filter_map(script).collect() }
    }
}

/// The scale of a display as it gives it, from one kept in single precision. Displays give theirs
/// in 120ths where it is not a whole number: 4/3 kept so is 1.3333334, and 864 points at that are
/// a little over 1152 pixels, one more once rounded up. A scale that is no 120th is kept as it is.
pub fn exact_scale(scale: f32) -> f64 {
    let scale = f64::from(scale);
    let near = (scale * 120.0).round() / 120.0;
    if (near - scale).abs() < 1e-6 { near } else { scale }
}

pub trait Backend: Sync {
    /// Opens the window and runs the drawing loop on the calling thread until the window
    /// closes. On macOS this must be the process's main thread.
    fn run(&'static self, window: WindowSpec);

    /// Starts the drawing loop on a thread of the backend's own and returns at once, so the
    /// caller's thread stays free (one JavaScript context instead of two). Not every backend or
    /// platform allows it: an error says why.
    fn run_detached(&'static self, window: WindowSpec) -> Result<(), String>;

    /// Where events go from now on.
    fn set_sink(&self, sink: EventSink);

    /// Waits until the window exists and batches can be submitted.
    fn wait_ready(&self, timeout: Duration) -> Result<(), String>;

    /// One commit. Decoded by the caller; applied on the drawing thread before its next frame.
    fn submit(&self, batch: Batch) -> Result<(), String>;

    /// A synchronous read of what the drawing thread publishes. Answered on the calling thread.
    fn request(&self, request: Request) -> Result<serde_json::Value, String>;

    /// Closes the window.
    fn quit(&self);

    /// The app has finished what it does on [`crate::protocol::Event::Closing`]: the process may
    /// end now, before [`CLOSING_BOUND`].
    fn closing_done(&self) {}

    /// The app's code was handed something to answer that is no event of the drawing side: another
    /// app's file dialog, or the question whether it is there. It counts as unanswered until that
    /// code has come to it. On any thread.
    fn expect_answer(&self) {}

    /// A window of the app's comes forward, for a request it is answering
    /// (crate::show_requests): the one called `window`, or the one used last, or else the next
    /// that opens. Only with `press`, asked as the window is brought forward.
    fn come_forward(&self, _window: Option<String>, _press: crate::show_requests::Press) {}

    /// Asks the person for one folder with the desktop's dialog, over a window of the app's
    /// (crate::folder_choice), and gives `answer` what came of it, on a thread of the backend's.
    /// A backend with no way to ask says there is no dialog.
    fn choose_folder(&self, _asked: crate::folder_choice::Asked, _request: std::sync::Arc<crate::folder_choice::Request>, answer: Box<dyn FnOnce(crate::folder_choice::Chosen) + Send>) {
        answer(crate::folder_choice::Chosen::Unavailable)
    }

    /// Tells `on_value` whether such a dialog can be had, once and again when that changes, until
    /// what is returned is called.
    fn follow_folder_chooser(&self, on_value: Box<dyn Fn(bool) + Send>) -> Box<dyn FnOnce() + Send> {
        on_value(false);
        Box::new(|| {})
    }

    /// How another app is given a file ([`crate::apps::open`]). Without a way of the backend's
    /// own, none can be. Asked for on the JavaScript thread, and used on others.
    fn apps(&self) -> &(dyn crate::apps::Deliver + Sync) {
        &crate::apps::Nowhere
    }

    /// Takes the press that the app is answering, to ask for its token with, which lets another app's
    /// window come forward with the keyboard (desktop/compositor/docs/activation.md). The token comes
    /// through what [`crate::apps::PressAsk`] returns, and none where there is no press or no such
    /// thing. `app`: the one that the caller names, if it names one; a window asks once the app is
    /// found, and names that one. `is_sure`: that app comes forward for it; where it may not, a piece
    /// of the shell too asks once it is known to, as its token takes the keyboard from the window in
    /// front. On the JavaScript thread.
    fn press_token(&self, _app: Option<&str>, _is_sure: bool) -> crate::apps::PressAsk {
        Box::new(|_| std::sync::mpsc::channel().1)
    }

    /// Before any of the app's code runs (docs/app-structure.md, "Launches"): with `is_single`,
    /// the app becomes its id's one process, or hands its own launch ([`Start`]) to the one that
    /// is; as the first, that launch is the app's first launch event. Without a backend of its
    /// own: the first, and no launch.
    fn claim(&self, _id: Option<&str>, _start: Start, _is_single: bool) -> Claim {
        Claim::First
    }

    /// The app's code has loaded, or failed to, the process then ending at once (T714): the launches
    /// that a start by the bus gave the app meanwhile are answered now, as taken or with
    /// [`crate::launch::DID_NOT_START`].
    fn app_loaded(&self, _is_loaded: bool) {}

    /// The app's whole tree was taken down by an error that nothing caught. A backend with no window
    /// of the app on screen ends the process with status 1, saying `error`, and does not return; one
    /// with a window does nothing. `has_drawn`: a frame of the app's has been on screen.
    fn app_failed(&self, _error: &str, _has_drawn: bool) {}

    /// Run by an app's own unit as it stops (`kit-react did-not-start`, T714), in a process that is
    /// not the app and shows nothing: if the unit's last run was not seen to start, every call the
    /// session's bus holds for the app is answered [`crate::launch::DID_NOT_START`]. The name may
    /// then be this process's until it ends, which it must do at once. An error, why it could not be
    /// done: the name is then not held.
    fn did_not_start(&self, _id: &str) -> Result<(), String> {
        Ok(())
    }

    /// Renders a tree off screen, with no window (`crate::picture`, `docs/pictures.md`):
    /// `batch` holds the whole tree's operations, its top-level elements appended to the root.
    /// Returns at once: pictures render one at a time on a thread of the backend's own, and
    /// `done` is called there with the result. A picture too large, or one asked while
    /// [`crate::picture::QUEUE`] already wait, is answered before this returns. Needs no window
    /// to be open.
    fn render_picture(&self, _spec: crate::picture::Spec, _batch: Batch, done: crate::picture::Done) {
        done(Err(crate::picture::Failure::new(crate::picture::FailKind::Failed, "this backend cannot render pictures")))
    }

    /// Any thread: sends a call that takes passwords ([`crate::password_calls`]), each the text that its
    /// field holds then. `done` is told once, whatever becomes of the fields: with no such field, that
    /// there is no password. A key that waits for the app's answer waits for this too.
    fn call_with_passwords(&self, _call: crate::password_calls::PasswordCall, done: crate::password_calls::Done) {
        done(Err(crate::password_calls::Unsent::NoPassword));
    }

    /// Serves as the desktop's painter (`crate::painter`, `docs/painter.md`) under the set
    /// `set`: connects to the compositor, names the set, and from then on hands each piece asked
    /// for to `sink`, on a thread of the backend's own. Needs no window to be open. An error if
    /// this process was not started as the shell's painter, or already serves. `display` is the
    /// descriptor of the connection the shell handed this process, as the launcher took it from
    /// the environment (docs/shell-surfaces.md, "What a piece hands its children"); the backend
    /// then owns it. None: the backend reads `WAYLAND_SOCKET` itself (an older launcher).
    fn painter_serve(&self, _set: &str, _display: Option<i32>, _sink: crate::painter::Sink) -> Result<(), String> {
        Err("this backend cannot paint for the desktop".into())
    }

    /// Names another set while serving: the questions still open are dropped, and the pieces of
    /// the new set are asked for. At most four sets in ten seconds, the first included.
    fn painter_set(&self, _set: &str) -> Result<(), String> {
        Err("this backend cannot paint for the desktop".into())
    }

    /// The answer to the request numbered `serial`: rendered at the size asked and handed over,
    /// or the reason it could not be, given to the compositor. A failure on the way is told to
    /// the sink as [`crate::painter::Event::Failed`].
    fn painter_answer(&self, _serial: u32, _answer: Result<crate::painter::Answer, String>) {}

    /// The app's JavaScript thread has ended (a worker that exited, whatever the reason): nothing
    /// will answer events again. The window says so in the log and is drawn busy from now on,
    /// rather than drawing normally and ignoring input (docs/threads.md, "Busy state"). With no
    /// window open, the process ends with status 1. `why` is for the log.
    fn app_gone(&self, _why: &str) {}

    /// The app has handled every event the backend sent before its `ping` numbered `seq`
    /// ([`crate::protocol::Event::Ping`]).
    fn pong(&self, _seq: u64) {}

    /// The host for surface elements whose `source` is `name` ([`crate::surface`]), made on
    /// first use. A backend without surfaces says so.
    fn surface(&self, name: &str) -> Result<Arc<dyn SurfaceHost>, String> {
        Err(format!("this backend draws no surfaces ({name})"))
    }

    /// Forgets a surface's host; elements naming it draw nothing.
    fn drop_surface(&self, _name: &str) {}

    /// Runs tasks on the drawing thread, for producers tied to it.
    fn post_ui(&self) -> Option<PostUi> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ContentSize, DEFAULT_MIN_SIZE, is_command_logo, parse_size, window_min_size, window_size_for,
    };

    #[test]
    fn min_sizes() {
        // Declared: that one, below or above the default and the opening size.
        assert_eq!(window_min_size(Some((360.0, 280.0)), (400.0, 300.0)), (360.0, 280.0));
        assert_eq!(window_min_size(Some((840.0, 420.0)), (1000.0, 760.0)), (840.0, 420.0));
        // None declared: the default, lowered on each axis to the opening size.
        assert_eq!(window_min_size(None, (400.0, 300.0)), (400.0, 300.0));
        assert_eq!(window_min_size(None, (600.0, 300.0)), (420.0, 300.0));
        assert_eq!(window_min_size(None, (1000.0, 760.0)), DEFAULT_MIN_SIZE);
    }

    /// The figures of docs/proposals/window-content-size.md: a picture window's bar and insets
    /// (16 by 52), its minimum (500 by 320), a room of 1440 by 820.
    #[test]
    fn window_sizes_for_content() {
        const AROUND: (f32, f32) = (16.0, 52.0);
        const MIN: (f32, f32) = (500.0, 320.0);
        const ROOM: Option<(f32, f32)> = Some((1440.0, 820.0));
        let picture = |width: f32, height: f32| ContentSize { width, height, is_proportional: true };
        let page = |width: f32, height: f32| ContentSize { width, height, is_proportional: false };
        // It fits: the content exactly, and what is around it.
        assert_eq!(window_size_for(picture(864.0, 540.0), AROUND, MIN, ROOM), (880.0, 592.0));
        // Under the minimum: the minimum, on the sides that are.
        assert_eq!(window_size_for(picture(320.0, 200.0), AROUND, MIN, ROOM), (500.0, 320.0));
        assert_eq!(window_size_for(picture(432.0, 270.0), AROUND, MIN, ROOM), (500.0, 322.0));
        // Too big: in proportion, down to the minimum.
        assert_eq!(window_size_for(picture(6000.0, 4000.0), AROUND, MIN, ROOM), (1168.0, 820.0));
        assert_eq!(window_size_for(picture(4032.0, 3024.0), AROUND, MIN, ROOM), (1040.0, 820.0));
        assert_eq!(window_size_for(picture(6000.0, 500.0), AROUND, MIN, ROOM), (1440.0, 320.0));
        assert_eq!(window_size_for(picture(1200.0, 8000.0), AROUND, MIN, ROOM), (500.0, 820.0));
        // Too big: each side on its own.
        assert_eq!(window_size_for(page(800.0, 20000.0), AROUND, MIN, ROOM), (816.0, 820.0));
        // No room known; a room smaller than the minimum; not whole points.
        assert_eq!(window_size_for(picture(6000.0, 4000.0), AROUND, MIN, None), (6016.0, 4052.0));
        assert_eq!(window_size_for(picture(6000.0, 4000.0), AROUND, MIN, Some((400.0, 300.0))), MIN);
        assert_eq!(window_size_for(picture(691.2, 432.0), AROUND, MIN, ROOM), (708.0, 484.0));
    }

    #[test]
    fn a_scale_in_120ths_is_exact_and_any_other_is_kept() {
        for n in 30..=960 {
            let scale = f64::from(n) / 120.0;
            assert_eq!(super::exact_scale(scale as f32), scale, "{n}/120");
        }
        assert_eq!((864.0 * super::exact_scale(4.0_f32 / 3.0)).ceil(), 1152.0);
        assert_eq!(super::exact_scale(1.0833), f64::from(1.0833_f32));
    }

    #[test]
    fn sizes() {
        assert_eq!(parse_size("720x420"), Some((720.0, 420.0)));
        assert_eq!(parse_size(" 640.5x400 "), Some((640.5, 400.0)));
        for bad in ["", "720", "720x", "x420", "0x420", "720x-1", "widexhigh", "infx400"] {
            assert_eq!(parse_size(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_logo_key_is_command_on_our_desktop_alone() {
        for ours in ["Rouge", "Rouge:GNOME", "X:Rouge"] {
            assert!(is_command_logo(Some(ours)), "{ours}");
        }
        for other in [None, Some(""), Some("KDE"), Some("GNOME:ubuntu"), Some("rouge-like")] {
            assert!(!is_command_logo(other), "{other:?}");
        }
    }
}
