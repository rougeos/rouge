//! Surfaces: elements that show pictures made outside the tree, by another process or another
//! graphics API, replaced over time. A web view is the first user: the engine draws the page in
//! its own processes and hands each frame over as a shared GPU texture.
//!
//! A surface element (kind `surface`, prop `source`) is placed, clipped, rounded, faded,
//! transformed and covered by the tree like any other element. Its pictures and its input do
//! not go through the tree: a producer asks the backend for the [`SurfaceHost`] of a source
//! name, attaches a [`SurfaceClient`], which gets the element's size and input, and presents
//! frames through the [`SurfaceHold`] it is given for it. Both sides run on the drawing thread
//! unless noted, so input reaches the producer without a round trip through the interface.
//!
//! Nothing here names a renderer or a producer (specs/13-app-framework.md, section 2).
//! `docs/web-view.md` describes the web view built on it.

use std::ffi::c_void;
use std::sync::Arc;

/// The size the element is drawn at: its layout size in points, and the display's scale. A
/// producer renders `width * scale` by `height * scale` pixels.
#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct SurfaceSize {
    pub width: f32,
    pub height: f32,
    pub scale: f32,
}

impl SurfaceSize {
    /// The size in device pixels, rounded as the backend draws it.
    pub fn pixels(&self) -> (u32, u32) {
        ((self.width * self.scale).round().max(1.0) as u32, (self.height * self.scale).round().max(1.0) as u32)
    }
}

/// How a frame's colour channels relate to its alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alpha {
    /// Every pixel is opaque; alpha is ignored.
    Opaque,
    /// Colour is multiplied by alpha (a compositor's output: a browser engine's, for one).
    Premultiplied,
    Straight,
}

/// One plane of a Linux dmabuf.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DmabufPlane {
    pub fd: i32,
    pub offset: u32,
    pub stride: u32,
}

/// How a YCbCr picture's numbers make colours. RGB pictures have nothing of the kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct YuvColor {
    pub matrix: Matrix,
    /// Luma and chroma take all of their numbers (0 to 255 in 8 bits), not the television's part (16 to 235).
    pub is_full_range: bool,
    /// Kept for later (high dynamic range): a backend draws every picture as sRGB for now.
    pub transfer: Transfer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Matrix {
    Bt601,
    #[default]
    Bt709,
    Bt2020,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Transfer {
    #[default]
    Sdr,
    Pq,
    Hlg,
}

/// How a picture is turned to be seen as it was meant: mirrored left to right first, if it is, then turned
/// clockwise by quarters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Turn {
    /// 0 to 3.
    pub quarters: u8,
    pub is_mirrored: bool,
}

/// The shape of one pixel: as wide to as high.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelShape {
    pub wide: u32,
    pub high: u32,
}

impl Default for PixelShape {
    fn default() -> Self {
        PixelShape { wide: 1, high: 1 }
    }
}

/// How a frame's pixels make the picture that is seen. The default: RGB, as they lie.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Form {
    pub turn: Turn,
    pub pixel: PixelShape,
    pub color: YuvColor,
}

impl Form {
    /// The size that a picture of `width` by `height` pixels is seen at: its pixels' shape first, then the turn.
    pub fn seen(&self, width: u32, height: u32) -> (u32, u32) {
        let PixelShape { wide, high } = self.pixel;
        let width = (u64::from(width) * u64::from(wide.max(1)) + u64::from(high.max(1)) / 2) / u64::from(high.max(1));
        let width = width.clamp(1, u64::from(u32::MAX)) as u32;
        if self.turn.quarters % 2 == 1 { (height, width) } else { (width, height) }
    }
}

