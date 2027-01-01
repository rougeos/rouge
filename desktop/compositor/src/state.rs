//! The compositor's state and its Wayland protocol handlers.
//!
//! The protocol wiring follows Smithay's `smallvil` and `anvil` examples
//! (MIT, Copyright (c) 2017 Victor Berger and Smithay contributors), as the
//! earlier proof (spec 02 section 10.1) did, reduced to what one window of
//! ours needs.

use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, VecDeque},
    path::PathBuf,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use smithay::reexports::wayland_server::backend::ObjectId;
use smithay::reexports::wayland_protocols_wlr::layer_shell::v1::server::zwlr_layer_surface_v1;
use smithay::wayland::shell::wlr_layer::{Anchor, ExclusiveZone};

use smithay::{
    backend::allocator::dmabuf::Dmabuf,
    desktop::{
        LayerSurface, PopupKind, PopupManager, Window, WindowSurfaceType, find_popup_root_surface,
        get_popup_toplevel_coords, layer_map_for_output,
    },
    input::{
        Seat, SeatHandler, SeatState,
        dnd::{DnDGrab, DndGrabHandler, DndTarget, GrabType, Source},
        keyboard::XkbConfig,
        pointer::{CursorImageStatus, Focus},
        tablet::TabletSeatHandler,
    },
    output::Output,
    reexports::{
        calloop::{LoopHandle, LoopSignal, RegistrationToken},
        wayland_protocols::xdg::{
            decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode as DecorationMode,
            shell::server::{xdg_toplevel, xdg_wm_base},
        },
        wayland_server::{
            Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource,
            backend::{ClientData, ClientId, DisconnectReason},
            protocol::{wl_buffer::WlBuffer, wl_data_device, wl_data_device_manager, wl_data_source::WlDataSource, wl_output::WlOutput, wl_region, wl_seat::WlSeat, wl_subcompositor, wl_surface::{self, WlSurface}},
        },
    },
    utils::{Clock, Logical, Monotonic, Point, Rectangle, Serial, Size},
    wayland::{
        Dispatch2, GlobalDispatch2,
        buffer::BufferHandler,
        compositor::{
            BufferAssignment, CompositorClientState, CompositorHandler, CompositorState, SurfaceAttributes, add_pre_commit_hook, get_children, get_parent, get_role, is_sync_subsurface, with_states,
        },
        cursor_shape::CursorShapeManagerState,
        dmabuf::{DmabufFeedback, DmabufFeedbackBuilder, DmabufGlobal, DmabufHandler, DmabufState, ImportNotifier},
        fractional_scale::{FractionalScaleHandler, FractionalScaleManagerState, with_fractional_scale},
        output::{OutputHandler, OutputManagerState},
        presentation::PresentationState,
        selection::{
            SelectionHandler, SelectionTarget,
            data_device::{DataDeviceHandler, DataDeviceState, WaylandDndGrabHandler},
        },
        shell::{
            wlr_layer::{
                KeyboardInteractivity, Layer, LayerSurface as WlrLayerSurface, LayerSurfaceData, WlrLayerShellHandler,
                WlrLayerShellState,
            },
            xdg::{
                PopupSurface, PositionerState, ShellClient, SurfaceCachedState as XdgSurfaceCachedState, ToplevelSurface,
                XDG_POPUP_ROLE, XdgPopupSurfaceData, XdgShellHandler, XdgShellState, XdgToplevelSurfaceData,
                decoration::{XdgDecorationHandler, XdgDecorationState},
            },
        },
        shm::{ShmHandler, ShmState},
        viewporter::ViewporterState,
    },
};

use smithay::utils::IsAlive;

use crate::{
    activation::{InFront, Stroke},
    backend::Backend,
    grabs::{self, MoveGrab, ResizeGrab},
    password::Did,
    screens::{ScreenId, ScreenState, Screens},
};

/// What the compositor keeps per window (in the window's user data).
pub struct WinData {
    pub id: u64,
    /// Placed and shown (its first commit with content has arrived).
    pub mapped: bool,
    /// Its client wants a server frame (decorations.rs, `frame_wanted`).
    pub wants_frame: bool,
    /// Its client has said that it draws its frame itself. Not the mode in its
    /// configure, which is client-side for a window that says nothing too.
    pub says_own_frame: bool,
    /// It never has been, since then (apps.rs, `now`).
    pub waiting: Option<std::time::Duration>,
    /// When it last got the keyboard, by the switcher's count (switcher.rs); 0: never, and below 0:
    /// it has since gone behind the others of its app.
    pub used: i64,
    /// Its step in the cascade from the centre, while it is shown there.
    pub step: Option<i32>,
    /// It took a kept place and stepped aside from it (uncovered.rs).
    pub is_aside: bool,
    /// The output it was on when that screen went, by name, and its place from that screen's
    /// corner: what brings it back with its monitor is to find here (step 5).
    pub was_on: Option<(String, Point<i32, Logical>)>,
    /// Its corner radius in points, as declared (for now by the check's
    /// `test_radius`; the shape protocol is stage 4): with one, it gets
    /// rounded corners and a shadow (frames.rs).
    pub radius: Option<u32>,
    /// Its frame's own copies (frames.rs).
    pub frame: crate::frames::WinFrame,
    /// The screens whose passes have it (screens.rs).
    pub passes: crate::screens::Passes,
    /// The fitted size it was sent at its first place (T299), and the
    /// pending size before it: the fitted size stays pending, so that every
    /// configure until the client acknowledges one carrying it carries it
    /// too (one held back included); then the size before comes back.
    pub fit: Option<(Size<i32, Logical>, PendingSize)>,
    /// The fitted size again, from its acknowledgment until the client's next
    /// commit, which draws it.
    pub drawing: PendingSize,
    /// The size its configures ask for (a person's resize, the size back
    /// from maximized), and the one its client answered it with, once it has
    /// (`size_left`, T983).
    pub taken: Option<(Size<i32, Logical>, Size<i32, Logical>)>,
    /// Its size when the compositor placed it (`place`; the fitted size
    /// when it was asked for one), and whether the person has moved or
    /// resized it since: a window nobody moved or resized is placed again
    /// when the scale or its bar changes (scale.rs, decorations.rs), where a
    /// fresh start would put it.
    pub placed_size: Option<Size<i32, Logical>>,
    pub touched: bool,
    /// Its content's size as last committed, and whether it was in `Normal`
    /// then; none before the first commit on the screen (dialogs.rs, rule 7).
    pub size_seen: Option<(Size<i32, Logical>, bool)>,
    /// Where it goes back to after a change of scale fitted it (scale.rs,
    /// T361): kept until the person moves or resizes it or its client takes
    /// a size of its own.
    pub home: Option<crate::scale::Home>,
    /// The person's press that a token shown for it before it was itself shown was made for
    /// (desktops.rs).
    pub opened_by: Option<u64>,
    /// It is minimized: the desktop that it goes back to, and the number of the person's last press by then
    /// (minimize.rs).
    pub minimized_from: Option<(crate::desktops::DesktopId, u64)>,
    /// Hiding its app was what last took it off the screen (minimize.rs).
    pub is_hidden: bool,
    /// It asks for attention: its app wanted it forward and the person did
    /// not ask for it (activation.rs). Until it has the keyboard, or is no
    /// longer shown.
    pub attention: bool,
    /// It opened without the person having asked for it, and has not had the
    /// keyboard since (activation.rs, `open_unasked`).
    pub unasked: bool,
    /// It says that it is a modal dialog (dialogs.rs).
    pub modal: bool,
    /// What it is a dialog of, and its own dialogs (dialogs.rs, `set_over`).
    pub over: Option<crate::dialogs::Over>,
    pub dialogs: Vec<Window>,
    /// The last window that it was a dialog of, by its number.
    pub belonged: Option<u64>,
    /// What its app calls it, and what was kept of it (sessions.rs).
    pub session: crate::sessions::InSession,
}

impl WinData {
    /// The fitted size that its client was asked for and has not drawn yet.
    pub fn asked(&self) -> PendingSize {
        self.fit.map(|(size, _)| size).or(self.drawing)
    }
}

/// Whether nobody has moved or resized a window since the compositor
/// placed it: the person (`touch`), or its client (its size is not the
/// one it was placed at, seen here; it stays touched after).
pub fn untouched(w: &Window) -> bool {
    let Some(d) = w.user_data().get::<RefCell<WinData>>() else { return false };
    let mut d = d.borrow_mut();
    // Its client resized it: kept as touched from now on.
    if resized_by_client(w, &d) {
        d.touched = true;
    }
    d.placed_size.is_some() && !d.touched
}

/// `untouched` as it would answer now, marking nothing (the control
/// socket's `windows`).
pub fn untouched_now(w: &Window) -> bool {
    let Some(d) = w.user_data().get::<RefCell<WinData>>() else { return false };
    let d = d.borrow();
    d.placed_size.is_some() && !d.touched && !resized_by_client(w, &d)
}

/// Whether a window's client gave it a size other than the one it was
/// placed at. Not while the fitted size it was asked for at its first
/// place is not drawn yet, nor while it is maximized or fullscreen (its
/// size is then the compositor's: B4 of the outside review).
fn resized_by_client(w: &Window, d: &WinData) -> bool {
    crate::mode::mode_of(w) == crate::mode::Mode::Normal
        && d.asked().is_none()
        && d.placed_size.is_some_and(|s| s != crate::shape::geometry(w).size)
}

/// The person moved or resized a window (grabs.rs): where they put it is
/// its place from now on, and no change of scale puts it back (T361).
pub fn touch(w: &Window) {
    if let Some(d) = w.user_data().get::<RefCell<WinData>>() {
        let mut d = d.borrow_mut();
        d.touched = true;
        d.home = None;
        d.session.is_returned = false;
    }
}

/// Whether a window stands where it was kept, and nobody has moved it since
/// (sessions.rs).
pub fn is_returned(w: &Window) -> bool {
    w.user_data().get::<RefCell<WinData>>().is_some_and(|d| d.borrow().session.is_returned)
}

/// A toplevel's pending size (None: its own choice).
type PendingSize = Option<Size<i32, Logical>>;

// Some protocol states are only held so their globals live.
#[allow(dead_code)]
pub struct Comp {
    pub start: Instant,
    pub clock: Clock<Monotonic>,
    pub socket_name: String,
    pub dh: DisplayHandle,
    pub handle: LoopHandle<'static, Comp>,
    pub loop_signal: LoopSignal,
    /// Who has connections, and how many there may be (clients.rs).
    pub peers: crate::clients::Peers,
    /// The regions' rectangles, and when every app's share was last looked at (shares.rs).
    pub regions: crate::shares::Regions,
    pub shares_looked: std::time::Instant,
    pub weighed: crate::shares::Weighed,
    /// The sandboxes whose apps may connect (sandbox.rs).
    pub contexts: crate::sandbox::Contexts,
    /// Who is told that nobody is using the machine (idle.rs).
    pub idle: crate::idle::Idle,
    pub alive: crate::alive::Alive,
    pub away: crate::away::Away,
    pub layouts: crate::layout::Layouts,
    pub shortcut_key: crate::shortcut_key::ShortcutKey,
    pub screen_sizes: crate::screen_size::Kept,
    /// Which apps of other makers are told Control where Command is held (translate.rs).
    pub translate: crate::translate::Translate,
    /// What the screen does when nobody uses the machine (unused.rs).
    pub unused: crate::unused::Unused,
    /// Which windows under our bar are dark, by their picture (top_edge.rs).
    pub tops: crate::top_edge::Tops,
    /// Screens that left while dark (held_screens.rs).
    pub held_screens: crate::held_screens::HeldScreens,
    /// Who started us, as a unit (session.rs).
    pub manager: crate::session::Manager,
    /// What keeps the screen on, and which apps the person stopped (awake.rs).
    pub awake: crate::awake::Awake,
    /// The game in front (game.rs).
    pub game: crate::game::Game,
    /// The screen reader's keys (reader.rs).
    pub reader: crate::reader::Reader,
    pub reader_switch: crate::reader_switch::Switch,
    /// The words that are said where no reader runs (voice.rs).
    pub voice: crate::voice::Voice,
    /// What the screens that speak for themselves are saying (spoken.rs).
    pub spoken: crate::spoken::Spoken,
    /// The screen reader's word to the computer (reader_kept.rs).
    pub reader_kept: crate::reader_kept::Kept,
    /// The volume keys where nobody is signed in (volume.rs).
    pub volume: crate::volume::Volume,
    /// How each app is, for the shell's piece that shows it (apps.rs).
    pub apps: crate::apps::Apps,

    /// The windows of the desktops in sight, each with its place. Whoever goes through them asks
    /// `windows` or `windows_in_sight` (screens.rs), and not the list itself.
    pub space: crate::placed::PlacedWindows,
    pub popups: PopupManager,
    /// What is kept once for each screen (screens.rs).
    pub screens: Screens,
    /// Toplevels that have not shown anything yet: placed on their first
    /// commit with content.
    pub unmapped: Vec<Window>,

    pub compositor_state: CompositorState,
    pub xdg_shell_state: XdgShellState,
    pub layer_shell_state: WlrLayerShellState,
    pub xdg_decoration_state: XdgDecorationState,
    /// KDE's older server-decoration protocol (GTK 3 asks for a server frame
    /// only through it): decorations.rs.
    pub kde_decoration_state: smithay::wayland::shell::kde::decoration::KdeDecorationState,
    pub shm_state: ShmState,
    pub dmabuf_state: DmabufState,
    pub dmabuf_global: Option<DmabufGlobal>,
    /// The advice to an app that covers the screen (scanout.rs).
    pub scanout: crate::scanout::Scanout,
    pub output_manager_state: OutputManagerState,
    pub seat_state: SeatState<Comp>,
    pub data_device_state: DataDeviceState,
    /// How much of each copy's list of types is kept (copied.rs).
    pub copied: crate::copied::Lists,
    /// What is copied, and who is offered it (pasted.rs).
    pub clipboard: crate::pasted::Clipboard,
    /// The layer surfaces that asked for a size since their last commit: each
    /// is owed a configure, also when the size it may have is the same.
    size_asked: HashSet<ObjectId>,
    pub fractional_scale_state: FractionalScaleManagerState,
    pub viewporter_state: ViewporterState,
    pub presentation_state: PresentationState,
    pub cursor_shape_state: CursorShapeManagerState,
    /// The touchpad's gestures: a hold (T449) and a pinch of two fingers (T1025) are forwarded
    /// (scroll.rs) to the surface under the pointer; swipes are not.
    pub pointer_gestures_state: smithay::wayland::pointer_gestures::PointerGesturesState,
    /// The window that holds the pointer (pointer_hold.rs).
    pub hold: crate::pointer_hold::Hold,
    pub seat: Seat<Comp>,

    pub cursor_status: CursorImageStatus,
    /// A grab of ours names the cursor while it lasts (grabs.rs): a
    /// resize its edge's, a move the arrow.
    pub grab_cursor: Option<&'static str>,
    /// What the pointer shows this frame (cursor.rs, `cursor_prepare`).
    pub cursor_draw: crate::cursor::Draw,
    /// Our cursors from the image's theme, for when the painter has none
    /// (theme_cursor.rs, T2741).
    pub cursor_theme: crate::theme_cursor::Theme,
    /// The cursor debug mark (cursor.rs, T106): off unless switched on.
    pub cursor_mark: crate::cursor::Mark,
    /// Our cursor theme's pictures, recognized in a client's cursor
    /// (recognize.rs).
    pub pictures: crate::recognize::Pictures,
    /// The drag in progress, if there is one (drag.rs).
    pub drag: Option<crate::drag::Drag>,
    /// The file that says whose apps are drawn smaller (app_scale.rs).
    pub scale_switch: Option<std::path::PathBuf>,
    /// The renderer's largest texture side (the shrink way's bound; set
    /// from the backend at the start, lowered by `test_max_texture`).
    pub max_texture: i32,
    pub backend: Backend,
    /// Set while the control socket looks at what a frame is made of (cost.rs).
    pub cost: Option<std::cell::RefCell<crate::cost::Cost>>,
    /// The screen whose frames `cost` is of.
    pub cost_screen: ScreenId,
    pub control_path: Option<PathBuf>,

    pub next_window_id: u64,
    /// The person's last take-out of fullscreen (mode.rs: the quiet time).
    pub last_take_out: Option<Instant>,
    /// What is under a still pointer may have changed since the loop's last
    /// pass: a commit or a layer (`pointer_recheck`: the focus again if
    /// another surface is under it), or a window placed by its mode
    /// (`pointer_moved`: again in any case, the surface's own coordinates
    /// having moved). `pointer_follow` acts on them.
    pub pointer_recheck: bool,
    /// Clients that have stopped reading (behind.rs).
    pub behind: crate::behind::Behind,
    pub pointer_moved: bool,
    /// The window a move or resize grab of ours is on (grabs.rs): ended
    /// when that window changes mode, unmaps or goes.
    pub grab_window: Option<Window>,
    /// A window is moved from the dock (dock_move.rs).
    pub dock_move: Option<crate::dock_move::DockMove>,
    /// It is held at a side of the screen (carried.rs).
    pub dwell: Option<crate::carried::Dwell>,
    /// A row moved under a drag.
    pub drag_passed: bool,
    /// The last grab a client was given (a popup grab, a move or resize
    /// it asked for, a drag and drop it started): whose, and the serial it
    /// was installed with. Ended at the moment its client is marked not
    /// answering if it is still the pointer's or the keyboard's grab (the
    /// grab's serial says so; `release_input`).
    pub client_grab: Option<ClientGrab>,
    /// Until those buttons are let go, however the menu ends.
    pub held_press: Option<HeldPress>,
    /// Buttons whose press went to no client and started nothing of ours
    /// that ends at the release (`press_kept`): their release goes to no
    /// client either.
    pub kept_presses: Vec<u32>,
    /// Buttons whose last press was made in a popup (`menu_presses_end`).
    pub menu_presses: Vec<u32>,
    /// A press on an inactive window's own surface, sent to its app before
    /// the window is activated (`button_input`; T275, C1; D213): the window
    /// is raised and activated at that button's release, at once if the
    /// app answers the press with a popup grab, a move or a resize
    /// (`activate_for`) or with a popup it shows while the button is down
    /// (`popup_answers`), and never if it starts a drag with it.
    pub activating: Option<Activating>,
    pub desktop_changes: crate::desktops::Changes,
    /// The wake-up for the callbacks that windows out of sight wait for, and when (render.rs,
    /// `answer_away`).
    pub away_timer: Option<(RegistrationToken, std::time::Duration)>,
    /// The last button press sent to a client: what a drag from inside an open menu
    /// names (`drag_asked`).
    pub last_press: Option<LastPress>,
    /// The serials of the last key and button events (at most 16), and the
    /// client each went to: a popup grab must name one of its own
    /// (xdg_popup.grab). A client's entries go when the keyboard focus moves
    /// to another client.
    pub recent_input: VecDeque<(Serial, ClientId)>,
    /// What the bar's menu that its app closed last left (`follows_menu`).
    pub menu_left: Option<MenuLeft>,
    /// The serial each key's press was sent with, by its code, until it is
    /// let go; and of the last releases, (the release's serial, its
    /// press's). For a popup grab alone (`popup_grab_allowed`): GTK names a
    /// key's release too.
    key_presses: HashMap<smithay::input::keyboard::Keycode, Serial>,
    key_releases: VecDeque<(Serial, Serial)>,
    /// Activation tokens, and the person's last press, which they stand for
    /// (activation.rs, T511).
    pub activation: crate::activation::Activation,
    /// Where each held key's press went (`KeyFate`), written at every press
    /// and taken at its release, which goes the same way.
    pub key_fates: std::collections::HashMap<smithay::input::keyboard::Keycode, KeyFate>,
    /// The launcher's panel, kept off the screen until its key (launcher.rs).
    pub launcher: crate::launcher::Launcher,
    /// A first click's release that waits for its app to know of the copy (first_click.rs).
    pub first_click: crate::first_click::FirstClick,
    /// The system menu's key (menu_key.rs).
    pub menu_key: crate::menu_key::MenuKey,
    /// The menu bar over an app in full screen (full_screen_bar.rs).
    pub full_screen_bar: crate::full_screen_bar::FullScreenBar,
    /// The order to close before an end (closing.rs).
    pub closing: Option<crate::closing::Closing>,
    /// The order to quit apps (closing.rs).
    pub quitting: Vec<crate::closing::Quitting>,
    /// A press taken for an end that is ordered later: whose, and on which feed.
    pub end_permit: Option<(usize, u64)>,
    /// What was started at the locked screen (leave.rs).
    pub leave: Option<crate::leave::Leave>,
    /// The sign-in screen's connection to the service that does it.
    pub leave_line: crate::accounts_line::AccountsLine,
    pub join: crate::leave::Join,
    /// How many times the desktop's program was told to do one of those: the last order's number.
    pub leave_n: u64,
    /// The program that draws the locked screen, over the cover (lock_program.rs).
    pub lock_program: crate::lock_program::LockProgram,
    /// Personal setup before the desktop (personal_setup.rs).
    pub personal_setup: crate::personal_setup::PersonalSetup,
    /// The check's: how long its program has to its first picture.
    pub personal_setup_draws: Option<std::time::Duration>,
    /// The end edge of the desktop's area, and what lies beside it (edge.rs).
    pub edge: crate::edge::Edge,
    /// An app that opens, while nobody has the keyboard (opening.rs).
    pub opening: crate::opening::Opening,
    pub questions: crate::questions::Questions,
    /// The apps that are paused as memory runs out, and the question about them (paused.rs).
    pub paused: crate::paused::Paused,
    /// The core's speed asked for the thread that draws (speed.rs).
    pub speed: crate::speed::Speed,
    pub unseen: crate::unseen::Unseen,
    /// The held system key that repeats, and its timer.
    pub key_repeat: Option<KeyRepeat>,
    /// The key that switches apps and windows (switcher.rs).
    pub switcher: crate::switcher::Switcher,
    /// The row of apps that goes with it (switcher_row.rs).
    pub switcher_row: crate::switcher_row::SwitcherRow,
    /// The words to choose from that a typing method offers (word_list.rs).
    pub word_list: crate::word_list::WordList,
    /// The dock's key (dock_keys.rs).
    pub dock_keys: crate::dock_keys::DockKeys,
    /// What the dock was last told of the windows (dock.rs).
    pub dock: crate::dock::Dock,
    /// Whether windows can be minimized now (minimize.rs).
    pub minimizing: crate::minimize::Minimizing,
    /// The dock, while it hides (hiding.rs).
    pub hiding: crate::hiding::Hiding,
    /// The longest a held system key repeats (`key_repeat_start`).
    pub repeat_limit: std::time::Duration,
    /// The control socket's open connections, and whether a picture is
    /// being sent on one of them.
    pub control_conns: usize,
    pub control_picture_busy: bool,
    /// The rectangle whose frames the check has counted (control.rs, `watch`).
    #[cfg(feature = "test-hooks")]
    pub watched: Option<crate::control::Watched>,
    /// The check's test input (`ROUGE_COMPOSITOR_TEST_INPUT=1`, headless
    /// only): clicks and keys through the control socket.
    pub test_input: bool,
    /// A test-only fault in starting a shell process (shell.rs, `fault`).
    pub test_fault: Option<String>,
    /// How a finger's travel becomes scroll distance (scroll.rs), and the
    /// finger's recent movements it is measured from.
    pub scroll_feel: crate::scroll::Feel,
    /// Where a window's frame resizes it (grips.rs): the values in force,
    /// `set_grips` on the control socket.
    pub grips: crate::grips::Grips,
    /// How a dragged window resists where it lines up (align.rs): the values
    /// in force, `set_alignment` on the control socket.
    pub align: crate::align::Align,
    /// Whether the grips are tinted over every window (grips_show.rs,
    /// `set_grips` `"show"`); the tints are each screen's (screens.rs).
    pub grips_show: bool,
    pub scroll_speed: crate::scroll::Speed,
    /// The fingers on a row of desktops.
    pub swipe: Option<crate::swipe::Swipe>,
    /// The finger scroll in progress, for the swipe from the edge (edge_swipe.rs).
    pub edge_swipe: Option<crate::edge_swipe::Held>,
    /// What the protocol's steps left out of the last scroll sent (scroll.rs).
    pub scroll_rest: crate::scroll::Rest,
    /// Fingers are scrolling: from their first movement to their lift.
    pub scroll_stroke: bool,
    /// The glide after a flick for apps of other toolkits, and whose it is
    /// (glide.rs).
    pub glides: crate::glide::Glides,
    pub glide_of: crate::glide::GlideOf,
    /// Which toolkit each client draws with (toolkit.rs).
    pub toolkits: crate::toolkit::Reads,
    /// Commits that wait for their pictures (ready.rs).
    pub held: crate::ready::Held,
    /// The touchpad's hold or pinch in progress, as sent to clients (scroll.rs).
    pub holds: crate::scroll::Holds,
    /// The touchpads' settings and the touchpads the input library has
    /// (touchpad.rs; none headless).
    pub touchpads: crate::touchpad::Pads<smithay::reexports::input::Device>,
    /// Each client's last ping, and whether it answers (T120), by its
    /// connection: one record however many xdg_wm_base it binds, and none
    /// for a client gone.
    pub pings: std::collections::HashMap<ClientId, Ping>,
    /// How long a client has to answer a ping (`PING_DELAY`; shorter for
    /// the check, through a test-only variable).
    pub ping_delay: std::time::Duration,
    /// The window that had the keyboard before a layer surface took it, which
    /// gives it back there. None: nobody had it, and nobody gets it back.
    pub focus_return: Option<WlSurface>,
    /// The shell's processes (--shell).
    pub shell: Vec<crate::shell::ShellProc>,
    /// The session's READY=1 while it waits for the shell's processes
    /// (shell.rs, `wait_ready`; T351).
    pub ready_wait: Option<crate::shell::ReadyWait>,
    /// The early start's picture, until there is something finished to show (early.rs).
    pub early: Option<crate::early::Early>,
    pub setup: crate::early::Setup,
    /// A failure found inside the loop that ends the compositor (READY=1
    /// could not be sent): `run` returns it once the loop has stopped.
    pub failure: Option<String>,
    /// The painter's global and the pieces it hands over (painter.rs).
    pub painter: crate::painter::Painter,
    /// rouge_window_shape_v1's global (shape.rs).
    pub shape_global: crate::shape::ShapeGlobal,
    /// rouge_capture_v1's global and its clients' objects (capture.rs).
    pub capture_global: crate::capture::CaptureGlobal,
    /// xdg-dialog's global, and the windows' handles (dialogs.rs, foreign.rs).
    pub dialog_state: smithay::wayland::shell::xdg::dialog::XdgDialogState,
    pub foreign: crate::foreign::Foreign,
    /// An item of an app's menus that the person chose in the shell (app_menus.rs).
    pub app_menu: Option<crate::app_menus::Chosen>,
    /// The windows' names, and where each was (sessions.rs).
    pub sessions: crate::sessions::Sessions,
    /// The last session's windows, as they come back (T426).
    pub restore: crate::restore::Restore,
    /// Who tells that the session ends (ending.rs).
    pub callers: crate::ending::Callers,
    _waiting: smithay::reexports::wayland_server::backend::GlobalId,
    /// The fields that the desktop can put text in (text_input.rs).
    pub text: crate::text_input::TextInputs,
    /// The typing method that is on, and what waits for its answer (typing.rs).
    pub typing: crate::typing::Typing,
    /// Who takes the input, since when (taken.rs).
    pub taken: crate::taken::Taken,
    /// rouge_material_v1's global (material.rs), and whether materials are
    /// drawn.
    pub material_global: crate::material::MaterialGlobal,
    /// The wallpaper's color, which the materials' fills are tinted by (fill.rs, `set_tint`).
    pub tint: crate::fill::Tint,
    /// A menu that went and whose successor is waited for (replaced.rs).
    pub replaced: crate::replaced::Replaced,
    /// The popups and the windows that have gone and are still seen (leaving.rs).
    pub leaving: crate::leaving::Leaving,
    pub ways: crate::to_dock::Ways,
    /// The small pictures of the minimized windows, and where the dock has them (pictures.rs).
    pub window_pictures: crate::pictures::WindowPictures,
    /// The windows on their way in (entering.rs).
    pub entering: crate::entering::Entering,
    /// The popups finished and still drawn (finished.rs).
    pub finished: Option<crate::finished::Finished>,
    /// Whether the screen is locked, and its cover (lock.rs). Open until
    /// main.rs sets the start that was asked.
    pub lock: crate::lock::Lock,
    /// What is typed at it, and the service that checks that (T1516).
    pub password: crate::password::Password,
    pub check: crate::check::Checks,
    pub between: crate::between::Between,
    pub asking: crate::administrator::Asking,
    /// Each framed window's shadow and corners for the next frame (frames.rs).
    pub frame_draws: crate::frames::Draws,
    pub sliced: crate::frames::SlicedPictures,
    /// The passes that are due are to be drawn (render.rs, `draw_due`).
    pub due_queued: bool,
    /// The wallpaper (wallpaper.rs): none until main.rs sets the one asked.
    pub wallpaper: crate::wallpaper::Wallpaper,
    /// The focused window, for the shell's pieces (feed.rs).
    pub feed: crate::feed::Feed,
    /// Reduced motion: a stuck window's spinner holds one phase (frames.rs),
    /// what comes and goes fades in place (entering.rs, leaving.rs), and the desktop's edge is where it
    /// goes at once (edge.rs). What the desktop's program last said on its feed;
    /// before that, `ROUGE_REDUCED_MOTION=1`.
    pub reduced_motion: bool,
    /// The spinner shared by every stuck window, and whether a timer is
    /// set to draw its next phase (frames.rs).
    pub spin: crate::frames::Spin,
    /// A server frame's button held, and the last press on a bar
    /// (decorations.rs).
    pub bar_held: Option<crate::decorations::Held>,
    /// The window that does not answer and is held by the first button, not yet moved (T2857).
    pub stuck_pressed: Option<Window>,
    /// The pointer's buttons held now (pressed, not yet released).
    pub buttons_down: Vec<u32>,
    pub bar_last: Option<crate::decorations::LastBarPress>,
}

