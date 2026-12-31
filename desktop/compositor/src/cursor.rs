//! The pointer (T312, D83): our cursor set (kit/design/cursors/ours),
//! drawn by the painter at the output's scale and asked of it by name (a
//! piece of kind `cursor`), placed by its hot spot; the spinner cursors
//! turn from the painter's spinner sheet, as a stuck window's spinner
//! does. A client names a standard shape (cursor-shape-v1), and the near
//! names share one of ours (`ours`, and the table in docs/cursors.md); a
//! client's own surface cursor is drawn as it is. Without a painter, or
//! while a piece is being asked, ours from the theme on the image
//! (theme_cursor.rs); the built-in arrow below is the last way, where
//! that can not be read.

use smithay::backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer};
use smithay::input::pointer::CursorIcon;
use crate::screens::ScreenId;
use crate::test_hooks::{self, Hook};
use smithay::utils::{Physical, Point, Transform};

/// One of our cursors: its name in the set, its box in points (the
/// drawing's own size), and for a spinner cursor where its turning disc is
/// (`Spin`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub name: &'static str,
    pub size: (u32, u32),
    pub spin: Option<Spin>,
    /// Drawn by the spinner's cell alone (the wait cursor): no piece.
    pub cell_only: bool,
}

/// A spinner cursor's disc: its centre and its cell's side, in points.
/// The cell is the stuck window's spinner drawing (the wait cursor's), at
/// that side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spin {
    pub centre: (f64, f64),
    pub side: u32,
}

/// Our set's cursors and their boxes (the SVGs' own width and height).
pub(crate) const SET: [(&str, (u32, u32)); 23] = [
    ("default", (24, 24)),
    ("context-menu", (28, 40)),
    ("help", (28, 40)),
    ("pointer", (28, 28)),
    ("progress", (28, 40)),
    ("wait", (28, 28)),
    ("crosshair", (24, 24)),
    ("text", (24, 24)),
    ("alias", (28, 40)),
    ("copy", (28, 40)),
    ("not-allowed", (28, 40)),
    ("grab", (28, 28)),
    ("grabbing", (28, 28)),
    ("ew-resize", (24, 24)),
    ("ns-resize", (24, 24)),
    ("nesw-resize", (24, 24)),
    ("nwse-resize", (24, 24)),
    ("cell", (24, 24)),
    ("vertical-text", (24, 24)),
    ("move", (28, 28)),
    ("zoom-in", (24, 24)),
    ("zoom-out", (24, 24)),
    ("dnd-ask", (28, 40)),
];

/// Our cursor for a shape's CSS name: its own or a near one (the table in
/// docs/cursors.md), and the arrow for a name we do not know.
pub fn ours(css: &str) -> &'static str {
    match css {
        "e-resize" | "w-resize" | "col-resize" => "ew-resize",
        "n-resize" | "s-resize" | "row-resize" => "ns-resize",
        "ne-resize" | "sw-resize" => "nesw-resize",
        "nw-resize" | "se-resize" => "nwse-resize",
        "no-drop" => "not-allowed",
        "all-scroll" | "all-resize" => "move",
        other => SET.iter().find(|(n, _)| *n == other).map_or("default", |(n, _)| n),
    }
}

/// The look of one of our cursors by its name in the set (the arrow's for
/// a name not in it).
pub fn look(name: &str) -> Look {
    let (name, size) = SET.iter().copied().find(|(n, _)| *n == name).unwrap_or(SET[0]);
    let spin = match name {
        // The whole drawing turns: the cell fills its box.
        "wait" => Some(Spin { centre: (14.0, 14.0), side: 28 }),
        // The arrow with the disc of the wait cursor at nine tenths of its
        // size, centred at (15, 25): a cell of 25 points.
        "progress" => Some(Spin { centre: (15.0, 25.0), side: 25 }),
        _ => None,
    };
    Look { name, size, spin, cell_only: name == "wait" }
}

/// The cursor for a shape a client names.
pub fn for_icon(icon: CursorIcon) -> Look {
    look(ours(icon.name()))
}

/// The cursor of a resize from these edges (xdg_toplevel's bits: top 1,
/// bottom 2, left 4, right 8).
pub fn for_edges(edges: u32) -> &'static str {
    let (v, h) = (edges & 3 != 0, edges & 12 != 0);
    match (v, h) {
        (true, true) if (edges & 1 != 0) == (edges & 4 != 0) => "nwse-resize",
        (true, true) => "nesw-resize",
        (true, false) => "ns-resize",
        _ => "ew-resize",
    }
}