/// Where a frame's pixels are. The handle is lent for the duration of
/// [`SurfaceHold::present`] only: a producer's buffers come from a pool it reuses as soon as
/// the call returns, so the backend copies or holds what it needs before returning (each
/// backend documents which). Colour is sRGB-encoded BGRA, 8 bits a channel.
#[derive(Clone, Copy, Debug)]
pub enum FrameHandle<'a> {
    /// macOS: an `IOSurfaceRef`.
    IoSurface(*mut c_void),
    /// Linux: dmabuf planes with a DRM fourcc and format modifier. The file descriptors stay
    /// the producer's.
    Dmabuf { fourcc: u32, modifier: u64, planes: &'a [DmabufPlane] },
    /// Any platform: pixels in memory, `stride` bytes a row (a software-rendered producer).
    Bgra { data: &'a [u8], stride: u32 },
    /// Any platform: 8-bit YCbCr 4:2:0 in memory, a plane of luma and one of chroma, Cb and Cr in turn. The
    /// frame's width and height are even.
    Nv12 { luma: &'a [u8], luma_stride: u32, chroma: &'a [u8], chroma_stride: u32 },
}

/// One frame for a surface.
#[derive(Clone, Copy, Debug)]
pub struct Frame<'a> {
    pub handle: FrameHandle<'a>,
    /// Size in device pixels.
    pub width: u32,
    pub height: u32,
    pub alpha: Alpha,
    pub form: Form,
}

/// Which picture of a surface a frame is for. A page's own popups (a `select`'s list, a date
/// picker) arrive as a second picture, drawn above the first at [`SurfaceHold::popup`]'s place.
#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Layer {
    Main,
    Popup,
}

/// The pointer shape a producer asks for while the pointer is over its surface, or an element
/// shows while the pointer is over it or pressing it (the `cursor-*` classes, `Style::cursor`).
/// Names follow CSS's `cursor` values (`col-resize`); a name not known here is the default arrow.
#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum Cursor {
    Pointer,
    Text,
    VerticalText,
    Wait,
    Progress,
    Help,
    Crosshair,
    Move,
    Grab,
    Grabbing,
    NotAllowed,
    ColResize,
    RowResize,
    EwResize,
    NsResize,
    NeswResize,
    NwseResize,
    ZoomIn,
    ZoomOut,
    Copy,
    Alias,
    ContextMenu,
    Cell,
    None,
    /// The arrow. Last, so that it can stand for every name not known here.
    #[default]
    #[serde(other)]
    Default,
}

/// A page's own pointer picture (CSS `cursor: url(…)`), checked by [`CursorPicture::new`]: a producer and the
/// backend take no other, as a page chooses all of it.
#[derive(Clone, PartialEq)]
pub struct CursorPicture {
    width: u32,
    height: u32,
    hot: [u32; 2],
    scale: f32,
    bgra: Vec<u8>,
}

impl CursorPicture {
    /// The longest side in points, as the engine's own limit.
    pub const POINTS: f32 = 128.0;
    /// The longest side in pixels.
    pub const PIXELS: u32 = 256;
    /// The pixels to a point that a picture may have.
    pub const SCALES: std::ops::RangeInclusive<f32> = 0.5..=4.0;

    /// How many bytes a picture of these numbers has, or `None` for numbers that no picture may have. Asked before
    /// room is made for one.
    pub fn bytes(width: u32, height: u32, scale: f32) -> Option<usize> {
        let side = |v: u32| (1..=Self::PIXELS).contains(&v) && (1.0..=Self::POINTS).contains(&(v as f32 / scale));
        if !Self::SCALES.contains(&scale) || !side(width) || !side(height) {
            return None;
        }
        (width as usize).checked_mul(height as usize)?.checked_mul(4)
    }

    /// `bgra`: BGRA with colour multiplied by alpha, row after row with no gap. `hot`: the pointer's pixel, moved
    /// inside the picture where it lies outside. `None` for a picture out of bounds or not as long as it says.
    pub fn new(width: u32, height: u32, hot: [i64; 2], scale: f32, bgra: Vec<u8>) -> Option<CursorPicture> {
        if Self::bytes(width, height, scale)? != bgra.len() {
            return None;
        }
        let inside = |at: i64, side: u32| at.clamp(0, i64::from(side) - 1) as u32;
        Some(CursorPicture { width, height, hot: [inside(hot[0], width), inside(hot[1], height)], scale, bgra })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// The pointer's pixel.
    pub fn hot(&self) -> [u32; 2] {
        self.hot
    }

    /// Pixels to a point.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    pub fn bgra(&self) -> &[u8] {
        &self.bgra
    }
}