impl Comp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        dh: DisplayHandle,
        handle: LoopHandle<'static, Comp>,
        loop_signal: LoopSignal,
        socket_name: String,
        output: Output,
        backend: Backend,
        control_path: Option<PathBuf>,
        start: Instant,
    ) -> Result<Self, String> {
        let clock = Clock::<Monotonic>::new();
        let pass_began = clock.now();
        let compositor_state = CompositorState::new_v6::<Self>(&dh);
        let xdg_shell_state = XdgShellState::new_with_capabilities::<Self>(&dh, crate::minimize::capabilities(false));
        // Who is offered each global is in one list (globals.rs), asked in
        // `can_view` below: none is filtered here.
        let layer_shell_state = WlrLayerShellState::new::<Self>(&dh);
        let xdg_decoration_state = XdgDecorationState::new::<Self>(&dh);
        let kde_decoration_state = smithay::wayland::shell::kde::decoration::KdeDecorationState::new::<Self>(
            &dh,
            smithay::reexports::wayland_protocols_misc::server_decoration::server::org_kde_kwin_server_decoration_manager::Mode::Server,
        );
        let shm_state = ShmState::new::<Self>(&dh, vec![]);
        let output_manager_state = OutputManagerState::new_with_xdg_output::<Self>(&dh);
        let data_device_state = DataDeviceState::new::<Self>(&dh);
        let fractional_scale_state = FractionalScaleManagerState::new::<Self>(&dh);
        let viewporter_state = ViewporterState::new::<Self>(&dh);
        // No `wp_single_pixel_buffer`: Smithay draws its buffers as solid
        // colours, which the rounded corners' program does not cut
        // (render.rs, `Rounded`; T377). Offering it needs that path first.
        let presentation_state = PresentationState::new::<Self>(&dh, clock.id() as u32);
        let cursor_shape_state = CursorShapeManagerState::new::<Self>(&dh);
        let pointer_gestures_state = smithay::wayland::pointer_gestures::PointerGesturesState::new::<Self>(&dh);
        // (A window holds the pointer: pointer_hold.rs. The globals stay without their states.)
        smithay::wayland::pointer_constraints::PointerConstraintsState::new::<Self>(&dh);
        smithay::wayland::relative_pointer::RelativePointerManagerState::new::<Self>(&dh);
        // The painter's protocol (painter.rs).
        let painter = crate::painter::Painter::new(&dh);
        let shape_global = crate::shape::ShapeGlobal::new(&dh);
        let capture_global = crate::capture::CaptureGlobal::new(&dh);
        let dialog_state = smithay::wayland::shell::xdg::dialog::XdgDialogState::new::<Self>(&dh);
        let foreign = crate::foreign::Foreign::new(&dh);
        crate::app_menus::offer(&dh);
        let sessions = crate::sessions::Sessions::new(&dh);
        let waiting = crate::waiting::global(&dh);
        crate::quit_orders::global(&dh);
        let material_global = crate::material::MaterialGlobal::new(&dh, true);
        let leaving = crate::leaving::Leaving::new(&dh);
        let window_pictures = crate::pictures::WindowPictures::new(&dh);
        let activation = crate::activation::Activation::new(&dh, &handle)?;
        let contexts = crate::sandbox::Contexts::new(&dh);
        let idle = crate::idle::Idle::new(&dh);
        let awake = crate::awake::Awake::new(&dh);
        crate::press_asked::create(&dh);
        crate::parent_asked::create(&dh);
        let text = crate::text_input::TextInputs::new(&dh);

        let mut seat_state = SeatState::new();
        let mut seat: Seat<Self> = seat_state.new_wl_seat(&dh, "seat0");
        // Repeat is the client's job; the seat tells it the delay and rate.
        // The system keys kept for the shell repeat at the same (T555).
        seat.add_keyboard(XkbConfig::default(), REPEAT_DELAY_MS, REPEAT_RATE).map_err(|e| format!("keyboard (XKB_DEFAULT_*): {e}"))?;
        seat.add_pointer();

        let output_global = output.create_global::<Self>(&dh);
        let mut space = crate::placed::PlacedWindows::default();
        space.map_output(&output, (0, 0));

        // linux-dmabuf, v4 with default feedback naming the render node,
        // only on a real GPU. On software paths shared memory only: Mesa's
        // llvmpipe accepts dmabufs it cannot map and then crashes sampling
        // them (seen in the proof's GPU VM).
        let mut dmabuf_state = DmabufState::new();
        let dmabuf_global = backend.dmabuf_offer().and_then(|(node, formats)| {
            let fb = DmabufFeedbackBuilder::new(node.dev_id(), formats).build().ok()?;
            Some(dmabuf_state.create_global_with_default_feedback::<Self>(&dh, &fb))
        });

        Ok(Comp {
            start,
            clock,
            socket_name,
            dh,
            toolkits: crate::toolkit::Reads::new(&handle),
            held: Default::default(),
            handle,
            loop_signal,
            // Room for nobody until main says the limit.
            peers: crate::clients::Peers::new(0),
            regions: Default::default(),
            shares_looked: std::time::Instant::now(),
            weighed: Default::default(),
            contexts,
            idle,
            alive: Default::default(),
            away: crate::away::Away::new(),
            layouts: Default::default(),
            shortcut_key: Default::default(),
            screen_sizes: Default::default(),
            translate: Default::default(),
            unused: crate::unused::Unused::new(),
            tops: Default::default(),
            held_screens: Default::default(),
            manager: Default::default(),
            awake,
            game: crate::game::Game::default(),
            reader: crate::reader::Reader::default(),
            reader_switch: crate::reader_switch::Switch::default(),
            voice: crate::voice::Voice::default(),
            spoken: Default::default(),
            reader_kept: Default::default(),
            volume: Default::default(),
            apps: Default::default(),
            space,
            popups: PopupManager::default(),
            screens: Screens::new({
                let mut first = ScreenState::new(output, pass_began);
                first.global = Some(output_global);
                first
            }),
            unmapped: Vec::new(),
            compositor_state,
            xdg_shell_state,
            layer_shell_state,
            xdg_decoration_state,
            kde_decoration_state,
            shm_state,
            dmabuf_state,
            dmabuf_global,
            scanout: crate::scanout::Scanout::from_environment(),
            output_manager_state,
            seat_state,
            data_device_state,
            copied: Default::default(),
            clipboard: Default::default(),
            size_asked: Default::default(),
            fractional_scale_state,
            viewporter_state,
            presentation_state,
            cursor_shape_state,
            pointer_gestures_state,
            hold: Default::default(),
            seat,
            cursor_status: CursorImageStatus::default_named(),
            grab_cursor: None,
            cursor_draw: Default::default(),
            cursor_theme: Default::default(),
            cursor_mark: Default::default(),
            pictures: crate::recognize::Pictures::off(),
            drag: None,
            scale_switch: None,
            max_texture: crate::scale::SHRINK_MAX_SIDE as i32,
            backend,
            cost: None,
            cost_screen: ScreenId::FIRST,
            control_path,
            next_window_id: 1,
            last_take_out: None,
            pointer_recheck: false,
            behind: Default::default(),
            pointer_moved: false,
            grab_window: None,
            dock_move: None,
            dwell: None,
            drag_passed: false,
            client_grab: None,
            held_press: None,
            kept_presses: Vec::new(),
            menu_presses: Vec::new(),
            activating: None,
            desktop_changes: Default::default(),
            away_timer: None,
            last_press: None,
            recent_input: VecDeque::new(),
            menu_left: None,
            key_presses: HashMap::new(),
            key_releases: VecDeque::new(),
            activation,
            key_fates: Default::default(),
            launcher: Default::default(),
            closing: None,
            quitting: Vec::new(),
            end_permit: None,
            leave: None,
            join: Default::default(),
            leave_n: 0,
            leave_line: Default::default(),
            first_click: Default::default(),
            menu_key: Default::default(),
            full_screen_bar: Default::default(),
            lock_program: Default::default(),
            personal_setup: Default::default(),
            personal_setup_draws: None,
            edge: Default::default(),
            opening: Default::default(),
            questions: Default::default(),
            paused: Default::default(),
            speed: Default::default(),
            unseen: Default::default(),
            key_repeat: None,
            switcher: Default::default(),
            switcher_row: Default::default(),
            word_list: Default::default(),
            dock_keys: Default::default(),
            dock: Default::default(),
            minimizing: Default::default(),
            hiding: Default::default(),
            repeat_limit: REPEAT_LIMIT,
            control_conns: 0,
            control_picture_busy: false,
            #[cfg(feature = "test-hooks")]
            watched: None,
            test_input: false,
            test_fault: None,
            scroll_feel: crate::scroll::Feel::DEFAULT,
            grips: crate::grips::Grips::DEFAULT,
            align: crate::align::Align::DEFAULT,
            grips_show: false,
            scroll_speed: Default::default(),
            swipe: None,
            edge_swipe: None,
            scroll_rest: Default::default(),
            scroll_stroke: false,
            glides: Default::default(),
            glide_of: Default::default(),
            holds: Default::default(),
            touchpads: crate::touchpad::Pads::new(crate::touchpad::Settings::DEFAULT),
            pings: Default::default(),
            ping_delay: PING_DELAY,
            focus_return: None,
            shell: Vec::new(),
            ready_wait: None,
            early: None,
            setup: Default::default(),
            failure: None,
            painter,
            shape_global,
            capture_global,
            dialog_state,
            foreign,
            app_menu: None,
            sessions,
            restore: Default::default(),
            callers: Default::default(),
            _waiting: waiting,
            text,
            typing: Default::default(),
            taken: Default::default(),
            material_global,
            tint: Default::default(),
            replaced: Default::default(),
            leaving,
            ways: Default::default(),
            window_pictures,
            entering: Default::default(),
            finished: None,
            lock: crate::lock::Lock::new(crate::lock::Start::Open, None),
            password: Default::default(),
            check: Default::default(),
            between: Default::default(),
            asking: Default::default(),
            frame_draws: Default::default(),
            sliced: Default::default(),
            due_queued: false,
            wallpaper: crate::wallpaper::Wallpaper::new(crate::wallpaper::Source::None),
            feed: Default::default(),
            reduced_motion: std::env::var("ROUGE_REDUCED_MOTION").is_ok_and(|v| v == "1"),
            spin: Default::default(),
            bar_held: None,
            stuck_pressed: None,
            buttons_down: Vec::new(),
            bar_last: None,
        })
    }

    pub fn ms_since_start(&self) -> f64 {
        self.start.elapsed().as_secs_f64() * 1000.0
    }

    pub fn output_rect(&self, screen: ScreenId) -> Rectangle<i32, Logical> {
        self.space.output_geometry(&self.screens[screen].output).unwrap_or_default()
    }

    /// The output less the layer surfaces' exclusive zones: where windows
    /// are placed and maximized.
    pub fn usable_rect(&self, screen: ScreenId) -> Rectangle<i32, Logical> {
        let out = self.output_rect(screen);
        let mut zone = layer_map_for_output(&self.screens[screen].output).non_exclusive_zone();
        for h in &self.screens[screen].held_zones {
            let n = h.amount;
            match h.edge {
                Edge::Top => {
                    zone.loc.y = zone.loc.y.saturating_add(n);
                    zone.size.h = zone.size.h.saturating_sub(n);
                }
                Edge::Bottom => zone.size.h = zone.size.h.saturating_sub(n),
                Edge::Left => {
                    zone.loc.x = zone.loc.x.saturating_add(n);
                    zone.size.w = zone.size.w.saturating_sub(n);
                }
                Edge::Right => zone.size.w = zone.size.w.saturating_sub(n),
            }
        }
        if zone.size.w <= 0 || zone.size.h <= 0 {
            return out;
        }
        zone.loc += out.loc;
        zone
    }

    /// The shell's mapped layer surfaces with an exclusive zone: remember
    /// each zone, and release a held zone whose namespace is back.
    fn note_layer_zones(&mut self, screen: ScreenId) {
        // (Of its own, so that the zones beside it can be written while the map is held.)
        let output = self.screens[screen].output.clone();
        let map = layer_map_for_output(&output);
        let mut back = Vec::new();
        for l in map.layers() {
            let Some(client) = l.wl_surface().client() else { continue };
            let Some(data) = client.get_data::<ClientState>() else { continue };
            let Some(proc_) = data.shell else { continue };
            let st = l.cached_state();
            let ExclusiveZone::Exclusive(n) = st.exclusive_zone else {
                self.screens[screen].layer_zones.remove(&l.wl_surface().id());
                continue;
            };
            let (t, b, le, r) = (Anchor::TOP, Anchor::BOTTOM, Anchor::LEFT, Anchor::RIGHT);
            let a = st.anchor;
            let edge = if a == t || a == t | le | r {
                Some((Edge::Top, st.margin.top))
            } else if a == b || a == b | le | r {
                Some((Edge::Bottom, st.margin.bottom))
            } else if a == le || a == le | t | b {
                Some((Edge::Left, st.margin.left))
            } else if a == r || a == r | t | b {
                Some((Edge::Right, st.margin.right))
            } else {
                None
            };
            let Some((edge, margin)) = edge else { continue };
            let amount = i32::try_from(n).unwrap_or(i32::MAX).saturating_add(margin.max(0));
            let namespace = l.namespace().to_string();
            back.push(namespace.clone());
            self.screens[screen].layer_zones.insert(l.wl_surface().id(), Zone { namespace, edge, amount, proc_, gone: data.gone.clone() });
        }
        drop(map);
        self.screens[screen].held_zones.retain(|h| !back.contains(&h.namespace));
    }

    /// A layer surface went: if it went with its process, its exclusive
    /// zone is held until the process is back with the same namespace, or
    /// is left stopped.
    fn hold_layer_zone(&mut self, screen: ScreenId, surface: &WlSurface) {
        let Some(z) = self.screens[screen].layer_zones.remove(&surface.id()) else { return };
        let stopped = self.shell.get(z.proc_).is_none_or(|p| p.stopped);
        if z.gone.load(Ordering::Relaxed) && !stopped && !self.screens[screen].held_zones.iter().any(|h| h.namespace == z.namespace) {
            tracing::info!("holding the space of the shell's `{}` while its process is away", z.namespace);
            self.screens[screen].held_zones.push(z);
        }
    }

    /// The shell process `i` is left stopped: the space held for it goes,
    /// and windows are laid out again once.
    pub fn release_held_zones(&mut self, i: usize) {
        let mut released = false;
        for screen in self.screens.ids() {
            let held = &mut self.screens[screen].held_zones;
            let before = held.len();
            held.retain(|h| h.proc_ != i);
            released |= held.len() != before;
        }
        if released {
            tracing::info!("released the space held for a shell process that is left stopped");
            self.layers_changed();
        }
    }

    /// The topmost mapped layer surface (overlay, then top) that asks for
    /// the keyboard exclusively; after them all the one beside the desktop's
    /// area, while its edge is in (edge.rs).
    pub fn exclusive_layer(&self) -> Option<WlSurface> {
        self.exclusive_over_edge().or_else(|| self.edge.shown().map(|l| l.wl_surface().clone()))
    }

    /// The same without that one, which makes way for any other.
    pub fn exclusive_over_edge(&self) -> Option<WlSurface> {
        // Personal setup's panel is the only one while it shows.
        if self.personal_setup_at() == crate::personal_setup::At::Up {
            return self.personal_setup_keyboard();
        }
        [Layer::Overlay, Layer::Top].into_iter().find_map(|layer| {
            self.screens.ids().find_map(|screen| {
                layer_map_for_output(&self.screens[screen].output)
                    .layers_on(layer)
                    .rev()
                    .find(|l| {
                        l.cached_state().keyboard_interactivity == KeyboardInteractivity::Exclusive
                            && !self.edge.is_it(l.wl_surface())
                            && !self.is_unasked_question(l)
                            // (One that fades out over the desktop has no keyboard.)
                            && !crate::personal_setup::is_of_setup(l.wl_surface())
                    })
                    .map(|l| l.wl_surface().clone())
            })
        })
    }

    /// Whether a surface is a mapped layer surface that takes the keyboard
    /// (on demand or exclusively). The one beside the desktop's area does not
    /// while its edge is away.
    pub fn layer_takes_keyboard(&self, surface: &WlSurface) -> bool {
        // While personal setup shows it is the only one, and it is none once it leaves.
        if (self.personal_setup_at() == crate::personal_setup::At::Up) != crate::personal_setup::is_of_setup(surface) {
            return false;
        }
        if self.edge.is_it(surface) && self.edge.shown().is_none() {
            return false;
        }
        let map = layer_map_for_output(&self.screens[self.surface_screen(surface)].output);
        map.layer_for_surface(surface, WindowSurfaceType::TOPLEVEL).is_some_and(|l| l.can_receive_keyboard_focus())
    }

    /// **The one way a surface gets the keyboard:** none does while the screen is
    /// locked, whoever asks (lock.rs), or a question for an administrator stands
    /// (administrator.rs); and while a layer surface holds it exclusively, that
    /// one does, and the window it was for has it after.
    pub fn give_keyboard(&mut self, to: Option<WlSurface>, serial: Serial) {
        if to.as_ref().is_some_and(|to| self.is_taken_from(to)) {
            return;
        }
        if let Some(layer) = to.as_ref().and_then(|to| self.kept_from(to)) {
            self.focus_layer(&layer);
            if let Some(window) = to.filter(|to| self.window_for_surface(to).is_some()) {
                self.focus_return = Some(window);
            }
            return;
        }
        // One whose app is paused reads nothing: it has the keyboard as the app goes on (paused.rs).
        if let Some(to) = to.as_ref().filter(|to| crate::paused::is_paused(to)) {
            let window = self.window_of(to);
            self.keyboard_to_nobody();
            self.focus_return = window.and_then(|w| Some(w.toplevel()?.wl_surface().clone()));
            return;
        }
        let kb = self.seat.get_keyboard().unwrap();
        if kb.current_focus() != to {
            // While the app that has it still reads what it is sent.
            self.typing_breaks_off();
        }
        let is_going = to.is_none();
        kb.set_focus(self, to, serial);
        // (Smithay calls `focus_changed` for a surface only.)
        if is_going {
            self.text_moves();
        }
    }

    /// The layer surface that holds the keyboard exclusively, if `surface` does not
    /// get it past that one. A menu does: the person opened it (`popup_grab_allowed`).
    fn kept_from(&self, surface: &WlSurface) -> Option<WlSurface> {
        self.exclusive_layer().filter(|layer| layer != surface && get_role(surface) != Some(XDG_POPUP_ROLE))
    }

    /// The same for what `give_keyboard` is not asked: the library gives a menu's
    /// window the keyboard itself, if the pointer's grab ends before the
    /// keyboard's (`release_input`). From the loop's pass, and before a key.
    pub fn keyboard_follow(&mut self) {
        if self.personal_setup_in_front() {
            return self.personal_setup_follows();
        }
        let focus = self.seat.get_keyboard().unwrap().current_focus();
        if focus.as_ref().is_some_and(|f| self.kept_from(f).is_some()) {
            self.give_keyboard(focus, smithay::utils::SERIAL_COUNTER.next_serial());
        }
    }

    /// Whether no window gets the keyboard now: a layer surface holds it
    /// exclusively, the screen is locked, or an app is being chosen. The window that would have it waits
    /// (`focus_return`).
    pub fn keyboard_is_kept(&self) -> bool {
        self.input_is_taken() || self.exclusive_layer().is_some() || self.switching().is_some()
    }

    /// Give the keyboard to a layer surface, remembering who had it, so that it
    /// goes back there afterwards. An app that opens is waited for no longer.
    /// While the screen is locked it is not remembered: one that holds the
    /// keyboard exclusively has it as the lock opens.
    pub fn focus_layer(&mut self, surface: &WlSurface) {
        self.switcher_cancel();
        let kb = self.seat.get_keyboard().unwrap();
        if !self.is_taken_from(surface) && kb.current_focus().as_ref() != Some(surface) {
            // What is typed there moves no window (dock_move.rs).
            if self.dock_move.is_some() {
                self.dock_move_ends();
            }
            self.focus_return = self.keyboard_had();
            self.opening_ends();
            self.give_keyboard(Some(surface.clone()), smithay::utils::SERIAL_COUNTER.next_serial());
        }
    }

    /// The window that has the keyboard, or had it before the layer surface or
    /// the menu that has it now, or before an app that opens (opening.rs). It
    /// may be gone. None: nobody has it, nor had it.
    pub fn keyboard_had(&self) -> Option<WlSurface> {
        if let Some(had) = self.opening_had() {
            return had;
        }
        let kb = self.seat.get_keyboard().unwrap();
        let window = kb.current_focus().and_then(|f| self.window_of(&f));
        if let Some(t) = window.as_ref().and_then(|w| w.toplevel()) {
            return Some(t.wl_surface().clone());
        }
        // (`client_grab` outlives its grab: the serial says whether it is on.)
        let menu = self.client_grab.as_ref().filter(|g| g.popup.is_some() && kb.with_grab(|s, _| s) == Some(g.serial));
        menu.map_or_else(|| self.focus_return.clone(), |g| g.had.clone())
    }

    /// The window that the keyboard is given back to: the one that had it, if it
    /// is in sight, else the next one. None if nobody had it.
    pub fn window_back(&self, had: Option<&WlSurface>) -> Option<Window> {
        self.window_for_surface(had?).filter(|w| self.space.is_in_sight(w)).or_else(|| self.next_window())
    }

    /// **The one way to give the keyboard back:** to the window that `had` it,
    /// where it stands, else forward to the next one (`window_back`). That need
    /// not be the one on top: a window's dialogs are over it, also while it has
    /// the keyboard. False: nobody had it, or no window is left.
    pub fn give_back(&mut self, had: Option<&WlSurface>) -> bool {
        match self.window_back(had) {
            Some(w) if w.toplevel().map(|t| t.wl_surface()) == had => self.focus_in_place(&w),
            Some(w) => self.focus_window(&w),
            None => return false,
        }
        true
    }

    /// Whether the keyboard is on something that stands: a window in sight, or a layer surface that takes it.
    pub fn keyboard_is_somewhere(&self) -> bool {
        let focus = self.seat.get_keyboard().unwrap().current_focus().filter(|f| f.alive());
        focus.is_some_and(|f| {
            self.window_of(&f).is_some_and(|w| self.space.is_in_sight(&w)) || self.layer_root(&f).is_some_and(|l| self.layer_takes_keyboard(&l))
        })
    }

    /// Whether this layer surface asked for a size since it was last asked
    /// here, at its commit.
    pub fn take_size_asked(&mut self, layer: &WlrLayerSurface) -> bool {
        self.size_asked.remove(&layer.shell_surface().id())
    }

    /// After a layer surface changed (committed, or went): the windows'
    /// usable area, and who has the keyboard.
    pub fn layers_changed(&mut self) {
        self.layers_changed_with(true);
    }

    /// `layers_changed`; with `refit`, a window nobody moved that is no
    /// longer inside a usable area that changed is placed again from its
    /// home (scale.rs, `refit_to_usable`). A change of scale places its
    /// windows itself and passes false.
    pub fn layers_changed_with(&mut self, refit: bool) {
        self.edge_look();
        self.hiding_look();
        self.pictures_look();
        for screen in self.screens.ids() {
            self.note_layer_zones(screen);
            let u = self.usable_rect(screen);
            let before = self.screens[screen].usable_logged.replace(u);
            if before != Some(u) {
                tracing::info!("the usable area is now {},{} {}x{} (the layer surfaces' exclusive zones)", u.loc.x, u.loc.y, u.size.w, u.size.h);
                // (The places are kept with it.)
                self.sessions.changed();
            }
            // Maximized windows fill what is left.
            self.mode_refit();
            // (At the first layer surface, windows may be there already: they
            // had the whole output.)
            let before = before.unwrap_or_else(|| self.output_rect(screen));
            if refit && before != u {
                self.refit_to_usable(screen, before);
                for w in self.windows().cloned().collect::<Vec<_>>() {
                    self.reach_again(&w);
                }
            }
        }
        // The keyboard: an exclusive layer surface takes it; when the layer
        // surface that has it can no longer take it, it goes back. The
        // launcher does not stay under one that is over it.
        if self.launcher_is_covered() {
            self.launcher_close("another surface has the keyboard");
        }
        let kb = self.seat.get_keyboard().unwrap();
        let focus = kb.current_focus();
        if self.input_is_taken() && !self.personal_setup_in_front() {
            // Nobody has it, and who does next is seen as the lock opens.
        } else if let Some(l) = self.exclusive_layer() {
            // The launcher keeps it, also in a menu of its own; what lies beside
            // the desktop's area, also in one of the bar's.
            if focus.as_ref().is_none_or(|f| !self.launcher_holds(f) && !self.edge_leaves(f)) {
                // A menu's grab would keep the keyboard from it: the menu goes
                // first, as at the take-out (T441).
                if kb.with_grab(|_, g| g.is::<smithay::desktop::PopupKeyboardGrab<Comp>>()).unwrap_or(false)
                    && let Some((client, root)) = self.client_grab.as_ref().and_then(|g| Some((g.client.clone(), g.popup_root.clone()?)))
                {
                    let windows: Vec<Window> = self.window_for_surface(&root).into_iter().collect();
                    self.release_input(&windows, Some(&client));
                }
                self.focus_layer(&l);
            }
        } else if self.is_opening() {
            self.opening_take();
        } else if let Some(f) = focus
            && self.window_for_surface(&f).is_none()
            && !self.layer_takes_keyboard(&f)
            && self.popups.find_popup(&f).is_none()
            && !self.menu_key_waits_on(&f)
            && !self.dock_keys_has(&f)
            && !self.is_banners(&f)
        {
            let had = self.focus_return.take();
            if !self.give_back(had.as_ref()) {
                self.keyboard_to_nobody();
            }
        }
        self.pointer_recheck = true;
        self.schedule_redraw();
    }

    pub fn window_for_surface(&self, surface: &WlSurface) -> Option<Window> {
        self.windows()
            .chain(self.unmapped.iter())
            .find(|w| w.toplevel().is_some_and(|t| t.wl_surface() == surface))
            .cloned()
    }

    /// The surface under a point, front to back: overlay and top layers,
    /// windows, bottom and background layers. While the screen is locked, what
    /// the program that draws it has there, or none: the cover is over them all.
    /// The pointer is over it then, and has its press there (`button_input`);
    /// what a press does to windows, menus, the launcher and the edge is not
    /// reached (`button_does`), nor is a scroll or a gesture (scroll.rs).
    pub fn surface_under(&self, pos: Point<f64, Logical>) -> Option<(WlSurface, Point<f64, Logical>)> {
        if self.personal_setup_in_front() {
            return self.personal_setup_under(pos);
        }
        if self.input_is_taken() {
            return self.lock_program_under(pos);
        }
        let screen = self.screen_at(pos);
        // (A layer map's places are from its own screen's corner.)
        let corner = self.output_rect(screen).loc;
        // The layer map is locked for each look only: what is under a
        // window asks for it too (the usable area), and it is not reentrant.
        // (Not the map's own `layer_under`: that stops at the first surface that is there, also one that
        // lets the pointer through, and those below it in the layer would have no press.)
        // The bar as it hangs over a full screen window (full_screen_bar.rs).
        let bar = self.bar_reach(screen);
        let layer_hit_among = |layer: Layer, is_asked: &dyn Fn(&LayerSurface) -> bool| {
            let map = layer_map_for_output(&self.screens[screen].output);
            let on_screen = pos - corner.to_f64();
            // (Personal setup that fades out takes nothing: the desktop under it has the input at once.)
            map.layers_on(layer).rev().filter(|l| is_asked(l) && !crate::personal_setup::is_of_setup(l.wl_surface())).find_map(|l| {
                let mut geo = map.layer_geometry(l)?;
                geo.loc.y += self.hiding.of(l.wl_surface())?.round() as i32;
                if let Some((_, up)) = bar.filter(|_| crate::corners::reserves_top(&l.cached_state())) {
                    geo.loc.y -= up.round() as i32;
                }
                l.surface_under(on_screen - geo.loc.to_f64(), WindowSurfaceType::ALL)
                    .map(|(s, p)| (s, (p + geo.loc + corner).to_f64()))
            })
        };
        // What lies beside the desktop's area has its own place, below. A banner came by itself:
        // while a window holds the pointer, the pointer goes through it (pointer_hold.rs).
        let is_held = self.hold.is_held();
        let layer_hit = |layer: Layer| layer_hit_among(layer, &|l| !self.edge.is_it(l.wl_surface()) && !(is_held && self.is_banners_layer(l)));
        // The overlay layer is above everything; the top layer is above
        // windows unless the front window is fullscreen (mode.rs).
        // (Nothing but the question about the paused apps, while it is there: paused.rs.)
        if let Some(question) = self.paused.question() {
            return layer_hit_among(Layer::Overlay, &|l| l.wl_surface() == question);
        }
        if let Some(hit) = layer_hit(Layer::Overlay) {
            return Some(hit);
        }
        let front_full = self.mode_front_fullscreen(screen);
        if let Some((strip, _)) = bar {
            if let Some(hit) = layer_hit_among(Layer::Top, &|l| crate::corners::reserves_top(&l.cached_state())) {
                return Some(hit);
            }
            // Its strip is nobody else's.
            if pos.y < f64::from(corner.y) + strip {
                return None;
            }
        }
        // Beside the desktop's area nothing of it is reached (edge.rs); the bar's
        // menus are over both.
        if !front_full && let Some(strip) = self.edge_strip().filter(|_| screen == self.main_screen()) {
            if let Some(hit) = layer_hit_among(Layer::Top, &|l| crate::corners::reserves_top(&l.cached_state())) {
                return Some(hit);
            }
            if let Some(beside) = self.edge_under(strip, pos) {
                return beside;
            }
        }
        let is_moving = self.screens[screen].row.is_moving();
        if (!front_full || is_moving) && let Some(hit) = layer_hit(Layer::Top) {
            return Some(hit);
        }
        // Nothing of a desktop that moves is where it is seen (row.rs).
        if is_moving {
            return None;
        }
        // A server frame is no client's: nothing under it gets the pointer.
        match self.window_hit(pos) {
            crate::decorations::WinHit::Surface(s, p) => return Some((s, p)),
            crate::decorations::WinHit::Frame(..) => return None,
            crate::decorations::WinHit::Nothing => {}
        }
        if front_full && let Some(hit) = layer_hit(Layer::Top) {
            return Some(hit);
        }
        layer_hit(Layer::Bottom).or_else(|| layer_hit(Layer::Background))
    }

    /// Raise a window, with its dialogs, and give it the keyboard (or, while a
    /// layer surface holds the keyboard exclusively, the keyboard once that
    /// ends). One that a modal dialog holds is not given it: the dialog is
    /// (dialogs.rs).
    pub fn focus_window(&mut self, window: &Window) {
        self.focus(window, true);
    }

    /// The keyboard back to the window that had it, or to the dialog that holds
    /// it by now. All stand where they stood.
    pub fn focus_in_place(&mut self, window: &Window) {
        self.focus(window, false);
    }

    fn focus(&mut self, window: &Window, comes_forward: bool) {
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        self.activation.settled(window.toplevel().unwrap().wl_surface());
        let window = &self.front_of(window);
        // One out of sight never has it: who gives it does not always know.
        if self.space.away(window).is_some() {
            return self.ask_attention(window, crate::activation::Refusal::OutOfSight);
        }
        if comes_forward {
            self.raise_group(window);
        } else {
            for w in self.windows() {
                w.set_activated(w == window);
            }
        }
        let surface = window.toplevel().unwrap().wl_surface().clone();
        self.activation.settled(&surface);
        self.opening_ends();
        if self.keyboard_is_kept() {
            self.focus_return = Some(surface);
            self.schedule_redraw();
            return;
        }
        self.focus_return = None;
        self.give_keyboard(Some(surface), serial);
        for w in self.windows() {
            crate::mode::configure(w.toplevel().unwrap(), true);
        }
        self.schedule_redraw();
    }

    /// Where new windows go on a screen: its usable area, or the whole of it
    /// when the usable area is shorter than a bar and a point (N8 C).
    pub(crate) fn place_area(&self, screen: ScreenId) -> Rectangle<i32, Logical> {
        let u = self.usable_rect(screen);
        if u.size.w < 1 || u.size.h < crate::decorations::BAR + 1 { self.output_rect(screen) } else { u }
    }

    /// A new window's bar height (a server frame's), 0 without one.
    /// The bar it has, or has just been given (decorations.rs places a
    /// window again when it is asked, before its client commits it).
    pub(crate) fn bar_of(window: &Window) -> i32 {
        if window.toplevel().is_some_and(|t| crate::decorations::decorated(t) || crate::decorations::frame_asked(t)) {
            crate::decorations::BAR
        } else {
            0
        }
    }

    /// The size a new window too big for the place area is asked to take
    /// (T299), None when it fits: each side on its own, a side that fits
    /// kept, one that does not the area's less `FIT_MARGIN` at each end
    /// (the bar counted in the height), but never less than the smallest
    /// size its client said it takes.
    fn first_fit(&self, window: &Window) -> Option<Size<i32, Logical>> {
        self.fit_size(window, crate::shape::geometry(window).size)
    }

    /// The smallest size a window's client said it takes
    /// (xdg_toplevel.set_min_size); 0 on a side it said nothing of. The
    /// client's numbers, bounded as its geometry is (`shape::sane_rect`).
    pub(crate) fn smallest_of(window: &Window) -> Size<i32, Logical> {
        let said = window.toplevel().map_or_else(Size::default, |t| {
            with_states(t.wl_surface(), |s| s.cached_state.get::<XdgSurfaceCachedState>().current().min_size)
        });
        crate::shape::sane_rect(Rectangle::new(Point::default(), said)).size
    }

    /// The largest, in the same way (xdg_toplevel.set_max_size).
    pub(crate) fn largest_of(window: &Window) -> Size<i32, Logical> {
        let said = window.toplevel().map_or_else(Size::default, |t| {
            with_states(t.wl_surface(), |s| s.cached_state.get::<XdgSurfaceCachedState>().current().max_size)
        });
        crate::shape::sane_rect(Rectangle::new(Point::default(), said)).size
    }

    /// The size `window`, were it of `size`, is fitted to in the place area
    /// (`first_fit`'s rule), None when it fits. Asked for less than its
    /// smallest size, an app may take that once and go back to its smallest
    /// at its next choice, below the screen (T956); so it is not asked, and
    /// what of it does not fit is past the area's far edge.
    pub(crate) fn fit_size(&self, window: &Window, size: Size<i32, Logical>) -> Option<Size<i32, Logical>> {
        let (bar, min) = (Self::bar_of(window), Self::smallest_of(window));
        let out = self.place_area(self.window_screen(window));
        let fits_w = size.w <= out.size.w;
        let fits_h = size.h.saturating_add(bar) <= out.size.h;
        if fits_w && fits_h {
            return None;
        }
        // Never larger than it is.
        let w = if fits_w { size.w } else { out.size.w.saturating_sub(2 * FIT_MARGIN).max(min.w).min(size.w).max(1) };
        let h = if fits_h { size.h } else { out.size.h.saturating_sub(2 * FIT_MARGIN).saturating_sub(bar).max(min.h).min(size.h).max(1) };
        Some((w, h).into())
    }

    /// Where a new window goes. A dialog: over its window (dialogs.rs,
    /// `place_over`), on no step. Another that fits: centered on the place area,
    /// cascading from there by the first step that no shown window holds (a
    /// window that closes frees its step), its whole frame (bar included)
    /// kept inside the area, never resized for it. One that does not fit:
    /// at the area's top left, `FIT_MARGIN` in where its fitted size leaves
    /// room, on no step. Sums on the client's sizes saturate (N3).
    fn place(&mut self, window: &Window) -> Point<i32, Logical> {
        const STEPS: i32 = 8;
        let step = if self.first_fit(window).is_some() || crate::dialogs::parent_of(window).is_some() {
            None
        } else {
            let taken: Vec<i32> = self
                .windows_in_sight()
                .filter(|w| *w != window)
                .filter_map(|w| w.user_data().get::<RefCell<WinData>>().and_then(|d| d.borrow().step))
                .collect();
            Some((0..STEPS).find(|s| !taken.contains(s)).unwrap_or((taken.len() as i32) % STEPS))
        };
        if let Some(d) = window.user_data().get::<RefCell<WinData>>() {
            d.borrow_mut().step = step;
        }
        self.place_at(window, step)
    }

    /// A window nobody moved or resized, placed again by the same rule (at
    /// its step, if it still fits), with its bar as it is now (scale.rs
    /// after a change of scale, decorations.rs after a change of
    /// decoration). It is not asked for another size.
    pub fn place_again(&mut self, window: &Window) -> Point<i32, Logical> {
        let step = window.user_data().get::<RefCell<WinData>>().and_then(|d| d.borrow().step);
        let at = match step {
            Some(n) if self.first_fit(window).is_none() => self.place_at(window, Some(n)),
            _ => self.place(window),
        };
        // Its size placed is the one it has, or the fitted size its client
        // was sent and has not drawn yet: the one it is to take, not
        // one counted again now (a decoration asked meanwhile counts the bar
        // that the configure sent did not; B5 of the outside review).
        if let Some(d) = window.user_data().get::<RefCell<WinData>>() {
            let mut d = d.borrow_mut();
            d.placed_size = Some(d.asked().unwrap_or_else(|| crate::shape::geometry(window).size));
        }
        at
    }

    /// The place of a window: on a step of the cascade if it fits, at the
    /// area's top left if it does not (`place`). Its size placed is kept
    /// (the fitted size, when it will be asked for one).
    fn place_at(&mut self, window: &Window, step: Option<i32>) -> Point<i32, Logical> {
        self.place_at_sized(window, step, crate::shape::geometry(window).size)
    }

    /// A window nobody moved, placed again after a change of scale from its
    /// home's size (T361): at its step if that size fits, at the area's top
    /// left with the fitted size if it does not. Its step is kept, so that
    /// it goes back to it when the room allows again.
    pub(crate) fn place_home(&mut self, window: &Window, size: Size<i32, Logical>) -> Point<i32, Logical> {
        let step = window.user_data().get::<RefCell<WinData>>().and_then(|d| d.borrow().step);
        self.place_at_sized(window, step, size)
    }

    /// `place_at` for a window of `size` (the one it has, or its home's).
    fn place_at_sized(&mut self, window: &Window, step: Option<i32>, size: Size<i32, Logical>) -> Point<i32, Logical> {
        let out = self.place_area(self.window_screen(window));
        let bar = Self::bar_of(window);
        let fit = self.fit_size(window, size);
        if let Some(d) = window.user_data().get::<RefCell<WinData>>() {
            d.borrow_mut().placed_size = Some(fit.unwrap_or(size));
        }
        if let Some(at) = self.place_over(window, fit.unwrap_or(size)) {
            return at;
        }
        let n = match (fit, step) {
            (None, Some(n)) => n,
            _ => {
                let fit = fit.unwrap_or(size);
                let mx = if fit.w.saturating_add(2 * FIT_MARGIN) <= out.size.w { FIT_MARGIN } else { 0 };
                let my = if fit.h.saturating_add(bar).saturating_add(2 * FIT_MARGIN) <= out.size.h { FIT_MARGIN } else { 0 };
                let at = (out.loc.x.saturating_add(mx), out.loc.y.saturating_add(my).saturating_add(bar)).into();
                return self.uncovering(window, at, fit);
            }
        };
        // It fits (`first_fit` said so): every sum below stays within the
        // area, so none needs to saturate.
        let x = out.loc.x + (out.size.w - size.w) / 2 + 32 * n;
        let y = out.loc.y + bar + (out.size.h - size.h - bar) / 2 + 32 * n;
        let x = x.min(out.loc.x + out.size.w - size.w);
        let y = y.min(out.loc.y + out.size.h - size.h);
        self.uncovering(window, (x, y).into(), size)
    }

    /// The room a window is told it has (xdg_toplevel.configure_bounds,
    /// sent with its first configure and at a change of scale): the place
    /// area less `FIT_MARGIN` at each end, and less the bar when it asked
    /// for a server frame. It is the size a window too big for the area is
    /// fitted to (`fit_size`), so that one that keeps within its bounds
    /// clears the bar and the dock too (T668).
    pub(crate) fn room_told(&self, tl: &ToplevelSurface) -> Size<i32, Logical> {
        let out = self.place_area(self.surface_screen(tl.wl_surface())).size;
        let bar = if crate::decorations::frame_asked(tl) { crate::decorations::BAR } else { 0 };
        let within = |side: i32| side.saturating_sub(2 * FIT_MARGIN);
        (within(out.w).max(1), within(out.h).saturating_sub(bar).max(1)).into()
    }

    /// A window told its room anew, with its next configure. Never less than
    /// `size`, the one a change of scale leaves it with, which may reach the
    /// area's edges: told less, an app that keeps within its bounds would
    /// shrink at the next configure that asks for no size (T956).
    pub(crate) fn tell_room(&self, window: &Window, size: Size<i32, Logical>) {
        if let Some(tl) = window.toplevel() {
            let room = self.room_told(tl);
            // (In its app's points: app_scale.rs.)
            let own = crate::app_scale::ask_within(tl, (room.w.max(size.w), room.h.max(size.h)).into());
            tl.with_pending_state(|s| s.bounds = Some(own));
        }
    }

    /// A popup's parents are walked by the compositor, at most
    /// `POPUP_PARENTS_MAX` of them, and none may repeat. A popup gets its
    /// parent in two places, xdg_surface.get_popup and the layer surface's
    /// get_popup, and each asks here first; every other walk, up the parents
    /// or down the popups' tree, relies on it.
    ///
    /// It holds for a popup's whole life because nothing above it is given
    /// another parent: a parent has its role already, and a surface gets a
    /// new popup only once its last is gone, with none open from it.
    ///
    /// One that does not pass ends its client: true, and it is left with no
    /// parent and in no tree. The program that draws the locked screen has
    /// none, whatever it is of (lock_program.rs): true, and that one is told
    /// to go.
    fn popup_refused(&mut self, popup: &PopupSurface, new: bool) -> bool {
        let surface = popup.wl_surface();
        let is_locks = surface.client().is_some_and(|c| crate::shell::draws_lock(&c));
        let why = match popup_parents(surface) {
            Err(why) => why,
            Ok(()) if is_locks => {
                // (One of a layer surface comes here twice.)
                if new {
                    popup.send_popup_done();
                }
                return true;
            }
            Ok(()) if !new || with_states(surface, |s| s.data_map.insert_if_missing_threadsafe(|| HadPopup)) => return false,
            // A surface whose popups come and go (a menu hidden and shown).
            Ok(()) => {
                let mut others = self.xdg_shell_state.popup_surfaces().iter().filter(|p| p.alive() && p.xdg_popup() != popup.xdg_popup());
                if !others.any(|p| p.wl_surface() == surface || popup_parent(p.wl_surface()).as_ref() == Some(surface)) {
                    // The ones gone leave the tree now, not at the next frame.
                    self.popups.cleanup();
                    return false;
                }
                "the surface has a popup, or one is open from it"
            }
        };
        with_states(surface, |s| {
            if let Some(d) = s.data_map.get::<XdgPopupSurfaceData>() {
                d.lock().unwrap().parent = None;
            }
        });
        tracing::warn!("popup: protocol error invalid_popup_parent: {why}");
        popup.xdg_popup().post_error(xdg_wm_base::Error::InvalidPopupParent, why);
        true
    }

    /// Where a popup is kept, in its parent's coordinates: a window's within
    /// the usable area (the output less the reserving pieces, as windows are
    /// placed), so that a menu slides or flips off the bar and the dock rather
    /// than under them, as a menu does on macOS; a layer surface's (the bar's
    /// own menus) within the whole output, less the bar for one that lies below
    /// it (the dock's). The popup's offsets are the client's numbers: the sums
    /// saturate rather than overflow.
    pub(crate) fn unconstrain_popup(&self, popup: &PopupSurface) {
        fn sub(a: Point<i32, Logical>, b: Point<i32, Logical>) -> Point<i32, Logical> {
            (a.x.saturating_sub(b.x), a.y.saturating_sub(b.y)).into()
        }
        fn add(popup: Point<i32, Logical>, root: Point<i32, Logical>) -> Point<i32, Logical> {
            (popup.x.saturating_add(root.x), popup.y.saturating_add(root.y)).into()
        }
        let Ok(root) = find_popup_root_surface(&PopupKind::Xdg(popup.clone())) else { return };
        let screen = self.surface_screen(&root);
        let mut target = self.output_rect(screen);
        if let Some(window) = self.window_for_surface(&root)
            && let Some(geo) = self.space.element_geometry(&window)
        {
            // From the window's place, in its app's points (app_scale.rs).
            target = self.usable_rect(screen);
            target.loc = sub(target.loc, geo.loc);
            target = crate::app_scale::own_area(target, crate::app_scale::of(&root));
            target.loc = sub(target.loc, get_popup_toplevel_coords(&PopupKind::Xdg(popup.clone())));
        } else {
            // Read before the map is held: it takes the map too.
            let usable = self.usable_rect(screen);
            let map = layer_map_for_output(&self.screens[screen].output);
            if let Some(l) = map.layer_for_surface(&root, WindowSurfaceType::TOPLEVEL)
                && let Some(geo) = map.layer_geometry(l)
            {
                // From the layer surface's place, which is from its own screen's corner.
                let corner = target.loc;
                target = below_the_bar(target, usable, geo.loc.y);
                target.loc = sub(sub(target.loc, corner), add(get_popup_toplevel_coords(&PopupKind::Xdg(popup.clone())), geo.loc));
            }
        }
        popup.with_pending_state(|state| {
            state.geometry = state.positioner.get_unconstrained_geometry(target);
        });
    }
}