/// What the pointer shows this frame, made before the scene
/// (`Comp::cursor_prepare`): the piece and the spinner's cell, each with
/// its top-left corner from the pointer, in pixels, its size in points
/// and its buffer's in pixels. Empty: the scene draws the built-in arrow,
/// or a client's surface.
#[derive(Default)]
pub struct Draw {
    pub piece: Option<Shown>,
    pub cell: Option<Shown>,
}

/// The mark's side, in points.
pub const MARK_SIDE: i32 = 8;
/// The mark's corner from the hot spot, in points (below and to the right,
/// so that the hot spot itself stays visible).
pub const MARK_GAP: i32 = 2;

/// Where the pointer's picture comes from, for the debug mark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    /// Ours by name: a client named it (cursor-shape), or it is the
    /// compositor's own (over no client, a grab): blue.
    Named,
    /// A client's picture recognized as one of ours (recognize.rs): green.
    Recognized,
    /// A client's picture drawn as it sent it (not recognized, recognition
    /// off, or our drawing not ready): magenta.
    AsSent,
}

impl Source {
    pub fn color(self) -> [f32; 4] {
        match self {
            Source::Named => [0.0, 0.4, 1.0, 1.0],
            Source::Recognized => [0.0, 0.8, 0.0, 1.0],
            Source::AsSent => [1.0, 0.0, 1.0, 1.0],
        }
    }
}

/// The cursor debug mark (T106): off unless switched on; when on, a square
/// of `MARK_SIDE` points below and right of the hot spot, in the colour of
/// where the pointer's picture comes from. Our own drawing, never part of
/// what a client sent. One buffer, kept: its colour changes in place.
pub struct Mark {
    pub on: bool,
    pub shown: Option<Source>,
    pub buf: smithay::backend::renderer::element::solid::SolidColorBuffer,
}

impl Default for Mark {
    fn default() -> Self {
        Mark {
            on: test_hooks::var(Hook::CursorDebug).as_deref() == Some("on"),
            shown: None,
            buf: smithay::backend::renderer::element::solid::SolidColorBuffer::new((MARK_SIDE, MARK_SIDE), Source::AsSent.color()),
        }
    }
}

/// A picture of the pointer's: the buffer, its corner from the pointer
/// (pixels), its size in points and in pixels.
pub type Shown = (MemoryRenderBuffer, Point<i32, Physical>, (i32, i32), (i32, i32));

/// `#` outline, `.` fill, anything else transparent. The hot spot is the
/// top-left pixel.
const ARROW: [&str; 19] = [
    "#           ",
    "##          ",
    "#.#         ",
    "#..#        ",
    "#...#       ",
    "#....#      ",
    "#.....#     ",
    "#......#    ",
    "#.......#   ",
    "#........#  ",
    "#.........# ",
    "#......#####",
    "#...#..#    ",
    "#..# #..#   ",
    "#.#  #..#   ",
    "##    #..#  ",
    "#     #..#  ",
    "       #..# ",
    "       ###  ",
];

/// The arrow at an integer scale, as a buffer the renderers can draw.
pub fn arrow(scale: i32) -> MemoryRenderBuffer {
    let scale = scale.max(1) as usize;
    let (w, h) = (ARROW[0].len(), ARROW.len());
    let (bw, bh) = (w * scale, h * scale);
    let mut px = vec![0u8; bw * bh * 4];
    for (y, row) in ARROW.iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            // Argb8888 is B, G, R, A in memory (little endian), premultiplied.
            let v: [u8; 4] = match c {
                b'#' => [0, 0, 0, 255],
                b'.' => [255, 255, 255, 255],
                _ => continue,
            };
            for dy in 0..scale {
                for dx in 0..scale {
                    let i = ((y * scale + dy) * bw + x * scale + dx) * 4;
                    px[i..i + 4].copy_from_slice(&v);
                }
            }
        }
    }
    MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (bw as i32, bh as i32), scale as i32, Transform::Normal, None)
}