/// Mouse buttons.
#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Button {
    Primary,
    Secondary,
    Middle,
    Back,
    Forward,
}

/// Modifier keys held during an input event.
#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    /// Command on macOS, the Windows or Super key elsewhere.
    pub meta: bool,
}

/// Where a wheel or trackpad scroll is.
#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum WheelPhase {
    Began,
    Moved,
    Ended,
    /// Coasting after the fingers lifted: the system's momentum, its first movement, those after it and its
    /// end. Where only `Momentum` is given, the platform does not say where it starts and ends.
    MomentumBegan,
    Momentum,
    MomentumEnded,
}

/// A key, by what it does rather than by where it is.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Key {
    /// A key that types: its text with the modifiers the layout applied (`"a"`, `"A"`, `"é"`).
    Text(String),
    Enter,
    Tab,
    Backspace,
    Delete,
    Escape,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Space,
    /// A function key, 1 to 24.
    F(u8),
    Other,
}

/// Input over or into a surface, in the element's own points (top-left origin), before any
/// scrolling of the framework's: a wheel's deltas go to the producer as they came.
///
/// A web engine in a program of its own is sent these in these words (kit-web, `line`), so a name
/// here is not changed: a test there holds them.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Input {
    PointerMove { x: f32, y: f32, mods: Mods },
    PointerLeave,
    Button { x: f32, y: f32, button: Button, down: bool, clicks: u32, mods: Mods },
    /// `dx`, `dy` in points, positive moving the content right and down (the fingers'
    /// direction with natural scrolling). `precise`: a trackpad's point deltas rather than a
    /// notched wheel's.
    Wheel { x: f32, y: f32, dx: f32, dy: f32, precise: bool, phase: WheelPhase, mods: Mods },
    /// A key went down or up while the surface had the keyboard. `native` is the platform's
    /// own key code (a macOS virtual key code, an evdev code on Linux), 0 if unknown; `text` is
    /// what the key types, if anything.
    Key { key: Key, down: bool, repeat: bool, mods: Mods, native: u32, text: Option<String> },
    /// Text from the platform's input method, committed.
    Commit { text: String },
    /// The input method's composition in progress (empty to clear it); `cursor` in characters. `parts`: how the
    /// method splits it, if it says.
    Compose {
        text: String,
        cursor: usize,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parts: Vec<Part>,
    },
    /// The surface gained or lost the keyboard.
    Focus { on: bool },
}

/// A part of a composition, from one character to before another. The chosen one is what the input method's list
/// is about.
#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub from: usize,
    pub to: usize,
    pub is_chosen: bool,
}

/// Where a producer's text goes now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caret {
    /// Where the input method's list goes, in the surface's points: left, top, width, height. A place outside
    /// the surface is moved to its nearest edge.
    pub place: [f32; 4],
    /// A password's: no input method gets to read it.
    pub is_secret: bool,
}

/// Comes with a frame whose pixels the producer lends for longer than the call, and is dropped when
/// nothing reads them any more: after a newer frame took its place and the graphics card is done
/// with it, or at once for a frame that is copied or cannot be shown. Then the producer may draw into
/// them again. Any thread drops it, also from within [`SurfaceHold::present`] and its other calls, so its
/// `drop` waits for nothing that their caller holds, and calls nothing of the hold.
pub type Lent = Box<dyn Send>;

/// What draws the app's windows, for a producer that goes about its pictures otherwise where the
/// computer draws them in software.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Painter {
    /// No backend says: tests, a program without windows.
    Unsaid,
    /// A backend will, once a window has been drawn.
    NotYet,
    Card,
    Software,
}