/// The output for the popups of a layer surface whose top is `y` below the
/// output's: less what is reserved along the output's top, where the surface
/// lies wholly below that.
fn below_the_bar(output: Rectangle<i32, Logical>, usable: Rectangle<i32, Logical>, y: i32) -> Rectangle<i32, Logical> {
    let reserved = usable.loc.y.saturating_sub(output.loc.y);
    if usable.is_empty() || reserved <= 0 || y < reserved {
        return output;
    }
    let mut room = output;
    room.loc.y += reserved;
    room.size.h -= reserved;
    room
}

/// The most parents a surface has, its window's own counted: a program's
/// subsurfaces are a few deep.
pub const SURFACE_PARENTS_MAX: usize = 32;

/// Whether there is more than `levels` of subsurfaces below a surface.
fn is_deeper(surface: &WlSurface, levels: usize) -> bool {
    get_children(surface).iter().any(|c| levels == 0 || is_deeper(c, levels - 1))
}

/// The most parents a popup has, its window counted: menus are a few deep.
const POPUP_PARENTS_MAX: usize = 32;

/// In a surface's data once it has had a popup (`Comp::popup_refused`).
struct HadPopup;

/// The surface a popup opened from; None: it has none yet (a layer surface's,
/// until it is given), or its popup is gone.
pub(crate) fn popup_parent(surface: &WlSurface) -> Option<WlSurface> {
    with_states(surface, |s| s.data_map.get::<XdgPopupSurfaceData>().and_then(|d| d.lock().unwrap().parent.clone()))
}

/// Whether a popup is in the tree of its window or layer surface. That tree alone is looked into:
/// the popup manager's own search copies every client's.
fn in_its_tree(popup: &WlSurface) -> bool {
    std::iter::successors(Some(popup.clone()), popup_parent)
        .last()
        .is_some_and(|root| PopupManager::popups_for_surface(&root).any(|(p, _)| p.wl_surface() == popup))
}

/// The walk of a popup's parents up to a window or a layer surface, or why
/// they may not be its.
fn popup_parents(surface: &WlSurface) -> Result<(), &'static str> {
    let mut walked = vec![surface.clone()];
    let mut at = surface.clone();
    while let Some(parent) = popup_parent(&at) {
        if walked.contains(&parent) {
            return Err("a popup's parent repeats");
        }
        match get_role(&parent) {
            None => return Err("a popup's parent has no role"),
            Some(XDG_POPUP_ROLE) if walked.len() == POPUP_PARENTS_MAX => return Err("a popup has too many parents"),
            Some(XDG_POPUP_ROLE) => {}
            Some(_) => return Ok(()),
        }
        walked.push(parent.clone());
        at = parent;
    }
    Ok(())
}