impl crate::state::Comp {
    /// The cursor the pointer shows now, by our name: a grab of ours names
    /// its own (a resize its edge's, a move the arrow); over no client's
    /// surface, ours (a frame's edge its resize shape, else the arrow);
    /// over a client's, the shape it names, or the kind of ours its surface
    /// is a picture of. None for a client's own surface or a hidden
    /// pointer.
    /// And where it comes from (for the debug mark); None with it: nothing
    /// is shown.
    pub(crate) fn cursor_shown(&self) -> (Option<Look>, Option<Source>) {
        use smithay::input::pointer::CursorImageStatus;
        if let Some(name) = self.grab_cursor {
            return (Some(look(name)), Some(Source::Named));
        }
        let Some(pointer) = self.seat.get_pointer() else { return (None, None) };
        if pointer.current_focus().is_none() {
            // (On a locked screen there is no window under it.)
            let hit = (!self.input_is_taken()).then(|| self.window_hit(pointer.current_location()));
            let l = look(match hit {
                Some(crate::decorations::WinHit::Frame(_, crate::decorations::Part::Edges(e))) => for_edges(e),
                _ => "default",
            });
            return (Some(l), Some(Source::Named));
        }
        match &self.cursor_status {
            CursorImageStatus::Hidden => (None, None),
            CursorImageStatus::Named(icon) => (Some(for_icon(*icon)), Some(Source::Named)),
            // A picture from our theme: ours of that kind, as if named
            // (recognize.rs, D218).
            CursorImageStatus::Surface(s) => match self.pictures.recognize(s, self.cursor_mark.on) {
                Some(kind) => (Some(look(kind)), Some(Source::Recognized)),
                None if crate::render::cursor_surface_ok(s) => (None, Some(Source::AsSent)),
                None => (Some(look("default")), Some(Source::AsSent)),
            },
        }
    }

    /// Before each frame (frames.rs): the cursor's piece and a spinner
    /// cursor's cell, asked of the painter at the output's scale. True if
    /// the cell turns (a sheet, motion not reduced): the next frame is
    /// asked for.
    /// On a commit: a cursor surface's buffer offset (wl_surface.offset, or
    /// attach's x and y before version 5) moves its hot spot by minus the
    /// offset, as wl_pointer.set_cursor says (T382). Smithay at our pin
    /// leaves the offset in the surface's state and does not fold it. Every
    /// surface that has the cursor role is followed, shown or not, so that
    /// the hot spot is right when it is shown again. The offset is the
    /// client's number, near as all are (`numbers.rs`; a hot spot that far
    /// off is then not drawn, `render::cursor_surface_ok`).
    pub(crate) fn cursor_commit(&mut self, surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface) {
        use smithay::{input::pointer::CursorImageSurfaceData, wayland::compositor::{SurfaceAttributes, with_states}};
        with_states(surface, |states| {
            let Some(data) = states.data_map.get::<CursorImageSurfaceData>() else { return };
            let Some(d) = states.cached_state.get::<SurfaceAttributes>().current().buffer_delta.take() else { return };
            if let Ok(mut attrs) = data.lock() {
                attrs.hotspot = crate::numbers::moved(attrs.hotspot, (-d.x, -d.y).into());
            }
        });
    }

    pub(crate) fn cursor_prepare(&mut self, screen: ScreenId, scale: f64, s120: u32) -> bool {
        self.cursor_draw = Draw::default();
        self.cursor_mark.shown = None;
        // Off the output nothing of the pointer is drawn, nor asked.
        if self.scene_pointer(screen).is_none() {
            return false;
        }
        let (look, source) = self.cursor_shown();
        let turning = match look {
            Some(l) => self.cursor_build(screen, l, scale, s120),
            None => false,
        };
        // Recognized, but ours not drawn yet (the painter's piece not
        // ready): the client's picture is what shows.
        let source = match source {
            Some(Source::Recognized) if self.cursor_draw.piece.is_none() && self.cursor_draw.cell.is_none() => Some(Source::AsSent),
            s => s,
        };
        if self.cursor_mark.on
            && let Some(src) = source
        {
            if self.cursor_mark.buf.color() != src.color().into() {
                self.cursor_mark.buf.set_color(src.color());
            }
            self.cursor_mark.shown = Some(src);
        }
        turning
    }

    /// Our drawing of `l` into `cursor_draw`: the painter's; where it has
    /// none to give, the theme's. True if it turns: the next frame is asked
    /// for.
    fn cursor_build(&mut self, screen: ScreenId, l: Look, scale: f64, s120: u32) -> bool {
        let painted = self.cursor_painted(screen, l, scale, s120);
        if let Some((draw, turns, true)) = painted {
            self.cursor_draw = draw;
            return turns;
        }
        if let Some(turns) = self.cursor_themed(l, scale) {
            return turns;
        }
        // No theme: a spinner's ring made in code, if that is all there is
        // (else nothing of ours, and `pointer` draws as before).
        let Some((draw, turns, _)) = painted else { return false };
        self.cursor_draw = draw;
        turns
    }