static PAINTER: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn painter() -> Painter {
    match PAINTER.load(std::sync::atomic::Ordering::Relaxed) {
        1 => Painter::NotYet,
        2 => Painter::Card,
        3 => Painter::Software,
        _ => Painter::Unsaid,
    }
}

/// The backend's word. `NotYet` takes back nothing that is known.
pub fn set_painter(painter: Painter) {
    use std::sync::atomic::Ordering::Relaxed;
    match painter {
        Painter::Unsaid => {}
        Painter::NotYet => _ = PAINTER.compare_exchange(0, 1, Relaxed, Relaxed),
        Painter::Card => PAINTER.store(2, Relaxed),
        Painter::Software => PAINTER.store(3, Relaxed),
    }
}

/// What a backend gives a producer for one surface. Methods may be called from any thread.
pub trait SurfaceHost: Send + Sync {
    /// Gives the surface to a producer: its client gets each new size, and the input. The size that the
    /// element has already is [`SurfaceHost::size`]. Whoever had the surface before has it no more, and its
    /// popup, cursor and caret are gone. Its last picture stays until there is a newer one.
    fn attach(self: Arc<Self>, client: Arc<dyn SurfaceClient>) -> Arc<dyn SurfaceHold>;
    /// The element's current size, once it has been laid out.
    fn size(&self) -> Option<SurfaceSize>;
    /// Takes the surface from this client, also when its hold is stopped or nobody has it any more: the last
    /// picture stays, and the client is told nothing more. Does nothing when the surface has another by now.
    fn leave(&self, client: &dyn SurfaceClient);
}

/// A producer's hold on a surface: what it shows there, and says of it. Methods may be called from any
/// thread. Once the hold has ended, by [`SurfaceHold::stop`], by [`SurfaceHold::end`] or because the surface was
/// given to another, none of them does anything, and a call that is under way is through or comes to nothing.
/// How long a producer may take over a key's press before it is taken not to answer, and for how long after
/// the press its being unused still counts (`docs/web-view.md`, "Keys over a page").
pub const PAGE_ANSWER: std::time::Duration = std::time::Duration::from_secs(2);

pub trait SurfaceHold: Send + Sync {
    /// Shows a frame. The handle is valid during the call only (see [`FrameHandle`]). Without `lent`
    /// so are the pixels, as far as the producer says; a backend that reads them later may then
    /// read what the producer has drawn since.
    fn present(&self, layer: Layer, frame: Frame<'_>, lent: Option<Lent>);
    /// Where the popup picture goes, in the surface's points, or `None` to hide it. What lies outside the
    /// surface is not drawn.
    fn popup(&self, rect: Option<[f32; 4]>);
    /// The pointer shape over the surface. It takes the place of a picture.
    fn cursor(&self, cursor: Cursor);
    /// A picture of the producer's own as the pointer over the surface, until [`SurfaceHold::cursor`] is said. The
    /// backend shows it only while the whole of it lies over the surface, with nothing of the app's over it, and
    /// the arrow otherwise.
    fn cursor_picture(&self, _picture: CursorPicture) {}
    /// The producer had no use for the key press that it was given under this number ([`SurfaceClient::press`]):
    /// the window's commands get it.
    fn unused(&self, _press: u64) {}
    /// The producer's page does not answer any more: whether it used the presses from this number on is not
    /// known.
    fn silent(&self, _since: u64) {}
    /// It answers again.
    fn answers(&self) {}
    /// The producer gave up the keyboard (Tab past its last control, Shift-Tab past its
    /// first): move focus to the next (or previous) element of the window.
    fn focus_next(&self, forward: bool);
    /// That the producer takes text now, or no more. While it does and the surface has the keyboard, it is sent
    /// what an input method makes.
    fn caret(&self, caret: Option<Caret>);
    /// `tell` is called, on any thread, each time a dmabuf of this hold cannot be shown: the graphics card
    /// does not take its format, or it was made on another card. A producer that can, goes on with pictures in
    /// memory. It waits for nothing and calls nothing of the hold.
    fn when_refused(&self, _tell: Box<dyn Fn() + Send + Sync>) {}
    /// Takes the last picture away, whoever's it was.
    fn clear(&self);
    /// Puts plain text on the clipboard, for the producer's answer to [`SurfaceClient::edit`]. `then` is told
    /// whether the clipboard took it, or is dropped without being called.
    fn copy(&self, _text: String, _then: Box<dyn FnOnce(bool) + Send>) {}
    /// What the producer shows is another document now, or is shown to nobody: input that was on its way to the
    /// one before, such as the momentum after a flick, stops.
    fn moved_on(&self) {}
    /// Ends the hold: the last picture stays, and nothing else that this producer showed. Its client is still told
    /// of each size and input, until it leaves ([`SurfaceHost::leave`]) or the surface is given to another.
    fn stop(&self);
    /// As [`SurfaceHold::stop`], and the client is told nothing more either.
    fn end(&self);
}

/// What the person asks of the text of a producer that takes edits ([`SurfaceClient::takes_edits`]), by its key or
/// from a menu. Paste is not one: its text comes by [`SurfaceClient::paste`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    Copy,
    Cut,
    SelectAll,
    Undo,
    Redo,
}