impl Comp {
    /// A popup grab is allowed when the popup's root is a mapped window (or
    /// layer surface), the serial is that of a key or button press this
    /// client was sent since it last got the keyboard, or of the release of
    /// such a key (`pressed_as`), and the client has the
    /// keyboard or the pointer now; or it follows a menu of the same bar
    /// (`follows_menu`); or the client already holds the popup
    /// grab (a nested menu). Neither the pointer nor the keyboard may be
    /// grabbed by anything else: a client can have the focus of a keyboard
    /// that something else holds, and that gives it no menu (T890). While the
    /// screen is locked or a question for a password stands, each one is
    /// refused, also where the app has the keys beside the question: the
    /// pointer is the question's.
    fn popup_grab_allowed(&self, surface: &PopupSurface, seat: &WlSeat, serial: Serial) -> Result<(), &'static str> {
        let seat = Seat::<Self>::from_resource(seat).ok_or("unknown seat")?;
        let root = find_popup_root_surface(&PopupKind::Xdg(surface.clone())).map_err(|_| "no root")?;
        let mapped = self.windows_in_sight().any(|w| w.toplevel().is_some_and(|t| t.wl_surface() == &root))
            || layer_map_for_output(&self.screens[self.surface_screen(&root)].output).layer_for_surface(&root, WindowSurfaceType::TOPLEVEL).is_some();
        if !mapped {
            return Err("its window is not mapped");
        }
        let client = surface.wl_surface().client().ok_or("no client")?.id();
        if self.out_of_reach(&client) {
            return Err("its client is not answering");
        }
        // Its app may have the input all the same: in the dialog.
        if self.window_for_surface(&root).is_some_and(|w| self.holder(&w).is_some()) {
            return Err("a dialog holds its window");
        }
        let keyboard = seat.get_keyboard().ok_or("no keyboard")?;
        let pointer = seat.get_pointer().ok_or("no pointer")?;
        let holds_grab = keyboard.with_grab(|_, g| g.is::<smithay::desktop::PopupKeyboardGrab<Self>>()).unwrap_or(false)
            && keyboard.current_focus().and_then(|f| f.client()).is_some_and(|c| c.id() == client);
        let pressed = self.pressed_as(serial);
        let from_input = self.recent_input.iter().any(|(s, c)| *s == pressed && *c == client);
        // And the client has the input now, not only a moment ago.
        let has = |f: Option<WlSurface>| f.and_then(|f| f.client()).is_some_and(|c| c.id() == client);
        let has_input = has(keyboard.current_focus()) || has(pointer.current_focus().map(|f| f.0));
        if !(holds_grab || from_input && has_input) {
            self.follows_menu(&root, &client, pressed).unwrap_or(Err(if from_input {
                "the client has neither the keyboard nor the pointer"
            } else {
                "the serial is not of an input event sent to this client"
            }))?;
        }
        if keyboard.is_grabbed() && !(holds_grab || keyboard.has_grab(serial)) {
            return Err("the keyboard is grabbed");
        }
        if pointer.is_grabbed() && !(holds_grab || pointer.has_grab(serial)) {
            return Err("the pointer is grabbed");
        }
        // (Last, so that one after a menu keeps its own reason, `follows_menu`.)
        if self.is_taken_from(&root) {
            return Err("the screen is locked, a question stands or personal setup shows");
        }
        Ok(())
    }

    /// Whether a popup of `root`'s may have its grab for the menu that `root`, a bar, had before it; none
    /// if no such menu left anything (`menu_closes`).
    ///
    /// A bar never takes the keyboard, so with its menu closed its client has nothing left to ask with.
    /// Two things come after a menu all the same: the menu of the next title that the pointer goes to
    /// (T879), and what was chosen may ask something (a network's password, T2389). Both are the
    /// person's doing while the press that was the last one as the menu closed still is, and has given
    /// nothing else, for `MENU_FOLLOWED`. Not under the lock, while an app opens or past a surface that
    /// holds the keyboard. `menu_left_asked` has how often.
    fn follows_menu(&self, root: &WlSurface, client: &ClientId, pressed: Serial) -> Option<Result<(), &'static str>> {
        let left = self.menu_left.as_ref().filter(|m| m.bar == *root)?;
        let presses = &self.activation.presses;
        Some(if self.input_is_taken() {
            Err("after a menu: the screen is locked, or a question stands")
        } else if self.is_opening() {
            Err("after a menu: an app opens")
        } else if self.exclusive_layer().is_some() {
            Err("after a menu: a surface holds the keyboard")
        } else if left.at.elapsed() >= MENU_FOLLOWED {
            Err("after a menu: too late")
        } else if presses.number() != left.press || !presses.is_unused_on(client) {
            Err("after a menu: its press is not the last one, or gave something already")
        } else if !left.serials.contains(&pressed) {
            Err("after a menu: the serial is not of an input event sent to this client")
        } else {
            Ok(())
        })
    }

    /// `popup` asked for its grab, and it was given or not: what a menu of its bar left is gone with
    /// that, and so is the press, so that it gives one popup. But where the pointer is on the bar as it
    /// is given, a menu gives way to the next title's: that is one menu left open by another name, and
    /// as it closes in its turn it leaves the same again. This ends with any press or key that goes
    /// elsewhere, and with the pointer's leaving the bar: the one after that is the last.
    ///
    /// Accepted, as only the shell has bars:
    /// - A subsurface of the bar's counts as the bar, wherever it reaches.
    /// - The next title's menu opened by an arrow key with the pointer off the bar spends that key: the
    ///   pointer opens another title's only after a press or a key more. It looks as a question does.
    /// - A dialog that came while the menu was open does not end this: what follows opens over it, as the
    ///   menu was.
    fn menu_left_asked(&mut self, popup: &PopupSurface, is_given: bool) {
        let Ok(root) = find_popup_root_surface(&PopupKind::Xdg(popup.clone())) else { return };
        let Some(left) = self.menu_left.take_if(|m| m.bar == root) else { return };
        // The bar itself, not another surface of its client's that came to be under the pointer.
        let under = self.seat.get_pointer().unwrap().current_focus().map(|f| f.0);
        let is_next_title = is_given && under.is_some_and(|s| s.alive() && tree_root(&s) == root);
        // (A later press is another's: not this one's to spend.)
        if !is_next_title
            && self.activation.presses.number() == left.press
            && let Some(client) = root.client()
        {
            self.activation.presses.take(&client.id());
        }
    }

    /// Runs `end`, in which a menu of `root`'s that its app closes gives the keyboard back, and keeps
    /// what it leaves if `root` is a bar that never takes the keyboard: only the shell has such
    /// surfaces. `serial`: the one its grab was asked for with. The bar's serials are no longer in
    /// `recent_input` then (`focus_changed`), and stay out of it.
    pub(crate) fn menu_closes(&mut self, root: Option<&WlSurface>, serial: Serial, end: impl FnOnce(&mut Self)) {
        let bar = root.filter(|r| r.alive() && self.layer_of(r).is_some() && !self.layer_takes_keyboard(r));
        let left = bar.and_then(|bar| {
            let client = bar.client()?.id();
            let presses = &self.activation.presses;
            // Many keys in the menu push the press that opened it out of the list.
            let serials = self.recent_input.iter().filter(|(_, c)| *c == client).map(|(s, _)| *s).chain([self.pressed_as(serial)]).collect();
            presses.is_unused_on(&client).then(|| MenuLeft { bar: bar.clone(), serials, press: presses.number(), at: Instant::now() })
        });
        end(self);
        self.menu_left = left;
    }

    /// Whether a popup that has a parent is in no tree: dismissed, or never tracked.
    pub(crate) fn popup_is_gone(&self, popup: &PopupSurface) -> bool {
        popup.get_parent_surface().is_some() && !in_its_tree(popup.wl_surface())
    }

    /// The press a popup grab's `serial` stands for: itself, or for the
    /// release of a key the serial of its press. So a release is good only
    /// while its press is still in `recent_input` for the asking client:
    /// whatever drops the press (the keyboard going elsewhere, the lock, the
    /// way out) drops the release with it, and the release gives a client
    /// nothing that the press does not give at that moment.
    fn pressed_as(&self, serial: Serial) -> Serial {
        self.key_releases.iter().find(|(r, _)| *r == serial).map_or(serial, |(_, p)| *p)
    }

    /// What a popup grab is judged on, for the log (T357): the serial and
    /// whose input it was, where the keyboard and the pointer are, their
    /// grabs, and the popup's window. Written only when the debug lines of
    /// `rouge_compositor::popup_grab` are on (`ROUGE_COMPOSITOR_LOG`).
    fn popup_grab_report(&self, surface: &PopupSurface, serial: Serial) -> String {
        let who = |s: Option<WlSurface>| match s {
            None => "none".to_string(),
            Some(s) => match (s.client(), self.window_for_surface(&s)) {
                (Some(c), Some(w)) => format!("{:?} (window {})", c.id(), win_id(&w)),
                (Some(c), None) => format!("{:?} (not a window)", c.id()),
                (None, _) => "a dead surface".to_string(),
            },
        };
        let keyboard = self.seat.get_keyboard().unwrap();
        let pointer = self.seat.get_pointer().unwrap();
        let client = surface.wl_surface().client().map(|c| c.id());
        let pressed = self.pressed_as(serial);
        let serial_of = self.recent_input.iter().find(|(s, _)| *s == pressed).map(|(_, c)| format!("{c:?}"));
        let root = find_popup_root_surface(&PopupKind::Xdg(surface.clone())).ok();
        let window = root.as_ref().and_then(|r| self.window_for_surface(r));
        format!(
            "serial {:?} (input of {}; {} remembered), client {:?} (answering {}), keyboard {} (grabbed {}), pointer {} (grabbed {}), window {}",
            serial,
            serial_of.as_deref().unwrap_or("no client remembered"),
            self.recent_input.len(),
            client,
            client.as_ref().is_none_or(|c| !self.client_stuck(c)),
            who(keyboard.current_focus()),
            keyboard.is_grabbed(),
            who(pointer.current_focus().map(|f| f.0)),
            pointer.is_grabbed(),
            window.map_or("none (not mapped, or a layer surface's)".to_string(), |w| format!(
                "{} mapped {} mode {:?}",
                win_id(&w),
                self.windows_in_sight().any(|e| e == &w),
                crate::mode::mode_of(&w)
            )),
        )
    }

    /// Ping the client of a window the person acts on, at most once a
    /// second (but for a key in a field where text follows it, typing.rs);
    /// no pong within `ping_delay` marks it not answering.
    ///
    /// The rule, in one place: a ping is sent only at an act of the person
    /// on that window that the compositor itself saw: a press or a key it
    /// delivered to the client's window, a press on the window's frame, a
    /// press on the window that its dialog holds (`press_on`), or a close it
    /// sends at the person's (or the control socket's) asking;
    /// never at a client's own request (a move or resize request is
    /// answered without one: its press was pinged when it was delivered).
    /// One exception: as a dialog begins to hold a window (`hold_begins`), so
    /// that one that hangs at once does not hold it until the next press.
    /// An app is also asked, with a window or none, as the person starts it
    /// again or acts on it in the shell (apps.rs).
    pub fn ping_window(&mut self, w: &Window) {
        if let (Some(tl), Some(id)) = (w.toplevel(), client_id(w)) {
            self.ping(id, Rc::new(tl.client()));
        }
    }

    /// Ping a client through `shell`, a bind of its.
    pub fn ping(&mut self, id: ClientId, shell: Rc<ShellClient>) {
        let is_soon = |p: &Ping| p.last.is_some_and(|t| t.elapsed() < PING_EVERY);
        if !self.pings.get(&id).is_some_and(is_soon) {
            self.ping_now(id, shell);
        }
    }

    /// The same, however short a time after the last one: whether it was sent. None is while
    /// another is waited for.
    pub fn ping_now(&mut self, id: ClientId, shell: Rc<ShellClient>) -> bool {
        if !shell.alive() || self.client_paused(&id) {
            return false;
        }
        let p = self.pings.entry(id.clone()).or_insert_with(|| Ping { shell: shell.clone(), pending: None, last: None, due: None, answering: true, is_missed: false });
        let now = std::time::Instant::now();
        if p.pending.is_some() {
            return false;
        }
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        // Its timer first: a ping with no end would be waited for always, and
        // no other sent.
        let Some(timer) = self.pong_waits(&id, serial) else { return false };
        if shell.send_ping(serial).is_err() {
            self.handle.remove(timer);
            return false;
        }
        // Sent now, not at the end of this turn of the loop: the frame drawn
        // after the press that caused it (an idle callback, before the
        // turn's flush) can take longer than the delay, which would count
        // against the client (T357: CI's GLES runs marked an answering
        // client and lost its menu). Its pong, read before an expired
        // timer is (calloop), then counts.
        let _ = self.dh.backend_handle().flush(Some(id.clone()));
        if let Some(p) = self.pings.get_mut(&id) {
            (p.shell, p.pending, p.last) = (shell, Some(serial), Some(now));
        }
        true
    }

    /// The pong of that serial has its time from now on. None: that could not be timed.
    fn pong_waits(&mut self, id: &ClientId, serial: Serial) -> Option<smithay::reexports::calloop::RegistrationToken> {
        let delay = self.ping_delay;
        let due = std::time::Instant::now() + delay;
        let mut has_more = false;
        let client = id.clone();
        let id = client.clone();
        let timer = smithay::reexports::calloop::timer::Timer::from_duration(delay);
        let inserted = self.handle.insert_source(timer, move |_, _, state| {
            // A client gone: its record goes, and nothing is said.
            if state.dh.backend_handle().get_client_data(id.clone()).is_err() {
                state.pings.remove(&id);
                return smithay::reexports::calloop::timer::TimeoutAction::Drop;
            }
            if let Some(p) = state.pings.get_mut(&id)
                && p.pending == Some(serial)
                && p.due == Some(due)
                && p.answering
            {
                // We are late ourselves: what held us up may have held up the
                // client too, so it has the time once more, and no third time.
                let late = std::time::Instant::now().saturating_duration_since(due);
                if late > OWN_LATENESS && !has_more {
                    tracing::info!("the answer to a ping is looked at {} ms late: the client has {} ms more", late.as_millis(), delay.as_millis());
                    has_more = true;
                    return smithay::reexports::calloop::timer::TimeoutAction::ToDuration(delay);
                }
                p.answering = false;
                tracing::warn!("{} did not answer a ping within {} ms: not answering", state.client_named(&id), delay.as_millis());
                state.stuck_started(&id);
                state.feed_apps();
            }
            smithay::reexports::calloop::timer::TimeoutAction::Drop
        });
        let timer = inserted.map_err(|e| tracing::warn!("the ping's timer could not be registered: {e}: not asked")).ok()?;
        if let Some(p) = self.pings.get_mut(&client) {
            p.due = Some(due);
        }
        Some(timer)
    }

    /// Its app is paused (paused.rs): its pong is not waited for, and it is not marked.
    pub fn ping_stands(&mut self, id: &ClientId) {
        let Some(p) = self.pings.get_mut(id) else { return };
        p.due = None;
        if !std::mem::replace(&mut p.answering, true) {
            self.stuck_over(id);
        }
    }

    /// It goes on: a pong that is still to come has its time anew.
    pub fn ping_goes_on(&mut self, id: &ClientId) {
        if let Some(serial) = self.pings.get(id).and_then(|p| p.pending) {
            let _ = self.pong_waits(id, serial);
        }
    }

    /// The client answered through this bind of its, if it was asked there last.
    fn answered(&mut self, shell: ShellClient) {
        let Some((id, p)) = self.pings.iter_mut().find(|(_, p)| *p.shell == shell) else { return };
        let is_there = self.dh.backend_handle().get_client_data(id.clone()).is_ok_and(|d| d.downcast_ref::<ClientState>().is_some_and(|c| !c.gone.load(Ordering::Relaxed)));
        if !is_there {
            return;
        }
        let id = id.clone();
        p.pending = None;
        p.is_missed = false;
        if !p.answering {
            p.answering = true;
            tracing::info!("{} answers again", self.client_named(&id));
            self.stuck_over(&id);
            self.stuck_answers(&id);
        }
        // (In this order: both may ask again, one ping serves one of them, and the menu asks until its own went.)
        self.typing_app_answers(&id);
        self.app_menu_answered(&id);
    }

    /// A client is not marked any more.
    fn stuck_over(&mut self, id: &ClientId) {
        self.feed_apps();
        // Its windows' dark layers go now, shown or not (S4).
        for w in self.windows().chain(self.unmapped.iter()).filter(|w| client_id(w).as_ref() == Some(id)) {
            if let Some(d) = w.user_data().get::<RefCell<WinData>>() {
                d.borrow_mut().frame.stuck_ended(self.reduced_motion);
            }
        }
        self.pointer_recheck = true;
        self.schedule_redraw();
        // Its modal dialogs hold their windows again.
        let its: Vec<Window> = self.windows().filter(|w| crate::dialogs::is_modal(w) && client_id(w).as_ref() == Some(id)).cloned().collect();
        for w in its {
            self.holds_now(&w);
        }
    }

    /// A client has just been marked not answering (D202, S1): what it
    /// held of the person's input is taken back, as at the take-out
    /// (`mode::release_input`): its popups dismissed, and the pointer's or
    /// the keyboard's grab ended if it is the client's (a popup grab, a
    /// drag and drop it started, a move or resize it asked for; the
    /// compositor's own move of its window is kept). Then the pointer's
    /// focus is looked at again (through `pointer_recheck`, never from
    /// inside a grab) and its windows are drawn stuck.
    fn stuck_started(&mut self, id: &ClientId) {
        let windows: Vec<Window> = self.windows().chain(self.unmapped.iter()).filter(|w| client_id(w).as_ref() == Some(id)).cloned().collect();
        self.release_input(&windows, Some(id));
        self.pointer_recheck = true;
        self.schedule_redraw();
    }

    /// Whether a window's client answers its pings (true until one is late).
    pub fn answering(&self, w: &Window) -> bool {
        client_id(w).is_none_or(|id| !self.client_stuck(&id))
    }

    /// Whether a client is marked not answering.
    pub fn client_stuck(&self, id: &ClientId) -> bool {
        self.pings.get(id).is_some_and(|p| !p.answering)
    }

    /// Whether a client is given nothing of the person's input: it is marked, or
    /// paused (paused.rs).
    pub fn out_of_reach(&self, id: &ClientId) -> bool {
        self.client_stuck(id) || self.client_paused(id)
    }

    /// A move or resize grab given to the client of `surface`.
    fn note_client_grab(&mut self, surface: &WlSurface, serial: Serial) {
        // A move or a resize has the pointer now: it finds what is under it.
        self.held_press = None;
        if let Some(c) = surface.client() {
            self.client_grab = Some(ClientGrab { client: c.id(), serial, popup_root: None, popup: None, had: None, drag: None, given: Vec::new() });
        }
    }

    /// A client by the ids of its windows, for the log; of one with none, by
    /// its process or its app.
    fn client_named(&self, id: &ClientId) -> String {
        let ids: Vec<u64> = self.windows().filter(|w| client_id(w).as_ref() == Some(id)).map(win_id).collect();
        if !ids.is_empty() {
            return format!("windows {ids:?}: their client");
        }
        let data = self.dh.backend_handle().get_client_data(id.clone()).ok();
        let peer = data.as_ref().and_then(|d| d.downcast_ref::<ClientState>()).and_then(|c| c.peer.as_ref());
        peer.map_or("a piece of the shell".into(), |p| format!("{p}, which has no window,"))
    }

    /// A press with `window_modifiers` held on a window: the compositor
    /// moves it (or resizes it from the edge or corner within `EDGE_BAND`),
    /// and the press and its release go to no client.
    fn window_drag(&mut self, w: &Window, button: u32, time: smithay::backend::input::InputTime) {
        let pos = self.seat.get_pointer().unwrap().current_location();
        let Some(loc) = self.space.element_location(w) else { return };
        let rect = Rectangle::new(loc, crate::shape::geometry(w).size);
        let (x0, y0) = (rect.loc.x as f64, rect.loc.y as f64);
        let (x1, y1) = (x0 + rect.size.w as f64, y0 + rect.size.h as f64);
        let mut edges = 0u32;
        if pos.x < x0 + EDGE_BAND {
            edges |= 4; // left
        } else if pos.x >= x1 - EDGE_BAND {
            edges |= 8; // right
        }
        if pos.y < y0 + EDGE_BAND {
            edges |= 1; // top
        } else if pos.y >= y1 - EDGE_BAND {
            edges |= 2; // bottom
        }
        self.window_grab(w, button, time, edges);
    }

    /// The compositor moves a window (`edges` 0) or resizes it from its
    /// edges, from a press of `button` that goes to no client.
    pub fn window_grab(&mut self, w: &Window, button: u32, time: smithay::backend::input::InputTime, edges: u32) {
        use smithay::input::pointer::GrabStartData;
        self.stuck_pressed = None;
        let pointer = self.seat.get_pointer().unwrap();
        let pos = pointer.current_location();
        let Some(loc) = self.space.element_location(w) else { return };
        let rect = Rectangle::new(loc, crate::shape::geometry(w).size);
        let start_data = GrabStartData { focus: None, button, location: pos };
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        // A window maximized or fullscreen is moved, not resized (the
        // modifier press took it out before this; a bar drag takes a
        // maximized one out at its first motion: grabs.rs, mode.rs).
        let edges = if crate::mode::mode_of(w) == crate::mode::Mode::Normal { edges } else { 0 };
        match xdg_toplevel::ResizeEdge::try_from(edges) {
            Ok(e) if edges != 0 => {
                let grab = ResizeGrab::start(start_data, w.clone(), e, rect, Some((time.micros() / 1000) as u32));
                // Smithay's leave at Focus::Clear cancels a hold too; this does not depend on it (T449).
                self.cancel_hold();
                pointer.set_grab(self, grab, serial, Focus::Clear);
            }
            _ => {
                // Smithay's leave at Focus::Clear cancels a hold too; this does not depend on it (T449).
                self.cancel_hold();
                pointer.set_grab(self, MoveGrab::new(start_data, w.clone(), loc, Some((time.micros() / 1000) as u32)), serial, Focus::Clear);
            }
        }
        self.grab_window = Some(w.clone());
        // The press goes to the grab, which hands it to no surface.
        let state = smithay::backend::input::ButtonState::Pressed;
        pointer.button(self, &smithay::input::pointer::ButtonEvent { button, state, serial, time });
        pointer.frame(self);
    }

    /// A key from the seat (the screen backend, or the check's test input):
    /// to the focused client, except Ctrl+Alt+F1..F12, which are kept and
    /// answered with the VT to switch to (0 for a kept release), and, while
    /// a piece of the shell says `keys = system`, the system keys (volume,
    /// the lights, the media keys: feed.rs), which are kept and sent on that
    /// piece's feed (answered 0). So are the desktops' keys (desktops.rs), and the launcher's, while a piece has
    /// the launcher (launcher.rs). Caps Lock goes to the client as any key;
    /// its state after the key goes on the feed. While the screen is locked
    /// (lock.rs) the VT keys and the system keys do as ever, and every other
    /// key is kept: it types the password. The key that locks is kept too.
    pub fn key_input(&mut self, code: smithay::input::keyboard::Keycode, state: smithay::backend::input::KeyState, time: smithay::backend::input::InputTime) {
        let field = self.typing_field();
        if self.typing.waits(crate::typing::Waiting::Key(code, state, time, field, std::time::Instant::now())) {
            self.typing.is_leaving |= state == smithay::backend::input::KeyState::Pressed && self.is_way_out(code);
            return;
        }
        self.key_is_done(code, state, time, field);
    }

    /// Whether this key's press leads away from what is typed: Escape, or one with Command, Control or Option,
    /// which that key's own press begins. For a key that waits: what is held is what will be held then.
    fn is_way_out(&mut self, code: smithay::input::keyboard::Keycode) -> bool {
        use smithay::input::keyboard::keysyms;
        let kb = self.seat.get_keyboard().unwrap();
        let mut keys = kb.pressed_keys();
        keys.retain(|held| !self.typing.lets_go(*held));
        kb.with_xkb_state(self, |context| {
            let xkb = context.xkb().lock().unwrap();
            // SAFETY: the state is not kept.
            let sym = |code| unsafe { xkb.state() }.key_get_one_sym(code).raw();
            let leads = |code| {
                matches!(
                    sym(code),
                    keysyms::KEY_Control_L | keysyms::KEY_Control_R | keysyms::KEY_Alt_L | keysyms::KEY_Alt_R | keysyms::KEY_Meta_L | keysyms::KEY_Meta_R | keysyms::KEY_Super_L | keysyms::KEY_Super_R
                )
            };
            sym(code) == keysyms::KEY_Escape || leads(code) || keys.iter().any(|held| leads(*held))
        })
    }

    /// `field`: the one that keys are written in as text now, if this one was typed there (typing.rs).
    pub fn key_is_done(
        &mut self,
        code: smithay::input::keyboard::Keycode,
        state: smithay::backend::input::KeyState,
        time: smithay::backend::input::InputTime,
        field: Option<u64>,
    ) {
        self.release_comes();
        if let Some(vt) = self.key_does(code, state, time, field).filter(|v| *v > 0) {
            self.change_vt(vt);
        }
    }

    /// Whether the seat is not to see this key (reader.rs); the reader is told it then.
    fn reader_takes_first(&mut self, code: smithay::input::keyboard::Keycode, pressed: bool, time: smithay::backend::input::InputTime, may_hear: bool, may_take: bool) -> bool {
        let kb = self.seat.get_keyboard().unwrap();
        let (first, sym, modifiers) = kb.with_xkb_state(self, |context| {
            let key = smithay::input::keyboard::KeysymHandle::new(context.xkb(), code);
            (key.raw_syms().first().map_or(0, |s| s.raw()), key.modified_sym(), real_modifiers(context.xkb()))
        });
        if !self.reader.takes_first(code.raw(), first, sym.raw(), modifiers, pressed, time.micros(), may_take) {
            return false;
        }
        if may_hear {
            self.reader.says(code.raw(), pressed, sym, modifiers, true);
        }
        true
    }

    fn key_does(
        &mut self,
        code: smithay::input::keyboard::Keycode,
        state: smithay::backend::input::KeyState,
        time: smithay::backend::input::InputTime,
        field: Option<u64>,
    ) -> Option<i32> {
        use smithay::input::keyboard::{FilterResult, keysyms};
        let pressed = state == smithay::backend::input::KeyState::Pressed;
        // The kernel's number of the key.
        let number = code.raw().saturating_sub(8);
        if !pressed {
            self.activation.presses.went_up(number, std::time::Instant::now());
            self.switcher_up(number);
        }
        // Before the key is routed: the bar is given the keyboard, and the key then goes to it
        // as any key, with a serial it can open its menu with.
        let is_kept_back = pressed && self.asking_keeps_key();
        if pressed {
            self.asking_hears_key();
        }
        let is_menu = pressed && !is_kept_back && self.is_menu_key(code);
        if is_menu {
            self.menu_key_pressed();
        }
        // The dock's key the same way; where the dock can not have the keyboard it is nobody's
        // (dock_keys.rs).
        let is_dock = pressed && !is_kept_back && self.is_dock_key(code);
        let is_for_dock = is_dock && !self.input_is_taken() && self.dock_key_pressed();
        // The panel that waits for its picture has this key.
        if pressed {
            self.launcher_turned();
        }
        self.keyboard_follow();
        // The screen reader's own modifier never reaches the seat (reader.rs).
        let may_hear = !self.keys_are_taken() && !is_kept_back;
        if !may_hear {
            self.reader.hushes();
        }
        // The press that only lights the screen, or that woke the computer (unused.rs).
        let is_waking = pressed && self.unused.takes_wake_key(time.micros());
        // (Not that one, nor one of a window moved from the dock.)
        let may_take = may_hear && !is_menu && !is_dock && !self.unused.only_lights && !is_waking && self.dock_move.is_none();
        if !self.reader.is_idle() && self.reader_takes_first(code, pressed, time, may_hear, may_take) {
            return None;
        }
        let waiting_goes = if pressed { self.waiting_key_goes(code) } else { None };
        let is_waiting = pressed && self.is_waiting_key(code);
        let kb = self.seat.get_keyboard().unwrap();
        let focus = kb.current_focus();
        let keyed = focus.as_ref().and_then(|f| f.client()).map(|c| c.id());
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        // For a token (activation.rs): whether the key is a modifier, which
        // alone is no press of the person's. None for a key the seat absorbs
        // (one already held, on another keyboard say): no client is sent it.
        let mut modifier = None;
        // And whether it may be typing (`Presses::pressed`).
        let mut stroke = Stroke::Command;
        // What the launcher's key asks for.
        let mut launcher = None;
        let mut desktop = None;
        // What the key that switches apps asks (switcher.rs).
        let mut switch = None;
        // What it does to a window that is moved from the dock (dock_move.rs).
        let mut moves = None;
        // The typing method is switched (typing.rs), and whether by Control-Space.
        let mut turns = None;
        // The window that Alt-F4 is to close (shortcut_key.rs).
        let mut closes = None;
        // The one that Command-M minimizes (minimize.rs).
        let mut minimizes = None;
        // The window whose app Command-H hides, or with Option every other one (minimize.rs).
        let mut hides = None;
        // Where the key that goes to what waits leads (waiting_key.rs).
        let mut waiting = None;
        // An app opens, and nobody has the keyboard, or still the launcher it
        // was started from (opening.rs): this key is dropped, and whether it
        // was Escape.
        let is_dropping = self.is_opening() && focus.as_ref().is_none_or(|f| !f.alive() || self.launcher_holds(f));
        let mut dropped = None;
        // Escape, with no Command, Control or Option, ends the drag in
        // progress (drag.rs) and is nobody else's.
        let mut ends_drag = false;
        // Escape, with the keyboard in the dock and nothing open over it, gives it back.
        let mut leaves_dock = false;
        // Command-Escape (way_back.rs).
        let mut goes_back = false;
        let is_locked = self.lock.is_shut();
        // It is typed for a question for an administrator (administrator.rs), or on nothing while one stands and
        // for a moment after.
        let is_asked = self.asking.has_keys() || is_kept_back;
        // While one stands, also without the keys, none of them moves the keyboard, or a window.
        // A sign-in's desktop is arriving (lock.rs): open already, and no key is an app's yet.
        let is_arriving = self.lock.is_arriving();
        // Personal setup shows: no key of the desktop's does anything, and what is typed is its.
        let is_setup = self.personal_setup_in_front();
        let is_taken = is_locked || is_arriving || self.asking.has_input() || is_kept_back || is_setup;
        // A question stands and the keys are the app's all the same.
        let is_beside = !is_locked && !is_asked && self.asking.has_input();
        // The screen reader is to be turned on or off (reader_switch.rs).
        let mut switches_reader = false;
        // Control alone went down: what is said stops (voice.rs).
        let mut hushes = false;
        // The key that locks; and what a key did to the password.
        let mut is_lock = false;
        let mut typed = Did::Nothing;
        // A key that is written in a field as text, or that a typing method is asked about.
        let mut asked = None;
        // What a screen reader is told of this key, and whether the key is its own.
        let is_heard = may_hear && !self.reader.is_idle();
        let mut heard = None;
        let mut is_readers = false;
        let kept = kb.input::<i32, _>(self, code, state, serial, time, |data, held, keysym| {
            let code = keysym.raw_code();
            modifier = Some(keysym.raw_syms().first().is_some_and(|s| s.is_modifier_key()));
            if is_heard {
                heard = Some((keysym.modified_sym(), real_modifiers(keysym.xkb())));
            }
            if !pressed {
                // A release goes where its press went (`KeyFate`).
                return if data.release_is_kept(code) { FilterResult::Intercept(0) } else { FilterResult::Forward };
            }
            let sym = keysym.modified_sym().raw();
            stroke = Stroke::of(sym, held);
            // Who gets a system key is decided by the key's first-level
            // symbol: no modifier changes it (Shift+Play is XF86AudioPause on
            // the standard layouts, and still the bar's).
            let first = keysym.raw_syms().first().map(|s| s.raw());
            hushes = matches!(first, Some(keysyms::KEY_Control_L | keysyms::KEY_Control_R)) && !(held.alt || held.logo || held.shift);
            // A press on a dark screen only lights it (unused.rs): it runs no command, and at the
            // lock the first one is not typed (the next ones are, dark or not).
            // The screen reader's keys, before all but the terminals': also on a dark screen,
            // which whoever cannot see does not know of, and at the lock.
            let fate = if data.reader_switch.is_enabled() && crate::reader_switch::is_key(first, || crate::layout::letter_of(&keysym), held) {
                switches_reader = true;
                KeyFate::Dropped
            } else if let Some(key) = first.and_then(crate::feed::SystemKey::from_sym).filter(|&key| data.volume_takes(key)) {
                // Where nobody is signed in and the reader is on (volume.rs): as its keys, also on
                // a dark screen.
                KeyFate::System(key)
            } else if is_waking || data.unused.only_lights && !is_locked {
                KeyFate::Dropped
            } else if (keysyms::KEY_XF86Switch_VT_1..=keysyms::KEY_XF86Switch_VT_12).contains(&sym) {
                KeyFate::Vt
            } else if let Some(view) = crate::launcher::view_of_key(first, sym, held).filter(|_| !is_taken && data.dock_move.is_none() && data.launcher_key_kept()) {
                launcher = Some(view);
                KeyFate::Launcher
            } else if let Some(way) = crate::desktops::way_of_key(first, held).filter(|_| !is_taken) {
                desktop = Some(way);
                KeyFate::Dropped
            } else if let Some(key) = first.and_then(crate::feed::SystemKey::from_sym)
                && data.system_keys_kept()
            {
                KeyFate::System(key)
            } else if is_arriving && !crate::lock::is_key(|| crate::layout::letter_of(&keysym), held) {
                KeyFate::Dropped
            } else if (data.lock.is_shut() || data.asking.has_input()) && crate::typing::switch_of(first, held) == Some(true) && data.typing_may_switch() && !data.asking_awaits_pause() {
                // (Control-Space alone: the key 한/영 is for Korean, which is not there.)
                data.lock_program.any_key(None);
                turns = Some(true);
                KeyFate::Locked
            } else if is_locked || is_asked && !crate::lock::is_key(|| crate::layout::letter_of(&keysym), held) {
                let one = [keysym.modified_sym()];
                let xkb = keysym.xkb().lock().unwrap();
                // Several at once, on some layouts. Read in place: a copy of them
                // would stay behind in memory.
                // SAFETY: the state is not kept.
                let all = unsafe { xkb.state() }.key_get_syms(code);
                let syms = if all.len() > 1 { all } else { &one };
                typed = if is_locked { data.lock_key(syms, held) } else { data.asking_key(syms, held) };
                KeyFate::Locked
            } else if crate::lock::is_key(|| crate::layout::letter_of(&keysym), held) {
                is_lock = true;
                KeyFate::Locked
            } else if is_setup && crate::way_back::is_key(first, held) {
                goes_back = true;
                KeyFate::Dropped
            } else if is_dock && !is_for_dock
                || is_beside
                    && (is_menu
                        || is_waiting
                        || crate::desktops::way_of_key(first, held).is_some()
                        || crate::launcher::view_of_key(first, sym, held).is_some()
                        || crate::switcher::act_of(number, first, held, data.shortcut_key, data.switching()).is_some()
                        || crate::shortcut_key::closes(first, held, data.shortcut_key)
                        || crate::shortcut_key::quits_or_shuts(crate::layout::letter_of(&keysym), held)
                        || sym == keysyms::KEY_Escape && !(held.ctrl || held.alt || held.logo || held.shift) && focus.as_ref().is_some_and(|f| data.is_banners(f))
                        || crate::minimize::is_key(|| crate::layout::letter_of(&keysym), held)
                        || crate::minimize::hide_key(|| crate::layout::letter_of(&keysym), held).is_some())
            {
                // What would switch, close, minimize or hide is nobody's while it stands, and no app's either.
                KeyFate::Dropped
            } else if data.dock_move.is_some() {
                let act = crate::dock_move::act_of(sym, held);
                moves = Some(act);
                if matches!(act, crate::dock_move::Act::Step(_)) { KeyFate::Moves } else { KeyFate::Dropped }
            } else if let Some(act) = crate::switcher::act_of(number, first, held, data.shortcut_key, data.switching()).filter(|_| !is_setup) {
                switch = Some(act);
                KeyFate::Dropped
            } else if let Some(is_held) = crate::typing::switch_of(first, held).filter(|_| data.typing_may_switch()) {
                turns = Some(is_held);
                KeyFate::Dropped
            } else if !is_setup
                && crate::shortcut_key::closes(first, held, data.shortcut_key)
                && let Some(w) = focus.as_ref().and_then(|f| data.window_of(f))
            {
                closes = Some(w);
                KeyFate::Dropped
            } else if !is_setup
                && crate::minimize::is_key(|| crate::layout::letter_of(&keysym), held)
                && let Some(w) = focus.as_ref().and_then(|f| data.window_of(f))
            {
                minimizes = Some(w);
                KeyFate::Dropped
            } else if let Some(others) = crate::minimize::hide_key(|| crate::layout::letter_of(&keysym), held).filter(|_| !is_setup)
                && let Some(w) = focus.as_ref().and_then(|f| data.window_of(f))
            {
                hides = Some((w, others));
                KeyFate::Dropped
            } else if data.drag.is_some() && sym == keysyms::KEY_Escape && !(held.ctrl || held.alt || held.logo) {
                ends_drag = true;
                KeyFate::Dropped
            } else if sym == keysyms::KEY_Escape && !(held.ctrl || held.alt || held.logo || held.shift) && data.dock_keys_in_front() {
                leaves_dock = true;
                KeyFate::Dropped
            } else if let Some(goes) = waiting_goes.filter(|_| !is_setup) {
                waiting = Some(goes);
                KeyFate::Dropped
            } else if sym == keysyms::KEY_Escape
                && !(held.ctrl || held.alt || held.logo || held.shift)
                && focus.as_ref().is_some_and(|f| data.is_banners(f))
            {
                waiting = Some(crate::waiting_key::Goes::Back);
                KeyFate::Dropped
            } else if is_heard
                && !is_menu
                && !is_dock
                && data.reader.takes(first.unwrap_or(0), sym, real_modifiers(keysym.xkb()), modifier == Some(true))
            {
                is_readers = true;
                KeyFate::Dropped
            } else if is_dropping && modifier == Some(false) {
                dropped = Some(sym == keysyms::KEY_Escape);
                KeyFate::Dropped
            } else if modifier == Some(false) && field.is_some() && !(held.ctrl || held.alt || held.logo) {
                asked = Some(crate::typing::Key { code, sym: keysym.modified_sym(), time, is_shifted: held.shift, is_caps: held.caps_lock, is_of_list: false });
                KeyFate::Typed
            } else {
                if modifier == Some(false) {
                    data.typing_breaks_off();
                }
                KeyFate::Forwarded
            };
            // Every press writes where it went, over whatever an earlier press
            // of the code left (a release that never came).
            data.key_fates.insert(code, fate);
            if data.key_repeat.as_ref().is_some_and(|r| r.code == code || (modifier == Some(false) && matches!(r.what, Repeats::Typed(_)))) {
                data.key_repeat_stop();
            }
            match fate {
                KeyFate::Vt => FilterResult::Intercept((sym - keysyms::KEY_XF86Switch_VT_1 + 1) as i32),
                KeyFate::System(key) => {
                    if data.system_key(key, false) {
                        data.key_repeat_start(code, Repeats::System(key));
                    } else {
                        // No feed took it: no repeat of a press nobody saw.
                        data.key_repeat_stop();
                    }
                    FilterResult::Intercept(0)
                }
                KeyFate::Launcher | KeyFate::Dropped | KeyFate::Locked | KeyFate::Typed | KeyFate::Moves => FilterResult::Intercept(0),
                KeyFate::Forwarded => {
                    if modifier == Some(false)
                        && let Some(c) = &keyed
                    {
                        data.copy_again(c);
                    }
                    // Before the key goes: what it is to be read with.
                    if modifier == Some(false)
                        && let Some(client) = focus.as_ref().and_then(|f| f.client())
                    {
                        data.translate_key(&client, code, crate::layout::letter_of(&keysym), *held);
                    }
                    FilterResult::Forward
                }
            }
        });
        // A key that the desktop keeps for itself leads out of the app, and gives the pointer
        // back first. (The volume's and its like, and what is typed through a method, do not.)
        if pressed && matches!(self.key_fates.get(&code), Some(KeyFate::Vt | KeyFate::Launcher | KeyFate::Dropped | KeyFate::Locked | KeyFate::Moves)) {
            self.hold_leaves();
        }
        if let Some((sym, modifiers)) = heard {
            self.reader.says(code.raw(), pressed, sym, modifiers, is_readers);
        }
        if hushes {
            self.voice_hush();
        }
        if switches_reader {
            self.reader_switch_toggle();
            // (The keys alone: reader_kept.rs.)
            self.reader_kept_tells(self.reader_switch.wish());
        }
        // (Before its window is pinged for the press: one ping serves both.)
        if pressed && kept.is_none() && modifier == Some(false) && field.is_some() {
            self.typing_app_reads();
        }
        // A key that went to the focused client, and only such a key, pings
        // its window and is remembered for its client: a kept key gives no
        // client a serial of input to present, nor a ping to time.
        if pressed && kept.is_none() {
            self.key_went(code, serial, focus.as_ref());
        } else if !pressed
            && kept.is_none()
            && let Some(press) = self.key_presses.remove(&code)
        {
            if self.key_releases.len() >= 16 {
                self.key_releases.pop_front();
            }
            self.key_releases.push_back((serial, press));
        }
        // A key that is not a modifier is the person's last press, sent to
        // the focused client or to none (a VT switch, the launcher's key); a
        // system key is none (the volume says nothing of where the person is),
        // nor is a key dropped while an app opens: it went nowhere. Nor is
        // any key under the lock, also one that goes to another terminal.
        // A modifier or a release names the press before it.
        let to = keyed.filter(|_| kept.is_none() && modifier.is_some());
        // The first press of a choice of app or window is the person's, as the launcher's key is.
        let is_switch = self.switching().is_none() && matches!(switch, Some(crate::switcher::Act::Tab(..) | crate::switcher::Act::Window(..)));
        if pressed && modifier == Some(false) && !is_locked && (kept != Some(0) || launcher.is_some() || is_switch || asked.is_some()) {
            let now = std::time::Instant::now();
            self.activation.presses.pressed(now, crate::launched::step_now(), stroke);
            if let Some(c) = to {
                self.activation.presses.sent(c.clone(), serial.into());
                self.activation.presses.went_down(c, number, now);
                if let Some(focus) = kb.current_focus() {
                    self.question_pressed(&focus);
                    self.memory_pressed(&focus);
                }
            }
            self.question_press_look();
            if launcher.is_none() {
                self.opening_over("another press");
                self.launcher_forget();
            }
        } else if let Some(c) = to {
            self.activation.presses.followed(&c, serial.into());
        }
        // The library tells of the modifiers with a key only, and this one is
        // kept: one pressed under the lock and let go after it (lock.rs).
        if !pressed && kept.is_some() && modifier == Some(true) {
            kb.advertise_modifier_state(self);
        }
        let caps = kb.modifier_state().caps_lock;
        self.feed_caps_lock(caps);
        match dropped {
            Some(true) => self.opening_over("Escape"),
            Some(false) => self.opening_typed(),
            None => {}
        }
        if ends_drag {
            self.drag_escape();
        }
        if leaves_dock {
            self.dock_keys_leave();
        }
        if goes_back {
            self.way_back();
        }
        if is_asked {
            self.asking_typed(typed);
        } else {
            self.lock_typed(typed);
        }
        // Last: they may move the keyboard, which the next key then follows.
        if let Some(view) = launcher {
            self.switcher_cancel();
            self.launcher_key(view, time);
        }
        if let Some(act) = switch {
            self.switcher_act(act, number);
        }
        match moves {
            Some(crate::dock_move::Act::Step(by)) => {
                self.dock_move_step(by);
                self.key_repeat_start(code, Repeats::Moves(by));
            }
            Some(crate::dock_move::Act::PutDown) => self.dock_move_ends(),
            Some(crate::dock_move::Act::PutBack) => self.dock_move_back(),
            Some(crate::dock_move::Act::Nothing) | None => {}
        }
        if let Some(is_held) = turns {
            self.typing_switches(is_held);
        }
        let held = kb.modifier_state();
        self.switcher_modifiers(&held);
        self.typing.is_choosing &= held.ctrl;
        self.typing.has_lit = held.ctrl && (self.typing.has_lit || self.unused.only_lights || is_waking);
        // (A window held by a dialog is not closed, as by its button.)
        if let Some(w) = closes
            && self.holder(&w).is_none()
        {
            self.close_asked(&w);
        }
        if let Some(w) = minimizes {
            self.minimize(&w);
        }
        if let Some((w, others)) = hides {
            self.hide_app(&w, others);
        }
        if let Some(goes) = waiting {
            self.waiting_key(goes);
        }
        if let Some(way) = desktop {
            self.switcher_cancel();
            self.step_desktop(self.pointer_screen(), way);
        }
        // Where nothing could open it again it is not locked, and the log says so. The key leads to
        // the desktop all the same: a picture of a locked screen, which an app can draw over the
        // whole screen, never stands after it.
        if is_lock && self.lock_order("the key").is_err() {
            self.take_out();
        }
        if let (Some(field), Some(key)) = (field, asked) {
            // (Its repeat first: where the method can't be asked, what waited is done inside the second call,
            // and this key's release may be in it.)
            self.key_repeat_start(code, Repeats::Typed(key));
            self.typing_key(field, key);
        }
        // Last of all: the library has told of the modifiers by now.
        self.translate_sync();
        kept
    }

    /// A key's press went to the focused client.
    fn key_went(&mut self, code: smithay::input::keyboard::Keycode, serial: Serial, focus: Option<&WlSurface>) {
        // An app may read a scroll otherwise with it held (a zoom).
        self.glide_end();
        if let Some(w) = focus.and_then(|f| self.window_of(f)) {
            self.ping_window(&w);
        }
        self.note_input(serial, focus);
        self.key_presses.insert(code, serial);
    }

    /// Done once the loop has done what is in hand, also where it is asked for after the loop's turn (main.rs):
    /// an idle callback alone would wait there for the next event.
    pub fn soon(&self, what: impl FnOnce(&mut Self) + 'static) {
        self.handle.insert_idle(what);
        self.loop_signal.wakeup();
    }

    /// A key that is held and was kept for a typing method goes to the focused client after all, as a
    /// key, and so will its release.
    pub fn key_goes_on(&mut self, key: crate::typing::Key) {
        self.keyboard_follow();
        let kb = self.seat.get_keyboard().unwrap();
        let focus = kb.current_focus();
        let client = focus.as_ref().and_then(|f| f.client()).map(|c| c.id());
        if let Some(c) = &client {
            self.copy_again(c);
        }
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        self.key_fates.insert(key.code, KeyFate::Forwarded);
        // The app repeats it.
        if self.key_repeat.as_ref().is_some_and(|r| r.code == key.code) {
            self.key_repeat_stop();
        }
        kb.input_forward(self, key.code, smithay::backend::input::KeyState::Pressed, serial, key.time, false);
        self.typing_app_reads();
        self.key_went(key.code, serial, focus.as_ref());
        if let Some(c) = client {
            self.activation.presses.sent(c.clone(), serial.into());
            self.activation.presses.went_down(c, key.code.raw().saturating_sub(8), std::time::Instant::now());
        }
    }

    /// The release of `code`: whether its press was kept (a VT key, a system
    /// key, the launcher's, one dropped while an app opens, the Escape that
    /// ended a drag, any while the screen was locked), so that the release is not forwarded either; a
    /// system key's repeat ends with it. One decision for the ordinary release
    /// and for the releases made when the session pauses (udev.rs). A key held
    /// as the screen was locked counts as one pressed under the lock
    /// (`Comp::held_ends`).
    pub fn release_is_kept(&mut self, code: smithay::input::keyboard::Keycode) -> bool {
        let repeating = self.key_repeat.as_ref().map(|r| r.code);
        let (kept, stop) = release_decision(&mut self.key_fates, repeating, code);
        if stop {
            self.key_repeat_stop();
        }
        kept
    }

    /// Whether the system keys are kept from clients now: a piece that takes
    /// them runs with its feed open, or is between two starts (its first
    /// included). One left stopped, or running with its feed closed, gives
    /// them back to the focused client.
    pub fn system_keys_kept(&mut self) -> bool {
        // One piece has the keys (pieces.rs).
        let Some(i) = self.shell.iter().position(|p| p.keys) else { return false };
        let p = &self.shell[i];
        !p.stopped && (!p.is_running() || self.feed_is_open(i))
    }

    /// A system key that the compositor kept: for the volume here (volume.rs), or told to the piece
    /// that has the keys (feed.rs). True when somebody took it.
    fn system_key(&mut self, key: crate::feed::SystemKey, repeat: bool) -> bool {
        if self.volume_takes(key) {
            self.volume_key(key);
            return true;
        }
        self.feed_key(key, repeat)
    }

    /// A system key was pressed and told: if it is a level, it steps again
    /// after the keyboard's delay, then at its rate, while it is held; a press
    /// of another system key ends the repeat of the one before. It also ends
    /// when the feed that was told goes, when a keyboard is unplugged, and
    /// after `repeat_limit` (10 s: a level's whole range is about 4 s of
    /// repeats), in one line of the log: a release that never comes (a sleep
    /// with no pause of the session) cannot make it repeat for ever.
    /// So does a key that is held for a typing method.
    fn key_repeat_start(&mut self, code: smithay::input::keyboard::Keycode, what: Repeats) {
        use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
        self.key_repeat_stop();
        if matches!(&what, Repeats::System(key) if !key.repeats()) {
            return;
        }
        let delay = std::time::Duration::from_millis(REPEAT_DELAY_MS as u64);
        let every = std::time::Duration::from_millis(1000 / REPEAT_RATE as u64);
        let since = std::time::Instant::now();
        let t = self.handle.insert_source(Timer::from_duration(delay), move |_, _, state: &mut Comp| {
            // Ours still (the same press), or it ends.
            if !state.key_repeat.as_ref().is_some_and(|r| r.code == code && r.since == since)
                || !matches!(state.key_fates.get(&code), Some(KeyFate::System(_) | KeyFate::Typed | KeyFate::Moves))
            {
                return TimeoutAction::Drop;
            }
            // Taken while it runs: what it calls may end it, and this source
            // is not removed from inside its own callback.
            let r = state.key_repeat.take();
            if since.elapsed() > state.repeat_limit {
                tracing::warn!("a key held for more than {} s: its repeat ends (its release did not come)", state.repeat_limit.as_secs_f32());
                return TimeoutAction::Drop;
            }
            let goes_on = match what {
                Repeats::System(key) => state.system_key(key, true),
                Repeats::Typed(key) => state.typing_repeats(key),
                Repeats::Moves(by) => state.dock_move_step(by),
            };
            if !goes_on {
                return TimeoutAction::Drop;
            }
            state.key_repeat = r;
            TimeoutAction::ToDuration(every)
        });
        match t {
            Ok(token) => self.key_repeat = Some(KeyRepeat { code, what, token, since }),
            Err(e) => tracing::warn!("a held key cannot repeat: {e}"),
        }
    }

    /// The held system key's repeat ends (its release, another system key,
    /// its feed gone, a keyboard unplugged, the session leaving the VT).
    pub fn key_repeat_stop(&mut self) {
        if let Some(r) = self.key_repeat.take() {
            self.handle.remove(r.token);
        }
    }

    /// A button from the seat. The launcher's key waits for the last to be up
    /// (launcher.rs), and for all that its release does.
    pub fn button_input(&mut self, button: u32, state: smithay::backend::input::ButtonState, time: smithay::backend::input::InputTime) {
        if self.typing.waits(crate::typing::Waiting::Button(button, state, time)) {
            return;
        }
        self.release_comes();
        let is_down = state == smithay::backend::input::ButtonState::Pressed;
        if !is_down {
            self.activation.presses.went_up(button, std::time::Instant::now());
        }
        // A press on a dark screen only lights it (unused.rs).
        let only_lights = is_down && self.unused.only_lights;
        if is_down && !self.keys_are_taken() && self.asking_was_missed() {
            self.button_is_down(button);
            return self.press_kept(button);
        }
        if only_lights && !self.lock.is_shut() {
            self.button_is_down(button);
            return self.press_kept(button);
        }
        if self.personal_setup_in_front() {
            return self.personal_setup_button(button, state, time);
        }
        // Locked: known to be held, and nobody's but the locked screen's
        // (lock_program.rs). The release of one pressed before is nobody's either
        // (lock.rs), and one pressed now is let go after the lock without a word
        // to anybody. The same while a question for an administrator stands.
        if self.input_is_taken() {
            let is_shut = self.lock.is_shut();
            let is_its = self.buttons_down.contains(&button) && !self.kept_presses.contains(&button);
            self.buttons_down.retain(|b| *b != button);
            self.kept_presses.retain(|b| *b != button);
            if is_down {
                self.button_is_down(button);
                if is_shut && !only_lights {
                    self.between_wakes();
                }
                if only_lights || !self.lock_program_press(button, time) {
                    self.press_kept(button);
                    if is_shut && !only_lights {
                        self.between_press();
                    }
                }
            } else if is_its {
                self.lock_program_release(button, time);
            }
            return;
        }
        if is_down && self.opening_doubles(button) {
            self.button_is_down(button);
            return self.press_kept(button);
        }
        // It reaches an app or the desktop: a pause in the keys is over (administrator.rs).
        if is_down {
            self.asking_pointed();
        }
        // Up, or down again: it no longer keeps the pointer for a menu. Taken
        // out here, whatever way `button_does` returns.
        let was_held = self.held_press_lets_go(button);
        let before = self.last_press.as_ref().map(|p| p.serial);
        self.button_does(button, state, time);
        if was_held {
            self.refresh_pointer_focus();
        }
        if is_down {
            self.opening_clicked(button);
        }
        // After it, by what the person saw under the pointer.
        // (`last_press` is still an older one if this one went to nobody.)
        let press = self.last_press.as_ref().filter(|p| is_down && Some(p.serial) != before).map(|p| (p.serial, tree_root(&p.surface)));
        if is_down {
            // The window it was delivered to, and not to a menu of it: it may hold the pointer now.
            let pressed = press.as_ref().zip(self.last_press.as_ref()).filter(|(_, p)| !self.in_popup(&p.surface));
            self.hold_pressed(pressed.and_then(|(_, p)| self.window_of(&p.surface)));
        }
        self.opening_button(is_down, self.activating.as_ref().is_some_and(|a| a.button == button), press);
        if state == smithay::backend::input::ButtonState::Released && self.buttons_down.is_empty() {
            self.launcher_released();
        }
    }

    /// The held press, while a button of it is down.
    fn held_down(&self) -> Option<&HeldPress> {
        self.held_press.as_ref().filter(|h| h.buttons.iter().any(|b| self.buttons_down.contains(b)))
    }

    /// `button` taken out of the held press; true if it was one of it.
    fn held_press_lets_go(&mut self, button: u32) -> bool {
        let Some(h) = self.held_press.as_mut() else { return false };
        let Some(i) = h.buttons.iter().position(|b| *b == button) else { return false };
        h.buttons.remove(i);
        if h.buttons.is_empty() {
            self.held_press = None;
        }
        true
    }

    fn button_is_down(&mut self, button: u32) {
        if !self.buttons_down.contains(&button) && self.buttons_down.len() < 32 {
            self.buttons_down.push(button);
        }
    }

    /// A press focuses the window of the surface hit (a click on a layer
    /// surface above a window leaves the window).
    fn button_does(&mut self, button: u32, state: smithay::backend::input::ButtonState, time: smithay::backend::input::InputTime) {
        let pointer = self.seat.get_pointer().unwrap();
        let pos = pointer.current_location();
        // Another button held when this one is pressed (none of the shape's
        // own handling starts then).
        let others_held = self.buttons_down.iter().any(|b| *b != button);
        let mut is_on_words = false;
        if state == smithay::backend::input::ButtonState::Pressed {
            self.glide_end();
            // (A press on the words to choose from goes on with the word, and with what it is typed in.)
            is_on_words = self.word_list_press(pos);
            if !is_on_words {
                self.typing_breaks_off();
            }
            // (Before anything is looked for under it.)
            self.rows_rest();
            self.button_is_down(button);
            // A new press decides its own release (`press_kept`).
            self.kept_presses.retain(|b| *b != button);
            self.menu_presses.retain(|b| *b != button);
            // The person's last press from here on, sent to no client until
            // it is (below): wherever this function returns before that, no
            // client has it and the tokens made before it are over.
            self.activation.presses.pressed(std::time::Instant::now(), crate::launched::step_now(), Stroke::Command);
            self.question_press_look();
            self.launcher_forget();
            let under = self.surface_under(pos).map(|(s, _)| s);
            self.dock_keys_press(under.as_ref());
            // (Before a menu of the bar's is ended by it.)
            self.bar_pressed(pos);
        } else {
            self.buttons_down.retain(|b| *b != button);
            self.pointer_recheck |= self.hiding.hides();
        }
        if state == smithay::backend::input::ButtonState::Released && self.frame_release(button, pos) {
            return;
        }
        // A release whose press went to no client goes to none either
        // (Astra 14).
        if state == smithay::backend::input::ButtonState::Released
            && let Some(i) = self.kept_presses.iter().position(|b| *b == button)
        {
            self.kept_presses.remove(i);
            return;
        }
        // A window that is moved from the dock is put down by a press, which does nothing else
        // (dock_move.rs).
        if state == smithay::backend::input::ButtonState::Pressed && self.dock_move.is_some() {
            self.dock_move_ends();
            self.press_kept(button);
            return;
        }
        // While an app is chosen a press ends the choice, and goes on as any press (one held
        // from before goes on too, with what it drags); but for one on the row of apps, which is
        // its own, and one beside it, which does nothing else (switcher_row.rs).
        if state == smithay::backend::input::ButtonState::Pressed && self.switching().is_some() && self.switcher_row_press(pos) {
            self.press_kept(button);
            return;
        }
        // A press outside the open launcher closes it and does nothing else
        // (launcher.rs).
        if state == smithay::backend::input::ButtonState::Pressed && !is_on_words && self.launcher_press_outside(pos) {
            self.press_kept(button);
            return;
        }
        // With the desktop's edge in, a press on the desktop gives it back and
        // does nothing else, and one beside it that is on nothing does nothing
        // (edge.rs).
        if state == smithay::backend::input::ButtonState::Pressed && !is_on_words && self.edge_press(pos) {
            self.press_kept(button);
            return;
        }
        // The modifier press is the person's way out (mode.rs, `take_out`),
        // first, whatever grab a client holds and whatever is under the
        // pointer; then it moves the window under the pointer (a popup's:
        // its toplevel's), or resizes it from its edges if it was `Normal`.
        // A maximized one comes out under the pointer and is moved. The
        // press goes to no client.
        if state == smithay::backend::input::ButtonState::Pressed
            && self.seat.get_keyboard().is_some_and(|k| window_modifiers(&k.modifier_state()))
        {
            let under = self.window_at(pos);
            let was_normal = under.as_ref().is_some_and(|w| crate::mode::mode_of(w) == crate::mode::Mode::Normal);
            self.take_out();
            if let Some(w) = under
                && self.space.element_location(&w).is_some()
            {
                if crate::mode::mode_of(&w) != crate::mode::Mode::Normal {
                    self.mode_take_out(&w, pos);
                }
                self.press_on(&w);
                if was_normal {
                    self.window_drag(&w, button, time);
                } else {
                    self.window_grab(&w, button, time, 0);
                }
            }
            self.press_kept(button);
            return;
        }
        // A press outside a menu chain, on nothing or on another client's
        // surface, dismisses the chain and is consumed (D63): no client gets
        // it or its release, and the keyboard goes back to the menus' window,
        // which stays the active one. Smithay's popup pointer grab would hand
        // the same press to the surface under the pointer once it has
        // dismissed the chain (T583; docs/upstream.md).
        if state == smithay::backend::input::ButtonState::Pressed && self.menu_press_outside(pos) {
            self.press_kept(button);
            return;
        }
        // A second button, with one still down in a window that a dialog holds
        // since, or whose app is paused since: only what was begun before is that window's to end.
        if state == smithay::backend::input::ButtonState::Pressed
            && pointer.is_grabbed()
            && let Some(w) = pointer.current_focus().and_then(|f| self.window_of(&f)).filter(|w| self.holder(w).is_some() || client_id(w).is_some_and(|id| self.client_paused(&id)))
        {
            self.press_on(&w);
            self.press_kept(button);
            return;
        }
        let mut first_click = None;
        // With a press still held for a menu that has gone, a second button's
        // press goes to that press's surface, as with any held button: so it
        // focuses and activates nothing under the pointer.
        if state == smithay::backend::input::ButtonState::Pressed && !pointer.is_grabbed() && self.held_down().is_none() {
            if self.surface_under(pos).is_none()
                && let crate::decorations::WinHit::Frame(w, part) = self.window_hit(pos)
                // With another button held, only a server frame's own parts
                // take a press; a stuck window's content takes none, framed
                // by the server or not (S8).
                && (!others_held || (part != crate::decorations::Part::Stuck && w.toplevel().is_some_and(crate::decorations::decorated)))
            {
                self.frame_press(&w, part, button, time);
                self.press_kept(button);
                return;
            }
            if let Some((s, _)) = self.surface_under(pos) {
                if let Some(w) = self.window_of(&s) {
                    self.ping_window(&w);
                    // The window's drag region (shape.rs): the compositor
                    // moves it, as a press on a bar does; the client sees none.
                    // The primary button alone, with no other held, and
                    // never under a popup (the surface hit is the toplevel's).
                    // It raises and activates at the press, as a bar does.
                    if button == 0x110
                        && !others_held
                        && !self.in_popup(&s)
                        && self.in_drag_region(&w, pos - self.space.rest_points(&w))
                    {
                        self.focus_window(&w);
                        self.frame_press(&w, crate::decorations::Part::Bar, button, time);
                        self.press_kept(button);
                        return;
                    }
                    // The first click (D213): a press on an inactive window
                    // goes to its app first, so that the app reads its
                    // window as inactive at the press; the window comes
                    // forward afterwards (`activating`). While a layer
                    // holds the keyboard, as before.
                    if self.window_active(&w) || self.exclusive_layer().is_some() {
                        self.focus_window(&w);
                    } else {
                        first_click = Some(w);
                    }
                } else if let Some(root) = self.layer_root(&s) {
                    if self.layer_takes_keyboard(&root) {
                        if self.exclusive_layer().is_none_or(|e| e == root) {
                            self.focus_layer(&root);
                        }
                    } else if self.layer_of(&root) == Some(Layer::Background) {
                        // The background piece is the desktop; a bar or a
                        // strip that never takes the keyboard leaves the
                        // focus where it is, as the Mac's menu bar does.
                        self.desktop_press();
                    }
                }
            } else if matches!(self.window_hit(pos), crate::decorations::WinHit::Nothing) {
                // Nothing under the press: the desktop.
                self.desktop_press();
            }
        }
        let pressed = state == smithay::backend::input::ButtonState::Pressed;
        if !pressed
            && let Some(w) = self.activating.as_ref().filter(|a| a.button == button).map(|a| a.window.clone())
            && self.is_told_of_copy_first(&w)
        {
            self.activating = None;
            return self.release_waits(w, button, time);
        }
        let grabbed = pointer.is_grabbed();
        // A press with no grab goes to what is under the pointer now, not to
        // a focus the scene left stale.
        if pressed && !grabbed {
            self.pointer_recheck = true;
            self.pointer_follow();
        }
        // What the compositor itself finds under the press: the one surface
        // on which a press may count as the person's press in a window
        // (mode.rs), and only if the press is delivered to it.
        let hit = if pressed && !grabbed { self.surface_under(pos).map(|(s, _)| s) } else { None };
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        let target = pointer.current_focus().map(|f| f.0);
        if pressed {
            self.note_input(serial, target.as_ref());
            if let Some(c) = target.as_ref().and_then(|t| t.client()) {
                self.copy_again(&c.id());
            }
            if target.as_ref().is_some_and(|s| self.in_popup(s)) && self.menu_presses.len() < 32 {
                self.menu_presses.push(button);
            }
        }
        pointer.button(self, &smithay::input::pointer::ButtonEvent { button, state, serial, time });
        pointer.frame(self);
        if pressed {
            self.last_press = target.clone().map(|surface| LastPress { serial, button, surface });
        } else {
            self.menu_takes_pointer_back();
        }
        // Whom a press went to is read after it, as every grab sends it to
        // the focus it has or leaves: none during a move, a resize or a drag,
        // another client's when it ended a menu's grab. A release went to the
        // focus before it, which it may have ended.
        if pressed {
            if let Some(t) = pointer.current_focus()
                && let Some(c) = t.client()
            {
                self.activation.presses.sent(c.id(), serial.into());
                self.activation.presses.went_down(c.id(), button, std::time::Instant::now());
                self.question_pressed(&t.0);
                self.memory_pressed(&t.0);
            }
        } else if let Some(c) = target.as_ref().and_then(|t| t.client()) {
            self.activation.presses.followed(&c.id(), serial.into());
        }
        if let Some(s) = hit.as_ref()
            && target.as_ref() == Some(s)
        {
            self.mode_press_delivered(s, pos);
        }
        if let Some(w) = first_click {
            // Delivered to the window's own surface: it waits for the
            // release. Gone elsewhere (the focus moved under the press):
            // forward now, as before.
            if target.as_ref().and_then(|t| self.window_of(t)).as_ref() == Some(&w) {
                self.activating = Some(Activating { window: w, button, serial, popups: Vec::new() });
            } else {
                self.focus_window(&w);
            }
        } else if !pressed && self.activating.as_ref().is_some_and(|a| a.button == button) {
            let a = self.activating.take().unwrap();
            if self.space.element_location(&a.window).is_some() {
                self.focus_window(&a.window);
            }
        }
    }

    /// A press on the desktop (T560): the windows lose the keyboard and are
    /// shown inactive, as a click on the desktop makes the active window
    /// inactive on the Mac; nothing is raised and their order is kept. Then
    /// nothing has the keyboard until a window is pressed (the first click,
    /// D213) or maps. Not while a layer surface holds the keyboard
    /// exclusively; a layer surface that has it without holding it loses it
    /// too, and no window gets it back when that layer goes.
    fn desktop_press(&mut self) {
        if self.exclusive_layer().is_some() {
            return;
        }
        self.opening_ends();
        self.windows_inactive();
    }

    /// The keyboard to nobody, and every window shown inactive.
    pub fn windows_inactive(&mut self) {
        self.keyboard_to_nobody();
        self.none_active();
    }

    /// Every window shown inactive, whoever has the keyboard.
    pub fn none_active(&mut self) {
        let windows: Vec<Window> = self.windows().cloned().collect();
        for w in &windows {
            w.set_activated(false);
            if let Some(tl) = w.toplevel() {
                crate::mode::configure(tl, true);
            }
        }
        self.schedule_redraw();
    }

    /// A layer surface's layer (`root`: its own surface).
    pub fn layer_of(&self, root: &WlSurface) -> Option<Layer> {
        layer_map_for_output(&self.screens[self.surface_screen(root)].output).layer_for_surface(root, WindowSurfaceType::TOPLEVEL).map(|l| l.layer())
    }

    /// Whether the keyboard is on `w` (its toplevel or one of its popups).
    fn window_active(&self, w: &Window) -> bool {
        let kb = self.seat.get_keyboard().unwrap();
        kb.current_focus().and_then(|f| self.window_of(&f)).as_ref() == Some(w)
    }

    /// The app answered its window's first click (serial `serial`) with a
    /// popup grab, a move or a resize: the window comes forward now.
    fn activate_for(&mut self, serial: Serial) {
        if self.activating.as_ref().is_some_and(|a| a.serial == serial) {
            self.activate_waiting();
        }
    }

    /// The window that waits for its first click's release comes forward.
    fn activate_waiting(&mut self) {
        if let Some(a) = self.activating.take()
            && self.space.element_location(&a.window).is_some()
        {
            self.focus_window(&a.window);
        }
    }

    /// A popup asked for while a first click is held, by the window pressed on: a menu
    /// without a grab (a browser's) is known by this alone. Its submenu has the same window.
    fn popup_asked(&mut self, popup: &PopupSurface) {
        let Some(a) = self.activating.as_mut() else { return };
        let Ok(root) = find_popup_root_surface(&PopupKind::Xdg(popup.clone())) else { return };
        if a.window.toplevel().is_some_and(|t| t.wl_surface() == &root) && a.popups.len() < 8 {
            a.popups.push(popup.wl_surface().clone());
        }
    }

    /// Such a popup's first picture, the button still down, is the app's answer to the press.
    fn popup_answers(&mut self, surface: &WlSurface) {
        if self.activating.as_ref().is_some_and(|a| a.popups.contains(surface)) && has_buffer(surface) {
            self.activate_waiting();
        }
    }

    /// `wl_data_device.start_drag`, before the library has it: false if it is not to see it.
    ///
    /// The library starts a drag only for the serial of the pointer's (or a finger's) grab,
    /// and while a menu is open that grab is the menu's, begun by an earlier press. So for a
    /// press sent since, still down, on the surface the drag names, a grab of that press is
    /// put in the menu's place, which the drag's then replaces. The menu keeps the
    /// keyboard, and gets the pointer back after the drag (`menu_takes_pointer_back`).
    /// Any other request that no grab answers is told so: its source is cancelled.
    fn drag_asked(&mut self, source: Option<&WlDataSource>, origin: &WlSurface, serial: Serial) -> bool {
        use smithay::desktop::{PopupKeyboardGrab, PopupPointerGrab};
        self.release_comes();
        let pointer = self.seat.get_pointer().unwrap();
        let grab_serial = pointer.with_grab(|s, g| g.is::<PopupPointerGrab<Comp>>().then_some(s)).flatten();
        let menu = self.client_grab.as_ref().filter(|g| grab_serial == Some(g.serial)).and_then(|g| Some((g.serial, g.popup.clone()?)));
        let allowed = match &menu {
            // And the press was sent to the app that asks.
            None => {
                (pointer.has_grab(serial) || self.seat.get_touch().is_some_and(|t| t.has_grab(serial)))
                    && !self.recent_input.iter().any(|(s, c)| *s == serial && origin.client().is_none_or(|o| o.id() != *c))
            }
            Some((menu_serial, _)) => self.last_press.as_ref().is_some_and(|p| {
                p.serial == serial
                    && self.buttons_down.contains(&p.button)
                    && p.surface.alive()
                    && p.surface.client().map(|c| c.id()) == origin.client().map(|c| c.id())
                    // The press that opened the menu: whatever the library took before.
                    && (serial == *menu_serial || tree_root(&p.surface) == tree_root(origin))
            }),
        };
        if !allowed {
            tracing::debug!("drag refused: no press that is still down answers it");
            if let Some(s) = source {
                s.cancelled();
            }
            return false;
        }
        let (Some((menu_serial, grab)), Some(button)) = (menu, self.last_press.as_ref().map(|p| p.button)) else { return true };
        // (The keyboard's grab under a serial no grab has while the pointer's is replaced:
        // else the library takes the keyboard from the menu; `grab` has why.)
        let keyboard = self.seat.get_keyboard().unwrap();
        let holds_keyboard = keyboard.with_grab(|s, g| s == menu_serial && g.is::<PopupKeyboardGrab<Comp>>()).unwrap_or(false);
        if holds_keyboard {
            keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), smithay::utils::SERIAL_COUNTER.next_serial());
        }
        // No surface in its start: the library drops a grab whose surface has gone, and the
        // app may close its menu as the drag begins.
        let start = smithay::input::pointer::GrabStartData { focus: None, button, location: pointer.current_location() };
        pointer.set_grab(self, grabs::SpentGrab(start), serial, Focus::Keep);
        if holds_keyboard {
            keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), menu_serial);
        }
        if let Some(g) = self.client_grab.as_mut() {
            g.drag = Some(serial);
        }
        true
    }

    /// The drag from inside a menu is over, however it ended: the menu, if it is still
    /// there, holds the pointer again, so that a press outside closes it.
    pub fn menu_takes_pointer_back(&mut self) {
        use smithay::desktop::PopupPointerGrab;
        if self.drag.is_some() {
            return;
        }
        let pointer = self.seat.get_pointer().unwrap();
        if pointer.is_grabbed() {
            return;
        }
        let Some(g) = self.client_grab.as_mut().filter(|g| g.drag.is_some()) else { return };
        g.drag = None;
        let Some((serial, grab)) = g.popup.clone().map(|p| (g.serial, p)) else { return };
        self.popups.cleanup();
        if !grab.has_ended() {
            pointer.set_grab(self, PopupPointerGrab::new(&grab), serial, Focus::Keep);
            self.pointer_recheck = true;
        }
    }

    /// A press went to no client: unless a grab of ours started with it (its
    /// release ends that grab) or a frame button holds it (`frame_release`),
    /// its release is kept from clients too.
    pub(crate) fn press_kept(&mut self, button: u32) {
        let pointer = self.seat.get_pointer().unwrap();
        let grab_of_it = pointer.is_grabbed() && pointer.grab_start_data().is_some_and(|d| d.button == button);
        let framed = self.bar_held.is_some_and(|h| h.button == button);
        if !grab_of_it && !framed && !self.kept_presses.contains(&button) && self.kept_presses.len() < 32 {
            self.kept_presses.push(button);
        }
    }

    /// A move or resize of `w` is over now: its mode changes, it unmaps or
    /// it goes (ruling 3). The grab, if one of ours holds it, ends (a
    /// resize's own end writes its last size only on a mapped window in
    /// `Normal`), and no later commit is placed by the resize. Never from
    /// inside a grab: the pointer's grab is locked there.
    pub fn end_move_resize(&mut self, w: &Window) {
        if self.grab_window.as_ref() == Some(w) {
            let pointer = self.seat.get_pointer().unwrap();
            pointer.unset_grab(self, smithay::utils::SERIAL_COUNTER.next_serial(), smithay::backend::input::InputTime::now());
            self.grab_window = None;
        }
        if let Some(tl) = w.toplevel() {
            grabs::resize_forget(tl.wl_surface());
        }
    }

    /// The window the person sees at `pos`: one of its surfaces or popups,
    /// its frame, or its backdrop (a layer surface above it hides it).
    pub fn window_at(&self, pos: Point<f64, Logical>) -> Option<Window> {
        match self.surface_under(pos) {
            Some((s, _)) => self.window_of(&s),
            None => match self.window_hit(pos) {
                crate::decorations::WinHit::Frame(w, _) => Some(w),
                _ => None,
            },
        }
    }

    /// The pointer's focus again after what is under a still pointer
    /// changed (`pointer_recheck`, `pointer_moved`): from the loop's pass
    /// and before a press, never while a grab holds the pointer (the flags
    /// wait for it to end), never from inside a grab.
    pub fn pointer_follow(&mut self) {
        // (A locked pointer keeps its focus, and what changed under it waits.)
        if self.hold.is_locked() || !self.pointer_recheck && !self.pointer_moved {
            return;
        }
        self.hiding_rule();
        let pointer = self.seat.get_pointer().unwrap();
        if pointer.is_grabbed() {
            return;
        }
        let moved = std::mem::take(&mut self.pointer_moved);
        self.pointer_recheck = false;
        if moved || self.surface_under(pointer.current_location()).map(|(s, _)| s) != pointer.current_focus().map(|f| f.0) {
            self.refresh_pointer_focus();
        }
    }

    /// The pointer moved to `pos`.
    pub fn pointer_to(&mut self, pos: Point<f64, Logical>, time: smithay::backend::input::InputTime) {
        // (A locked pointer stays, a confined one stops at its region: pointer_hold.rs.)
        let Some(pos) = self.hold_constrains(pos) else { return };
        if self.typing.waits(crate::typing::Waiting::Pointer(pos, time)) {
            return;
        }
        let under = self.surface_under(pos);
        self.glide_over(under.as_ref().map(|u| &u.0));
        let pointer = self.seat.get_pointer().unwrap();
        let was = self.screen_at(pointer.current_location());
        self.pointer_motion(&pointer, pos, under, time);
        self.hiding_pointer(pos);
        self.bar_pointer(pos);
        // The pointer is drawn by us: it moved, so the screen it left and the one it is on
        // changed. It is not drawn over the cover (render.rs), but over what a program draws there, or
        // where the cover has a sign to press.
        if !self.lock.is_shut() || self.lock_program.is_seen() || self.between_has_pointer() {
            self.schedule_redraw_on(was.bit() | self.screen_at(pos).bit());
        }
    }

    /// Remember the serial of a key or button press and its client: what a
    /// popup grab may be asked with, and a drag. Never a release: a popup
    /// grab takes a key's release only as its press (`pressed_as`), so that
    /// letting go of the keys of the way out, which forgets the presses
    /// (`take_out`), hands the client nothing.
    pub fn note_input(&mut self, serial: Serial, surface: Option<&WlSurface>) {
        if let Some(c) = surface.and_then(|s| s.client()) {
            if self.recent_input.len() >= 16 {
                self.recent_input.pop_front();
            }
            self.recent_input.push_back((serial, c.id()));
        }
    }
}

