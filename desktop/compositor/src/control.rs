//! The control socket, a development and test tool: a Unix socket in
//! `XDG_RUNTIME_DIR` (`$WAYLAND_DISPLAY.control`, mode 0600), off unless
//! `--control` is given. It speaks JSON lines, one request and one answer a
//! line. It reads only: nothing here injects input or changes the desktop,
//! except `set_scale`, `set_scrolling`, `set_touchpad`, `set_pad_reader`, `set_grips`,
//! `set_alignment` and `set_desktop_corners` (development tools: the
//! display's scale, the finger's scrolling, the touchpads, where a window
//! resizes, how a dragged window resists where it lines up and the
//! desktop's corners, until settings exist), and `test_click`, `test_drag`, `test_key`,
//! `test_scroll`, `test_axis`, `test_hold`, `test_pinch` and `close`,
//! which answer only on the headless backend started with
//! `ROUGE_COMPOSITOR_TEST_INPUT=1`, for the check.
//! It is not the product's way to read the screen (README, "Security notes").
//!
//!   {"cmd":"info"}      the backend, renderer, output, pid
//!   {"cmd":"input"}     who takes the pointer and the keys now and since when
//!                       (`pointer`, `keys`: `by` a state, "app", "desktop" or
//!                       "nobody"; `since_s`), where the pointer is (`at`), and
//!                       every state that holds or drops input (`states`;
//!                       taken.rs). No key and no text is said
//!   {"cmd":"windows"}   title, app id, geometry, focus of each window, and
//!                       whether its client answers its pings (`answering`),
//!                       is maximized, and has a frame drawn (`framed`)
//!   {"cmd":"desktops"}  each screen's row of desktops (desktops.rs), by their
//!                       numbers, left to right, and the one `in_sight`
//!   {"cmd":"close","id":N}  the window's polite close (xdg_toplevel.close;
//!                       test input only)
//!   {"cmd":"picture"}   the output as PNG: a header line
//!                       {"ok":true,"width":W,"height":H,"bytes":N,
//!                       "launcher_frames":F}, then N bytes. F: how many frames
//!                       had the open launcher so far. Headless, the picture is
//!                       the last frame drawn: with F 1 the launcher's first
//!   {"cmd":"frame_cost","mode":"pixels"}  what a frame is made of (cost.rs):
//!                       "times" or "pixels" from now on, "off"; without
//!                       `mode`, what was counted, and the screen's formats
//!   {"cmd":"frames"}    the frame log: frames drawn since start, first-frame
//!                       times, the last frames, the last frame's filters
//!   {"cmd":"watch","rect":[x,y,w,h]}  headless: from now on, for each frame
//!                       drawn, how many pixels of the rectangle differ from
//!                       what it shows now. Without "rect" it stops, and says
//!                       them: "differing", a number a frame
//!   {"cmd":"late_popups","ms":25}  each new popup is told its size that long
//!                       after it asks; null: at once. Only with test input on
//!   {"cmd":"display_properties"}  each connector of the screen's device:
//!                       its properties, its CRTC's and primary plane's,
//!                       and its EDID's colour (display_props.rs); read
//!                       only; headless, none and why
//!   {"cmd":"scale"}     each output's scale, its default and what that
//!                       was made from (scale.rs)
//!   {"cmd":"touchpad"} the touchpads' settings (touchpad.rs), the defaults,
//!                       and what they did on each touchpad
//!   {"cmd":"pad_reader"}  each touchpad there is: its node's name, whether
//!                       it is built in, who reads it (`reader`: "ours",
//!                       "library" or "none"), why it is not ours, its fault
//!                       and the frames our reader has made. No position
//!   {"cmd":"set_pad_reader","on":true}  our own reader (pad_reader.rs) for
//!                       every touchpad of its class, or with "device" one;
//!                       off unless asked, until the session ends
//!   {"cmd":"set_touchpad","tap_to_click":true}  any of tap_to_click,
//!                       tap_and_drag, natural_scrolling, disable_while_typing
//!                       set now on every touchpad; "default":true alone for
//!                       the defaults
//!   {"cmd":"scrolling"} how a finger's travel becomes scroll distance
//!                       (scroll.rs): `gain`, `v_half`, `top`, `v_grow`, the
//!                       defaults
//!   {"cmd":"set_tint","color":"#ba6047"}  what the materials' fills are
//!                       tinted by (fill.rs) in place of the wallpaper's
//!                       color; null for none. Only with test input on
//!   {"cmd":"set_material","on":true,"reblur":true}  every material blurred
//!                       again in each frame drawn: the kept picture off, to
//!                       measure a blur; no picture changes
//!   {"cmd":"set_material","on":true,"alone":true}  every blur made with its
//!                       own steps, none shared, to hold the shared way against
//!                       it. With test input, "fail_share" makes the shared steps
//!                       fail, "fail_waiting" the blurs that waited too, and
//!                       "scratch_limit" sets the working pictures' limit in
//!                       bytes (0: the real one)
//!   {"cmd":"set_material","on":true,"last_step":true}  the blur's picture made
//!                       the old way, by one more step, to hold it against the new
//!   {"cmd":"set_material","on":true,"stops_at_two":false}  the blur's picture
//!                       half of each side, not a quarter, to hold the two together
//!   {"cmd":"card_times","mode":"steps"}  what frames cost the card, step by
//!                       step (card_times.rs); "one": one query round the whole
//!                       pass; "off" as at the start; no mode: the readings.
//!                       "slow": true traces each pass and keeps the slow ones;
//!                       "calls": true makes a blur's calls with next to no pixels
//!   {"cmd":"leaving"}   the popups and windows that have gone and are still seen
//!                       (leaving.rs), and what their pictures cost
//!   {"cmd":"entering"}  the windows on their way in (entering.rs)
//!   {"cmd":"hold_entering","ms":53}  each of them held as it is that long
//!                       after its first frame; null: let run from its start.
//!                       Only with test input on
//!   {"cmd":"shares"}    what each app has now of what is limited, and the most it
//!                       was seen with (shares.rs)
//!   {"cmd":"ways"}      the windows on their way to the dock or back
//!                       (to_dock.rs): where each is, its place and its slot in the
//!                       dock, in points; how many set off, turned round and faded
//!   {"cmd":"hold_ways","ms":120}  each of them held as it is that long
//!                       after it set off; null: let run. Only with test input on
//!   {"cmd":"window_pictures"}  the small pictures of the minimized windows
//!                       (pictures.rs): their sizes in pixels, the bytes of them all,
//!                       and how long the last one took to make
//!   {"cmd":"hold_leaving","ms":53}  each of them held as it is that long
//!                       after it went; null: let run. Only with test input on
//!   {"cmd":"set_scrolling","gain":1,"v_half":130,"top":2.5,"v_grow":5000}
//!                       any of them set now, the others kept;
//!                       "gain":"default" alone for the defaults
//!   {"cmd":"grips"}     where a window's frame resizes it (grips.rs): `out`,
//!                       `inside`, `corner_inside`, `corner_reach`,
//!                       `corner_min`, the defaults, `show`
//!   {"cmd":"set_grips","out":4,"inside":3,"corner_inside":6,"corner_reach":"curve","corner_min":12}
//!                       any of them set now for every window, the others
//!                       kept; "default":true without them for the
//!                       defaults; "show":true or false, with either or
//!                       alone, tints the grips over every window
//!   {"cmd":"alignment"} how a dragged window resists where it lines up
//!                       (align.rs): `hold`, `pass_speed`, `gap`, the defaults
//!   {"cmd":"set_alignment","hold":32,"pass_speed":300,"gap":1}
//!                       any of them set now, the others kept (a drag in
//!                       progress takes them at its next motion);
//!                       "default":true alone for the defaults; hold 0: off
//!   {"cmd":"set_scale","logical":[1440,900]}   an output made that many points,
//!                                   exactly, drawn the shrink way (scale.rs);
//!                                   kept for the next start
//!   {"cmd":"scale"}     each output's scale, and the `sizes` it is offered (sizes.rs):
//!                       `logical` and whether it is the `default`, from larger text to
//!                       more space; none for a screen of an odd shape
//!   {"cmd":"set_scale","scale":2}   an output's scale changed now (a number
//!                       from 0.25 to 8, kept in 120ths, or "default": the screen's default
//!                       scale, or its default size (`default_size` of `scale`));
//!                       `output` may name it (there is one); `way`:
//!                       "exact" or "shrink" (scale.rs); `nudge`: true to
//!                       move it to the nearest scale the screen divides by
//!   {"cmd":"full_screen_bar"}   the menu bar over a full screen window (full_screen_bar.rs):
//!                               how far down it is, in points
//!   {"cmd":"desktop_corners"}   the desktop's rounded corners (corners.rs):
//!                       `radius`, `corners`, the `area` they round (points),
//!                       whether they are `drawn` now, `square_px`, and how
//!                       many times their pictures were `made`
//!   {"cmd":"set_desktop_corners","radius":16,"corners":"top"}  either or
//!                       both set now: a radius in points (0: off;
//!                       "default": the windows' radius), "all" or "top"
//!   {"cmd":"wallpaper"} what is behind everything (wallpaper.rs): `shows`
//!                       ("picture", "gradient" or "none"), its mean `color`
//!                       and the `size` in pixels on the first screen; how many
//!                       gradients its frames made (`makes`, the last in
//!                       `made_ms`); of a chosen picture (chosen.rs) the sizes
//!                       held (`pictures`), how many came (`loads`, the last in
//!                       `load_ms`) or did not (`failures`), and the `parts`
//!                       the renderer was given, the longest in `part_ms`; of a
//!                       fade, the new picture's share (`fading`, null with
//!                       none), how many there were (`fades`), and the pictures
//!                       it comes from (`old`) and those that wait (`next`)
//!   {"cmd":"hold_wallpaper","ms":53}  every fade held as it is that long
//!                       after its start; null: let run from its start. Only
//!                       with test input on
//!   {"cmd":"feed"}      the focused window's feed (feed.rs): `built`, the
//!                       state lines built so far, and the `pieces` that
//!                       have one
//!   {"cmd":"lock"}      the screen locked now (lock.rs); answers as `lock_state`
//!   {"cmd":"unlock"}    opened again: refused where a password would, which is
//!                       everywhere but in a compositor started open (`--start`)
//!                       or for the check
//!   {"cmd":"personal_setup"}  Personal setup before the desktop (personal_setup.rs): `at` ("off", "up" or
//!                       "leaving"), whether its program `runs` and `drew`, and its `ends`
//!   {"cmd":"voice_say","text":"…","lang":"de"}  for the check: the sentence said by the voice (voice.rs);
//!                       answers `said`
//!   {"cmd":"lock_state"}  `reader` (the screen reader on or off; null: no keys for it); its `stage` (open, locking, locked, opening), whether
//!                       that it is locked was `shown`, whether the session is
//!                       `in_front`, and whether it `may_open` once by itself.
//!                       `program`: the program that draws it (lock_program.rs),
//!                       whether it `runs`, on how many screens it is `shown`,
//!                       how many `surfaces` it has, the last state it was `told`
//!                       and has `drawn`, whether it is `late`, put `aside` or
//!                       put `away` for a sleep, and whether it has a `menu`
//!   {"cmd":"cursor_debug","on":true}   the cursor debug mark on or off
//!                       (cursor.rs, docs/cursors.md "Seeing a miss");
//!                       answers what it is now
//!
//! Test input only (the check's): `test_click`, `test_drag`, `test_key` (with `time_us`, pressed then),
//! `test_motion` (to a place, or by an amount as a touchpad moves the
//! pointer), `test_button`,
//! `test_scroll` (a scroll as a device reports it, through scroll.rs),
//! `test_axis` (one axis frame sent as given, past scroll.rs: a value of 0
//! that is not a stop, stops alone or together; T479's toolkit check),
//! `test_hold` (fingers resting on a touchpad, through scroll.rs),
//! `test_pinch` (fingers that spread, close or turn, the same way),
//! `test_desktop_add` (an empty desktop at the end of a screen's row, whose empty ones all stay),
//! `test_desktop_go` (its screen shows it), `test_row` (a screen's row stands at a place between two
//! desktops, as it will while it moves, or is at rest again: row.rs),
//! `test_piece` (a painter's piece shown at a place), `test_radius` (a
//! window's corner radius, until the shape protocol), `test_focus` (the
//! keyboard on a window, mapped or not: the feed's check), `test_ping` (its
//! client asked whether it answers, mapped or not), `test_keys_held`
//! (the keyboard held by something that is no menu, T890), `test_text` (the
//! field of the app with the keyboard, and text put in it: text_input.rs),
//! `test_lock` (what
//! else happens to the lock: a sleep, another session in front, ours again;
//! T1360), `test_lookup`
//! (what is under the pointer found the quick way and the long one, over the
//! whole output, T1039), `test_top_held` (the card never has a window's first
//! rows: top_edge.rs) and `bench`
//! (frames of the whole scene drawn in full, timed).
//!
//! What a client of it cannot do to the desktop:
//! - stall it: nothing is written with the socket blocking; an answer is
//!   queued and sent as the client reads it, the next request waits until it
//!   has gone, one request is answered a turn of the loop;
//! - hold it: at most `MAX_CONNS` connections, each closed after `IDLE`
//!   without a request, or when an answer is not all read within `DEADLINE`;
//! - make it render pictures in a row: one picture at a time for all
//!   connections together, and none while the session is paused.