/// What a producer gives a surface. Called on the drawing thread; must not block.
pub trait SurfaceClient: Send + Sync {
    /// The element's drawn size or scale changed. The producer renders at the new size; until
    /// its next frame arrives the backend keeps the last one in place (it does not stretch).
    fn resized(&self, size: SurfaceSize);
    fn input(&self, input: Input);
    /// A key press that the app's commands would take if the producer has no use for it. The producer is given
    /// it, as by [`Self::input`], and may say later that it had none ([`SurfaceHold::unused`], with `number`).
    fn press(&self, _number: u64, input: Input) {
        self.input(input);
    }
    /// Whether the producer is to be asked which sideways strokes it has no use for ([`Self::is_free_stroke`]).
    fn takes_free_strokes(&self) -> bool {
        false
    }
    /// The first movement of a sideways stroke of the fingers over the element. The producer is given it, as by
    /// [`Self::input`], and says whether it has no use for the stroke, which is then for what is around the
    /// element. Unlike the rest it may wait for that, a moment; with no answer by then the stroke is the producer's.
    fn is_free_stroke(&self, movement: Input) -> bool {
        self.input(movement);
        false
    }
    /// Whether a key pressed on the element is for the producer. If not, it does in the app what a key
    /// does that no element uses: Tab moves on.
    fn takes_keys(&self) -> bool {
        true
    }
    /// Whether the producer has text that the person copies and pastes (a web page). Its Copy, Cut and Paste keys are
    /// then not sent to it as keys: the app does them, through [`SurfaceClient::edit`] and
    /// [`SurfaceClient::paste`].
    fn takes_edits(&self) -> bool {
        false
    }
    /// The person pressed the key of this, or chose it from a menu. For no other reason: a producer's text gets to
    /// the clipboard only as the answer to a call here ([`SurfaceHold::copy`]).
    fn edit(&self, _edit: Edit) {}
    /// The person pressed Paste, or chose it, and this is what the clipboard holds.
    fn paste(&self, _text: &str) {}
    /// Whether the producer's pictures are of a size of their own, a film's for one, and it takes nothing
    /// back. Then each is shown whole, as large as the element has room for, in its proportions and in the
    /// middle, and the element takes no pointer, keys or focus: they are for what is around it. Asked
    /// once, as the producer is given the surface.
    fn is_picture_only(&self) -> bool {
        false
    }
}

/// Runs a task on the drawing thread. Producers whose platform ties them to that thread (a
/// browser engine on macOS, whose UI thread is the main thread) post their work through it.
pub type UiTask = Box<dyn FnOnce() + Send>;
pub type PostUi = Arc<dyn Fn(UiTask) + Send + Sync>;