/// Where a key's press went (T555): forwarded to the focused client, kept as
/// a VT switch, as a system key for the shell or as the launcher's, dropped while an app
/// opens (opening.rs), or the lock's: the key that locks, and any while it is
/// locked (lock.rs). Written at every press of the code, over what was there, and taken at its release, so that a
/// press and its release go the same way whatever changed between them (the
/// shell piece's state, a keyboard unplugged, a release that never came).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyFate {
    Forwarded,
    Vt,
    System(crate::feed::SystemKey),
    Launcher,
    Dropped,
    Locked,
    /// Kept for a typing method, which is asked about it (typing.rs).
    Typed,
    /// An arrow that moves a window (dock_move.rs).
    Moves,
}

/// The release of `code`, decided from where its press went (`fates`, whose
/// record of it is taken): whether it is kept too (its press was a VT key or
/// a system key), and whether the repeat of the key repeating (`repeating`)
/// ends with it. A release with no record (its press came before the
/// compositor started, or before the session's pause cleared the records)
/// goes to the client. A pure function, so that the rule the ordinary release
/// and the pause's releases share is tested alone (below).
fn release_decision(
    fates: &mut std::collections::HashMap<smithay::input::keyboard::Keycode, KeyFate>,
    repeating: Option<smithay::input::keyboard::Keycode>,
    code: smithay::input::keyboard::Keycode,
) -> (bool, bool) {
    match fates.remove(&code) {
        Some(KeyFate::Vt | KeyFate::Launcher | KeyFate::Dropped | KeyFate::Locked) => (true, false),
        Some(KeyFate::System(_) | KeyFate::Typed | KeyFate::Moves) => (true, repeating == Some(code)),
        Some(KeyFate::Forwarded) | None => (false, false),
    }
}