    /// The painter's drawing of `l`, whether it turns, and whether all of it
    /// is the painter's (false: a spinner's ring made in code). None while a
    /// piece is missing: a cursor of two parts (the progress arrow and its
    /// spinner) is never shown with one alone.
    fn cursor_painted(&mut self, screen: ScreenId, l: Look, scale: f64, s120: u32) -> Option<(Draw, bool, bool)> {
        let px = |pt: f64| (pt * scale).round() as i32;
        let mut draw = Draw::default();
        // The hot spot, in pixels from the box's corner: the piece's, or
        // the disc's centre for the wait cursor (no piece).
        let mut hot = None;
        if !l.cell_only {
            let (w, h) = (px(l.size.0 as f64).max(1) as u32, px(l.size.1 as f64).max(1) as u32);
            let key = crate::painter::Key::new(crate::painter::CURSOR, 0, w, h, s120, crate::painter::Appearance::Light, l.name)?;
            self.painter.want(&key);
            let (buf, a, b) = self.painter.cursor(&key)?;
            draw.piece = Some((buf, Point::from((-a, -b)), (l.size.0 as i32, l.size.1 as i32), (w as i32, h as i32)));
            hot = Some((a, b));
        }
        let Some(spin) = l.spin else { return Some((draw, false, true)) };
        let side = px(spin.side as f64).clamp(1, crate::painter::SPINNER_CELL_MAX as i32) as u32;
        let (buf, sheet) = self.spinner_cell(screen, true, side, s120)?;
        let (cx, cy) = (px(spin.centre.0), px(spin.centre.1));
        let (hx, hy) = hot.unwrap_or((cx, cy));
        let corner = Point::from((cx - side as i32 / 2 - hx, cy - side as i32 / 2 - hy));
        draw.cell = Some((buf, corner, (spin.side as i32, spin.side as i32), (side as i32, side as i32)));
        Some((draw, sheet && !self.reduced_motion, sheet))
    }

    /// The theme's picture of `l` into `cursor_draw`, whole (a spinner
    /// cursor's disc is in it); None if the theme has none. True if it turns.
    fn cursor_themed(&mut self, l: Look, scale: f64) -> Option<bool> {
        let cursor = self.cursor_theme.cursor(l.name, scale)?;
        let turns = cursor.turns() && !self.reduced_motion;
        let ms = if turns { self.start.elapsed().as_millis() as u64 } else { 0 };
        let f = cursor.at(ms);
        // The box in pixels, as the painter is asked for it; the hot spot goes with the picture's size.
        let px = |pt: u32| (pt as f64 * scale).round().max(1.0);
        let hot = |v: i32, out: f64, of: i32| (v as f64 * out / of as f64).round() as i32;
        let corner = Point::from((-hot(f.hot.0, px(l.size.0), f.size.0), -hot(f.hot.1, px(l.size.1), f.size.1)));
        self.cursor_draw = Draw { piece: Some((f.buf.clone(), corner, (l.size.0 as i32, l.size.1 as i32), f.size)), cell: None };
        Some(turns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_edges() {
        // Ours by their own names, the near names, and the arrow for a name we do not know.
        for n in SET.iter().map(|(n, _)| *n) {
            assert_eq!(ours(n), n);
        }
        let near = [("e-resize", "ew-resize"), ("col-resize", "ew-resize"), ("n-resize", "ns-resize"), ("row-resize", "ns-resize"), ("ne-resize", "nesw-resize"), ("sw-resize", "nesw-resize"), ("nw-resize", "nwse-resize"), ("se-resize", "nwse-resize"), ("no-drop", "not-allowed"), ("all-scroll", "move"), ("all-resize", "move")];
        for (css, want) in near {
            assert_eq!(ours(css), want, "{css}");
        }
        // Every shape a client can name (cursor-shape version 2: the CSS
        // names and its own two) has a cursor of its own or a near one.
        let shapes = ["context-menu", "help", "pointer", "progress", "wait", "cell", "crosshair", "text", "vertical-text", "alias", "copy", "move", "no-drop", "not-allowed", "grab", "grabbing", "e-resize", "n-resize", "ne-resize", "nw-resize", "s-resize", "se-resize", "sw-resize", "w-resize", "ew-resize", "ns-resize", "nesw-resize", "nwse-resize", "col-resize", "row-resize", "all-scroll", "zoom-in", "zoom-out", "dnd-ask", "all-resize"];
        for css in shapes {
            assert_ne!(ours(css), "default", "{css}");
        }
        for unknown in ["", "constructor"] {
            assert_eq!(ours(unknown), "default", "{unknown}");
        }
        // xdg_toplevel's edges: top 1, bottom 2, left 4, right 8.
        assert_eq!([1, 2, 4, 8].map(for_edges), ["ns-resize", "ns-resize", "ew-resize", "ew-resize"]);
        assert_eq!([5, 10, 9, 6].map(for_edges), ["nwse-resize", "nwse-resize", "nesw-resize", "nesw-resize"]);
        // The spinner cursors and their discs.
        assert_eq!(look("wait").spin, Some(Spin { centre: (14.0, 14.0), side: 28 }));
        assert!(look("wait").cell_only && !look("progress").cell_only);
        assert_eq!(look("nothing such").name, "default");
    }
}