use std::{
    cell::RefCell,
    io::{Read, Write},
    os::unix::{
        ffi::OsStrExt,
        net::UnixStream,
    },
    path::Path,
    rc::Rc,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

use serde::Deserialize;
use serde_json::{Value, json};
use smithay::{
    reexports::calloop::{
        Interest, LoopHandle, Mode, PostAction, RegistrationToken,
        generic::Generic,
        timer::{TimeoutAction, Timer},
    },
    wayland::{compositor::with_states, shell::xdg::XdgToplevelSurfaceData},
};

use crate::screens::{ScreenId, ScreenState};
use crate::socket_file::{self, ControlFile};
use crate::state::{Comp, WinData, win_id};

const MAX_REQUEST: usize = 64 * 1024;
/// The largest answer: a picture of an 8K output, uncompressed, fits.
const MAX_ANSWER: usize = 160 * 1024 * 1024;
const MAX_CONNS: usize = 4;
const IDLE: Duration = Duration::from_secs(30);
const DEADLINE: Duration = Duration::from_secs(5);

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Info,
    /// Who takes the pointer and the keys now (taken.rs).
    Input,
    /// The materials' blurs (blur.rs): whether drawn, and their work.
    Material,
    /// Materials drawn or not; clients are told (material.rs).
    /// `reblur`: every material blurred again in each frame that is drawn, the kept picture
    /// off, until told otherwise or the compositor ends; no picture changes (blur.rs).
    /// `last_step`: OpenGL ES, the blur drawn the way before T1563, by one more step into a
    /// picture of the box (false from the start: the material's own draw does it).
    /// `stops_at_two`: OpenGL ES, the blur's picture a quarter of each side (true from the
    /// start; false: half, enlarged by the same draw).
    /// `freeze`: pixman's materials while they move, "auto" (the rule),
    /// "on" or "off" (blur.rs, `Cache::freeze`).
    /// `fail` (the check's): every blur fails, to show what a failing blur costs.
    /// `retry_ms` (the check's): the first wait before a blur failing everywhere is tried
    /// again (schedule.rs, `Health`; 10 s otherwise). Both only with test input on (a headless
    /// compositor started for the check); like every request here, on the control socket
    /// (mode 0600, off unless asked), never on the Wayland socket: no client reaches them.
    SetMaterial { on: bool, freeze: Option<String>, fail: Option<bool>, retry_ms: Option<u64>, steps: Option<bool>, reblur: Option<bool>, last_step: Option<bool>, stops_at_two: Option<bool>, alone: Option<bool>, fail_share: Option<bool>, fail_waiting: Option<bool>, scratch_limit: Option<u64> },
    /// The color the materials' fills are tinted by (fill.rs), in place of the wallpaper's own:
    /// "#rrggbb", or null for none. The check's alone.
    SetTint { color: Option<String> },
    /// The popups and windows that have gone and are still seen (leaving.rs), and what they cost.
    Leaving,
    /// The small pictures of the minimized windows (pictures.rs): their sizes, and what they cost.
    WindowPictures,
    /// What each app has here, and the most it had (shares.rs).
    Shares,
    /// Every one drawn as it is `ms` after it went, and held there; null: let run. The check's alone.
    HoldLeaving { ms: Option<u64> },
    /// Each new popup is told its size `ms` after it asks for it; null: at once. The check's alone.
    LatePopups { ms: Option<u64> },
    /// The windows on their way in (entering.rs).
    Entering,
    /// `HoldLeaving` for those.
    HoldEntering { ms: Option<u64> },
    HoldWallpaper { ms: Option<u64> },
    /// The windows on their way to the dock or back (to_dock.rs).
    Ways,
    /// `HoldLeaving` for those.
    HoldWays { ms: Option<u64> },
    Windows,
    /// Each screen's desktops, and the one it shows (desktops.rs).
    Desktops,
    /// The output's last frame as a PNG; `rect` (x, y, width, height in pixels): only that part
    /// of it, cut to the output (a check sampling frames quickly). `captured`: as something that
    /// takes pictures of the screen may have it, drawn again.
    Picture { rect: Option<[i32; 4]>, output: Option<String>, #[serde(default)] captured: bool },
    Frames { output: Option<String> },
    /// What each frame shows of one rectangle (headless).
    Watch { rect: Option<[i32; 4]>, output: Option<String> },
    /// What a frame is made of (cost.rs): `mode` "off", "times" or "pixels" switches the
    /// looking; without it, what was counted. Nothing drawn changes.
    FrameCost { mode: Option<String>, age: Option<usize>, output: Option<String> },
    /// Each output's scale, its default and why.
    Scale,
    /// The screen's connectors, their CRTC and primary plane: their
    /// properties as the kernel gives them, and what the EDID says of
    /// colour (display_props.rs, T537). Read only.
    DisplayProperties,
    /// An output's scale set: a number, or "default". `slow_frame_ms`, with
    /// the test input only: the loop then held that long (at most 5000), as
    /// a slow first picture holds it (T830).
    SetScale { scale: Option<Value>, logical: Option<(i32, i32)>, output: Option<String>, way: Option<String>, nudge: Option<bool>, slow_frame_ms: Option<u64> },
    /// The touchpads' settings (touchpad.rs).
    Touchpad,
    /// Who reads each touchpad (seat_input.rs), on a card only.
    PadReader,
    /// Our own reader, for all touchpads or the one named (`event5`).
    SetPadReader {
        on: bool,
        device: Option<String>,
    },
    /// Any of them set, or `default: true` for all of them back to the
    /// defaults (alone).
    SetTouchpad {
        tap_to_click: Option<bool>,
        tap_and_drag: Option<bool>,
        natural_scrolling: Option<bool>,
        disable_while_typing: Option<bool>,
        default: Option<bool>,
    },
    /// The cursor debug mark on or off (cursor.rs).
    CursorDebug { on: bool },
    /// How a finger's travel becomes scroll distance (scroll.rs, `Feel`).
    Scrolling,
    /// Its values set, either or both: `gain`, `v_half`, or "default" for
    /// `gain` alone (both back to the defaults).
    SetScrolling { gain: Option<Value>, v_half: Option<f64>, top: Option<f64>, v_grow: Option<f64> },
    /// How a dragged window resists where it lines up (align.rs, `Align`).
    Alignment,
    /// Any of its values set, the others kept; `default` true alone for the
    /// defaults.
    SetAlignment { hold: Option<f64>, pass_speed: Option<f64>, gap: Option<f64>, default: Option<bool> },
    /// Where a window's frame resizes it (grips.rs, `Grips`).
    Grips,
    /// Any of its values set, the others kept; `corner_reach` a number or
    /// "curve"; `default` true for the defaults, with none of the values;
    /// `show` whether the grips are tinted over every window
    /// (grips_show.rs), with either or alone.
    SetGrips {
        out: Option<f64>,
        inside: Option<f64>,
        corner_inside: Option<f64>,
        corner_reach: Option<Value>,
        corner_min: Option<f64>,
        default: Option<bool>,
        show: Option<bool>,
    },
    /// The desktop's rounded corners (corners.rs): the setting, the area,
    /// whether they are drawn now, a square's side in pixels.
    DesktopCorners,
    /// The menu bar over a full screen window (full_screen_bar.rs): how far down it is.
    FullScreenBar,
    /// Either or both set now: `radius` in points (a whole number from 0,
    /// off, to `RADIUS_MAX`, or "default": the windows'), `corners` "all" or
    /// "top".
    SetDesktopCorners { radius: Option<Value>, corners: Option<String> },
    /// The wallpaper (wallpaper.rs): what it shows, its color, its kept picture.
    Wallpaper,
    /// The focused window's feed (feed.rs): the state lines built so far and
    /// the pieces that have one. Never a line's text.
    Feed,
    /// The launcher's panel (launcher.rs): how it stands, and how long its last
    /// openings took, from the key to the screen.
    Launcher,
    /// The row of apps while one is chosen (switcher_row.rs): how it stands. No app in it.
    Switcher,
    /// The list of the words that a typing method offers (word_list.rs): how it stands. No word in it.
    WordList,
    /// The screen locked, opened, and how the lock stands (lock.rs).
    Lock,
    Unlock,
    LockState,
    PersonalSetup,
    /// For the check: a sentence for the voice (voice.rs), as the screens' own will come. Answers `said`: whether
    /// the screen and the reader were such that it is.
    VoiceSay { text: String, #[serde(default)] lang: String },
    /// For the check: the app with the keyboard asked for its field, or no more (`ask`); a text put
    /// in the field of a number (text_input.rs, `Put`); and what that answers, with the field in use.
    TestText { ask: Option<bool>, field: Option<u64>, #[serde(default)] finished: String, #[serde(default)] unfinished: String, marked: Option<[usize; 2]> },
    /// A typing method added for the person (`Typing::is_added`); one turned on or off, the small one
    /// (small_method.rs) where none is named, and what that does with the next questions; `without_sequences`: from now on as on a
    /// system that has none of dead keys. Answers whether it types already, how many were started and
    /// asked, what waits, and what it still owes.
    TestTyping { added: Option<bool>, list: Option<Vec<crate::typing::Method>>, #[serde(default)] without_sequences: bool, on: Option<bool>, method: Option<crate::typing::Method>, how: Option<crate::small_method::How>, saves_ms: Option<u64> },
    /// For the check: `event` sleep, away, front or unused.
    TestLock { event: String },
    /// For the check: a move of the lock stands with so much of the lock there (`at`, 0 to 1), or goes on
    /// from its start (null). `refused`: there is no memory for its picture.
    TestLockMove { at: Option<f64>, #[serde(default)] refused: bool },
    /// Test input, refused unless the check turned it on (headless only).
    /// `slow_frame_ms`: the loop then held that long (at most 5000) after
    /// the click, in the same turn, before anything the click made is sent,
    /// as a slow frame drawn after a press holds it (T357).
    TestClick { x: f64, y: f64, slow_frame_ms: Option<u64> },
    /// Press at (x, y), move to (to_x, to_y), release.
    TestDrag { x: f64, y: f64, to_x: f64, to_y: f64 },
    /// The pointer moved to (x, y), or by (dx, dy) as a touchpad's motion
    /// moves it (T478: a trace's replay), no button changed; answers the
    /// cursor shown there, whether a client has the pointer, and a frame's
    /// edges. `raw`: the same amount without acceleration (else as `dx`, `dy`). `time_us` as for
    /// `test_scroll`.
    TestMotion { x: Option<f64>, y: Option<f64>, dx: Option<f64>, dy: Option<f64>, raw: Option<[f64; 2]>, raise: Option<u64>, time_us: Option<u64> },
    /// A button (default the left, 0x110) pressed or released at (x, y);
    /// `still`: where the pointer stands, with no motion first (x and y
    /// unused), so that a focus the scene left stale is what a press meets.
    /// `state` "release-press": released and pressed again in this one
    /// request, with no frame between (a grab let go and taken again within
    /// a frame). `time_us` as for `test_scroll`.
    TestButton { x: f64, y: f64, state: String, button: Option<u32>, still: Option<bool>, time_us: Option<u64> },
    /// What is under each point of a grid, `step` points apart, found as a
    /// motion finds it and by asking every window in full (decorations.rs,
    /// `lookup_check`), and where the two differ; and the windows whose kept
    /// place is not the list's (placed.rs).
    TestLookup { step: usize },
    /// The quiet time after a take-out ended now (mode.rs), so that a
    /// check need not wait ten seconds before each part.
    TestQuietOver,
    /// The compositor's loop held for `ms` (at most 5000), as a slow frame
    /// holds it (T357): what arrives meanwhile is read after.
    TestStall { ms: u64 },
    /// The card never has a window's first rows (top_edge.rs), or has them again.
    TestTopHeld { on: bool },
    /// A key pressed and released, or only pressed or released (`state`).
    TestKey { code: u32, state: Option<String>, time_us: Option<u64> },
    /// A scroll where the pointer stands, as a device reports it
    /// (scroll.rs): `source` finger, continuous, wheel or wheel_tilt; the
    /// amount on each axis (`dx`, `dy`; a finger's 0 is its stop); a
    /// wheel's clicks in 120ths (`v120_x`, `v120_y`).
    /// `time_us`: the event's time, in microseconds (default: now), so that
    /// a check can give a stroke an exact speed.
    TestScroll {
        source: String,
        dx: Option<f64>,
        dy: Option<f64>,
        v120_x: Option<f64>,
        v120_y: Option<f64>,
        time_us: Option<u64>,
        /// Where the fingers of a finger's scroll were (edge_swipe.rs): the
        /// rightmost, in millimeters from the touchpad's right edge.
        edge_mm: Option<f64>,
        /// Natural scrolling on that touchpad, and which of the check's
        /// touchpads it is (default 0).
        natural: Option<bool>,
        device: Option<u32>,
    },
    /// One axis frame sent to the client under the pointer as given, with
    /// no feel and no rule of a device's: a value of 0 stays a value; a stop
    /// goes on each axis named (`stop_x`, `stop_y`), in the same frame. For
    /// T479's check of what other toolkits do with a glide sent as finger
    /// frames and its stop held back.
    TestAxis { source: String, dx: Option<f64>, dy: Option<f64>, stop_x: Option<bool>, stop_y: Option<bool>, v120_y: Option<f64>, time_us: Option<u64> },
    /// A touchpad's hold, as the input library gives it (scroll.rs, Holds):
    /// `phase` begin with `fingers` (1 to 5), or end, `cancelled` or not;
    /// `time_us` as for `test_scroll`; `device`: which of the check's
    /// touchpads it comes from (default 0).
    TestHold { phase: String, fingers: Option<u32>, cancelled: Option<bool>, time_us: Option<u64>, device: Option<u32> },
    /// A swipe of three fingers or more, the same way: `phase` begin and end as for `test_hold`, or
    /// change, with `dx` and `dy`, the fingers' way since the last change in millimeters (swipe.rs).
    TestSwipe {
        phase: String,
        fingers: Option<u32>,
        cancelled: Option<bool>,
        dx: Option<f64>,
        dy: Option<f64>,
        time_us: Option<u64>,
        device: Option<u32>,
    },
    /// A touchpad's pinch, the same way: `phase` begin and end as for
    /// `test_hold`, or change, with `scale` (since the begin), `turn` (degrees
    /// clockwise since the last change) and `dx` and `dy` (the travel of the
    /// fingers' middle since then), each left out for none.
    TestPinch {
        phase: String,
        fingers: Option<u32>,
        cancelled: Option<bool>,
        scale: Option<f64>,
        turn: Option<f64>,
        dx: Option<f64>,
        dy: Option<f64>,
        time_us: Option<u64>,
        device: Option<u32>,
    },
    /// What keeps count of an unused machine (idle.rs): `wakes`, how often
    /// its timer woke us; `asked`, the requests there are; `awake`, whether
    /// something keeps the screen on; `keepers`, the surfaces that ask and are
    /// counted; `asks`, the objects that ask for an app through the portal;
    /// `stops`, the apps the person stopped (awake.rs).
    /// `slept_ms` is as if the machine had slept that much longer (away.rs).
    TestIdle {
        slept_ms: Option<u64>,
    },
    /// The places kept, the sessions in use and their windows, and whether a
    /// write is due (sessions.rs).
    TestPlaces,
    /// The session comes to the front for the first time, if it started behind
    /// another (`ROUGE_COMPOSITOR_TEST_BEHIND`; restore.rs).
    TestFront { shift: bool },
    /// Where apps are looked up from now on (awake.rs, `Places`), and the
    /// control group each program that connects is taken to be in.
    TestUnits { entries: std::path::PathBuf, declarations: Option<std::path::PathBuf>, group: Option<String>, starts: Option<std::path::PathBuf> },
    /// As the person's close of the window; with `quit`, as the close that a quit of its app sends it.
    Close { id: u64, #[serde(default)] quit: bool },
    /// `frames` frames of the whole scene drawn in full, each waited for:
    /// their times (headless only); `reblur`: every material blurred again
    /// each frame (blur.rs), as when all behind them moves; `watched`: each
    /// frame drawn as a real frame is, through `draw_sparing` (T588: its
    /// cost on a frame with nothing wrong, against the same frames drawn
    /// without it).
    Bench { frames: usize, reblur: Option<bool>, watched: Option<bool>, output: Option<String> },
    /// A window's corner radius in points, declared for it (until the shape
    /// protocol, stage 4); 0 takes it away.
    TestRadius { id: u64, radius: u32 },
    /// The keyboard put on a window's surface, mapped or not (the feed's
    /// check, T431): what no request of a client can do.
    TestFocus { id: u64 },
    /// The client of a window, mapped or not, asked whether it answers (`ping_window`): an app that is
    /// still opening has nothing to act on.
    TestPing { id: u64 },
    /// An activation token for a press made here, as the person's own start
    /// of an app gives one (activation.rs). Headless only, with or without
    /// the test input: the check's clients open their windows with it.
    TestToken,
    /// The keyboard held by something that is no menu, its focus left where
    /// it is (`on`), or let go: no request of a client does it (T890).
    TestKeysHeld { on: bool },
    /// How many activation tokens are remembered (activation.rs); never what they are.
    TestTokens,
    /// The windows' handles that open something, and their uses (foreign.rs).
    TestHandles,
    /// The answers on who started a program are held, or no more (launched.rs).
    TestLaunchedHold { hold: bool },
    /// A painter's piece shown at a place (logical points), for the check.
    TestPiece { kind: u32, state: u32, width: u32, height: u32, text: Option<String>, x: i32, y: i32, dark: Option<bool> },
    /// The check's pieces taken off the screen.
    TestPieceClear,
    /// Test only: the renderer's largest texture side taken as `size`
    /// (the shrink way's bound; T292's check of a picture over it).
    TestMaxTexture { size: i32 },
    /// Test only, headless: each pass takes `ms` longer from now on, or, `once`, the next alone
    /// (pace.rs, T1390). Of one screen where `output` names it.
    TestDrawTime { ms: u64, once: Option<bool>, output: Option<String> },
    /// Test only, headless: the next `n` passes fail (T2204: a locked frame that is not shown),
    /// of one screen where it is named (T2313).
    TestFailRenders { n: u32, output: Option<String> },
    /// Another headless screen, right of the last (screens.rs): its size in pixels, its rate
    /// (60 Hz) and its scale (1).
    TestScreenAdd { width: u32, height: u32, refresh: Option<u32>, scale: Option<f64> },
    /// A headless screen goes (screens.rs); the last one leaves none until the next is added.
    TestScreenRemove { output: String },
    /// A headless screen leaves the bus as a monitor does: held while dark (held_screens.rs), else
    /// removed. And it is there again, if it was held.
    TestScreenLeaves { output: String },
    TestScreenBack { output: String },
    /// A headless screen's size in pixels and its rate, each as it was where not given.
    TestScreenSet { output: String, width: Option<u32>, height: Option<u32>, refresh: Option<u32> },
    /// An empty desktop more at the end of a screen's row (desktops.rs), and its number.
    TestDesktopAdd { output: Option<String> },
    /// The screen that has this desktop shows it.
    TestDesktopGo { desktop: u32 },
    /// A screen's row stands at `at`, in desktops from the first, or is at rest with none (row.rs).
    TestRow { output: Option<String>, at: Option<f64> },
    /// A window's shadow piece as the frame asks it (frames.rs,
    /// `shadow_key`), shown at a place: whether it is painted yet.
    TestShadow { radius: u32, active: bool, dark: Option<bool>, x: i32, y: i32 },
    /// What frames cost the card, step by step (card_times.rs). `mode`, when
    /// said, "off" (the start), "steps" or "one" (one query round the whole
    /// pass), forgets every reading; the answer's `times` are those read so
    /// far, in ms, or `why` there are none.
    /// `slow`: every pass traced by its parts, the slow ones kept one by one (`traces`), in any
    /// mode. `calls`: each pass makes what one blur asks of the driver, on a picture of next to
    /// nothing. Either, said, forgets every reading too.
    CardTimes { mode: Option<crate::card_times::Mode>, slow: Option<bool>, calls: Option<bool> },
}

struct Conn {
    stream: UnixStream,
    inbuf: Vec<u8>,
    out: Vec<u8>,
    sent: usize,
    /// The client closed its writing half: answer what it asked, then close.
    read_eof: bool,
    last_request: Instant,
    /// When the answer being sent was queued.
    answer_since: Option<Instant>,
    /// The answer being sent is a picture (one at a time for everyone).
    has_picture: bool,
    token: Option<RegistrationToken>,
    timer: Option<RegistrationToken>,
    dead: bool,
}

type Shared = Rc<RefCell<Conn>>;

/// The socket's file for the fatal signals' handler: its path and identity.
/// And the process that made it: a child between its fork and its exec
/// runs the handler too, and must not remove it.
static FATAL_FILE: std::sync::OnceLock<(std::ffi::CString, u64, u64, libc::pid_t)> = std::sync::OnceLock::new();
/// The handlers before ours, by signal number (Rust's own for SIGSEGV and
/// SIGBUS: its report of a stack overflow).
static FATAL_OLD: std::sync::OnceLock<Vec<(i32, libc::sigaction)>> = std::sync::OnceLock::new();
const FATAL: [i32; 8] = [libc::SIGSEGV, libc::SIGBUS, libc::SIGILL, libc::SIGFPE, libc::SIGABRT, libc::SIGQUIT, libc::SIGHUP, libc::SIGSYS];

/// A death that skips `Drop` (a fault, an abort, a signal whose default is
/// to end the process; SIGTERM and SIGINT end the loop and come back
/// through `Drop`) still removes the socket's file, if it is still ours,
/// and then dies of the same signal. SIGKILL cannot be caught: the next
/// start takes the file over (`listen`), and the session's stop hook
/// removes it.
fn remove_on_fatal(file: &ControlFile) {
    let Ok(c) = std::ffi::CString::new(file.path.as_os_str().as_bytes()) else { return };
    // SAFETY: getpid cannot fail.
    let pid = unsafe { libc::getpid() };
    if FATAL_FILE.set((c, file.id.0, file.id.1, pid)).is_err() {
        return;
    }
    let mut old = Vec::new();
    for sig in FATAL {
        // SAFETY: a plain sigaction query and install at start-up; the
        // handler only calls async-signal-safe functions.
        unsafe {
            let mut prev: libc::sigaction = std::mem::zeroed();
            if libc::sigaction(sig, std::ptr::null(), &mut prev) != 0 || prev.sa_sigaction == libc::SIG_IGN {
                continue;
            }
            old.push((sig, prev));
        }
    }
    let _ = FATAL_OLD.set(old);
    for (sig, _) in FATAL_OLD.get().into_iter().flatten() {
        // SAFETY: as above.
        unsafe {
            let mut act: libc::sigaction = std::mem::zeroed();
            act.sa_sigaction = on_fatal as *const () as libc::sighandler_t;
            act.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK | libc::SA_NODEFER;
            libc::sigemptyset(&mut act.sa_mask);
            libc::sigaction(*sig, &act, std::ptr::null_mut());
        }
    }
}

extern "C" fn on_fatal(sig: i32, info: *mut libc::siginfo_t, _: *mut libc::c_void) {
    // SAFETY: getpid, lstat, unlink, sigaction and raise are async-signal-safe; the
    // statics were set before the handler was installed and are only read.
    unsafe {
        if let Some((path, dev, ino, pid)) = FATAL_FILE.get()
            && libc::getpid() == *pid
        {
            let mut st: libc::stat = std::mem::zeroed();
            if libc::lstat(path.as_ptr(), &mut st) == 0 && (st.st_dev as u64, st.st_ino as u64) == (*dev, *ino) {
                libc::unlink(path.as_ptr());
            }
        }
        // A fault raised by the processor (si_code above zero) goes back to
        // the handler before ours, which the faulting instruction meets
        // again on return; a signal sent by someone gets the default action
        // at once.
        let prev = FATAL_OLD.get().and_then(|o| o.iter().find(|(s, _)| *s == sig)).map(|(_, a)| *a);
        let from_fault = !info.is_null() && (*info).si_code > 0 && matches!(sig, libc::SIGSEGV | libc::SIGBUS | libc::SIGILL | libc::SIGFPE);
        match prev {
            Some(prev) if from_fault => {
                libc::sigaction(sig, &prev, std::ptr::null_mut());
            }
            _ => {
                let mut dfl: libc::sigaction = std::mem::zeroed();
                dfl.sa_sigaction = libc::SIG_DFL;
                libc::sigaction(sig, &dfl, std::ptr::null_mut());
                libc::raise(sig);
            }
        }
    }
}

pub fn listen(path: &Path, runtime: &Path, handle: &LoopHandle<'static, Comp>) -> std::io::Result<ControlFile> {
    let (listener, file) = socket_file::bind(path, runtime)?;
    remove_on_fatal(&file);
    let token: Rc<RefCell<Option<RegistrationToken>>> = Rc::default();
    let token2 = token.clone();
    let t = handle
        .insert_source(Generic::new(listener, Interest::READ, Mode::Level), move |_, listener, state| {
            loop {
                match listener.accept() {
                    Ok((stream, _)) => {
                        if state.control_conns >= MAX_CONNS {
                            continue; // dropped: closed at once
                        }
                        if let Err(e) = accept(stream, state) {
                            tracing::warn!("control client: {e}");
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(e) => {
                        // Out of descriptors, say: stop accepting for a
                        // second instead of spinning on a socket that stays
                        // readable.
                        tracing::warn!("control socket: {e}; paused for 1 s");
                        if let Some(t) = *token2.borrow() {
                            let _ = state.handle.insert_source(Timer::from_duration(Duration::from_secs(1)), move |_, _, state| {
                                let _ = state.handle.enable(&t);
                                TimeoutAction::Drop
                            });
                        }
                        return Ok(PostAction::Disable);
                    }
                }
            }
            Ok(PostAction::Continue)
        })
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    *token.borrow_mut() = Some(t);
    Ok(file)
}

fn accept(stream: UnixStream, state: &mut Comp) -> std::io::Result<()> {
    stream.set_nonblocking(true)?;
    let reg = stream.try_clone()?; // the registration's own handle: dropped with the source
    let conn: Shared = Rc::new(RefCell::new(Conn {
        stream,
        inbuf: Vec::new(),
        out: Vec::new(),
        sent: 0,
        read_eof: false,
        last_request: Instant::now(),
        answer_since: None,
        has_picture: false,
        token: None,
        timer: None,
        dead: false,
    }));
    // One registration, read and write, edge-triggered: each event reads
    // and writes until the socket would block.
    let c = conn.clone();
    let token = state
        .handle
        .insert_source(Generic::new(reg, Interest::BOTH, Mode::Edge), move |_, _, state| {
            on_event(&c, state);
            Ok(if c.borrow().dead { PostAction::Remove } else { PostAction::Continue })
        })
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    let c = conn.clone();
    let timer = state
        .handle
        .insert_source(Timer::from_duration(Duration::from_secs(1)), move |_, _, state| {
            let expired = {
                let c = c.borrow();
                if c.dead {
                    return TimeoutAction::Drop;
                }
                match c.answer_since {
                    Some(t) => t.elapsed() > DEADLINE,
                    None => c.last_request.elapsed() > IDLE,
                }
            };
            if expired {
                tracing::info!("control client closed: idle, or its answer not read in time");
                close(&c, state);
                return TimeoutAction::Drop;
            }
            TimeoutAction::ToDuration(Duration::from_secs(1))
        })
        .ok();
    {
        let mut c = conn.borrow_mut();
        c.token = Some(token);
        c.timer = timer;
    }
    state.control_conns += 1;
    Ok(())
}

fn on_event(conn: &Shared, state: &mut Comp) {
    {
        let mut c = conn.borrow_mut();
        if c.dead {
            return;
        }
        let mut chunk = [0u8; 4096];
        while !c.read_eof {
            match c.stream.read(&mut chunk) {
                Ok(0) => c.read_eof = true,
                Ok(n) => c.inbuf.extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => {
                    drop(c);
                    close(conn, state);
                    return;
                }
            }
            if c.inbuf.len() > MAX_REQUEST {
                drop(c);
                close(conn, state);
                return;
            }
        }
    }
    pump(conn, state);
}

/// Send what can be sent; if nothing is waiting, answer the next request
/// and come back on a later turn of the loop for the one after.
fn pump(conn: &Shared, state: &mut Comp) {
    if !flush(conn, state) {
        close(conn, state);
        return;
    }
    let line = {
        let mut c = conn.borrow_mut();
        if c.dead || !c.out.is_empty() {
            return;
        }
        // Blank lines are skipped in one pass.
        let start = c.inbuf.iter().position(|b| !b.is_ascii_whitespace()).unwrap_or(c.inbuf.len());
        c.inbuf.drain(..start);
        let Some(pos) = c.inbuf.iter().position(|b| *b == b'\n') else {
            let done = c.read_eof;
            drop(c);
            if done {
                close(conn, state);
            }
            return;
        };
        c.last_request = Instant::now();
        c.inbuf.drain(..=pos).collect::<Vec<u8>>()
    };
    let line = String::from_utf8_lossy(&line);
    let (answer, payload) = match serde_json::from_str::<Request>(line.trim()) {
        Ok(Request::Picture { .. }) if state.control_picture_busy => {
            (json!({"ok": false, "error": "busy: another picture is being sent"}), None)
        }
        Ok(req) => handle_request(state, req),
        Err(e) => (json!({"ok": false, "error": format!("bad request: {e}")}), None),
    };
    {
        let mut c = conn.borrow_mut();
        let mut bytes = answer.to_string().into_bytes();
        bytes.push(b'\n');
        if bytes.len() + payload.as_ref().map_or(0, Vec::len) > MAX_ANSWER {
            drop(c);
            tracing::warn!("control client dropped: the answer is too large");
            close(conn, state);
            return;
        }
        c.out = bytes;
        if let Some(p) = payload {
            c.out.extend_from_slice(&p);
            c.has_picture = true;
            state.control_picture_busy = true;
        }
        c.sent = 0;
        c.answer_since = Some(Instant::now());
    }
    if !flush(conn, state) {
        close(conn, state);
        return;
    }
    // The next request, on a later turn of the loop; woken, since an idle
    // callback alone waits for the next event.
    let c2 = conn.clone();
    state.handle.insert_idle(move |state| pump(&c2, state));
    state.loop_signal.wakeup();
}

/// Write what the socket takes now. False when the client is gone.
fn flush(conn: &Shared, state: &mut Comp) -> bool {
    let mut c = conn.borrow_mut();
    if c.dead {
        return true;
    }
    while c.sent < c.out.len() {
        let Conn { stream, out, sent, .. } = &mut *c;
        match stream.write(&out[*sent..]) {
            Ok(0) => return false,
            Ok(n) => c.sent += n,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return true,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return false,
        }
    }
    // All sent.
    c.out = Vec::new();
    c.sent = 0;
    c.answer_since = None;
    if std::mem::take(&mut c.has_picture) {
        state.control_picture_busy = false;
    }
    true
}

/// Forget the client: its queue is freed, its sources go, and its socket
/// with them.
fn close(conn: &Shared, state: &mut Comp) {
    let mut c = conn.borrow_mut();
    if c.dead {
        return;
    }
    c.dead = true;
    c.out = Vec::new();
    c.inbuf = Vec::new();
    if std::mem::take(&mut c.has_picture) {
        state.control_picture_busy = false;
    }
    // The shutdown wakes the connection's own source, which sees it dead
    // and removes itself (a source is not removed from outside while it may
    // be the one dispatching). The timer holds the connection too, so it goes
    // now and not at its next tick. (In the timer's own call as well: the
    // loop lets go of a source removed there once the call returns.)
    let _ = c.stream.shutdown(std::net::Shutdown::Both);
    c.token = None;
    if let Some(timer) = c.timer.take() {
        state.handle.remove(timer);
    }
    state.control_conns = state.control_conns.saturating_sub(1);
}

/// The part `rect` of an RGBA picture; all of it without one.
fn cut((w, h, data): (u32, u32, Vec<u8>), rect: Option<[i32; 4]>) -> (u32, u32, Vec<u8>) {
    let Some([x, y, cw, ch]) = rect else { return (w, h, data) };
    let (x0, y0) = (x.clamp(0, w as i32) as usize, y.clamp(0, h as i32) as usize);
    let (x1, y1) = (x.saturating_add(cw).clamp(0, w as i32) as usize, y.saturating_add(ch).clamp(0, h as i32) as usize);
    let (cw, ch) = (x1.saturating_sub(x0), y1.saturating_sub(y0));
    let mut out = Vec::with_capacity(cw * ch * 4);
    for row in y0..y0 + ch {
        let at = (row * w as usize + x0) * 4;
        out.extend_from_slice(&data[at..at + cw * 4]);
    }
    (cw as u32, ch as u32, out)
}

/// A rectangle of one screen, whose frames are counted for the check (`watch`).
pub(crate) struct Watched {
    screen: ScreenId,
    rect: [i32; 4],
    /// What it showed as the count began.
    before: Vec<u8>,
    /// For each frame since, how many of its pixels are other than those.
    differing: Vec<u32>,
}

fn watched_part(state: &mut Comp, screen: ScreenId, rect: [i32; 4]) -> Result<Vec<u8>, String> {
    state.picture(screen, false).map(|p| cut(p, Some(rect)).2)
}

/// A frame of `screen` was drawn.
pub(crate) fn frame_watched(state: &mut Comp, screen: ScreenId) {
    let Some(rect) = state.watched.as_ref().filter(|w| w.screen == screen).map(|w| w.rect) else { return };
    let Ok(now) = watched_part(state, screen, rect) else { return };
    let Some(w) = state.watched.as_mut() else { return };
    // (A picture holds some thousands of frames' worth of numbers at most.)
    if w.differing.len() < 4096 {
        let differing = now.as_chunks::<4>().0.iter().zip(w.before.as_chunks::<4>().0).filter(|(a, b)| a.iter().zip(b.iter()).any(|(a, b)| a.abs_diff(*b) > 2)).count();
        w.differing.push(differing as u32);
    }
}

fn handle_request(state: &mut Comp, req: Request) -> (Value, Option<Vec<u8>>) {
    // The requests that stand in for a device are the person's input, as
    // that device's events are (udev.rs, `of_the_person`).
    if state.test_input
        && matches!(
            req,
            Request::TestClick { .. }
                | Request::TestButton { .. }
                | Request::TestDrag { .. }
                | Request::TestMotion { .. }
                | Request::TestKey { .. }
                | Request::TestScroll { .. }
                | Request::TestHold { .. }
                | Request::TestPinch { .. }
                | Request::TestSwipe { .. }
        )
    {
        state.person_input(matches!(req, Request::TestKey { .. }));
    }
    let answer = match req {
        Request::Info => {
            let mode = state.screens[state.main_screen()].output.current_mode();
            json!({
                "ok": true,
                "pid": std::process::id(),
                "wayland_display": state.socket_name,
                "backend": state.backend.describe(),
                "output": {
                    "name": state.screens[state.main_screen()].output.name(),
                    "size": mode.map(|m| [m.size.w, m.size.h]),
                    "refresh_mhz": mode.map(|m| m.refresh),
                    "scale": state.screens[state.main_screen()].output.current_scale().fractional_scale(),
                },
                "dmabuf": state.dmabuf_global.is_some(),
                "uptime_ms": state.ms_since_start(),
                "shortcut_key": format!("{:?}", state.shortcut_key).to_lowercase(),
                // The core's speed asked for the thread that draws (speed.rs).
                "speed": {"full": state.speed.is_full, "calls": state.speed.calls, "wakes": state.speed.wakes},
                // Another session is in front, and how often who asked for a frame was answered then (unseen.rs).
                "behind": {"is": state.is_behind(), "wakes": state.unseen.wakes},
                // The signs of life that the service manager had (alive.rs).
                "alive": state.alive.report(),
                "grabs": {
                    "pointer": state.seat.get_pointer().is_some_and(|p| p.is_grabbed()),
                    "keyboard": state.seat.get_keyboard().is_some_and(|k| k.is_grabbed()),
                },
            })
        }
        Request::Input => state.taken_report(),
        Request::Windows => json!({"ok": true, "windows": windows(state)}),
        Request::Desktops => {
            let row = |s: ScreenId| {
                let ScreenState { output, row, .. } = &state.screens[s];
                json!({"output": output.name(), "in_sight": row.in_sight().number(), "desktops": row.desktops().iter().map(|d| d.number()).collect::<Vec<_>>()})
            };
            let moving: Vec<String> = state.screens.ids().filter(|s| state.screens[*s].row.goes()).map(|s| state.screens[s].output.name()).collect();
            // Where each row is, in desktops from the first: under the fingers too.
            let at: Vec<f64> = state.screens.ids().map(|s| state.screens[s].row.place()).collect();
            json!({"ok": true, "rows": state.screens.ids().map(row).collect::<Vec<_>>(), "moving": moving, "at": at})
        }
        Request::Scale => json!({"ok": true, "outputs": state.screens.ids().map(|s| scale_report(state, s)).collect::<Vec<_>>()}),
        Request::DisplayProperties => {
            let mut v = state.backend.display_properties();
            v["ok"] = json!(true);
            v
        }
        Request::SetScale { output: Some(name), .. } if state.screen_named(&name).is_none() => {
            json!({"ok": false, "error": format!("no output {name:?}")})
        }
        Request::SetScale { way: Some(w), .. } if crate::scale::Way::parse(&w).is_none() => {
            json!({"ok": false, "error": "way is \"exact\" or \"shrink\""})
        }
        Request::SetScale { slow_frame_ms: Some(_), .. } if !state.test_input => json!({"ok": false, "error": "test input is off"}),
        Request::SetScale { scale, logical, way, nudge, slow_frame_ms, output } => {
            // (An unknown name was answered above.)
            let screen = output.and_then(|n| state.screen_named(&n)).unwrap_or_else(|| state.main_screen());
            let way = way.as_deref().and_then(crate::scale::Way::parse);
            // "default" is the screen's default size where it has one (sizes.rs), drawn the shrink way.
            let is_default = matches!(&scale, Some(Value::String(s)) if s == "default");
            let logical = logical.or_else(|| state.default_size(screen).filter(|_| is_default && nudge != Some(true) && way != Some(crate::scale::Way::Exact)));
            let scale = scale.filter(|_| !(is_default && logical.is_some()));
            let set = match (logical, &scale, way) {
                // An exact size in points.
                (Some(size), None, way) if nudge != Some(true) => state.set_size(screen, size, way),
                (Some(_), ..) => Err("logical is an exact size: it goes without scale and nudge".to_string()),
                // The way alone: the scale, or the size asked, as it is.
                (None, None, Some(way)) if nudge != Some(true) => state.set_way_asked(screen, way),
                (None, scale, way) => {
                    let want = match scale {
                        None if way.is_some() => Some(state.scale(screen)),
                        Some(Value::String(s)) if s == "default" => state.screens[screen].output.user_data().get::<crate::scale::Defaults>().map(|d| d.default),
                        Some(v) => v.as_f64(),
                        None => None,
                    };
                    // Nudged for the output's size: none, nothing to nudge for.
                    let px = crate::scale::mode_px(&state.screens[screen].output);
                    let want = want.ok_or_else(|| "scale is a number or \"default\"".to_string()).and_then(|s| match (nudge == Some(true), px) {
                        (false, _) => Ok(s),
                        (true, Some(px)) => Ok(crate::scale::nudge(s, px)),
                        (true, None) => Err("the output has no size to nudge for".to_string()),
                    });
                    want.and_then(|s| state.set_scale(screen, s, way))
                }
            };
            if set.is_ok() {
                state.keep_size(screen);
            }
            if let Some(ms) = slow_frame_ms {
                std::thread::sleep(std::time::Duration::from_millis(ms.min(5000)));
            }
            match set {
                Ok(s) => json!({"ok": true, "scale": s, "output": scale_report(state, screen)}),
                Err(e) => json!({"ok": false, "error": e}),
            }
        }
        Request::Touchpad => json!({"ok": true, "touchpad": touchpad_report(state)}),
        Request::PadReader => pad_reader_report(state),
        Request::SetPadReader { on, device } => match &mut state.backend {
            crate::backend::Backend::Udev(u) => match u.seat_input.switch(device.as_deref(), on) {
                Ok(()) => pad_reader_report(state),
                Err(e) => json!({"ok": false, "error": e}),
            },
            _ => json!({"ok": false, "error": "no input devices without a card"}),
        },
        Request::SetTouchpad { tap_to_click, tap_and_drag, natural_scrolling, disable_while_typing, default } => {
            let given = [tap_to_click, tap_and_drag, natural_scrolling, disable_while_typing];
            let any = given.iter().any(Option::is_some);
            let settings = match default {
                Some(true) if !any => Ok(crate::touchpad::Settings::DEFAULT),
                Some(_) => Err("default is true, and alone"),
                None if !any => Err("give tap_to_click, tap_and_drag, natural_scrolling or disable_while_typing (true or false), or default: true"),
                None => {
                    let mut s = state.touchpads.settings();
                    for (name, v) in crate::touchpad::Settings::NAMES.iter().zip(given) {
                        if let Some(on) = v {
                            s.set(name, on);
                        }
                    }
                    Ok(s)
                }
            };
            match settings {
                Ok(s) => {
                    state.set_touchpad(s);
                    json!({"ok": true, "touchpad": touchpad_report(state)})
                }
                Err(e) => json!({"ok": false, "error": e}),
            }
        }
        Request::CursorDebug { on } => {
            state.cursor_mark.on = on;
            tracing::info!("cursor debug mark {}", if on { "on" } else { "off" });
            state.schedule_redraw();
            json!({"ok": true, "cursor_debug": on})
        }
        Request::Scrolling => json!({"ok": true, "scrolling": scrolling_report(state)}),
        Request::Grips => json!({"ok": true, "grips": grips_report(state)}),
        Request::SetGrips { out, inside, corner_inside, corner_reach, corner_min, default, show } => {
            use crate::grips::Grips;
            let given = out.is_some() || inside.is_some() || corner_inside.is_some() || corner_reach.is_some() || corner_min.is_some();
            let cur = state.grips;
            let grips = match (default, given) {
                (Some(true), false) => Ok(Grips::DEFAULT),
                (Some(_), _) => Err("\"default\":true without the values, or any of out, inside, corner_inside, corner_reach, corner_min".to_string()),
                (None, false) if show.is_some() => Ok(cur),
                (None, false) => Err("give out, inside, corner_inside, corner_reach, corner_min, or several, or show".to_string()),
                (None, true) => {
                    let reach = match corner_reach {
                        None => Ok(cur.corner_reach),
                        Some(Value::String(s)) if s == "curve" => Ok(None),
                        Some(v) => v.as_f64().map(Some).ok_or_else(|| "corner_reach is a number of points, or \"curve\"".to_string()),
                    };
                    reach.and_then(|reach| {
                        Grips::new(
                            out.unwrap_or(cur.out),
                            inside.unwrap_or(cur.inside),
                            corner_inside.unwrap_or(cur.corner_inside),
                            reach,
                            corner_min.unwrap_or(cur.corner_min),
                        )
                    })
                }
            };
            match grips {
                Ok(g) => {
                    state.grips = g;
                    if let Some(on) = show {
                        state.grips_show = on;
                    }
                    tracing::info!("grips: {g:?}, shown {}", state.grips_show);
                    // The cursor over a still pointer follows at once, and
                    // the tint (drawn or taken away) at the next frame.
                    state.pointer_recheck = true;
                    state.schedule_redraw();
                    json!({"ok": true, "grips": grips_report(state)})
                }
                Err(e) => json!({"ok": false, "error": e}),
            }
        }
        Request::Alignment => json!({"ok": true, "alignment": alignment_report(state)}),
        Request::SetAlignment { hold, pass_speed, gap, default } => {
            let any = hold.is_some() || pass_speed.is_some() || gap.is_some();
            let cur = state.align;
            let align = match default {
                Some(true) if !any => Ok(crate::align::Align::DEFAULT),
                Some(_) => Err("default is true, and alone".to_string()),
                None if !any => Err("give hold, pass_speed or gap (numbers), or default: true".to_string()),
                None => crate::align::Align::new(
                    hold.unwrap_or(cur.hold),
                    pass_speed.unwrap_or(cur.pass_speed),
                    gap.unwrap_or(cur.gap as f64),
                ),
            };
            match align {
                Ok(a) => {
                    state.align = a;
                    tracing::info!("window alignment: hold {} pt, pass_speed {} pt/s, gap {} pt", a.hold, a.pass_speed, a.gap);
                    json!({"ok": true, "alignment": alignment_report(state)})
                }
                Err(e) => json!({"ok": false, "error": e}),
            }
        }
        Request::SetScrolling { gain, v_half, top, v_grow } => {
            let cur = state.scroll_feel;
            let others = v_half.is_some() || top.is_some() || v_grow.is_some();
            let given = |cur: crate::scroll::Feel, gain: f64| {
                crate::scroll::Feel::new(gain, v_half.unwrap_or(cur.v_half), top.unwrap_or(cur.top), v_grow.unwrap_or(cur.v_grow))
            };
            let feel = match gain {
                Some(Value::String(d)) if d == "default" && !others => Ok(crate::scroll::Feel::DEFAULT),
                Some(Value::String(_)) => Err("gain is a number, or \"default\" alone".to_string()),
                Some(g) => g.as_f64().ok_or_else(|| "gain is a number".to_string()).and_then(|g| given(cur, g)),
                None if others => given(cur, cur.gain),
                None => Err("give gain, v_half, top, v_grow, or several".to_string()),
            };
            match feel {
                Ok(f) => {
                    state.set_scroll_feel(f);
                    json!({"ok": true, "scrolling": scrolling_report(state)})
                }
                Err(e) => json!({"ok": false, "error": e}),
            }
        }
        Request::DesktopCorners => json!({"ok": true, "desktop_corners": state.corners_report()}),
        Request::FullScreenBar => json!({"ok": true, "full_screen_bar": state.full_screen_bar_report()}),
        Request::Wallpaper => {
            let (w, s) = (&state.wallpaper, state.backend.wallpaper_stats());
            json!({"ok": true, "wallpaper": {
                "shows": w.shows(), "color": w.color.map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}")),
                "size": [s.size.0, s.size.1], "makes": s.makes, "made_ms": s.made_ms,
                "pictures": w.pictures.iter().map(|p| [p.size.0, p.size.1]).collect::<Vec<_>>(),
                "loads": w.chosen.loads, "load_ms": w.chosen.load_ms, "failures": w.chosen.failures,
                "parts": w.parts, "part_ms": w.part_ms,
                "fading": w.fade.as_ref().map(|f| f.share), "fades": w.fades, "old": w.old.len(), "next": w.next.len(),
            }})
        }
        Request::Feed => json!({"ok": true, "feed": state.feed_report()}),
        Request::Launcher => json!({"ok": true, "launcher": state.launcher_report()}),
        Request::Switcher => json!({"ok": true, "switcher": state.switcher_row_report()}),
        Request::WordList => json!({"ok": true, "word_list": state.word_list_report()}),
        // Where the tool may open it, it needs no other way to be opened.
        Request::Lock if state.test_input || state.lock.opens_by_tool() => {
            state.lock_on(crate::lock::Event::Order, "the test tool asks for it");
            json!({"ok": true, "lock": state.lock.report()})
        }
        Request::Lock => match state.lock_order("the test tool asks for it") {
            Ok(()) => json!({"ok": true, "lock": state.lock.report()}),
            Err(why) => json!({"ok": false, "error": why}),
        }
        Request::Unlock if state.test_input || state.lock.opens_by_tool() => {
            state.lock_on(crate::lock::Event::Right, "the test tool opens it");
            json!({"ok": true, "lock": state.lock.report()})
        }
        Request::Unlock => json!({"ok": false, "error": "not here: only a password opens it"}),
        Request::VoiceSay { .. } if !state.test_input => json!({"ok": false, "error": "test input is off"}),
        Request::VoiceSay { text, lang } => json!({"ok": true, "said": state.voice_say(&text, &lang)}),
        Request::PersonalSetup => {
            let mut said = state.personal_setup_report();
            said["ok"] = true.into();
            said
        }
        Request::LockState => json!({
            "ok": true, "lock": state.lock.report(), "program": state.lock_program.report(), "question": state.asking_report(), "between": state.between.report(),
            "reader": state.reader_switch.is_enabled().then(|| state.reader_switch.is_on()),
            "layout": state.layouts.has().name, "move_pictures": state.backend.move_pictures(),
        }),
        Request::Material => json!({
            "ok": true, "drawn": state.material_global.drawn, "stats": state.backend.material_stats(),
            "fill": state.backend.material_fills(), "tint": state.tint.by.map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}")),
        }),
        Request::SetTint { color } => {
            let tint = match color.as_deref() {
                None => Ok(None),
                Some(c) => match c.strip_prefix('#').filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit())).and_then(|h| u32::from_str_radix(h, 16).ok()) {
                    Some(v) => Ok(Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])),
                    None => Err("color: #rrggbb, or null"),
                },
            };
            // The wallpaper's color is the wallpaper's to give: another is the check's alone.
            match tint.and_then(|t| if state.test_input { Ok(t) } else { Err("test input is off") }) {
                Err(e) => json!({"ok": false, "error": e}),
                Ok(tint) => {
                    state.set_tint(tint);
                    json!({"ok": true})
                }
            }
        }
        Request::Leaving => json!({"ok": true, "leaving": state.leaving.report()}),
        Request::Shares => json!({"ok": true, "shares": state.shares_report()}),
        Request::WindowPictures => json!({"ok": true, "window_pictures": state.window_pictures.report()}),
        Request::Entering => json!({"ok": true, "entering": state.entering.report()}),
        Request::HoldEntering { .. } if !state.test_input => json!({"ok": false, "error": "test input is off"}),
        Request::HoldEntering { ms } => {
            state.hold_entering(ms.map(std::time::Duration::from_millis));
            json!({"ok": true})
        }
        Request::HoldWallpaper { .. } if !state.test_input => json!({"ok": false, "error": "test input is off"}),
        Request::HoldWallpaper { ms } => {
            state.hold_wallpaper(ms.map(std::time::Duration::from_millis));
            json!({"ok": true})
        }
        Request::Ways => json!({"ok": true, "ways": state.ways.report()}),
        Request::HoldWays { .. } if !state.test_input => json!({"ok": false, "error": "test input is off"}),
        Request::HoldWays { ms } => {
            state.hold_ways(ms.map(std::time::Duration::from_millis));
            json!({"ok": true})
        }
        Request::HoldLeaving { .. } if !state.test_input => json!({"ok": false, "error": "test input is off"}),
        Request::LatePopups { .. } if !state.test_input => json!({"ok": false, "error": "test input is off"}),
        Request::LatePopups { ms } => {
            state.replaced.late = ms.map(std::time::Duration::from_millis);
            json!({"ok": true})
        }
        Request::HoldLeaving { ms } => {
            state.hold_leaving(ms.map(std::time::Duration::from_millis));
            json!({"ok": true})
        }
        Request::SetMaterial { on, freeze, fail, retry_ms, steps, reblur, last_step, stops_at_two, alone, fail_share, fail_waiting, scratch_limit } => {
            let freeze = match freeze.as_deref() {
                None => Ok(None),
                Some("auto") => Ok(Some(None)),
                Some("on") => Ok(Some(Some(true))),
                Some("off") => Ok(Some(Some(false))),
                Some(_) => Err("freeze: auto, on or off"),
            };
            // Failing every blur, and every fill in steps, are the check's alone.
            let checks = fail.is_some() || retry_ms.is_some() || steps.is_some() || fail_share.is_some() || fail_waiting.is_some() || scratch_limit.is_some();
            let freeze = if checks && !state.test_input { Err("fail, fail_share, fail_waiting, retry_ms, scratch_limit, steps: test input is off") } else { freeze };
            match freeze {
                Err(e) => json!({"ok": false, "error": e}),
                Ok(f) => {
                    // The desktop's choice: not one the blur's return would undo. On, while
                    // the blur is off for a failure, is left to its return (render.rs): the
                    // clients are not told on and then off again.
                    if !(on && state.material_global.off_for_failure) {
                        state.material_global.off_for_failure = false;
                        state.material_global.set_drawn(on);
                    }
                    if let Some(f) = f {
                        state.backend.set_material_freeze(f);
                    }
                    if let Some(fail) = fail {
                        state.backend.set_material_fail(fail);
                    }
                    if let Some(fail) = fail_share {
                        crate::blur::FAIL_SHARE.store(fail, Ordering::Relaxed);
                    }
                    if let Some(fail) = fail_waiting {
                        crate::blur::FAIL_WAITING.store(fail, Ordering::Relaxed);
                    }
                    if let Some(bytes) = scratch_limit {
                        crate::blur::SCRATCH_LIMIT.store(usize::try_from(bytes).unwrap_or(usize::MAX), Ordering::Relaxed);
                    }
                    if let Some(alone) = alone {
                        crate::blur::ALONE.store(alone, Ordering::Relaxed);
                    }
                    if let Some(steps) = steps {
                        state.backend.set_fills_in_steps(steps);
                    }
                    if let Some(ms) = retry_ms {
                        state.backend.set_material_retry(std::time::Duration::from_millis(ms.clamp(1, 600_000)));
                    }
                    let reblur = state.backend.material_reblur(reblur);
                    let last_step = state.backend.material_last_step(last_step);
                    let stops_at_two = state.backend.material_stops_at_two(stops_at_two);
                    state.backend.redraw_all();
                    state.schedule_redraw();
                    json!({"ok": true, "drawn": on, "reblur": reblur, "last_step": last_step, "stops_at_two": stops_at_two, "alone": crate::blur::ALONE.load(Ordering::Relaxed)})
                }
            }
        }
        Request::SetDesktopCorners { radius, corners } => {
            let max = crate::corners::RADIUS_MAX;
            let radius = match radius {
                None => Ok(state.screens[state.main_screen()].desktop_corners.radius),
                Some(Value::String(d)) if d == "default" => Ok(crate::decorations::FRAME_RADIUS),
                Some(v) => v
                    .as_u64()
                    .filter(|r| *r <= max as u64)
                    .map(|r| r as u32)
                    .ok_or_else(|| format!("radius is a whole number of points from 0 (off) to {max}, or \"default\"")),
            };
            let top_only = match corners.as_deref() {
                None => Ok(state.screens[state.main_screen()].desktop_corners.top_only),
                Some("all") => Ok(false),
                Some("top") => Ok(true),
                Some(_) => Err("corners is \"all\" or \"top\"".to_string()),
            };
            match (radius, top_only) {
                (Ok(r), Ok(t)) => {
                    let d = &state.screens[state.main_screen()].desktop_corners;
                    if (d.radius, d.top_only) != (r, t) {
                        tracing::info!("desktop corners: radius {r}, {}", if t { "top" } else { "all" });
                    }
                    for screen in state.screens.ids() {
                        let d = &mut state.screens[screen].desktop_corners;
                        (d.radius, d.top_only) = (r, t);
                    }
                    state.schedule_redraw();
                    json!({"ok": true, "desktop_corners": state.corners_report()})
                }
                (Err(e), _) | (_, Err(e)) => json!({"ok": false, "error": e}),
            }
        }
        Request::Frames { output } => match named_screen(state, output.as_deref()) {
            // `due`: something changed that no frame shows yet (`picture` reads the last one).
            Ok(screen) => json!({"ok": true, "frames": state.screens[screen].frames, "due": state.screens[screen].dirty, "uptime_ms": state.ms_since_start(), "held": state.held.report()}),
            Err(e) => json!({"ok": false, "error": e}),
        },
        Request::Watch { rect: Some(rect), output } => match named_screen(state, output.as_deref()) {
            Ok(screen) => match watched_part(state, screen, rect) {
                Ok(before) => {
                    state.watched = Some(Watched { screen, rect, before, differing: Vec::new() });
                    json!({"ok": true})
                }
                Err(e) => json!({"ok": false, "error": e}),
            },
            Err(e) => json!({"ok": false, "error": e}),
        },
        Request::Watch { rect: None, .. } => match state.watched.take() {
            Some(w) => json!({"ok": true, "differing": w.differing}),
            None => json!({"ok": false, "error": "nothing is watched"}),
        },
        Request::FrameCost { mode, age, output } => match named_screen(state, output.as_deref()) {
            Ok(screen) => state.frame_cost(screen, mode.as_deref(), age),
            Err(e) => json!({"ok": false, "error": e}),
        },
        Request::TestClick { .. } | Request::TestButton { .. } | Request::TestDrag { .. } | Request::TestMotion { .. } | Request::TestKey { .. } | Request::Close { .. } | Request::TestPiece { .. }
            | Request::TestScroll { .. }
            | Request::TestAxis { .. }
            | Request::TestHold { .. }
            | Request::TestPinch { .. }
            | Request::TestSwipe { .. }
            | Request::TestPieceClear
            | Request::TestMaxTexture { .. }
            | Request::TestDrawTime { .. }
            | Request::TestFailRenders { .. }
            | Request::TestScreenAdd { .. }
            | Request::TestScreenSet { .. }
            | Request::TestScreenRemove { .. }
            | Request::TestScreenLeaves { .. }
            | Request::TestScreenBack { .. }
            | Request::TestDesktopAdd { .. }
            | Request::TestDesktopGo { .. }
            | Request::TestRow { .. }
            | Request::TestShadow { .. }
            | Request::TestLookup { .. }
            | Request::TestQuietOver
            | Request::TestText { .. }
            | Request::TestTyping { .. }
            | Request::TestLock { .. }
            | Request::TestLockMove { .. }
            | Request::TestStall { .. }
            | Request::TestTopHeld { .. }
            | Request::TestRadius { .. }
            | Request::TestFocus { .. }
            | Request::TestPing { .. }
            | Request::TestKeysHeld { .. }
            | Request::TestIdle { .. }
            | Request::TestPlaces
            | Request::TestFront { .. }
            | Request::TestUnits { .. }
            | Request::TestTokens
            | Request::TestHandles
            | Request::TestLaunchedHold { .. }
            | Request::Bench { .. }
            if !state.test_input => {
            json!({"ok": false, "error": "test input is off"})
        }
        Request::TestClick { x, y, slow_frame_ms } => {
            use smithay::backend::input::{ButtonState, InputTime};
            const BTN_LEFT: u32 = 0x110;
            let pos = state.in_screens((x, y).into());
            state.test_pointer_to(pos, InputTime::now());
            state.button_input(BTN_LEFT, ButtonState::Pressed, InputTime::now());
            state.button_input(BTN_LEFT, ButtonState::Released, InputTime::now());
            if let Some(ms) = slow_frame_ms {
                // Held here, not in an idle callback after the frame's: a
                // renderer that flushes the clients while it draws would
                // then send the ping first and hide the fault on one
                // renderer only.
                std::thread::sleep(std::time::Duration::from_millis(ms.min(5000)));
            }
            json!({"ok": true})
        }
        Request::TestButton { x, y, state: which, button, still, time_us } => {
            use smithay::backend::input::{ButtonState, InputTime};
            const BTN_LEFT: u32 = 0x110;
            let time = time_us.map_or_else(InputTime::now, InputTime::from_micros);
            let pos = state.in_screens((x, y).into());
            let states: &[ButtonState] = match which.as_str() {
                "press" => &[ButtonState::Pressed],
                "release" => &[ButtonState::Released],
                "release-press" => &[ButtonState::Released, ButtonState::Pressed],
                _ => return (json!({"ok": false, "error": "state is press, release or release-press"}), None),
            };
            if still != Some(true) {
                state.test_pointer_to(pos, time);
            }
            for st in states {
                state.button_input(button.unwrap_or(BTN_LEFT), *st, time);
            }
            json!({"ok": true})
        }
        Request::TestIdle { slept_ms } => {
            state.away.test_slept += Duration::from_millis(slept_ms.unwrap_or(0));
            let (wakes, asked, awake) = state.idle.report();
            let (keepers, asks, stops) = state.awake.report();
            json!({"ok": true, "screen": state.unused.report(), "wakes": wakes, "asked": asked, "awake": awake, "keepers": keepers, "asks": asks, "stops": stops})
        }
        Request::TestPlaces => {
            let mut v = state.sessions.report();
            v["on_disk"] = json!(state.restore.is_kept());
            v["due"] = json!(v["due"] == true || state.restore.is_busy());
            v["restore"] = state.restore_report();
            v["ok"] = json!(true);
            v
        }
        Request::TestFront { shift } => {
            state.restore.test_shift = shift;
            state.restore_in_front();
            json!({"ok": true})
        }
        Request::TestUnits { entries, declarations, group, starts } => {
            let starts = starts.unwrap_or_else(|| state.awake.places.starts.clone());
            let declarations = declarations.unwrap_or_else(|| state.awake.places.declarations.clone());
            state.awake.places = crate::awake::Places { entries, declarations, declared: Default::default(), group, starts };
            json!({"ok": true})
        }
        Request::TestLookup { step } => {
            let c = state.lookup_check(step.max(1));
            json!({"ok": true, "points": c.points, "hits": c.hits, "passed": c.passed, "misplaced": c.misplaced, "differ": c.wrong.len(), "wrong": c.wrong.iter().take(5).collect::<Vec<_>>()})
        }
        Request::TestText { ask, field, finished, unfinished, marked } => {
            if let Some(ask) = ask {
                state.text_ask(ask);
            }
            let put = crate::text_input::Put { finished: &finished, unfinished: &unfinished, marked: marked.map(|[from, to]| from..to), is_typed: false };
            let is_put = field.map(|f| state.text_put(f, &put));
            let field = state.text_field().map(|f| {
                json!({"number": f.number, "secret": f.kind.is_secret, "sensitive": f.kind.is_sensitive, "refuses_emoji": f.kind.refuses_emoji,
                       "caret": f.caret.map(|c| [c.loc.x, c.loc.y, c.size.w, c.size.h])})
            });
            json!({"ok": true, "put": is_put, "field": field, "inputs": state.text.count()})
        }
        Request::TestTyping { added, list, without_sequences, on, method, how, saves_ms } => {
            state.typing.is_added = added.unwrap_or(state.typing.is_added);
            state.typing.saves_within = saves_ms.map(std::time::Duration::from_millis).or(state.typing.saves_within);
            if let Some(list) = list {
                state.typing_lists(list.into_iter().map(crate::typing::Way::Typing).collect());
            }
            if without_sequences {
                state.typing.accents = Default::default();
            }
            if let Some(on) = on {
                state.typing_turns(on.then_some(method.unwrap_or(crate::typing::Method::Small)));
            }
            if let (Some(how), Some(crate::typing::AskedOf::Small(small))) = (how, state.typing.asked_of.as_mut()) {
                small.how = how;
            }
            let t = &state.typing;
            let is_ready = !t.is_starting();
            let words = json!({"rows": t.words().rows, "marked": t.words().marked, "before": t.words().has_before, "after": t.words().has_after});
            json!({"ok": true, "added": t.is_added, "on": t.is_on(), "method": t.on(), "is_ready": is_ready, "starts": t.starts, "asked": t.asked, "waiting": t.waiting(), "is_busy": t.is_busy(), "is_late": t.is_late(), "is_app_reading": t.is_app_reading(), "runs": t.asked_of.is_some(), "words": words})
        }
        Request::TestLockMove { at, refused } => {
            state.hold_lock(at, refused);
            json!({"ok": true, "lock": state.lock.report()})
        }
        Request::TestLock { event } => {
            let event = match event.as_str() {
                "sleep" => crate::lock::Event::Sleep,
                "away" => crate::lock::Event::Away,
                "front" => crate::lock::Event::Front,
                "unused" => crate::lock::Event::Unused,
                _ => return (json!({"ok": false, "error": "event is sleep, away, front or unused"}), None),
            };
            state.lock_on(event, "the check");
            // As where a screen is taken back: its next frame is a whole one.
            if event == crate::lock::Event::Front {
                state.backend.redraw_all();
                state.schedule_redraw();
            }
            json!({"ok": true, "lock": state.lock.report()})
        }
        Request::TestQuietOver => {
            state.mode_quiet_over();
            json!({"ok": true})
        }
        Request::TestStall { ms } => {
            std::thread::sleep(std::time::Duration::from_millis(ms.min(5000)));
            json!({"ok": true})
        }
        Request::TestTopHeld { on } => {
            state.tops.held = on;
            json!({"ok": true})
        }
        Request::TestDrag { x, y, to_x, to_y } => {
            use smithay::backend::input::{ButtonState, InputTime};
            const BTN_LEFT: u32 = 0x110;
            state.test_pointer_to(state.in_screens((x, y).into()), InputTime::now());
            state.button_input(BTN_LEFT, ButtonState::Pressed, InputTime::now());
            state.test_pointer_to(state.in_screens((to_x, to_y).into()), InputTime::now());
            state.button_input(BTN_LEFT, ButtonState::Released, InputTime::now());
            json!({"ok": true})
        }
        Request::TestMotion { x, y, dx, dy, raw, raise, time_us } => {
            // To a place, or by an amount from where the pointer stands, as
            // the seat moves it for a touchpad's motion (udev.rs).
            let time = time_us.map_or_else(smithay::backend::input::InputTime::now, smithay::backend::input::InputTime::from_micros);
            let pos = match (x, y, dx, dy) {
                (Some(x), Some(y), None, None) => {
                    let pos = state.in_screens((x, y).into());
                    state.hold_follow();
                    state.test_pointer_to(pos, time);
                    // (A held pointer does not go where it is told.)
                    if state.hold.is_held() { state.seat.get_pointer().unwrap().current_location() } else { pos }
                }
                (None, None, Some(dx), Some(dy)) if dx.is_finite() && dy.is_finite() && dx.abs() <= 1e6 && dy.abs() <= 1e6 => {
                    // (As a device's motion, udev.rs: nothing on a dark screen.)
                    // (`raise`: that window comes on top just before, with no turn of the
                    // loop between: the pointer's focus has not followed yet.)
                    if let Some(w) = raise.and_then(|id| state.windows().find(|w| crate::state::win_id(w) == id).cloned()) {
                        state.raise_group(&w);
                    }
                    if !state.unused.only_lights {
                        let [ux, uy] = raw.unwrap_or([dx, dy]);
                        state.pointer_moves((dx, dy).into(), (ux, uy).into(), time);
                    }
                    state.seat.get_pointer().unwrap().current_location()
                }
                _ => return (json!({"ok": false, "error": "x and y, or dx and dy (numbers within a million)"}), None),
            };
            // What the pointer shows there (our cursor's name, null for a
            // client's own), whether a client has it, and a frame's edges
            // under it (T448: the shape and the press agree).
            let cursor = state.cursor_shown().0.map(|l| l.name);
            let client = state.seat.get_pointer().is_some_and(|p| p.current_focus().is_some());
            let edges = match state.window_hit(pos) {
                crate::decorations::WinHit::Frame(_, crate::decorations::Part::Edges(e)) => e,
                _ => 0,
            };
            json!({"ok": true, "cursor": cursor, "client": client, "edges": edges})
        }
        Request::TestKey { code, state: which, time_us } => {
            use smithay::backend::input::{InputTime, KeyState};
            // An evdev code; XKB's are 8 more.
            let key = smithay::input::keyboard::Keycode::new(code.saturating_add(8));
            let (press, release) = match which.as_deref() {
                None => (true, true),
                Some("press") => (true, false),
                Some("release") => (false, true),
                Some(_) => return (json!({"ok": false, "error": "state is press or release"}), None),
            };
            if press {
                state.key_input(key, KeyState::Pressed, time_us.map_or_else(InputTime::now, InputTime::from_micros));
            }
            if release {
                state.key_input(key, KeyState::Released, InputTime::now());
            }
            json!({"ok": true})
        }
        Request::TestScroll { source, dx, dy, v120_x, v120_y, time_us, edge_mm, natural, device } => {
            use smithay::backend::input::{AxisSource, InputTime};
            let source = match source.as_str() {
                "finger" => AxisSource::Finger,
                "continuous" => AxisSource::Continuous,
                "wheel" => AxisSource::Wheel,
                "wheel_tilt" => AxisSource::WheelTilt,
                _ => return (json!({"ok": false, "error": "source is finger, continuous, wheel or wheel_tilt"}), None),
            };
            let finite = |v: Option<f64>| v.is_none_or(|v| v.is_finite() && v.abs() <= 1e6);
            if ![dx, dy, v120_x, v120_y].into_iter().all(finite) {
                return (json!({"ok": false, "error": "amounts are numbers within a million"}), None);
            }
            let time = time_us.map_or_else(InputTime::now, InputTime::from_micros);
            let pad = (edge_mm.is_some() || device.is_some()).then(|| crate::edge_swipe::Pad {
                device: format!("test:{}", device.unwrap_or(0)),
                is_natural: natural.unwrap_or(false),
                said: edge_mm,
            });
            state.scroll_input(crate::scroll::Scroll { source, amount: [dx, dy], v120: [v120_x, v120_y], time, pad });
            json!({"ok": true})
        }
        Request::TestAxis { source, dx, dy, stop_x, stop_y, v120_y, time_us } => {
            use smithay::backend::input::{Axis, AxisSource, InputTime};
            use smithay::input::pointer::AxisFrame;
            let source = match source.as_str() {
                "finger" => AxisSource::Finger,
                "continuous" => AxisSource::Continuous,
                "wheel" => AxisSource::Wheel,
                _ => return (json!({"ok": false, "error": "source is finger, continuous or wheel"}), None),
            };
            let finite = |v: Option<f64>| v.is_none_or(|v| v.is_finite() && v.abs() <= 1e6);
            if ![dx, dy, v120_y].into_iter().all(finite) {
                return (json!({"ok": false, "error": "amounts are numbers within a million"}), None);
            }
            let time = time_us.map_or_else(InputTime::now, InputTime::from_micros);
            let mut frame = AxisFrame::new(time).source(source);
            if let Some(v) = dx {
                frame = frame.value(Axis::Horizontal, v);
            }
            if let Some(v) = dy {
                frame = frame.value(Axis::Vertical, v);
                if let Some(d) = v120_y {
                    frame = frame.v120(Axis::Vertical, d as i32);
                }
            }
            if stop_x == Some(true) {
                frame = frame.stop(Axis::Horizontal);
            }
            if stop_y == Some(true) {
                frame = frame.stop(Axis::Vertical);
            }
            let pointer = state.seat.get_pointer().unwrap();
            pointer.axis(state, frame);
            pointer.frame(state);
            json!({"ok": true})
        }
        Request::TestHold { phase, fingers, cancelled, time_us, device } => {
            use crate::scroll::{Kind, Step};
            let step = match (phase.as_str(), fingers, cancelled) {
                ("begin", Some(n @ 1..=5), None) => Step::Begin { fingers: n },
                ("end", None, c) => Step::End { cancelled: c.unwrap_or(false) },
                _ => return (json!({"ok": false, "error": "phase begin with fingers 1 to 5, or end with cancelled or not"}), None),
            };
            let time = time_us.map_or_else(smithay::backend::input::InputTime::now, smithay::backend::input::InputTime::from_micros);
            state.gesture_input(&format!("test:{}", device.unwrap_or(0)), Kind::Hold, step, time);
            json!({"ok": true})
        }
        Request::TestPinch { phase, fingers, cancelled, scale, turn, dx, dy, time_us, device } => {
            use crate::scroll::{Kind, Step};
            let given = [scale, turn, dx, dy];
            let bare = given.iter().all(Option::is_none);
            let within = given.iter().flatten().all(|v| v.is_finite() && v.abs() <= 1e4) && scale.is_none_or(|s| s > 0.0);
            let step = match (phase.as_str(), fingers, cancelled) {
                ("begin", Some(n @ 2..=5), None) if bare => Step::Begin { fingers: n },
                ("change", None, None) if !bare && within => {
                    Step::Change { by: [dx.unwrap_or(0.0), dy.unwrap_or(0.0)], scale: scale.unwrap_or(1.0), turn: turn.unwrap_or(0.0) }
                }
                ("end", None, c) if bare => Step::End { cancelled: c.unwrap_or(false) },
                _ => {
                    let error = "phase begin with fingers 2 to 5, change with one of scale (above 0), turn, dx and dy, or end with cancelled or not";
                    return (json!({"ok": false, "error": error}), None);
                }
            };
            let time = time_us.map_or_else(smithay::backend::input::InputTime::now, smithay::backend::input::InputTime::from_micros);
            state.gesture_input(&format!("test:{}", device.unwrap_or(0)), Kind::Pinch, step, time);
            json!({"ok": true})
        }
        Request::TestSwipe { phase, fingers, cancelled, dx, dy, time_us, device } => {
            let time = time_us.map_or_else(smithay::backend::input::InputTime::now, smithay::backend::input::InputTime::from_micros);
            let device = format!("test:{}", device.unwrap_or(0));
            let by = [dx, dy].map(|v| v.unwrap_or(0.0));
            let is_way = dx.or(dy).is_some() && by.iter().all(|v| v.is_finite() && v.abs() <= 1e4);
            match (phase.as_str(), fingers, cancelled) {
                ("begin", Some(n @ 3..=5), None) if !is_way => state.swipe_begins(&device, n),
                ("change", None, None) if is_way => state.swipe_moves(&device, by, time),
                ("end", None, c) if !is_way => state.swipe_lifts(&device, c.unwrap_or(false), time),
                _ => return (json!({"ok": false, "error": "phase begin with fingers 3 to 5, change with dx or dy, or end with cancelled or not"}), None),
            }
            json!({"ok": true})
        }
        Request::TestPiece { kind, state: st, width, height, text, x, y, dark } => {
            let scale = state.draw_scale(state.main_screen());
            let px = |v: u32| (v as f64 * scale).round() as u32;
            let s120 = (scale * 120.0).round() as u32;
            let key = crate::painter::Key::new(kind, st, px(width), px(height), s120, if dark == Some(true) { crate::painter::Appearance::Dark } else { crate::painter::Appearance::Light }, text.as_deref().unwrap_or(""));
            match key {
                Some(key) => {
                    let at = smithay::utils::Rectangle::new((x, y).into(), (width as i32, height as i32).into());
                    state.painter_test_show(key, at);
                    json!({"ok": true})
                }
                None => json!({"ok": false, "error": "no such kind, or over its bound, or a state or text it does not take"}),
            }
        }
        Request::TestScreenAdd { width, height, refresh, scale } => match state.add_screen(width, height, refresh.unwrap_or(60), scale.unwrap_or(1.0)) {
            Ok(name) => json!({"ok": true, "output": name}),
            Err(e) => json!({"ok": false, "error": e}),
        },
        Request::TestScreenSet { output, width, height, refresh } => {
            match named_screen(state, Some(&output)).and_then(|screen| state.set_headless(screen, width, height, refresh)) {
                Ok(()) => json!({"ok": true}),
                Err(e) => json!({"ok": false, "error": e}),
            }
        }
        Request::TestScreenRemove { output } => match named_screen(state, Some(&output)).and_then(|screen| state.remove_screen(screen)) {
            Ok(()) => json!({"ok": true}),
            Err(e) => json!({"ok": false, "error": e}),
        },
        Request::TestScreenLeaves { output } => match named_screen(state, Some(&output)).and_then(|screen| {
            if state.held_gone(screen) { Ok(true) } else { state.remove_screen(screen).map(|()| false) }
        }) {
            Ok(is_held) => json!({"ok": true, "held": is_held}),
            Err(e) => json!({"ok": false, "error": e}),
        },
        Request::TestScreenBack { output } => match named_screen(state, Some(&output)) {
            Ok(screen) => json!({"ok": true, "held": state.held_back(screen)}),
            Err(e) => json!({"ok": false, "error": e}),
        },
        Request::TestDesktopAdd { output } => match named_screen(state, output.as_deref()) {
            Ok(screen) => {
                let row = &mut state.screens[screen].row;
                row.is_kept = true;
                json!({"ok": true, "desktop": row.add().number()})
            }
            Err(e) => json!({"ok": false, "error": e}),
        },
        Request::TestDesktopGo { desktop } => {
            match state.desktop_numbered(desktop).ok_or("no such desktop").and_then(|to| state.go_to_desktop(to, crate::row::Going::AtOnce)) {
                Ok(()) => json!({"ok": true}),
                Err(e) => json!({"ok": false, "error": e}),
            }
        }
        Request::TestRow { output, at } => match named_screen(state, output.as_deref()).and_then(|screen| state.row_stands(screen, at).map_err(String::from)) {
            Ok(()) => json!({"ok": true}),
            Err(e) => json!({"ok": false, "error": e}),
        },
        Request::TestDrawTime { ms, once, output } => match output.map(|name| named_screen(state, Some(&name))).transpose() {
            Ok(screen) => {
                state.backend.set_draw_time(screen, ms.min(1000), once == Some(true));
                json!({"ok": true})
            }
            Err(e) => json!({"ok": false, "error": e}),
        },
        Request::TestFailRenders { n, output } => match output.map(|name| named_screen(state, Some(&name))).transpose() {
            Ok(screen) => {
                state.backend.set_fail_renders(screen, n);
                json!({"ok": true})
            }
            Err(e) => json!({"ok": false, "error": e}),
        },
        Request::TestMaxTexture { size } => {
            // Taken at the next frame, which this does not ask for.
            state.max_texture = size.clamp(1, crate::scale::SHRINK_MAX_SIDE as i32);
            json!({"ok": true})
        }
        Request::TestShadow { radius, active, dark, x, y } => {
            // At the scale the frame asks it at: the output's, or in the
            // shrink way the whole number composed at (T292).
            let scale = state.draw_scale(state.main_screen());
            let appearance = if dark == Some(true) { crate::painter::Appearance::Dark } else { crate::painter::Appearance::Light };
            // A large window's.
            match crate::frames::shadow_key(radius, active, scale, appearance, u32::MAX) {
                Some(key) => {
                    let side = key.width();
                    let pt = (side as f64 / scale).ceil() as i32;
                    // How far in from the picture's sides the window's edge is, in pixels, as the painter said.
                    let reach = state.painter.current(&key).map(|p| p.b);
                    state.painter.test_shown.retain(|(k, _)| *k != key);
                    state.painter_test_show(key, smithay::utils::Rectangle::new((x, y).into(), (pt, pt).into()));
                    json!({"ok": true, "side": side, "painted": reach.is_some(), "reach": reach})
                }
                None => json!({"ok": false, "error": "no shadow piece for this radius at this scale"}),
            }
        }
        Request::TestPieceClear => {
            state.painter.test_shown.clear();
            state.schedule_redraw();
            json!({"ok": true})
        }
        Request::CardTimes { mode, slow, calls } => {
            let is_set = mode.is_some() || slow.is_some() || calls.is_some();
            let scale = state.scale(state.main_screen());
            let set = is_set.then(|| (mode.unwrap_or_default(), slow == Some(true), (calls == Some(true)).then_some(scale)));
            json!({"ok": true, "times": state.backend.card_times(set)})
        }
        Request::Bench { frames, reblur, watched, output } => match shown_screen(state, output.as_deref())
            .and_then(|screen| state.bench_frames(screen, frames.min(500), reblur.unwrap_or(false), watched.unwrap_or(false)))
        {
            Ok(ms) => json!({"ok": true, "ms": ms}),
            Err(e) => json!({"ok": false, "error": e}),
        },
        Request::TestToken if matches!(state.backend, crate::backend::Backend::Headless(_)) => json!({"ok": true, "token": state.activation.press_token()}),
        Request::TestToken => json!({"ok": false, "error": "headless only"}),
        Request::TestTokens => json!({"ok": true, "tokens": state.activation.tokens()}),
        Request::TestHandles => {
            let (given, uses) = state.foreign.counts();
            json!({"ok": true, "given": given, "uses": uses})
        }
        Request::TestLaunchedHold { hold } => {
            crate::launched::HOLD.store(hold, Ordering::Relaxed);
            json!({"ok": true})
        }
        Request::TestFocus { id } => {
            let w = state.windows().chain(state.unmapped.iter()).find(|w| crate::state::win_id(w) == id).cloned();
            match w.as_ref().and_then(|w| w.toplevel()).map(|t| t.wl_surface().clone()) {
                Some(s) => {
                    let serial = smithay::utils::SERIAL_COUNTER.next_serial();
                    state.give_keyboard(Some(s), serial);
                    json!({"ok": true})
                }
                None => json!({"ok": false, "error": "no such window"}),
            }
        }
        Request::TestPing { id } => {
            let w = state.windows().chain(state.unmapped.iter()).find(|w| crate::state::win_id(w) == id).cloned();
            match w {
                Some(w) => {
                    state.ping_window(&w);
                    json!({"ok": true})
                }
                None => json!({"ok": false, "error": "no such window"}),
            }
        }
        Request::TestKeysHeld { on } => {
            let kb = state.seat.get_keyboard().unwrap();
            if on {
                let start = smithay::input::keyboard::GrabStartData { focus: kb.current_focus() };
                kb.set_grab(state, crate::grabs::HeldKeys(start), smithay::utils::SERIAL_COUNTER.next_serial());
            } else {
                kb.unset_grab(state);
            }
            json!({"ok": true})
        }
        Request::TestRadius { id, radius } => {
            let w = state.windows().find(|w| crate::state::win_id(w) == id).cloned();
            match w.as_ref().and_then(|w| w.user_data().get::<RefCell<crate::state::WinData>>()) {
                Some(d) => {
                    d.borrow_mut().radius = (radius > 0).then_some(radius);
                    state.schedule_redraw();
                    json!({"ok": true})
                }
                None => json!({"ok": false, "error": "no such window"}),
            }
        }
        Request::Close { id, quit } => {
            let w = state.windows().find(|w| crate::state::win_id(w) == id).cloned();
            match w {
                Some(w) => {
                    state.ping_window(&w);
                    if quit {
                        state.send_quit_close(&w);
                    } else {
                        state.send_close(&w);
                    }
                    json!({"ok": true})
                }
                None => json!({"ok": false, "error": "no such window"}),
            }
        }
        Request::Picture { .. } if !state.backend.is_active() => json!({"ok": false, "error": "the session is paused"}),
        Request::Picture { rect, output, captured } => {
            let screen = match shown_screen(state, output.as_deref()) {
                Ok(screen) => screen,
                Err(e) => return (json!({"ok": false, "error": e}), None),
            };
            match state.picture(screen, captured).map(|p| cut(p, rect)).and_then(|(w, h, data)| Ok((w, h, crate::render::encode_png(w, h, &data)?))) {
                Err(e) => json!({"ok": false, "error": e}),
                Ok((w, h, png)) => {
                    return (json!({"ok": true, "width": w, "height": h, "bytes": png.len(), "launcher_frames": state.launcher.frames()}), Some(png));
                }
            }
        }
    };
    (answer, None)
}

/// What `scale` says of the output.
/// The touchpads' settings, the defaults, and what they did on each
/// touchpad there is (none headless).
fn pad_reader_report(state: &Comp) -> Value {
    let crate::backend::Backend::Udev(u) = &state.backend else {
        return json!({"ok": false, "error": "no input devices without a card"});
    };
    let pads: Vec<Value> = u
        .seat_input
        .pads()
        .into_iter()
        .map(|p| json!({"device": p.device, "built_in": p.is_built_in, "reader": p.reader, "why_not": p.why_not, "fault": p.fault, "frames": p.frames}))
        .collect();
    json!({"ok": true, "all": u.seat_input.switch_is_all(), "pads": pads})
}

fn touchpad_report(state: &Comp) -> Value {
    let named = |s: crate::touchpad::Settings| {
        crate::touchpad::Settings::NAMES.iter().map(|n| (n.to_string(), json!(s.get(n)))).collect::<serde_json::Map<_, _>>()
    };
    let devices: Vec<Value> = state
        .touchpad_devices()
        .into_iter()
        .map(|(name, a)| {
            json!({"name": name, "applied": {
                "tap_to_click": a.tap_to_click, "tap_and_drag": a.tap_and_drag,
                "natural_scrolling": a.natural_scrolling, "disable_while_typing": a.disable_while_typing,
            }})
        })
        .collect();
    json!({"settings": named(state.touchpads.settings()), "default": named(crate::touchpad::Settings::DEFAULT), "devices": devices})
}

/// The feel of finger scrolling: its values and the defaults.
fn grips_report(state: &Comp) -> Value {
    let one = |g: crate::grips::Grips| {
        json!({
            "out": g.out, "inside": g.inside, "corner_inside": g.corner_inside,
            "corner_reach": g.corner_reach.map_or(json!("curve"), |r| json!(r)), "corner_min": g.corner_min,
        })
    };
    let mut v = one(state.grips);
    v["default"] = one(crate::grips::Grips::DEFAULT);
    v["show"] = json!(state.grips_show);
    v["units"] = json!("points, from the outline a person sees (grips.rs)");
    v
}

fn alignment_report(state: &Comp) -> Value {
    let (a, d) = (state.align, crate::align::Align::DEFAULT);
    json!({
        "hold": a.hold, "pass_speed": a.pass_speed, "gap": a.gap,
        "default": {"hold": d.hold, "pass_speed": d.pass_speed, "gap": d.gap},
        "units": "points of the pointer's travel (hold), points a second (pass_speed, 0: never), points (gap)",
    })
}

fn scrolling_report(state: &Comp) -> Value {
    let (f, d) = (state.scroll_feel, crate::scroll::Feel::DEFAULT);
    json!({
        "gain": f.gain, "v_half": f.v_half, "top": f.top, "v_grow": f.v_grow,
        "default": {"gain": d.gain, "v_half": d.v_half, "top": d.top, "v_grow": d.v_grow},
        "units": "v_half and v_grow in the input library's units a second (about 10.5 a millimeter of finger travel on a trackpad)",
    })
}

/// `named_screen`, for what is asked of its picture: there must be a screen.
fn shown_screen(state: &Comp, name: Option<&str>) -> Result<ScreenId, String> {
    named_screen(state, name).and_then(|s| if state.screens[s].is_dark { Err("there is no screen".into()) } else { Ok(s) })
}

/// The screen a command names; unnamed, the main one.
fn named_screen(state: &Comp, name: Option<&str>) -> Result<ScreenId, String> {
    match name {
        None => Ok(state.main_screen()),
        Some(n) => state.screen_named(n).ok_or_else(|| format!("no output {n:?}")),
    }
}

fn scale_report(state: &Comp, screen: ScreenId) -> Value {
    let scale = state.scale(screen);
    let mode = state.screens[screen].output.current_mode();
    let logical = state.output_rect(screen).size;
    let usable = state.usable_rect(screen);
    let d = state.screens[screen].output.user_data().get::<crate::scale::Defaults>();
    // The sizes offered (sizes.rs), with the one it starts at with nothing chosen.
    let default_size = state.default_size(screen);
    let sizes = d.zip(mode).map(|(d, m)| {
        let px = (m.size.w, m.size.h);
        let of_scale = ((f64::from(px.0) / d.default).ceil() as i32, (f64::from(px.1) / d.default).ceil() as i32);
        let default = default_size.unwrap_or(of_scale);
        let panel = crate::scale::Panel { px, ..d.panel };
        let max = i64::from(state.max_texture).min(crate::scale::SHRINK_MAX_SIDE);
        crate::sizes::offered(&panel, default, max).iter().map(|o| json!({"logical": [o.size.0, o.size.1], "default": o.is_default})).collect::<Vec<_>>()
    });
    json!({
        "name": state.screens[screen].output.name(),
        "scale": scale,
        "scale_120": (scale * 120.0).round() as u32,
        "whole": crate::scale::whole(state.draw_scale(screen)),
        "way": state.scale_way(screen).name(),
        "way_note": state.scale_way_note(screen),
        "drawn_at": state.draw_scale(screen),
        "asked_logical": state.asked_size(screen).map(|(w, h)| [w, h]),
        "pointer": state.seat.get_pointer().map(|p| { let at = p.current_location(); [at.x, at.y] }),
        "sizes": sizes.unwrap_or_default(),
        "steps": mode.map(|m| crate::scale::steps((m.size.w, m.size.h))).unwrap_or_default(),
        "size": mode.map(|m| [m.size.w, m.size.h]),
        "logical": [logical.w, logical.h],
        "at": [state.output_rect(screen).loc.x, state.output_rect(screen).loc.y],
        "usable": [usable.loc.x, usable.loc.y, usable.size.w, usable.size.h],
        "default": d.map(|d| default_size.zip(mode).and_then(|(s, m)| crate::scale::exact_scale((m.size.w, m.size.h), s).ok()).unwrap_or(d.default)),
        "default_size": default_size.map(|(w, h)| [w, h]),
        "why": d.map(|d| d.why.clone()),
        "physical_mm": d.and_then(|d| d.panel.mm).map(|(w, h)| [w, h]),
        "internal": d.map(|d| d.panel.internal),
    })
}

fn windows(state: &Comp) -> Vec<Value> {
    let focus = state.seat.get_keyboard().and_then(|k| k.current_focus());
    state
        .windows()
        .chain(state.unmapped.iter())
        .map(|w| {
            let tl = w.toplevel().unwrap();
            let (app_id, title) = with_states(tl.wl_surface(), |s| {
                let d = s.data_map.get::<XdgToplevelSurfaceData>().unwrap().lock().unwrap();
                (d.app_id.clone().unwrap_or_default(), d.title.clone().unwrap_or_default())
            });
            let loc = state.space.element_location(w);
            let size = crate::shape::own(w).size;
            // An app drawn smaller: its factor, and its size in its own points (app_scale.rs).
            let (factor, own) = (crate::app_scale::of_window(w), w.geometry().size);
            // The opaque region its surface committed (what the scene takes as hiding what is
            // behind it): ["add" or "sub", x, y, width, height] in surface points; null: none.
            let opaque = with_states(tl.wl_surface(), |s| {
                s.cached_state.get::<smithay::wayland::compositor::SurfaceAttributes>().current().opaque_region.clone()
            })
            .map(|r| {
                r.rects
                    .iter()
                    .map(|(k, r)| json!([if matches!(k, smithay::wayland::compositor::RectangleKind::Add) { "add" } else { "sub" }, r.loc.x, r.loc.y, r.size.w, r.size.h]))
                    .collect::<Vec<_>>()
            });
            let mapped = w.user_data().get::<RefCell<WinData>>().is_some_and(|d| d.borrow().mapped);
            json!({
                "id": win_id(w),
                "app_id": app_id,
                // Who its sandbox says it is (sandbox.rs); null: not in one.
                "sandbox": smithay::reexports::wayland_server::Resource::client(tl.wl_surface()).as_ref().and_then(crate::clients::app_of)
                    .map(crate::sandbox::App::told),
                "toolkit": crate::toolkit::learned(tl.wl_surface()).name(),
                "title": title,
                "mapped": mapped,
                // Its number (desktops.rs); null: it is not shown on any.
                "desktop": loc.map(|_| state.desktop_of(w).number()),
                "in_sight": state.space.is_in_sight(w),
                // It is in the dock, and `desktop` is where it goes back to (minimize.rs).
                "minimized": state.is_minimized(w),
                // By hiding its app: it is no item of the dock's.
                "hidden": state.is_hidden(w),
                "x": loc.map(|l| l.x), "y": loc.map(|l| l.y),
                "width": size.w, "height": size.h,
                "factor": factor, "own": [own.w, own.h],
                "focused": focus.as_ref() == Some(tl.wl_surface()),
                // Drawn as the active one: also while a layer surface has the keyboard.
                "active": tl.with_pending_state(|s| s.states.contains(smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State::Activated)),
                // Told that nobody sees it (desktops.rs).
                "suspended": tl.with_pending_state(|s| s.states.contains(smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State::Suspended)),
                "attention": w.user_data().get::<RefCell<WinData>>().is_some_and(|d| d.borrow().attention),
                // A person has seen it (restore.rs): what a check waits for.
                "seen": crate::sessions::with(w, |s| s.is_seen) == Some(true),
                "answering": state.answering(w),
                "paused": crate::paused::is_paused(tl.wl_surface()),
                "framed": state.frame_draws.contains_key(&win_id(w)),
                "decorated": crate::decorations::decorated(tl),
                "shape": state.shape_report(w),
                // What each kind of capture shows of it (capture.rs).
                "capture": crate::capture::Capture::ALL.iter().map(|&(c, name)| (name.to_string(), state.capture_of(w, c).report())).collect::<serde_json::Map<_, _>>(),
                // Light or dark by its picture (top_edge.rs).
                "top": state.top_report(w),
                "frame": state.frame_rect(w).map(|f| json!({"x": f.loc.x, "y": f.loc.y, "width": f.size.w, "height": f.size.h})),
                "maximized": crate::mode::mode_of(w) == crate::mode::Mode::Maximized,
                "mode": crate::mode::report(w),
                "untouched": crate::state::untouched_now(w),
                "was_on": w.user_data().get::<std::cell::RefCell<crate::state::WinData>>().and_then(|d| d.borrow().was_on.as_ref().map(|(name, at)| json!([name, at.x, at.y]))),
                "opaque": opaque,
                "dialog": state.dialog_report(w),
            })
        })
        .collect()
}

impl Comp {
    /// `pointer_to` for the requests that stand in for a device: on a dark screen the pointer
    /// stays, as a device's does (udev.rs).
    fn test_pointer_to(&mut self, pos: smithay::utils::Point<f64, smithay::utils::Logical>, time: smithay::backend::input::InputTime) {
        if !self.unused.only_lights {
            self.pointer_to(pos, time);
        }
    }
}