/// The modifiers in force as X's eight bits (Shift, Lock, Control, Mod1 to Mod5).
fn real_modifiers(xkb: &std::sync::Mutex<smithay::input::keyboard::Xkb>) -> u32 {
    use smithay::input::keyboard::xkb::STATE_MODS_EFFECTIVE;
    let xkb = xkb.lock().unwrap();
    // SAFETY: the state is not kept.
    unsafe { xkb.state() }.serialize_mods(STATE_MODS_EFFECTIVE) & 0xff
}

/// The keyboard's repeat, told to clients, and used for the system keys
/// kept for the shell (T555): the delay before a held key repeats, in
/// milliseconds, and the repeats a second.
pub const REPEAT_DELAY_MS: i32 = 600;
pub const REPEAT_RATE: i32 = 25;
/// The longest a held system key repeats, its release not come.
pub const REPEAT_LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

/// What a held key that no app was sent does again.
#[derive(Clone, Copy)]
enum Repeats {
    System(crate::feed::SystemKey),
    Typed(crate::typing::Key),
    Moves(Point<i32, Logical>),
}

/// A held key's repeat: the key, its timer, and when it was pressed
/// (which press it is).
pub struct KeyRepeat {
    pub code: smithay::input::keyboard::Keycode,
    what: Repeats,
    pub token: RegistrationToken,
    pub since: std::time::Instant,
}

/// How long a client has to answer a ping before it is "not answering"
/// (docs/window-frames.md; a default awaiting the owner).
pub const PING_DELAY: std::time::Duration = std::time::Duration::from_secs(3);
/// No more than one ping a second to a client (so to a window).
pub const PING_EVERY: std::time::Duration = std::time::Duration::from_secs(1);
/// How much later than asked for the compositor may look whether the answer
/// came, and still judge the client by it.
const OWN_LATENESS: std::time::Duration = std::time::Duration::from_millis(500);
/// Within this many points of a window's edge, a modifier drag resizes
/// from that edge (from the corner where two meet).
pub const EDGE_BAND: f64 = 8.0;

/// The keys held with a press that make the compositor move or resize the
/// window, whatever its app does: Control and Command (Ctrl and Logo in
/// xkb's terms), as macOS's own. A default awaiting the owner: the one
/// place to change.
pub fn window_modifiers(m: &smithay::input::keyboard::ModifiersState) -> bool {
    m.ctrl && m.logo
}

/// A client's ping: the xdg_wm_base it went through (its pong comes back
/// there), the one waiting for its pong, when the last was sent, and
/// whether it answers.
pub struct Ping {
    pub shell: Rc<ShellClient>,
    pub pending: Option<Serial>,
    pub last: Option<std::time::Instant>,
    /// By when, if its pong is waited for.
    pub due: Option<std::time::Instant>,
    pub answering: bool,
    /// What was typed after a key waited for its pong in vain (typing.rs), and does not wait again until it
    /// answers.
    pub is_missed: bool,
}

/// A press that a popup grab came over (`Comp::held_press`): the client, the
/// buttons it has had down since before the grab, and the surface of its that
/// they were pressed on, with that surface's place.
pub struct HeldPress {
    pub client: smithay::reexports::wayland_server::backend::ClientId,
    pub buttons: Vec<u32>,
    pub on: (WlSurface, Point<f64, Logical>),
    /// The press was on a shell piece's own surface, not on a popup: while
    /// the left button of it is down, that surface hears the pointer also
    /// over the piece's popups, and the release.
    pub is_pieces: bool,
}

impl HeldPress {
    /// Whether the pointer over `under` is told to the surface pressed on.
    fn keeps(&self, under: Option<&WlSurface>) -> bool {
        const BTN_LEFT: u32 = 0x110;
        (self.is_pieces && self.buttons.contains(&BTN_LEFT)) || !under.is_some_and(|s| s.client().is_some_and(|c| c.id() == self.client))
    }
}

/// A first click whose window waits for its release (`Comp::activating`).
pub struct Activating {
    window: Window,
    button: u32,
    serial: Serial,
    /// The popups it has asked for since the press, shown or not (`popup_answers`).
    popups: Vec<WlSurface>,
}

impl Activating {
    pub(crate) fn window_id(&self) -> u64 {
        win_id(&self.window)
    }
}

pub struct LastPress {
    pub(crate) serial: Serial,
    button: u32,
    pub(crate) surface: WlSurface,
}

/// A grab given to a client (`Comp::client_grab`).
pub struct ClientGrab {
    /// The serial of a drag begun from inside the popup grab's menu, while that drag may
    /// have the pointer (`drag_asked`).
    pub drag: Option<Serial>,
    pub client: ClientId,
    pub serial: Serial,
    /// For a popup grab, its toplevel: the keyboard goes back there when
    /// the grab is ended.
    pub popup_root: Option<WlSurface>,
    /// For a popup grab, the popups of this chain it was given to, the first first: what a
    /// finish of the menu takes, and what is under it (finished.rs).
    pub given: Vec<PopupSurface>,
    /// For a popup grab, the grab itself: what it holds once one of its
    /// popups is gone (`popup_gone`).
    pub popup: Option<smithay::desktop::PopupGrab<Comp>>,
    /// For a popup grab, the window that had the keyboard as it began
    /// (`Comp::keyboard_had`). None: nobody had it (a press on the desktop
    /// came before), and a bar's menu leaves it so (T879).
    pub had: Option<WlSurface>,
}

/// How long after its app closed a bar's menu a popup may follow it (`Comp::follows_menu`).
const MENU_FOLLOWED: Duration = Duration::from_secs(1);

/// What a bar's menu leaves as its app closes it (`Comp::menu_closes`).
pub struct MenuLeft {
    /// The bar's own surface.
    bar: WlSurface,
    /// The serials of its client's input till then.
    serials: Vec<Serial>,
    /// The person's last press then, by its number.
    press: u64,
    at: Instant,
}

/// How far in from the place area's edges a new window too big for it is
/// put and fitted (T299), in points.
pub const FIT_MARGIN: i32 = 8;

/// A configure acknowledged: if it carried the fitted size of a window's
/// first place, the pending size goes back to what it was (unless
/// something since asked another size, which stays). If the pending size
/// is no longer the fitted one, there is nothing left to restore.
fn fit_acked(w: &Window, tl: &ToplevelSurface, acked: PendingSize) {
    let Some(d) = w.user_data().get::<RefCell<WinData>>() else { return };
    let Some((fit, before)) = d.borrow().fit else { return };
    let fit = crate::app_scale::ask(tl, fit);
    let pending = tl.with_pending_state(|s| s.size);
    if pending != Some(fit) {
        d.borrow_mut().fit = None;
    } else if acked == Some(fit) {
        tl.with_pending_state(|s| s.size = before);
        let mut d = d.borrow_mut();
        (d.fit, d.drawing) = (None, acked);
    }
}

/// At a window's commit: once its client has answered the size it was given
/// (a person's resize, the size back from maximized) and has left its answer
/// for a size of its own, the configures to come ask for none. The size given
/// would else stay in each of them, and the next one, sent for another reason
/// (the window is no longer active), would undo the client's choice (T983).
/// Its answer is the size it commits once every configure is acknowledged,
/// whatever it is: a terminal's is a whole number of cells (T1067). Not
/// judged during a resize, nor before all are acknowledged: a client on its
/// way to the size it was given has not left it.
fn size_left(w: &Window) {
    let (Some(tl), Some(d)) = (w.toplevel(), w.user_data().get::<RefCell<WinData>>()) else { return };
    let mut d = d.borrow_mut();
    let (given, resizing) = tl.with_pending_state(|s| (s.size, s.states.contains(xdg_toplevel::State::Resizing)));
    let Some(given) = given.filter(|_| crate::mode::mode_of(w) == crate::mode::Mode::Normal) else {
        d.taken = None;
        return;
    };
    let now = w.geometry().size;
    if now != given && (d.fit.is_some() || resizing || crate::mode::outstanding(tl) > 0 || crate::mode::is_ack_waiting(tl)) {
        return;
    }
    if now != given && d.taken.is_some_and(|(size, answer)| size == given && answer != now) {
        d.taken = None;
        tl.with_pending_state(|s| s.size = None);
    } else {
        d.taken = Some((given, now));
    }
}

/// The connection a window's client has.
pub fn client_id(w: &Window) -> Option<ClientId> {
    w.toplevel()?.wl_surface().client().map(|c| c.id())
}

/// Of windows from back to front, the one that gets the keyboard next (`Comp::next_window`).
pub fn next_of<'a>(windows: impl DoubleEndedIterator<Item = &'a Window>) -> Option<&'a Window> {
    let is_asked = |w: &Window| w.user_data().get::<RefCell<WinData>>().is_none_or(|d| !d.borrow().unasked);
    let mut top = None;
    for w in windows.rev() {
        if is_asked(w) {
            return Some(w);
        }
        top.get_or_insert(w);
    }
    top
}

pub fn win_id(w: &Window) -> u64 {
    w.user_data().get::<RefCell<WinData>>().map(|d| d.borrow().id).unwrap_or(0)
}

/// Which edge of the output an exclusive zone is taken from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

/// A shell layer surface's exclusive zone: its namespace, the edge and
/// the strip it takes (zone and margin), and the process it is from.
#[derive(Clone, Debug)]
pub struct Zone {
    pub namespace: String,
    pub edge: Edge,
    pub amount: i32,
    pub proc_: usize,
    pub gone: Arc<AtomicBool>,
}

/// Data kept per Wayland client.
#[derive(Default)]
pub struct ClientState {
    pub compositor_state: CompositorClientState,
    /// One of the shell's processes (its index in `Comp::shell`): a
    /// connection the compositor made and handed to a process it started
    /// (shell.rs).
    pub shell: Option<usize>,
    /// Which start of it (`ShellProc::generation`).
    pub shell_run: u64,
    /// It is the piece that draws the locked screen (lock_program.rs).
    pub draws_lock: bool,
    /// It is the piece of personal setup (personal_setup.rs).
    pub draws_personal_setup: bool,
    /// The number of its socket, which is the library's and open for as long
    /// as the client is there (behind.rs, `watch_for_room`).
    pub socket: Option<std::os::fd::RawFd>,
    /// The process or the app it is of, for a connection taken from a
    /// socket (clients.rs).
    pub peer: Option<Arc<crate::clients::Peer>>,
    /// When it connected (apps.rs, `now`).
    pub came: std::time::Duration,
    /// What it draws with (toolkit.rs).
    pub toolkit: std::sync::Mutex<crate::toolkit::Known>,
    /// Text may be put in its fields (text_input.rs), as it was known when it connected.
    pub takes_text: bool,
    /// It leaves accents to the desktop, as it is offered text input (accents.rs).
    pub leaves_accents: bool,
    /// The app it is, for one from a sandbox's socket (sandbox.rs).
    pub app: Option<Arc<crate::sandbox::App>>,
    /// The app of the image that the unit it ran in when it connected is named
    /// after, for a program of the person's (awake.rs).
    pub app_by_unit: Option<String>,
    /// It runs in the unit of the desktop's portal service (globals.rs).
    pub is_portal: bool,
    /// The unit of the copy of an app that it is of, and the service manager's id of that unit's start
    /// as it connected (awake.rs, `copy_unit`).
    pub copy_unit: Option<String>,
    pub start: Option<String>,
    /// The unit that the guard may pause it with, as it was when it connected; and whether it has
    /// (paused.rs).
    pub unit: Option<String>,
    pub paused: AtomicBool,
    /// The log says that a request of its to keep the screen on is not
    /// counted (awake.rs).
    pub not_counted: AtomicBool,
    /// The log says that it has as many windows' handles as it may
    /// (foreign.rs).
    pub foreign_told: AtomicBool,
    /// Its objects that give an address of menus (app_menus.rs).
    pub menu_objects: Arc<std::sync::atomic::AtomicUsize>,
    /// The log says that many commits of its wait for unfinished pictures
    /// (ready.rs).
    pub holding_told: AtomicBool,
    /// That process, also of an app in a sandbox, for who started whom
    /// (launched.rs) and for its toolkit (toolkit.rs), and the press it may
    /// have been started for.
    pub process: Option<crate::launched::Process>,
    pub asked: Option<crate::launched::Asked>,
    /// Set when the client is disconnected, before its objects are
    /// destroyed: a layer surface destroyed then went with its process.
    pub gone: Arc<AtomicBool>,
    /// The client has bound the painter's global, once in its life
    /// (painter.rs: a second bind is a protocol error).
    pub painter_bound: AtomicBool,
    /// Requests answered with a descriptor since its socket was last found
    /// to have room (clients.rs, `after_answer`).
    pub unread: std::sync::atomic::AtomicU32,
    /// Its data devices: each is sent an offer of its own (pasted.rs).
    pub data_devices: std::sync::atomic::AtomicU32,
    /// When the log last said that it was not given what is copied (pasted.rs).
    pub copy_told: std::sync::Mutex<Option<std::time::Instant>>,
    /// A window of its has been shown (activation.rs, `open_unasked`).
    pub has_shown: AtomicBool,
    /// It has named a window of its (sessions.rs).
    pub has_named: AtomicBool,
    /// The toolkits whose text was raised when it connected, and how much
    /// smaller than it draws itself the client is shown (app_scale.rs).
    pub raised: crate::app_scale::Raised,
    pub factor: crate::app_scale::Factor,
}

impl ClientData for ClientState {
    fn initialized(&self, _client_id: ClientId) {}
    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {
        self.gone.store(true, Ordering::Relaxed);
        if let Some(peer) = &self.peer {
            peer.left.store(true, Ordering::Relaxed);
        }
    }
}

// ---------------------------------------------------------------------------
// Surfaces and buffers

impl CompositorHandler for Comp {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client.get_data::<ClientState>().unwrap().compositor_state
    }

    /// Every surface is told the output's scale from the start (scale.rs),
    /// so that its first buffer can be drawn at it.
    fn new_surface(&mut self, surface: &WlSurface) {
        self.tell_scale_one(surface);
        self.surface_counts(surface);
        add_pre_commit_hook::<Self, _>(surface, |state, _, surface| {
            state.commit_asked(surface);
            state.hold_unfinished(surface);
        });
    }

    /// A surface's parents are walked by the compositor, at most
    /// `SURFACE_PARENTS_MAX` of them. A surface gets its parent here only, and
    /// brings what is below it already, so the count is of both: whichever way
    /// a tree is put together, every walk of it relies on this.
    fn new_subsurface(&mut self, surface: &WlSurface, parent: &WlSurface) {
        let (mut above, mut at) = (1, parent.clone());
        while above <= SURFACE_PARENTS_MAX
            && let Some(parent) = get_parent(&at)
        {
            above += 1;
            at = parent;
        }
        if above <= SURFACE_PARENTS_MAX && !is_deeper(surface, SURFACE_PARENTS_MAX - above) {
            // In a finished popup's tree with no commit (finished.rs).
            self.finished_commit(parent);
            return;
        }
        // Its error is the subcompositor's, which the library does not hand us.
        let Some(client) = surface.client() else { return };
        let handle = self.dh.backend_handle();
        let mut subcompositor = None;
        let _ = handle.with_all_objects_for(client.id(), |o| {
            if o.interface().name == "wl_subcompositor" {
                subcompositor = Some(o);
            }
        });
        if let Some(o) = subcompositor {
            tracing::warn!("subsurface: protocol error bad_parent: a surface has too many parents");
            handle.post_error(o, wl_subcompositor::Error::BadParent as u32, c"a surface has too many parents".into());
        }
    }

    fn commit(&mut self, surface: &WlSurface) {
        // Where its tree was shown before this commit: what it leaves is drawn again too. (With one
        // screen there is no other to leave.)
        let shown_before = if self.screens.is_one() { 0 } else { self.screens_showing(&tree_root(surface)) };
        let screen = self.surface_screen(surface);
        crate::damage::bound(surface, &mut self.screens[screen].redrawn);
        let had_buffer = has_buffer(surface);
        // (Read before the library takes them.)
        let is_damaged = has_new_damage(surface);
        smithay::backend::renderer::utils::on_commit_buffer_handler::<Self>(surface);
        self.commit_taken(surface);
        self.question_commit(surface, has_buffer(surface));
        self.memory_commit(surface);
        self.pictures_commit(surface);
        self.cursor_commit(surface);
        self.drag_commit(surface);
        // (Sent only if it changed since the surface was last told.)
        self.tell_scale_one(surface);
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        let mut unmapped = false;
        if !is_sync_subsurface(surface)
            && let Some(window) = self.window_for_surface(&root)
        {
            window.on_commit();
            if root == *surface {
                // Whether this commit may draw a size that was asked of it.
                let was_asked = window.user_data().get::<RefCell<WinData>>().is_some_and(|d| d.borrow().asked().is_some());
                if let Some(d) = window.user_data().get::<RefCell<WinData>>()
                    && !window.toplevel().is_some_and(crate::mode::is_ack_waiting)
                {
                    d.borrow_mut().drawing = None;
                }
                self.shape_commit(&window);
                if has_buffer(surface) {
                    self.map_if_ready(&window);
                    self.mode_commit(&window);
                    size_left(&window);
                    self.window_sized(&window, was_asked);
                    self.session_commit(&window, true);
                } else {
                    self.session_commit(&window, false);
                    unmapped = self.unmap_window(&window);
                    crate::decorations::asked_still(&window);
                }
            } else {
                // A desynchronized subsurface's own commit changes what the
                // window has on screen too.
                self.mode_commit(&window);
                if has_buffer(&root) {
                    self.session_commit(&window, true);
                }
            }
            self.top_commit(&window);
        }
        self.popups.commit(surface);
        self.finished_commit(surface);
        self.text_drawn(surface);
        self.popup_answers(surface);
        self.edge_commit(surface);
        // After an unmap the client commits again to ask for its initial
        // configure; it is not sent with the unmap.
        let hides = had_buffer && !has_buffer(surface);
        // Before the arranging: a question the person moved stays where they put it.
        self.question_place_commit(surface);
        if !unmapped && !self.lock_program_commit(surface, &root, hides) && !self.launcher_commit(surface) && !self.kept_commit(surface) {
            ensure_initial_configure(self, surface, hides);
        }
        grabs::resize_commit(self, surface);
        self.pointer_recheck = true;
        // Only what can be seen asks for a frame: a mapped window, a layer
        // surface, a popup of either, the cursor. (Mapping and unmapping ask
        // for theirs.)
        let shown = self.screens_showing(&root);
        if shown != 0 {
            if is_damaged {
                for screen in self.screens.ids().filter(|s| (shown | shown_before) & s.bit() != 0) {
                    self.screens[screen].is_damaged = true;
                }
            }
            self.schedule_redraw_on(shown | shown_before);
        } else if let Some(w) = self.window_of(surface).filter(|w| self.space.away(w).is_some()) {
            self.answer_away(Some(&w));
        }
    }

    fn destroyed(&mut self, surface: &WlSurface) {
        // The focused window's surface going (before its toplevel) is no
        // focus (feed.rs).
        self.feed_gone(surface);
        self.surface_uncounts(surface);
        self.keeper_gone(surface);
        self.launcher_gone(|l| l.wl_surface() == surface);
        self.kept_gone(|l| l.wl_surface() == surface);
        self.lock_program_lost(|l| l.wl_surface() == surface);
        self.edge_gone(surface);
        // A subsurface, a popup or a drag's picture going takes its pixels with it.
        let is_drag_icon = self.drag.as_ref().is_some_and(|d| d.icon.as_ref() == Some(surface));
        if is_drag_icon || get_parent(surface).is_some() || self.popups.find_popup(surface).is_some() {
            self.schedule_redraw();
        }
    }
}

/// The surface a tree of subsurfaces hangs on (itself, for one that is in none).
pub(crate) fn tree_root(surface: &WlSurface) -> WlSurface {
    let mut root = surface.clone();
    while let Some(parent) = get_parent(&root) {
        root = parent;
    }
    root
}

/// Whether the commit under way brings a new picture and says where it differs.
fn has_new_damage(surface: &WlSurface) -> bool {
    with_states(surface, |states| {
        let mut attributes = states.cached_state.get::<SurfaceAttributes>();
        let new = attributes.current();
        matches!(new.buffer, Some(BufferAssignment::NewBuffer(_))) && !new.damage.is_empty()
    })
}

pub fn has_buffer(surface: &WlSurface) -> bool {
    smithay::backend::renderer::utils::with_renderer_surface_state(surface, |s| s.buffer().is_some()).unwrap_or(false)
}

impl Comp {
    /// A toplevel's first commit with a buffer: place it, show it, and give
    /// it the keyboard if the person asked for it (activation.rs,
    /// `opens_in_front`); else it goes under the window that has it.
    fn map_if_ready(&mut self, window: &Window) {
        let Some(idx) = self.unmapped.iter().position(|w| w == window) else { return };
        if window.geometry().size.w <= 0 {
            return;
        }
        self.unmapped.remove(idx);
        if let Some(t) = window.toplevel() {
            self.leaving.is_back(t.wl_surface());
        }
        // It may be one of the last session's (restore.rs).
        let back = self.restore_comes(window);
        // Maximized or fullscreen before it mapped: where its mode puts it.
        // A new window is never held back (T299): one too big for the area
        // is shown at once at its top left and asked, once, for the fitted
        // size (`first_fit`; one that comes back, by `place_returned`).
        let (loc, fit, is_back) = match self.mode_place_at_map(window) {
            Some(at) => (at, None, false),
            None => match self.place_returned(window) {
                // (Not one that comes back by itself: all of those stand as they did.)
                Some(at) => match &back {
                    Some(entry) => (self.restore_stands(window, entry, at), None, true),
                    None => (self.uncovering_kept(window, at), None, true),
                },
                None => (self.place(window), self.first_fit(window), false),
            },
        };
        if let Some(d) = window.user_data().get::<RefCell<WinData>>() {
            let mut d = d.borrow_mut();
            (d.mapped, d.waiting) = (true, None);
        }
        // Judged before it is shown, by who has the keyboard now.
        let in_front = match &back {
            Some(entry) => self.restore_takes_keyboard(window, entry).then_some(InFront::Free),
            None => self.opens_in_front(window),
        };
        let client = window.toplevel().and_then(|t| t.wl_surface().client());
        let is_first = client.and_then(|c| Some(!c.get_data::<ClientState>()?.has_shown.swap(true, Ordering::Relaxed))).unwrap_or(false);
        self.space.map_element(window.clone(), loc, false);
        // A dialog of a window out of sight is with it, and takes nothing.
        self.go_along(window);
        if back.is_none() && let Some(press) = self.opened_by(window, is_first) {
            self.open_where_asked(window, press);
        }
        let in_front = in_front.filter(|_| self.space.is_in_sight(window));
        let screen = self.window_screen(window);
        if self.screens[screen].frames.first_window_ms.is_none() {
            self.screens[screen].frames.first_window_ms = Some(self.ms_since_start());
        }
        // What closes with a hold does before it is seen what grabs the input.
        self.hold_begins(window, in_front.is_some());
        let grabbed = self.seat.get_keyboard().is_some_and(|k| k.is_grabbed())
            || self.seat.get_pointer().is_some_and(|p| p.is_grabbed());
        match in_front {
            None => self.open_unasked(window, is_first, back.is_some()),
            Some(how) => {
                if back.is_none() || self.is_where_pressed(window) {
                    self.link_has(window);
                }
                self.takes_keyboard(window, how);
            }
        }
        // It may have kept the keyboard while unmapped: no focus_changed.
        self.feed_sync();
        self.app_shown(window);
        // After its activation's configure: one configure with the fitted
        // size. It stays pending until a configure carrying it is
        // acknowledged (`fit_acked`), so that a configure sent or held back
        // meanwhile carries it too; then later ones carry what they did
        // before (N9): the size asked does not stick.
        if let Some(size) = fit
            && let Some(tl) = window.toplevel()
        {
            let own = crate::app_scale::ask(tl, size);
            let before = tl.with_pending_state(|s| s.size.replace(own));
            if let Some(d) = window.user_data().get::<RefCell<WinData>>() {
                d.borrow_mut().fit = Some((size, before));
            }
            crate::mode::configure(tl, false);
        }
        if is_back && let Some(tl) = window.toplevel() {
            crate::mode::configure(tl, true);
        }
        // The pointer's focus now, but never into a grab (S9): then later,
        // through the guarded flag.
        if grabbed {
            self.pointer_recheck = true;
        } else {
            self.refresh_pointer_focus();
        }
        // (Not before its first picture is here: it may make none once it knows.)
        if self.is_behind() {
            self.tell_seen(std::iter::once(window));
        }
        self.window_enters(window);
        self.schedule_redraw();
    }

    /// A null buffer committed: the window goes back to waiting for its
    /// first buffer (and its initial configure), and gives up the focus.
    fn unmap_window(&mut self, window: &Window) -> bool {
        // One that waits for its first picture still: nothing to forget.
        if self.space.element_location(window).is_none() {
            return false;
        }
        // First, with its home and before it leaves the list of those shown.
        self.restore_window_goes(window);
        self.session_window_leaves(window);
        self.picture_ends(window);
        self.way_ends(window);
        self.top_forget(window);
        if let Some(d) = window.user_data().get::<RefCell<WinData>>() {
            // What it kept for the stuck look goes with its picture (S4);
            // its next first place is judged again.
            let mut d = d.borrow_mut();
            d.frame.stuck_ended(false);
            (d.fit, d.drawing, d.size_seen) = (None, None, None);
            (d.home, d.minimized_from) = (None, None);
            (d.session.is_returned, d.is_aside) = (false, false);
        }
        self.space.unmap_elem(window);
        // (Where it comes again is another matter.)
        crate::desktops::tell(window, true);
        self.tidy_desktops();
        if let Some(t) = window.toplevel() {
            self.feed_gone(t.wl_surface());
        }
        self.end_move_resize(window);
        self.mode_unmapped(window);
        if let Some(d) = window.user_data().get::<RefCell<WinData>>() {
            let mut d = d.borrow_mut();
            d.mapped = false;
            d.step = None;
            (d.attention, d.unasked) = (false, false);
        }
        // The mark goes with the picture.
        self.feed_attention();
        self.feed_apps();
        self.unmapped.push(window.clone());
        self.dialogs_move_up(window);
        self.focus_after_loss(window);
        self.refresh_pointer_focus();
        self.schedule_redraw();
        true
    }

    /// If `gone` had the keyboard (its own surface, one of its menus or
    /// subsurfaces, or a surface already dead), it goes on (T441): a menu's
    /// grab of it ends first (a grab keeps the keyboard otherwise), then to
    /// the window it was a dialog of (`belongs_to`), or on (`keyboard_to_top`).
    fn focus_after_loss(&mut self, gone: &Window) {
        if !self.keyboard_on(gone) {
            return;
        }
        // (Not when it was a dialog of another app's window: its own app was
        // not what the person was in.)
        if let Some(c) = client_id(gone).filter(|_| !self.is_of_another_app(gone)) {
            self.activation.presses.closes(c, std::time::Instant::now());
        }
        let kb = self.seat.get_keyboard().unwrap();
        if kb.is_grabbed()
            && let Some(tl) = gone.toplevel().filter(|t| t.wl_surface().alive())
            && let Some(c) = tl.wl_surface().client()
        {
            self.release_input(std::slice::from_ref(gone), Some(&c.id()));
        }
        match self.belongs_to(gone).filter(|w| self.exclusive_layer().is_none() && self.space.is_in_sight(w)) {
            Some(window) => self.focus_window(&window),
            None => self.keyboard_to_top(),
        }
    }

    /// Whether the keyboard is on `gone`: its toplevel's surface, or a menu
    /// or subsurface of it, or on a surface that is dead, if that is not
    /// another window's: a program that ends goes window by window, and the
    /// keyboard goes on from the one that had it.
    pub(crate) fn keyboard_on(&self, gone: &Window) -> bool {
        let Some(tl) = gone.toplevel() else { return false };
        let Some(f) = self.seat.get_keyboard().and_then(|k| k.current_focus()) else { return false };
        if !f.alive() {
            return self.window_for_surface(&f).is_none_or(|w| w == *gone);
        }
        let mut root = f;
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        if let Some(p) = self.popups.find_popup(&root)
            && let Ok(r) = find_popup_root_surface(&p)
        {
            root = r;
        }
        &root == tl.wl_surface()
    }

    /// The window that gets the keyboard when the one that had it goes: the
    /// topmost, but one that the person never asked for only when there is no
    /// other. Such a one may lie right under a dialog, and would take the
    /// keyboard from the app the person is in as the dialog closes.
    pub fn next_window(&self) -> Option<Window> {
        next_of(self.windows_in_sight()).cloned()
    }

    /// The keyboard to where it goes when what had it went: an exclusive
    /// layer surface, else nobody while an app opens (opening.rs), else a
    /// window (`next_window`), else nothing.
    pub fn keyboard_to_top(&mut self) {
        if self.input_is_taken() && !self.personal_setup_in_front() {
            // Who had it has it again, or the next one (`window_back`).
        } else if let Some(l) = self.exclusive_layer() {
            self.focus_layer(&l);
        } else if self.is_opening() {
            self.opening_take();
        } else if let Some(next) = self.next_window() {
            self.focus_window(&next);
        } else {
            self.keyboard_to_nobody();
        }
    }

    /// The keyboard to nobody: until a window is pressed or maps.
    pub(crate) fn keyboard_to_nobody(&mut self) {
        self.focus_return = None;
        let kb = self.seat.get_keyboard().unwrap();
        if kb.current_focus().is_some() {
            self.give_keyboard(None, smithay::utils::SERIAL_COUNTER.next_serial());
            // Smithay calls `focus_changed` when the focus is set, never when it is
            // unset: the selections, the popup serials and the feed are told here.
            let seat = self.seat.clone();
            SeatHandler::focus_changed(self, &seat, None);
        }
    }

    /// Whether the window on top is the active one: else none is.
    pub fn top_is_active(&self) -> bool {
        let top = self.windows_in_sight().last().and_then(|w| w.toplevel());
        top.is_some_and(|t| t.with_pending_state(|s| s.states.contains(xdg_toplevel::State::Activated)))
    }

    /// The keyboard once a menu's grab has ended. `root`: the window or the
    /// layer surface the menu hangs from; `had`: `ClientGrab::had`.
    /// While an app opens, to nobody, whatever the menu was of (opening.rs).
    /// Else to the root, if it is a window on screen or a layer surface that
    /// takes the keyboard. A bar never takes it: back to the window that had it
    /// (`give_back`), which stayed active while the menu had the keyboard; or to
    /// nobody, if nobody had it as the menu opened and no window is active now,
    /// so that a menu opened and closed activates nothing (T879). With the root
    /// gone, back too, or on to the top (T441).
    pub fn keyboard_after_menu(&mut self, root: Option<WlSurface>, had: Option<WlSurface>) {
        // The menu ends as the screen is locked: who had it is known (lock.rs).
        if self.input_is_taken() && !self.personal_setup_in_front() {
            return;
        }
        let is_exclusive = self.exclusive_layer().is_some();
        if self.is_opening() && !is_exclusive {
            return self.opening_take();
        }
        let keyboard = self.seat.get_keyboard().unwrap();
        match root.filter(|r| r.alive()) {
            // The dock that was brought the keyboard by its key has it again (dock_keys.rs).
            Some(r) if self.window_of(&r).is_some() || self.layer_takes_keyboard(&r) || self.dock_keys_has(&r) && !is_exclusive => {
                if self.dock_keys_has(&r) && had.is_some() {
                    self.focus_return = had;
                }
                // Its window, held by a dialog by now, is not given it.
                if let Some(w) = self.window_of(&r).filter(|w| self.holder(w).is_some()) {
                    self.focus_window(&w);
                } else if keyboard.current_focus().as_ref() != Some(&r) {
                    self.give_keyboard(Some(r), smithay::utils::SERIAL_COUNTER.next_serial());
                }
            }
            Some(r) if had.is_none() && !self.top_is_active() && self.layer_of(&r).is_some() && !is_exclusive => self.keyboard_to_nobody(),
            // To the surface that takes it from the menu, and back after.
            _ if is_exclusive => {
                if had.is_some() {
                    self.focus_return = had;
                }
                self.keyboard_to_top();
            }
            _ => {
                if !self.give_back(had.as_ref()) {
                    self.keyboard_to_top();
                }
            }
        }
    }

    /// `moves` gives the keyboard back to a window, which drops the serials of the clients it left
    /// (`focus_changed`). A press just made on a layer surface, a bar, is kept: its serial, and the
    /// surface it was on. The bar's menu may still be asked for with it, as with a press on a bar while
    /// no app opens, and with none before it. Only the shell has layer surfaces.
    pub(crate) fn bar_keeps_press(&mut self, press: Option<(Serial, WlSurface)>, moves: impl FnOnce(&mut Self)) {
        let kept = press.filter(|(_, on)| on.alive() && self.layer_of(on).is_some()).and_then(|(serial, on)| Some((serial, on.client()?.id())));
        moves(self);
        if let Some(kept) = kept.filter(|k| !self.recent_input.contains(k)) {
            self.recent_input.push_back(kept);
        }
    }

    /// A popup gone while a popup grab holds the input (its client
    /// destroyed it: Escape in a menu): the keyboard goes in this turn to
    /// what the grab holds now, the popup under it, or its window once no
    /// grabbing popup is left; an ended grab lets the pointer go too.
    /// Smithay's grabs look only at their next key or pointer event, so
    /// the window stayed without the keyboard until then (T583). A popup
    /// outside the grab (a tooltip) leaves the grab's topmost popup where
    /// it was: nothing moves.
    fn popup_gone(&mut self) {
        use smithay::desktop::{PopupKeyboardGrab, PopupPointerGrab};
        let Some((serial, grab, had)) = self.client_grab.as_ref().and_then(|g| Some((g.serial, g.popup.clone()?, g.had.clone()))) else { return };
        let keyboard = self.seat.get_keyboard().unwrap();
        let pointer = self.seat.get_pointer().unwrap();
        let holds_keyboard = keyboard.with_grab(|s, g| s == serial && g.is::<PopupKeyboardGrab<Comp>>()).unwrap_or(false);
        let holds_pointer = pointer.with_grab(|s, g| s == serial && g.is::<PopupPointerGrab<Comp>>()).unwrap_or(false);
        if !holds_keyboard && !holds_pointer {
            return;
        }
        // The popup leaves the grab's list here, not at the next frame.
        self.popups.cleanup();
        let ended = grab.has_ended();
        // The topmost grabbing popup alive, else the grab's window.
        let to = grab.current_grab();
        if holds_keyboard {
            if ended {
                keyboard.unset_grab(self);
                self.menu_closes(to.clone().as_ref(), serial, |state| state.keyboard_after_menu(to, had));
            } else if keyboard.current_focus() != to {
                // The grab takes the focus it holds itself.
                self.give_keyboard(to, smithay::utils::SERIAL_COUNTER.next_serial());
            }
        }
        if ended {
            if holds_pointer {
                pointer.unset_grab(self, smithay::utils::SERIAL_COUNTER.next_serial(), smithay::backend::input::InputTime::now());
            }
            // A drag from inside the menu goes on: it is the client's grab now.
            self.client_grab = self.client_grab.take().and_then(|g| {
                let serial = g.drag.filter(|s| pointer.has_grab(*s))?;
                Some(ClientGrab { client: g.client, serial, popup_root: None, popup: None, had: None, drag: None, given: Vec::new() })
            });
        }
    }

    /// A press at `pos` while a popup grab of ours holds the pointer, on
    /// nothing or on a surface of another client than the grab's: the whole
    /// chain dismissed and both grabs ended here; true if so, and the press
    /// is then the caller's to keep from every client (T583).
    pub(crate) fn menu_press_outside(&mut self, pos: Point<f64, Logical>) -> bool {
        use smithay::desktop::PopupPointerGrab;
        let Some((client, serial, grab)) = self.client_grab.as_ref().and_then(|g| Some((g.client.clone(), g.serial, g.popup.clone()?))) else {
            return false;
        };
        let pointer = self.seat.get_pointer().unwrap();
        if !pointer.with_grab(|s, g| s == serial && g.is::<PopupPointerGrab<Comp>>()).unwrap_or(false) {
            return false;
        }
        let under = self.surface_under(pos).map(|(s, _)| s);
        if under.and_then(|s| s.client()).is_some_and(|c| c.id() == client) {
            return false;
        }
        self.end_menus(serial, grab);
        true
    }

    /// The chain of menus a popup grab of ours holds (`client_grab`, its
    /// serial and its grab) dismissed, and what is left of the grab ended.
    /// The keyboard's part first, as in `popup_gone`: the pointer grab's own
    /// end would put the keyboard on the chain's root, also on a bar that
    /// never takes it (T879).
    pub(crate) fn end_menus(&mut self, serial: Serial, grab: smithay::desktop::PopupGrab<Self>) {
        self.end_menus_to(serial, grab, None);
    }

    /// The same, with who gets the keyboard if the menus had it (else
    /// `keyboard_after_menu` says who).
    pub(crate) fn end_menus_to(&mut self, serial: Serial, mut grab: smithay::desktop::PopupGrab<Self>, to: Option<&WlSurface>) {
        use smithay::desktop::PopupUngrabStrategy;
        let (root, had) = self.client_grab.take().map_or((None, None), |g| (g.popup_root, g.had));
        let _ = grab.ungrab(PopupUngrabStrategy::All);
        self.menu_grabs_end(serial, root, had, to);
    }

    /// The keyboard's and the pointer's part of the end of a popup grab of
    /// ours, `serial`'s: whatever of the two it still holds is given back, the
    /// keyboard first (`end_menus`), to `to` or else to who
    /// `keyboard_after_menu` says for the chain's `root` and who `had` it.
    /// Also for a finished chain, which keeps the grab's list (finished.rs).
    pub(crate) fn menu_grabs_end(&mut self, serial: Serial, root: Option<WlSurface>, had: Option<WlSurface>, to: Option<&WlSurface>) {
        use smithay::desktop::{PopupKeyboardGrab, PopupPointerGrab};
        let keyboard = self.seat.get_keyboard().unwrap();
        if keyboard.with_grab(|s, g| s == serial && g.is::<PopupKeyboardGrab<Comp>>()).unwrap_or(false) {
            keyboard.unset_grab(self);
            match to {
                Some(to) => self.give_keyboard(Some(to.clone()), smithay::utils::SERIAL_COUNTER.next_serial()),
                None => self.keyboard_after_menu(root, had),
            }
        }
        let pointer = self.seat.get_pointer().unwrap();
        if pointer.with_grab(|s, g| s == serial && g.is::<PopupPointerGrab<Comp>>()).unwrap_or(false) {
            pointer.unset_grab(self, smithay::utils::SERIAL_COUNTER.next_serial(), smithay::backend::input::InputTime::now());
        }
        // The pointer's focus follows what is under it now, at the loop's pass.
        self.pointer_recheck = true;
    }

    /// The buttons that are down as the menus of a window that a dialog holds
    /// now have closed (dialogs.rs, `hold_begins`): each press ends here, and its
    /// release, when it comes, goes to nobody. The window is told of the end of
    /// one that was made in it, the one that opened the menu; one made in the
    /// menu is ended by the menu's own end, and a release now could choose from
    /// it.
    pub(crate) fn menu_presses_end(&mut self, window: &Window) {
        // Each press ends here for its client, and with it the pointer's being
        // kept for one.
        self.held_press = None;
        let Some(surface) = window.toplevel().map(|t| t.wl_surface().clone()) else { return };
        // Its surface's origin, as `win_hit` has it: its geometry is in its
        // app's points (app_scale.rs).
        let from = window.geometry().loc.to_f64().upscale(crate::app_scale::of_window(window));
        let at = (self.space.element_location(window).unwrap_or_default() + self.mode_offset(window)).to_f64() + self.space.rest_points(window) - from;
        let pointer = self.seat.get_pointer().unwrap();
        let time = smithay::backend::input::InputTime::now();
        let down = self.buttons_down.iter().copied().filter(|b| !self.kept_presses.contains(b));
        let (in_menu, in_window): (Vec<u32>, Vec<u32>) = down.partition(|b| self.menu_presses.contains(b));
        for (buttons, focus) in [(in_menu, None), (in_window, Some((surface.into(), at)))] {
            if buttons.is_empty() {
                continue;
            }
            let (location, serial) = (pointer.current_location(), smithay::utils::SERIAL_COUNTER.next_serial());
            pointer.motion(self, focus, &smithay::input::pointer::MotionEvent { location, serial, time });
            for button in buttons {
                let (state, serial) = (smithay::backend::input::ButtonState::Released, smithay::utils::SERIAL_COUNTER.next_serial());
                pointer.button(self, &smithay::input::pointer::ButtonEvent { button, state, serial, time });
                self.press_kept(button);
            }
            pointer.frame(self);
        }
    }

    /// A layer surface goes, or is taken off the screen: a menu of its still
    /// open goes with it. Nobody would see it, and it would keep the keyboard
    /// (T879).
    pub fn end_menus_of(&mut self, layer: &WlSurface) {
        // A finished one is off `client_grab` (finished.rs).
        self.finished_goes();
        let menu = self.client_grab.as_ref().filter(|g| g.popup_root.as_ref() == Some(layer)).and_then(|g| Some((g.serial, g.popup.clone()?)));
        if let Some((serial, grab)) = menu {
            self.end_menus(serial, grab);
        }
    }

    /// The pointer's focus again, where it stands: after the scene under it
    /// changed (a window mapped, unmapped or gone), without a motion.
    pub fn refresh_pointer_focus(&mut self) {
        let pointer = self.seat.get_pointer().unwrap();
        let pos = pointer.current_location();
        let under = self.surface_under(pos);
        self.glide_over(under.as_ref().map(|u| &u.0));
        self.pointer_motion(&pointer, pos, under, smithay::backend::input::InputTime::now());
    }

    /// The pointer is over nothing, where it stands.
    pub(crate) fn pointer_to_nobody(&mut self) {
        let pointer = self.seat.get_pointer().unwrap();
        self.glide_over(None);
        self.pointer_motion(&pointer, pointer.current_location(), None, smithay::backend::input::InputTime::now());
    }

    /// The pointer's motion to `pos`, where `under` is, for every focus the
    /// compositor itself finds. While a button that was down as a popup grab
    /// began is still down (`held_press`), and nothing of its client is under
    /// the pointer, the events go to the surface it was pressed on, as the
    /// protocol's implicit grab has it, which the popup grab replaced. So the
    /// client hears the release wherever it is: a menu pressed open, dragged
    /// away from and let go. For a shell piece they go there also over the
    /// piece's own popups, with the left button (`HeldPress::is_pieces`): a
    /// menu of the bar is a surface of its own, and the press on its title
    /// chooses the row it is let go on (T3019).
    pub(crate) fn pointer_motion(&mut self, pointer: &smithay::input::pointer::PointerHandle<Self>, pos: Point<f64, Logical>, under: Option<(WlSurface, Point<f64, Logical>)>, time: smithay::backend::input::InputTime) {
        // While the pointer is locked no motion is sent. If that ends here, the end has told the
        // pointer's place already, so a motion to where it stood would take it back.
        if self.hold.is_locked() {
            let was = pointer.current_location();
            self.hold_follow();
            // (Nor one to nobody at the old place, if the end has moved the pointer.)
            if self.hold.is_locked() || pos == was && (under.is_some() || pointer.current_location() != was) {
                return;
            }
        }
        if self.motion_waits(pos, under.as_ref().map(|u| &u.0), time) {
            return;
        }
        let kept = self.held_down().filter(|h| h.on.0.alive() && h.keeps(under.as_ref().map(|(s, _)| s)));
        let under = kept.map(|h| h.on.clone()).or(under).map(|(s, p)| (s.into(), p));
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        pointer.motion(self, under, &smithay::input::pointer::MotionEvent { location: pos, serial, time });
        pointer.frame(self);
    }

    /// The mapped window a surface belongs to (itself, a subsurface, or a
    /// popup of it).
    /// Whether a surface is a popup or a popup's subsurface.
    pub(crate) fn in_popup(&self, surface: &WlSurface) -> bool {
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        self.popups.find_popup(&root).is_some()
    }

    pub fn window_of(&self, surface: &WlSurface) -> Option<Window> {
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        if let Some(p) = self.popups.find_popup(&root)
            && let Ok(r) = find_popup_root_surface(&p)
        {
            root = r;
        }
        self.windows().find(|w| w.toplevel().is_some_and(|t| t.wl_surface() == &root)).cloned()
    }

    /// The layer surface a surface belongs to (itself or a subsurface).
    pub(crate) fn layer_root(&self, surface: &WlSurface) -> Option<WlSurface> {
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        layer_map_for_output(&self.screens[self.surface_screen(&root)].output).layer_for_surface(&root, WindowSurfaceType::TOPLEVEL).map(|_| root)
    }

    /// The screens that show the tree of `root`, a bit each (`ScreenId::bit`); none for what
    /// is not seen. The cursor and a drag's picture are drawn where the pointer is alone.
    fn screens_showing(&self, root: &WlSurface) -> u8 {
        if let Some(window) = self.windows_in_sight().find(|w| w.toplevel().is_some_and(|t| t.wl_surface() == root)) {
            // With one screen there is nothing to tell apart.
            if self.screens.is_one() {
                return self.main_screen().bit();
            }
            return self.window_screens(window);
        }
        // On a desktop out of sight: where a row that moves shows that one (row.rs).
        if let Some(desktop) = self.window_for_surface(root).and_then(|w| self.space.away(&w)) {
            return self.screens.ids().filter(|s| self.cards(*s).iter().any(|c| c.away == Some(desktop))).fold(0, |on, s| on | s.bit());
        }
        let screen = self.surface_screen(root);
        // (The locked screen's also where the cover is seen instead: it is told
        // with the passes that it may go on drawing.)
        if self.lock_program.output_of(root).is_some() {
            return if self.lock_program.is_hidden(self.lock.stage()) { 0 } else { screen.bit() };
        }
        if layer_map_for_output(&self.screens[screen].output).layer_for_surface(root, WindowSurfaceType::TOPLEVEL).is_some()
        {
            return screen.bit();
        }
        if matches!(&self.cursor_status, CursorImageStatus::Surface(s) if s == root) || self.drag_icon() == Some(root) {
            return self.pointer_screen().bit();
        }
        // A popup: shown where its own root is.
        if let Some(p) = self.popups.find_popup(root)
            && let Ok(r) = find_popup_root_surface(&p)
            && &r != root
        {
            return self.screens_showing(&r);
        }
        0
    }
}

/// `hides`: this commit took the surface's picture away. A layer surface begins anew with that: it
/// asks for nothing any more, and its next commit is the one to answer.
pub fn ensure_initial_configure(state: &mut Comp, surface: &WlSurface, hides: bool) {
    if let Some(window) = state.window_for_surface(surface) {
        let toplevel = window.toplevel().unwrap();
        let sent = with_states(surface, |states| {
            states.data_map.get::<XdgToplevelSurfaceData>().unwrap().lock().unwrap().initial_configure_sent
        });
        // (With its client's toolkit known, toolkit.rs, and its session's answer.)
        if !sent && state.toolkit_first(surface) && !state.session_holds(&window) {
            state.session_returns(&window);
            let bounds = crate::app_scale::ask_within(toplevel, state.room_told(toplevel));
            toplevel.with_pending_state(|s| s.bounds = Some(bounds));
            toplevel.send_configure();
        }
        return;
    }
    if let Some(PopupKind::Xdg(xdg)) = state.popups.find_popup(surface) {
        if !xdg.is_initial_configure_sent() {
            #[cfg(feature = "test-hooks")]
            if state.configure_popup_late(&xdg) {
                return;
            }
            let _ = xdg.send_configure();
        }
        return;
    }
    let output = state.screens[state.surface_screen(surface)].output.clone();
    let mut map = layer_map_for_output(&output);
    if let Some(l) = map.layer_for_surface(surface, WindowSurfaceType::TOPLEVEL).cloned() {
        let sent = with_states(surface, |states| {
            states.data_map.get::<LayerSurfaceData>().unwrap().lock().unwrap().initial_configure_sent
        });
        // The arranging tells a new size; one asked for and not changed is
        // answered too: the client may hold its picture until it is (the
        // layer-shell protocol leaves it to us, and wlroots answers each).
        let answers = state.take_size_asked(l.layer_surface());
        let before = l.layer_surface().with_pending_state(|s| s.size);
        crate::kept_room::settle(&mut map, &state.shell);
        map.arrange();
        if !hides && (!sent || (answers && l.layer_surface().with_pending_state(|s| s.size) == before)) {
            l.layer_surface().send_configure();
        }
        let zone = map.layer_for_surface(surface, WindowSurfaceType::TOPLEVEL).map(|l| l.cached_state().exclusive_zone);
        drop(map);
        state.layers_changed();
        if let Some(i) = surface.client().and_then(|c| crate::shell::running(state, &c)) {
            crate::shell::layer_committed(state, i, l.namespace(), !sent && !hides, has_buffer(surface), zone);
        }
    }
}

impl BufferHandler for Comp {
    fn buffer_destroyed(&mut self, buffer: &WlBuffer) {
        crate::clients::buffer_destroyed(buffer);
    }
}

impl ShmHandler for Comp {
    fn shm_state(&self) -> &ShmState {
        &self.shm_state
    }
}

impl DmabufHandler for Comp {
    fn dmabuf_state(&mut self) -> &mut DmabufState {
        &mut self.dmabuf_state
    }

    fn dmabuf_imported(&mut self, _global: &DmabufGlobal, dmabuf: Dmabuf, notifier: ImportNotifier) {
        if self.backend.import_dmabuf(&dmabuf) {
            // The library shows an app's picture only when it knows the device it is of, and an
            // app does not say: our renderer has just taken it on ours.
            // Not for a picture that would not look as ours: unknown, it is never shown as is.
            #[cfg(feature = "scanout-check")]
            let tell = !crate::scanout_check::is_set(crate::test_hooks::Hook::ScanoutUntold);
            #[cfg(not(feature = "scanout-check"))]
            let tell = true;
            if self.scanout.is_on && tell {
                if !crate::scanout::shown_alike(smithay::backend::allocator::Buffer::format(&dmabuf).code) {
                    dmabuf.set_node(None);
                } else if dmabuf.node().is_none() {
                    // It may be another card's memory, which our renderer took as well: whether
                    // the screen can show it is the card's answer, at its test and at the commit.
                    // What an app said itself stands.
                    dmabuf.set_node(self.backend.render_node());
                }
            }
            let _ = notifier.successful::<Comp>();
        } else {
            notifier.failed();
        }
    }

    fn new_surface_feedback(&mut self, surface: &WlSurface, _global: &DmabufGlobal) -> Option<DmabufFeedback> {
        self.scanout_feedback_for(surface)
    }
}

// ---------------------------------------------------------------------------
// Shells

impl XdgShellHandler for Comp {
    /// A configure held back while too many were outstanding goes at the
    /// next acknowledgement (mode.rs, `configure`).
    fn ack_configure(&mut self, surface: WlSurface, configure: smithay::wayland::shell::xdg::Configure) {
        match configure {
            smithay::wayland::shell::xdg::Configure::Toplevel(c) => {
                if let Some(w) = self.window_for_surface(&surface)
                    && let Some(tl) = w.toplevel()
                {
                    fit_acked(&w, tl, c.state.size);
                    crate::mode::owed_goes(tl);
                }
            }
            smithay::wayland::shell::xdg::Configure::Popup(_) => {
                if let Some(PopupKind::Xdg(p)) = self.popups.find_popup(&surface) {
                    crate::mode::popup_acked(&p);
                }
            }
        }
    }

    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell_state
    }

    fn new_client(&mut self, client: ShellClient) {
        self.app_bound(client);
    }

    fn client_pong(&mut self, client: ShellClient) {
        self.answered(client);
    }

    /// Who destroys the bind that it was asked through runs, as one that sent
    /// the pong, and none can come through it any more. (Not one that has gone,
    /// and its binds with it.)
    fn client_destroyed(&mut self, client: ShellClient) {
        self.answered(client);
    }

    /// (Called when it changed, or was refused for a loop.)
    fn parent_changed(&mut self, surface: ToplevelSurface) {
        self.parent_asked(&surface);
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        if let Some(c) = surface.wl_surface().client().filter(crate::shell::draws_lock) {
            // (What an earlier start of it left behind is not this one's.)
            if crate::shell::running(self, &c).is_some() {
                self.lock_program_opens_window();
            }
            return;
        }
        // Its client's factor at the scale drawn at now: the scale may have
        // changed while it had no window (app_scale.rs).
        if let Some(d) = surface.wl_surface().client().as_ref().and_then(|c| c.get_data::<ClientState>()) {
            d.factor.refresh(self.draw_scale(self.main_screen()));
        }
        // Bounds: what a window may fill (xdg_toplevel.configure_bounds), so
        // that a client choosing its own size stays on the output: the same
        // as at its first configure (`room_told`).
        let bounds = crate::app_scale::ask_within(&surface, self.room_told(&surface));
        surface.with_pending_state(|s| {
            s.bounds = Some(bounds);
            s.decoration_mode = Some(DecorationMode::ClientSide);
        });
        // Asked for through KDE's protocol before the surface had its role.
        let wants_frame = crate::decorations::kde_wants_server(surface.wl_surface());
        if wants_frame {
            surface.with_pending_state(|s| s.decoration_mode = Some(DecorationMode::ServerSide));
        }
        let says_own_frame = crate::decorations::kde_wants_own(surface.wl_surface());
        crate::leaving::watch(surface.wl_surface());
        let window = Window::new_wayland_window(surface);
        let id = self.next_window_id;
        self.next_window_id += 1;
        window.user_data().insert_if_missing(|| RefCell::new(WinData { id, mapped: false, wants_frame, says_own_frame, waiting: Some(crate::apps::now()), step: None, is_aside: false, was_on: None, radius: None, frame: Default::default(), passes: Default::default(), fit: None, drawing: None, taken: None, placed_size: None, touched: false, size_seen: None, home: None, opened_by: None, minimized_from: None, is_hidden: false, attention: false, unasked: false, modal: false, over: None, dialogs: Vec::new(), belonged: None, session: Default::default(), used: 0 }));
        self.unmapped.push(window);
    }

    /// The focused window's app id goes to the shell's pieces (feed.rs), and
    /// says whether a program is its unit's app (apps.rs).
    fn app_id_changed(&mut self, surface: ToplevelSurface) {
        // (What it is shown as, parts.rs: the one change of a sandbox's window that the line of
        // the apps says.)
        if self.apps.parts.look(surface.wl_surface(), &crate::feed::app_id_of(surface.wl_surface())) {
            self.parts_changed();
        }
        self.feed_changed(surface.wl_surface());
    }

    fn toplevel_destroyed(&mut self, surface: ToplevelSurface) {
        // First, while it is as it was shown.
        if let Some(w) = self.window_for_surface(surface.wl_surface()) {
            self.window_leaves(&w);
        }
        self.feed_gone(surface.wl_surface());
        // (A new toplevel on the surface has said nothing yet.)
        self.apps.parts.look(surface.wl_surface(), "");
        // Its shape goes with the role (a new toplevel on the surface starts
        // without one), and so do a configure held back for it and a
        // resize's last commit, shown or not (the task's state list). The
        // way-out flag stays on the surface: a new toplevel does not lift
        // it (mode.rs).
        crate::shape::forget(surface.wl_surface());
        crate::mode::owed_forget(surface.wl_surface());
        self.scanout_window_gone(surface.wl_surface());
        grabs::resize_forget(surface.wl_surface());
        // A good token was for this window, not for the next on its surface.
        self.activation.settled(surface.wl_surface());
        self.handles_gone(&surface);
        // Found before it leaves `unmapped`: a window unmapped when it goes
        // may hold the keyboard too (T441).
        let window = self.window_for_surface(surface.wl_surface());
        self.unmapped.retain(|w| w.toplevel().is_some_and(|t| t != &surface));
        let Some(window) = window else { return };
        self.restore_window_goes(&window);
        self.session_window_gone(&window);
        self.picture_ends(&window);
        self.way_ends(&window);
        self.space.unmap_elem(&window);
        self.tidy_desktops();
        if let Some(d) = window.user_data().get::<RefCell<WinData>>() {
            d.borrow_mut().mapped = false;
        }
        self.dialogs_move_up(&window);
        self.feed_attention();
        self.apps_look();
        self.end_move_resize(&window);
        self.focus_after_loss(&window);
        self.dialog_gone(&window);
        self.refresh_pointer_focus();
        self.schedule_redraw();
    }

    fn popup_destroyed(&mut self, surface: PopupSurface) {
        // First, while its parent is known and its surfaces are as shown.
        self.menu_may_be_replaced(&surface);
        self.popup_leaves(&surface);
        self.popup_gone();
        self.finished_destroyed();
        // What was under it may be under the pointer now.
        self.pointer_recheck = true;
        self.schedule_redraw();
    }

    fn new_popup(&mut self, surface: PopupSurface, _positioner: PositionerState) {
        if self.popup_refused(&surface, true) {
            return;
        }
        self.unconstrain_popup(&surface);
        // Nothing opens from a finished popup (finished.rs), or from one that is in no tree: it was
        // told to go.
        if surface.get_parent_surface().is_some_and(|p| get_role(&p) == Some(XDG_POPUP_ROLE) && (self.is_finished(&p) || !in_its_tree(&p))) {
            surface.send_popup_done();
            return;
        }
        let stuck = surface.wl_surface().client().is_some_and(|c| self.out_of_reach(&c.id()));
        // One with no parent is a layer surface's: tracked once it has it (its
        // handler's `new_popup`). Tracked here too, it would be in the tree
        // twice, and there also when that refuses it.
        if surface.get_parent_surface().is_some() {
            let _ = self.popups.track_popup(PopupKind::Xdg(surface.clone()));
        }
        if !stuck {
            self.popup_asked(&surface);
        }
        // A client not answering gets no new popup: dismissed at once.
        if stuck {
            tracing::info!("popup dismissed as it is made: its client is not answering");
            surface.send_popup_done();
        }
    }

    fn reposition_request(&mut self, surface: PopupSurface, positioner: PositionerState, token: u32) {
        // A finished popup takes no new place: it is told the one it has (finished.rs).
        if self.is_finished(surface.wl_surface()) {
            crate::mode::popup_reposition(&surface, token);
            return;
        }
        surface.with_pending_state(|state| {
            state.geometry = positioner.get_geometry();
            state.positioner = positioner;
        });
        self.unconstrain_popup(&surface);
        // xdg_popup.reposition: repositioned, then a configure (Smithay's
        // `send_repositioned` sends both). At most `OUTSTANDING_MAX`
        // outstanding, as for toplevels; one held back goes at the next
        // acknowledgement, with the latest token and place.
        crate::mode::popup_reposition(&surface, token);
    }

    fn grab(&mut self, surface: PopupSurface, seat: WlSeat, serial: Serial) {
        // Every check before any focus or grab is set; a refused grab
        // dismisses the popup (xdg_popup.grab: popup_done).
        use smithay::desktop::{PopupKeyboardGrab, PopupPointerGrab};
        // A popup with a parent that is in no tree was told to go, as it was made or with its
        // menus: a grab it asked for before it read that is none. The popup manager would give it
        // one all the same: with no grab left it does not look for the parent.
        if self.popup_is_gone(&surface) {
            return;
        }
        self.release_comes();
        let allowed = self.popup_grab_allowed(&surface, &seat, serial);
        if tracing::enabled!(target: "rouge_compositor::popup_grab", tracing::Level::DEBUG) {
            let verdict = allowed.map_or_else(|why| format!("refused ({why})"), |()| "granted".to_string());
            tracing::debug!(target: "rouge_compositor::popup_grab", "popup grab {verdict}: {}", self.popup_grab_report(&surface, serial));
        }
        self.menu_left_asked(&surface, allowed.is_ok());
        if let Err(why) = allowed {
            tracing::info!("popup grab refused: {why}");
            surface.send_popup_done();
            return;
        }
        let Some(seat) = Seat::<Self>::from_resource(&seat) else { return };
        // A menu opened by the first click: its window comes forward first.
        self.activate_for(serial);
        let kind = PopupKind::Xdg(surface.clone());
        let Ok(root) = find_popup_root_surface(&kind) else { return };
        let had = self.keyboard_had();
        // A finished popup is still in the seat's list, and this one would be refused (finished.rs).
        self.finished_goes();
        // Which takes this one along, if it was made before the finish and grabs after it.
        if self.popup_is_gone(&surface) {
            return;
        }
        // The popups this chain's grab has been given to, this one among them if it is.
        let chain = self.client_grab.as_ref().filter(|g| g.popup_root.as_ref() == Some(&root) && g.popup.as_ref().is_some_and(|p| !p.has_ended()));
        let mut given = chain.map(|g| g.given.clone()).unwrap_or_default();
        given.retain(|p| p.alive());
        let grab = match self.popups.grab_popup(root.clone(), kind, &seat, serial) {
            Ok(g) => g,
            Err(e) => {
                tracing::info!("popup grab refused by the popup manager: {e:?}");
                surface.send_popup_done();
                return;
            }
        };
        // The keyboard's grab and the pointer's, in three steps (T583).
        // Smithay's `PopupPointerGrab::unset` (desktop/wayland/popup/grab.rs,
        // at the pin in Cargo.toml) calls `PopupGrab::unset_keyboard_grab`,
        // which ends the keyboard's grab and puts the keyboard on the root
        // whenever that grab's serial is the old pointer grab's serial or the
        // serial before it. A submenu grabbed with its menu's serial (opened
        // by hovering: the last press's serial) would lose its new keyboard
        // grab the moment its pointer grab replaces the menu's, since that
        // replacement unsets the menu's pointer grab. So:
        // 1. the keyboard's grab first under a serial no grab has, which the
        //    old pointer grab's unset cannot match (the old keyboard grab's
        //    own unset does nothing);
        // 2. the pointer's grab, replacing the old one;
        // 3. the keyboard's grab again under the grab's own serial, which the
        //    new pointer grab's unset (a press outside: the whole chain
        //    dismissed), `release_input` and `popup_gone` match.
        // No step moves the keyboard's focus but the last's `set_focus`, so
        // the app sees no leave and enter of its window. Pointer first and
        // keyboard after would do that: the old pointer grab's unset puts the
        // keyboard on the window before the new grab takes it to the popup.
        // Check this again at each move of the pin.
        // Read before the popup's grab replaces the press's own.
        let start = seat.get_pointer().and_then(|p| p.grab_start_data()).and_then(|d| d.focus);
        let keyboard = seat.get_keyboard();
        if let Some(keyboard) = &keyboard {
            keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), smithay::utils::SERIAL_COUNTER.next_serial());
        }
        if let Some(pointer) = seat.get_pointer() {
            self.cancel_hold();
            pointer.set_grab(self, PopupPointerGrab::new(&grab), serial, Focus::Keep);
        }
        if let Some(keyboard) = &keyboard {
            self.give_keyboard(grab.current_grab(), serial);
            keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), serial);
        }
        if let Some(c) = surface.wl_surface().client() {
            // A submenu keeps what its menu's grab found.
            if self.held_press.as_ref().is_none_or(|h| h.client != c.id()) {
                let buttons: Vec<u32> = self.buttons_down.iter().copied().filter(|b| !self.kept_presses.contains(b)).collect();
                let on = start.filter(|(under, _)| under.0.client().is_some_and(|o| o.id() == c.id()));
                self.held_press = on.filter(|_| !buttons.is_empty()).map(|(under, at)| {
                    let is_pieces = crate::shell::is_shell(&c) && !self.in_popup(&under.0);
                    HeldPress { client: c.id(), buttons, on: (under.0, at), is_pieces }
                });
            }
            given.push(surface.clone());
            self.client_grab = Some(ClientGrab { client: c.id(), serial, popup_root: Some(root), popup: Some(grab), had, drag: None, given });
        }
    }

    fn move_request(&mut self, surface: ToplevelSurface, seat: WlSeat, serial: Serial) {
        // No ping here (`ping_window`'s rule).
        let Some(seat) = Seat::<Self>::from_resource(&seat) else { return };
        self.release_comes();
        let Some(start_data) = grabs::check_grab(&seat, surface.wl_surface(), serial) else { return };
        let Some(window) = self.window_for_surface(surface.wl_surface()) else { return };
        let Some(initial) = self.space.element_location(&window) else { return };
        if client_id(&window).is_some_and(|id| self.out_of_reach(&id)) {
            tracing::debug!("window {}: move request refused (its client is not answering)", win_id(&window));
            return;
        }
        // A maximized window dragged by its app's own title bar comes out
        // at the first motion, as by our bar (grabs.rs, `take_out_first`);
        // a fullscreen one is not moved.
        if matches!(crate::mode::mode_of(&window), crate::mode::Mode::Fullscreen { .. }) {
            tracing::debug!("window {}: move request refused (fullscreen)", win_id(&window));
            return;
        }
        self.activate_for(serial);
        let pointer = seat.get_pointer().unwrap();
        // Smithay's leave at Focus::Clear cancels a hold too; this does not depend on it (T449).
        self.cancel_hold();
        pointer.set_grab(self, MoveGrab::new(start_data, window.clone(), initial, None), serial, Focus::Clear);
        self.grab_window = Some(window);
        self.note_client_grab(surface.wl_surface(), serial);
    }

    fn resize_request(&mut self, surface: ToplevelSurface, seat: WlSeat, serial: Serial, edges: xdg_toplevel::ResizeEdge) {
        // No ping here (`ping_window`'s rule).
        let Some(seat) = Seat::<Self>::from_resource(&seat) else { return };
        self.release_comes();
        let Some(start_data) = grabs::check_grab(&seat, surface.wl_surface(), serial) else { return };
        let Some(window) = self.window_for_surface(surface.wl_surface()) else { return };
        let Some(loc) = self.space.element_location(&window) else { return };
        if client_id(&window).is_some_and(|id| self.out_of_reach(&id)) {
            tracing::debug!("window {}: resize request refused (its client is not answering)", win_id(&window));
            return;
        }
        // A resize exists only while the window is `Normal`.
        if crate::mode::mode_of(&window) != crate::mode::Mode::Normal {
            tracing::debug!("window {}: resize request refused (not in normal mode)", win_id(&window));
            return;
        }
        let rect = Rectangle::new(loc, crate::shape::geometry(&window).size);
        self.activate_for(serial);
        let grab = ResizeGrab::start(start_data, window.clone(), edges, rect, None);
        let pointer = seat.get_pointer().unwrap();
        // Smithay's leave at Focus::Clear cancels a hold too; this does not depend on it (T449).
        self.cancel_hold();
        pointer.set_grab(self, grab, serial, Focus::Clear);
        self.grab_window = Some(window);
        self.note_client_grab(surface.wl_surface(), serial);
    }

    // Requests from the client: the window's mode decides (mode.rs).
    fn maximize_request(&mut self, surface: ToplevelSurface) {
        self.mode_ask(&surface, crate::mode::Ask::Maximize);
    }

    fn unmaximize_request(&mut self, surface: ToplevelSurface) {
        self.mode_ask(&surface, crate::mode::Ask::Unmaximize);
    }

    fn minimize_request(&mut self, surface: ToplevelSurface) {
        // (An app's dialog may be over another app's window, and takes none along.)
        if let Some(w) = self.window_for_surface(surface.wl_surface()).filter(|w| crate::dialogs::parent_of(w).is_none()) {
            self.minimize(&w);
        }
    }

    fn fullscreen_request(&mut self, surface: ToplevelSurface, _output: Option<smithay::reexports::wayland_server::protocol::wl_output::WlOutput>) {
        self.mode_ask(&surface, crate::mode::Ask::Fullscreen);
    }

    fn unfullscreen_request(&mut self, surface: ToplevelSurface) {
        self.mode_ask(&surface, crate::mode::Ask::Unfullscreen);
    }

    fn title_changed(&mut self, surface: ToplevelSurface) {
        // A server frame's title piece follows it, and so do the shell's
        // pieces (feed.rs), if it has the focus.
        self.schedule_redraw_on(self.screens_showing(surface.wl_surface()));
        self.feed_changed(surface.wl_surface());
    }
}

impl WlrLayerShellHandler for Comp {
    fn shell_state(&mut self) -> &mut WlrLayerShellState {
        &mut self.layer_shell_state
    }

    fn new_layer_surface(&mut self, surface: WlrLayerSurface, wl_output: Option<WlOutput>, _layer: Layer, namespace: String) {
        let layer = LayerSurface::new(surface, namespace);
        if self.lock_program_made(&layer, wl_output.as_ref()) || self.launcher_made(&layer) || self.kept_made(&layer) || self.edge_made(&layer) {
            return;
        }
        let output = match &wl_output {
            None => {
                // The message of a press on a window that does not answer is made on that window's screen.
                let is_questions = self.shell.iter().any(|p| p.questions.as_deref() == Some(layer.namespace()));
                let of_stuck = self.stuck_screen().filter(|_| is_questions);
                self.screens[of_stuck.unwrap_or_else(|| self.main_screen())].output.clone()
            }
            Some(o) => {
                layer.user_data().insert_if_missing(|| crate::backend::NamesOutput);
                // One that has gone is still answered to for a while, or no longer at all:
                // nothing would be drawn there, and it asked for no other.
                let Some(o) = Output::from_resource(o).filter(|o| self.screens.ids().any(|s| self.screens[s].output == *o)) else {
                    layer.layer_surface().send_close();
                    return;
                };
                o
            }
        };
        let mut map = layer_map_for_output(&output);
        if let Err(e) = map.map_layer(&layer) {
            tracing::warn!("layer surface: {e}");
        }
    }

    fn new_popup(&mut self, parent: WlrLayerSurface, popup: PopupSurface) {
        if self.popup_refused(&popup, false) {
            return;
        }
        // Nobody would see it (launcher.rs, edge.rs, kept.rs).
        if self.launcher.is_kept(&parent) || self.edge.is_kept(&parent) || self.kept_off_screen().any(|(l, _)| l.layer_surface() == &parent) {
            popup.send_popup_done();
            return;
        }
        self.unconstrain_popup(&popup);
        // Tracked now that it has a parent (it had none at xdg_surface.get_popup).
        let _ = self.popups.track_popup(PopupKind::Xdg(popup));
    }

    fn layer_destroyed(&mut self, surface: WlrLayerSurface) {
        if self.lock_program_lost(|l| *l.layer_surface() == surface) {
            return;
        }
        self.launcher_gone(|l| *l.layer_surface() == surface);
        self.kept_gone(|l| *l.layer_surface() == surface);
        self.edge_gone(surface.wl_surface());
        self.end_menus_of(surface.wl_surface());
        let screen = self.surface_screen(surface.wl_surface());
        let mut map = layer_map_for_output(&self.screens[screen].output);
        let layer = map.layers().find(|l| l.layer_surface() == &surface).cloned();
        if let Some(layer) = layer {
            map.unmap_layer(&layer);
        }
        drop(map);
        self.hold_layer_zone(screen, surface.wl_surface());
        self.memory_look();
        self.layers_changed();
    }
}

impl XdgDecorationHandler for Comp {
    // An app that has not said who draws its frame, or takes back what it said (`unset_mode`),
    // leaves it to us, and gets ours (docs/window-frames.md, section 2): told to draw its own, it
    // may have none (T1680). Our own apps say that they draw theirs.
    fn new_decoration(&mut self, toplevel: ToplevelSurface) {
        self.request_mode(toplevel, DecorationMode::ServerSide);
    }

    fn request_mode(&mut self, toplevel: ToplevelSurface, mode: DecorationMode) {
        self.frame_wanted(toplevel.wl_surface(), mode == DecorationMode::ServerSide);
        if mode == DecorationMode::ServerSide {
            // Smithay sends the decoration's configure only when the mode
            // changes: a second request for server side gets the
            // toplevel's configure alone.
            toplevel.with_pending_state(|state| state.decoration_mode = Some(DecorationMode::ServerSide));
            // One configure answers it: the mode's, if the change sent one
            // (Astra 12).
            if !self.decoration_changed(&toplevel) && toplevel.is_initial_configure_sent() {
                crate::mode::configure(&toplevel, false);
            }
            return;
        }
        // Answered every time (zxdg_toplevel_decoration_v1.set_mode), even
        // when our answer does not change. Smithay sends the decoration's
        // configure only when the pending mode differs from the last sent,
        // and sends client-side for "none": so the pending mode alternates
        // between client-side and none, and every answer says client-side.
        toplevel.with_pending_state(|state| {
            state.decoration_mode = match state.decoration_mode {
                Some(_) => None,
                None => Some(DecorationMode::ClientSide),
            }
        });
        if !self.decoration_changed(&toplevel) && toplevel.is_initial_configure_sent() {
            crate::mode::configure(&toplevel, false);
        }
    }

    fn unset_mode(&mut self, toplevel: ToplevelSurface) {
        self.request_mode(toplevel, DecorationMode::ServerSide);
    }

    fn decoration_destroyed(&mut self, toplevel: ToplevelSurface) {
        // Its frame goes with it (the protocol: the client draws its own).
        self.frame_wanted(toplevel.wl_surface(), false);
        toplevel.with_pending_state(|state| state.decoration_mode = Some(DecorationMode::ClientSide));
        self.decoration_changed(&toplevel);
        if toplevel.is_initial_configure_sent() {
            crate::mode::configure(&toplevel, true);
        }
    }
}

impl FractionalScaleHandler for Comp {
    fn new_fractional_scale(&mut self, surface: WlSurface) {
        // The scale the surface is drawn at, as the surfaces already there
        // are told: the output's, or in the shrink way the whole number
        // composed at, except a cursor's (scale.rs, `scale_for`; T352).
        let scale = self.scale_for(&surface);
        with_states(&surface, |states| {
            with_fractional_scale(states, |fs| fs.set_preferred_scale(scale));
        });
    }
}

// ---------------------------------------------------------------------------
// Seat and selections

impl SeatHandler for Comp {
    type KeyboardFocus = WlSurface;
    /// Sent what happens in its app's points (app_scale.rs).
    type PointerFocus = crate::app_scale::Under;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Comp> {
        &mut self.seat_state
    }

    /// Caps Lock or Num Lock changed: every keyboard's lights say so (T1795).
    fn led_state_changed(&mut self, _seat: &Seat<Self>, leds: smithay::input::keyboard::LedState) {
        if let Backend::Udev(u) = &mut self.backend {
            for keyboard in &mut u.keyboards {
                keyboard.led_update(leds.into());
            }
        }
    }

    fn cursor_image(&mut self, _seat: &Seat<Self>, image: CursorImageStatus) {
        // A surface that becomes the cursor is told the scale now: it may
        // have been made at another (scale.rs).
        if let CursorImageStatus::Surface(s) = &image {
            self.tell_scale_tree(s, self.scale(self.pointer_screen()));
        }
        if !self.hold.cursor_asked(&image) {
            return;
        }
        self.cursor_status = image;
        if self.screens.is_one() {
            self.schedule_redraw();
        } else {
            // Where the pointer is, is not to be asked here: the library may hold the pointer
            // while it says this, and would wait for itself.
            self.soon(|state| state.schedule_redraw_on(state.pointer_screen().bit()));
        }
    }

    fn focus_changed(&mut self, _seat: &Seat<Self>, focused: Option<&WlSurface>) {
        let client = focused.and_then(|s| self.dh.get_client(s.id()).ok());
        // The keyboard left the other clients: their input serials no longer
        // give a popup grab.
        let id = client.as_ref().map(|c| c.id());
        self.recent_input.retain(|(_, c)| Some(c) == id.as_ref());
        // Nor does a bar's menu that closed, once anything else has it.
        if id.is_some() {
            self.menu_left = None;
        }
        self.translate_focus(client.as_ref());
        self.copy_follows(client);
        // (Each change, also one that is undone before the loop's turn: pointer_hold.rs.)
        self.hold_front_is(focused.and_then(|f| self.window_of(f)).map(|w| win_id(&w)));
        if let Some(f) = focused {
            crate::behind::keep_more(&self.dh, f);
            self.text_moves();
            self.switcher_used(f);
        }
        // A window with the keyboard has the attention it asked for.
        if let Some(w) = focused.and_then(|f| self.window_of(f))
            && let Some(d) = w.user_data().get::<RefCell<WinData>>()
        {
            let mut d = d.borrow_mut();
            (d.attention, d.unasked, d.session.rank) = (false, false, None);
        }
        self.feed_attention();
        self.dock_keys_moved(focused);
        self.feed_focus(focused);
        self.app_menu_keyboard(focused);
        // (Which one had it is written too: restore.rs.)
        self.sessions.changed();
    }
}

impl TabletSeatHandler for Comp {
    type ToolFocus = WlSurface;
}

impl SelectionHandler for Comp {
    type SelectionUserData = crate::pasted::Offered;

    fn send_selection(&mut self, _: SelectionTarget, mime_type: String, fd: std::os::fd::OwnedFd, _: Seat<Self>, offered: &crate::pasted::Offered) {
        self.asked_for_copy(offered, mime_type, fd);
    }
}

impl DataDeviceHandler for Comp {
    fn data_device_state(&mut self) -> &mut DataDeviceState {
        &mut self.data_device_state
    }
}

impl DndGrabHandler for Comp {
    fn dropped(&mut self, _target: Option<DndTarget<'_, Self>>, _validated: bool, _seat: Seat<Self>, _location: Point<f64, Logical>) {
        self.drag_ended();
    }

    fn cancelled(&mut self, _seat: Seat<Self>, _location: Point<f64, Logical>) {
        self.drag_ended();
    }
}
impl WaylandDndGrabHandler for Comp {
    fn dnd_requested<S: Source>(&mut self, source: S, icon: Option<WlSurface>, seat: Seat<Self>, serial: Serial, type_: GrabType) {
        // The icon is told the scale, now and at a change (scale.rs).
        if let Some(i) = &icon {
            self.tell_scale_tree(i, self.draw_scale(self.pointer_screen()) * crate::app_scale::of(i));
        }
        match type_ {
            GrabType::Pointer => {
                let ptr = seat.get_pointer().unwrap();
                let Some(start_data) = ptr.grab_start_data() else {
                    source.cancel();
                    return;
                };
                // Its client: the one the press of that serial went to. A
                // drag that answers no press of a client's, or one from a
                // client not answering, is not started.
                let Some(client) = self.recent_input.iter().find(|(s, _)| *s == serial).map(|(_, c)| c.clone()) else {
                    source.cancel();
                    return;
                };
                if self.out_of_reach(&client) {
                    source.cancel();
                    return;
                }
                let data_source = (&source as &dyn std::any::Any).downcast_ref::<WlDataSource>().cloned();
                let (source, reads) = crate::held::Held::new(source, crate::held::From::new(&self.dh, Some(client.clone())));
                let grab = DnDGrab::new_pointer(&self.dh, start_data, source, seat);
                self.cancel_hold();
                // The drag finds what is under the pointer, not the surface a
                // menu's held press was made on.
                self.held_press = None;
                ptr.set_grab(self, grab, serial, Focus::Keep);
                // Only now, the drag allowed: taking the grab ends one that was
                // on, and its picture with it.
                self.drag = Some(crate::drag::Drag { icon, offset: Default::default(), source: data_source, reads });
                self.schedule_redraw();
                // A drag out of a window behind leaves it behind, through
                // the drop (D213).
                if self.activating.as_ref().is_some_and(|a| a.serial == serial) {
                    self.activating = None;
                }
                // A drag from inside a menu leaves that menu's grab the one noted.
                if !self.client_grab.as_ref().is_some_and(|g| g.drag == Some(serial)) {
                    self.client_grab = Some(ClientGrab { client, serial, popup_root: None, popup: None, had: None, drag: None, given: Vec::new() });
                }
            }
            GrabType::Touch => source.cancel(),
        }
    }
}

impl OutputHandler for Comp {
    fn output_bound(&mut self, output: Output, bound: WlOutput) {
        self.hiding_bound(&output, &bound);
        self.kept_bound(&output, &bound);
    }
}

// As Smithay's `delegate_dispatch2!` writes them, with `after_request`.
impl<I: Resource + 'static, U: Dispatch2<I, Comp>> Dispatch<I, U> for Comp
where
    I::Request: 'static,
{
    fn request(
        state: &mut Self, client: &Client, resource: &I, mut request: I::Request, data: &U, dh: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        crate::numbers::within(&mut request);
        if crate::copied::announces(&request).is_some_and(|bytes| !state.copied.add(resource.id(), bytes)) {
            return;
        }
        if let Some(wl_data_device::Request::StartDrag { source, origin, serial, .. }) = (&request as &dyn std::any::Any).downcast_ref()
            && !state.drag_asked(source.as_ref(), origin, Serial::from(*serial))
        {
            return;
        }
        if let Some(wl_region::Request::Add { .. } | wl_region::Request::Subtract { .. }) = (&request as &dyn std::any::Any).downcast_ref()
            && !state.region_takes(client, resource.id())
        {
            return;
        }
        let damaged = matches!((&request as &dyn std::any::Any).downcast_ref(), Some(wl_surface::Request::Damage { .. } | wl_surface::Request::DamageBuffer { .. }));
        // The library is given a copy of ours in its place (pasted.rs).
        if let Some(wl_data_device::Request::SetSelection { source, .. }) = (&request as &dyn std::any::Any).downcast_ref() {
            state.copies(client, source.clone());
            return;
        }
        // (Smithay keeps the size asked for, not that it was asked again.)
        if let Some(zwlr_layer_surface_v1::Request::SetSize { .. }) = (&request as &dyn std::any::Any).downcast_ref() {
            state.size_asked.insert(resource.id());
        }
        let answered = crate::clients::is_answered_with_a_descriptor(&request);
        let makes_device = matches!((&request as &dyn std::any::Any).downcast_ref(), Some(wl_data_device_manager::Request::GetDataDevice { .. }));
        data.request(state, client, resource, request, dh, init);
        if makes_device {
            state.data_device_made(client);
        }
        if answered {
            crate::clients::after_answer(state, client);
        }
        if crate::clients::leaves_descriptors(I::interface().name) {
            crate::clients::after_request(state);
        }
        if let Some(surface) = (resource as &dyn std::any::Any).downcast_ref().filter(|_| damaged) {
            crate::damage::bound_asked(surface);
        }
        state.asked(client);
    }

    fn destroyed(state: &mut Self, client: ClientId, resource: &I, data: &U) {
        if I::interface().name == "wl_region" {
            state.regions.gone(&resource.id());
        }
        if crate::copied::counted(I::interface().name) {
            state.copied.gone(&resource.id());
            state.copy_gone(&resource.id());
        }
        if I::interface().name == "wl_data_device" {
            state.data_device_gone(&client);
        }
        state.size_asked.remove(&resource.id());
        data.destroyed(state, client, resource);
    }
}

impl<I: Resource, U: GlobalDispatch2<I, Comp>> GlobalDispatch<I, U> for Comp {
    fn bind(state: &mut Self, dh: &DisplayHandle, client: &Client, resource: New<I>, data: &U, init: &mut DataInit<'_, Self>) {
        // (Handed to the library, which does not say whose it is: `new_client`.)
        state.apps.binds = (I::interface().name == "xdg_wm_base").then(|| client.id());
        data.bind(state, dh, client, resource, init);
    }

    fn can_view(client: Client, data: &U) -> bool {
        crate::globals::offered(I::interface().name, &client) && data.can_view(&client)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::SystemKey;
    use smithay::input::keyboard::Keycode;
    use std::collections::HashMap;

    /// A press: its record written over whatever was there, as `key_input`.
    fn press(fates: &mut HashMap<Keycode, KeyFate>, code: Keycode, fate: KeyFate) {
        fates.insert(code, fate);
    }

    #[test]
    fn a_kept_press_keeps_its_release_once_and_ends_its_repeat() {
        // T555, the outside readings' item 5: one rule for every release.
        let (vt, vol, mute, a) = (Keycode::new(67 + 8), Keycode::new(115 + 8), Keycode::new(113 + 8), Keycode::new(30 + 8));
        let (space, esc, b) = (Keycode::new(57 + 8), Keycode::new(1 + 8), Keycode::new(48 + 8));
        let mut fates = HashMap::new();
        press(&mut fates, vt, KeyFate::Vt);
        press(&mut fates, space, KeyFate::Launcher);
        press(&mut fates, esc, KeyFate::Dropped);
        press(&mut fates, b, KeyFate::Locked);
        press(&mut fates, vol, KeyFate::System(SystemKey::VolumeUp));
        press(&mut fates, mute, KeyFate::System(SystemKey::Mute));
        press(&mut fates, a, KeyFate::Forwarded);
        // A forwarded key goes to the client.
        assert_eq!(release_decision(&mut fates, Some(vol), a), (false, false));
        // A kept VT key: kept, no repeat touched.
        assert_eq!(release_decision(&mut fates, Some(vol), vt), (true, false));
        // So are the launcher's, one dropped while an app opened, and one of a
        // locked screen, also when it comes after the lock.
        assert_eq!(release_decision(&mut fates, Some(vol), space), (true, false));
        assert_eq!(release_decision(&mut fates, Some(vol), esc), (true, false));
        assert_eq!(release_decision(&mut fates, Some(vol), b), (true, false));
        // A system key that is not the one repeating: kept, the repeat goes on.
        assert_eq!(release_decision(&mut fates, Some(vol), mute), (true, false));
        // The repeating one: kept, and its repeat ends.
        assert_eq!(release_decision(&mut fates, Some(vol), vol), (true, true));
        // Each is forgotten: a second release of the same code, with no
        // record, is the client's.
        for code in [vt, vol, mute, space, esc, a] {
            assert_eq!(release_decision(&mut fates, None, code), (false, false));
        }
        assert!(fates.is_empty());
    }

    #[test]
    fn the_pause_releases_keep_what_was_kept_and_forward_the_rest() {
        // T555, item 5: the releases the session's pause sends for every held
        // key (udev.rs), through the same rule: a held VT key and a held
        // system key are not forwarded, an ordinary key is.
        let (vt, vol, a, b) = (Keycode::new(59 + 8), Keycode::new(225 + 8), Keycode::new(30 + 8), Keycode::new(48 + 8));
        let mut fates = HashMap::new();
        press(&mut fates, a, KeyFate::Forwarded);
        press(&mut fates, vt, KeyFate::Vt);
        press(&mut fates, vol, KeyFate::System(SystemKey::BrightnessUp));
        press(&mut fates, b, KeyFate::Forwarded);
        let held = [a, vt, vol, b];
        let forwarded: Vec<Keycode> = held.into_iter().filter(|&c| !release_decision(&mut fates, Some(vol), c).0).collect();
        assert_eq!(forwarded, [a, b]);
    }

    #[test]
    fn a_stale_kept_record_does_not_swallow_a_later_forwarded_release() {
        // T555, the second reading (a): a kept press whose release never came
        // (its keyboard unplugged, a release lost); the bar then gives the
        // keys back, and the same key is pressed again and forwarded. Its
        // release is the client's: the second press wrote over the first.
        let vol = Keycode::new(115 + 8);
        let mut fates = HashMap::new();
        press(&mut fates, vol, KeyFate::System(SystemKey::VolumeUp));
        press(&mut fates, vol, KeyFate::Forwarded);
        assert_eq!(release_decision(&mut fates, None, vol), (false, false));
        assert!(fates.is_empty());
    }

    #[test]
    fn a_forwarded_press_keeps_its_release_forwarded_when_the_bar_takes_the_keys_back() {
        // (b): the press went to the client while no piece had the keys; the
        // bar starts (or opens its feed) before the release. The release is
        // the client's, whatever the bar's state now.
        let vol = Keycode::new(114 + 8);
        let mut fates = HashMap::new();
        press(&mut fates, vol, KeyFate::Forwarded);
        assert_eq!(release_decision(&mut fates, None, vol), (false, false));
    }

    #[test]
    fn a_kept_press_keeps_its_release_kept_when_the_bar_stops() {
        // (c): the press was the bar's; the bar is left stopped before the
        // release. The release is still kept: the client never had the press.
        let vol = Keycode::new(115 + 8);
        let mut fates = HashMap::new();
        press(&mut fates, vol, KeyFate::System(SystemKey::VolumeUp));
        assert_eq!(release_decision(&mut fates, Some(vol), vol), (true, true));
    }

    #[test]
    fn one_code_has_one_record_whether_its_press_was_a_vt_switch_or_a_system_key() {
        // (d): a layout that puts a VT switch and a system key on one code.
        // The press decides (a VT switch first, by its modified symbol), and
        // its one record is what the release reads: a stale record of the
        // other kind is written over, never left behind.
        let code = Keycode::new(68 + 8);
        let mut fates = HashMap::new();
        press(&mut fates, code, KeyFate::System(SystemKey::BrightnessDown));
        press(&mut fates, code, KeyFate::Vt);
        // Kept, as a VT switch: the repeat of the earlier system press is
        // not touched by this release (key_input stopped it at the press).
        assert_eq!(release_decision(&mut fates, Some(code), code), (true, false));
        assert!(fates.is_empty());
        press(&mut fates, code, KeyFate::Vt);
        press(&mut fates, code, KeyFate::System(SystemKey::BrightnessDown));
        assert_eq!(release_decision(&mut fates, Some(code), code), (true, true));
        assert!(fates.is_empty());
    }

    #[test]
    fn the_docks_popups_are_kept_below_the_bar_and_the_bars_own_are_not() {
        let rect = |x, y, w, h| Rectangle::<i32, Logical>::new((x, y).into(), (w, h).into());
        // A second output, its bar 28 high and its dock 88.
        let (output, usable) = (rect(1200, 0, 600, 400), rect(1200, 28, 600, 284));
        assert_eq!(below_the_bar(output, usable, 284), rect(1200, 28, 600, 372));
        assert_eq!(below_the_bar(output, usable, 28), rect(1200, 28, 600, 372));
        assert_eq!(below_the_bar(output, usable, 0), output);
        // No bar, and pieces that reserve all of it.
        assert_eq!(below_the_bar(output, rect(1200, 0, 600, 312), 284), output);
        assert_eq!(below_the_bar(output, rect(1200, 400, 600, 0), 400), output);
    }
}
