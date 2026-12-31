//! The scene, the frame loop shared by both backends, and the picture.
//!
//! A frame is drawn only when something asked for one (a commit, the
//! pointer, a window moved): an idle desktop draws nothing and does not
//! wake. On the screen, frames are paced by page flips; headless, by a
//! timer at the output's refresh.

use std::{
    cell::Cell,
    collections::{HashSet, VecDeque},
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind, ContextId, ExportMem, Frame, FrameContext, ImportAll, ImportMem, Offscreen, Renderer, Texture, TextureFilter,
            damage::OutputDamageTracker,
            utils::{CommitCounter, DamageBag, DamageSet, DamageSnapshot, OpaqueRegions, RendererSurfaceStateUserData},
            gles::{GlesRenderer, GlesTexture},
            pixman::{PixmanRenderer, PixmanTexture},
            element::{
                AsRenderElements, Element, Id, Kind, RenderElement, RenderElementStates,
                texture::TextureRenderElement,
                solid::SolidColorRenderElement,
                utils::CropRenderElement,
                memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
                surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
            },
        },
    },
    reexports::wayland_protocols::wp::presentation_time::server::wp_presentation_feedback,
    desktop::{
        LayerMap, LayerSurface, PopupKind, PopupManager, Window, layer_map_for_output,
        utils::{
            OutputPresentationFeedback, surface_presentation_feedback_flags_from_states,
            surface_primary_scanout_output, take_presentation_feedback_surface_tree, update_surface_primary_scanout_output,
            with_surfaces_surface_tree,
        },
    },
    input::pointer::{CursorImageStatus, CursorImageSurfaceData},
    output::Output,
    reexports::calloop::{
        Interest, Mode, PostAction,
        generic::Generic,
        timer::{TimeoutAction, Timer},
    },
    utils::{Buffer as BufferCoords, Logical, Physical, Point, Rectangle, Scale, Size, Transform},
    wayland::shell::wlr_layer::Layer,
    wayland::compositor::{SurfaceAttributes, SurfaceData, with_states},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
};

use smithay::reexports::pixman;

use crate::app_scale::{AppSurface, Placed};
use crate::blur::MaterialDraw;
use crate::edge::{Beside, Black};
use crate::damage::{App, Counted};
use crate::screens::ScreenId;
use crate::session;
use crate::state::Comp;

/// How often a surface shown nowhere gets its frame callbacks.
pub(crate) const FRAME_THROTTLE: Duration = Duration::from_secs(1);

/// When a surface's frame callbacks were last sent (time since start).
#[derive(Clone, Copy)]
struct LastFrame(Duration);

fn last_frame(states: &SurfaceData) -> &Cell<Option<LastFrame>> {
    states.data_map.insert_if_missing(|| Cell::new(None::<LastFrame>));
    states.data_map.get().unwrap()
}

/// A surface that no screen shows: the callbacks it waits for go out, unless its last ones did less
/// than `apart` ago. Then, when they do.
fn answer_unseen(states: &SurfaceData, time: Duration, apart: Duration) -> Option<Duration> {
    let mut attrs = states.cached_state.get::<SurfaceAttributes>();
    let pending = &mut attrs.current().frame_callbacks;
    if pending.is_empty() {
        return None;
    }
    let last = last_frame(states);
    let due = last.get().map_or(Duration::ZERO, |l| l.0 + apart);
    if time < due {
        return Some(due);
    }
    for cb in pending.drain(..) {
        cb.done(time.as_millis() as u32);
    }
    // All sent: nothing is owed until it asks again, and its commit is looked at.
    last.set(Some(LastFrame(time)));
    None
}

fn earlier(a: Option<Duration>, b: Option<Duration>) -> Option<Duration> {
    a.into_iter().chain(b).min()
}

/// The screens whose last pass showed a surface through a material's blur alone
/// (`seen_through`), a bit for each (`ScreenId::bit`): one screen's pass says nothing of another's.
#[derive(Default)]
struct SeenThrough(Cell<u8>);

/// The output a surface is told of the frames of: where the last pass showed it, or `output`,
/// which is `screen`'s, where only a material's blur of its last pass did. What keeps the screen on (awake.rs) and which popups can
/// leave (leaving.rs) ask where it is itself shown, not this.
fn frame_output(surface: &WlSurface, states: &SurfaceData, screen: ScreenId, output: &Output) -> Option<Output> {
    surface_primary_scanout_output(surface, states)
        .or_else(|| states.data_map.get::<SeenThrough>().is_some_and(|s| s.0.get() & screen.bit() != 0).then(|| output.clone()))
}

/// The elements no part of a pass shows, though the blur of a material that it does show reads
/// them: their surfaces are told of each frame like those on the screen. `elems` front to back,
/// as composed, the materials with their pictures; `states` what the pass showed of them. Where
/// everything a blur reads is itself shown, this costs a look at each element and no more.
fn seen_through<R>(elems: &[OutElem<R>], states: &RenderElementStates, size: Size<i32, Physical>, scale: f64) -> HashSet<Id>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut through = HashSet::new();
    let shown = |e: &OutElem<R>| states.element_was_presented(e.id().clone());
    // Front to back: a material that another's blur shows is behind it, so what its own blur
    // shows is looked at too.
    for (i, e) in elems.iter().enumerate() {
        if !matches!(e, OutElems::Material(_)) || !(shown(e) || through.contains(e.id())) {
            continue;
        }
        // Only a surface, or another material, is of any use to find.
        let read = crate::blur::read_by(elems, i, size, scale, |b| {
            matches!(b, OutElems::Surface(_) | OutElems::Crop(_) | OutElems::Rounded(_) | OutElems::Material(_)) && !shown(b) && !through.contains(b.id())
        });
        through.extend(read.into_iter().filter(|id| !states.element_was_presented(id.clone())));
    }
    through
}

/// What every pass is cleared to: seen with no wallpaper (wallpaper.rs).
pub const BG: [f32; 4] = [0.16, 0.18, 0.23, 1.0];

smithay::backend::renderer::element::render_elements! {
    pub OutElems<R> where R: ImportAll + ImportMem + RoundDraw + MaterialDraw;
    /// The cursor's arrow, the painter's pieces, frames' shadows and corners.
    Memory=MemoryRenderBufferRenderElement<R>,
    /// Clients' surfaces: windows, layers, popups, a cursor surface.
    Surface=Counted<AppSurface<R>>,
    /// A framed window's surfaces, cut to its body (frames.rs).
    Crop=Counted<CropRenderElement<AppSurface<R>>>,
    /// A fullscreen window's black backdrop (mode.rs).
    Solid=SolidColorRenderElement,
    /// A framed window's parts, on the pixels its one rule gives them
    /// (frames.rs, `snap`).
    Snapped=Snapped<MemoryRenderBufferRenderElement<R>>,
    /// A framed window's dark layer and backdrop, the same way.
    SnappedSolid=Snapped<SolidColorRenderElement>,
    /// A framed window's surfaces cut to its rounded rectangle on OpenGL
    /// ES (frames.rs, `Round`; T377).
    Rounded=Counted<Rounded<CropRenderElement<AppSurface<R>>>>,
    /// A rounded window's dark layer, cut the same.
    RoundedLayer=Rounded<Snapped<MemoryRenderBufferRenderElement<R>>>,
    /// A picture over the whole of a pass: the shrink way's, composed at the
    /// next whole scale (scale.rs), or the wallpaper (wallpaper.rs).
    Full=FullElement<<R as smithay::backend::renderer::RendererSuper>::TextureId>,
    /// A surface's material: the blur of what is behind it (blur.rs).
    Material=crate::blur::MaterialElement<<R as smithay::backend::renderer::RendererSuper>::TextureId>,
    /// What a surface asked its material to be filled with, tinted (fill.rs).
    Fill=crate::fill::FillElement<<R as smithay::backend::renderer::RendererSuper>::TextureId>,
    /// What lies beside the desktop's end edge, as far as that uncovers it (edge.rs).
    Beside=Counted<Beside<AppSurface<R>>>,
    /// The black behind it.
    Black=Black,
    /// A popup or a window that has gone, as its picture (leaving.rs).
    Leaving=crate::leaving::LeavingElement<<R as smithay::backend::renderer::RendererSuper>::TextureId>,
    /// A minimized window's small picture in the dock (pictures.rs).
    WindowPicture=Rounded<crate::leaving::LeavingElement<<R as smithay::backend::renderer::RendererSuper>::TextureId>>,
}

/// The scene's elements for a renderer.
pub type OutElem<R> = OutElems<R>;

/// What a scene is built from (fields of `Comp`, borrowed apart from the
/// backend that holds the renderer).
#[derive(Clone)]
pub struct SceneInput<'a> {
    pub space: &'a crate::placed::PlacedWindows,
    /// The desktop whose windows are meant, if it is out of sight; none: the one in sight.
    pub away: Option<crate::desktops::DesktopId>,
    /// The desktops seen while the row moves (row.rs); none at rest.
    pub cards: Vec<crate::row::CardAt>,
    /// Whose pass's windows are meant; none with one screen (screens.rs, `windows_shown`).
    pub of_screen: Option<ScreenId>,
    /// Windows slide to the desktop's side or back (way_back.rs): those away are drawn too.
    pub is_sliding: bool,
    /// Of those that slide, the ones drawn over the bar and the dock (way_back.rs, `way_back_over_the_bar`),
    /// and whether this is their part of the pass: the rest of the windows is drawn without them.
    pub over_bar: Vec<Window>,
    pub is_over_pass: bool,
    pub output: &'a Output,
    /// The scale the scene is composed at (`Comp::draw_scale`): the
    /// output's, or in the shrink way its next whole number.
    pub scale: f64,
    /// The largest picture side the shrink way may compose into: the
    /// renderer's own limit, within scale.rs's bound.
    pub max_side: i32,
    pub pointer: Option<Point<f64, Logical>>,
    /// The picture of the drag in progress, and its top left from the
    /// pointer in its app's points (drag.rs).
    pub drag: Option<(&'a WlSurface, Point<i32, Logical>)>,
    pub cursor: &'a CursorImageStatus,
    pub arrow: &'a MemoryRenderBuffer,
    /// Our cursor this frame, when the painter has drawn it (cursor.rs).
    pub ours: &'a crate::cursor::Draw,
    /// The cursor debug mark, when switched on (cursor.rs).
    pub mark: Option<&'a smithay::backend::renderer::element::solid::SolidColorBuffer>,
    /// The painter's pieces to draw, with where (painter.rs).
    pub pieces: &'a [crate::painter::Ready],
    /// Framed windows' shadows and corners, by window id (frames.rs).
    pub frames: &'a crate::frames::Draws,
    /// What is behind everything (wallpaper.rs).
    pub wallpaper: &'a crate::wallpaper::Wallpaper,
    /// The desktop's rounded corners (corners.rs), and the points reserved
    /// at the output's top edge, where their area starts.
    pub corners: &'a crate::corners::DesktopCorners,
    pub corners_top: i32,
    /// The end edge of that area, and what lies beside it (edge.rs): on the
    /// main screen, while there is any.
    pub edge: Option<&'a crate::edge::Edge>,
    /// Where the dock is while it hides (hiding.rs).
    pub hiding: &'a crate::hiding::Hiding,
    /// The question about the paused apps, if it is seen, and the scrim under it (paused.rs).
    pub paused: &'a crate::paused::Paused,
    /// The small pictures of the minimized windows (pictures.rs).
    pub pictures: &'a crate::pictures::WindowPictures,
    /// The windows on their way to the dock or back (to_dock.rs).
    pub ways: &'a crate::to_dock::Ways,
    /// The grips' tints, when shown (grips_show.rs).
    pub grip_tints: &'a crate::grips_show::Tints,
    /// Whether surfaces' materials are blurred (material.rs, blur.rs).
    pub material: bool,
    /// The wallpaper's color, for the materials' fills, and whether clients are told that materials
    /// are blurred (fill.rs, `Colors`).
    pub tint: crate::fill::Tint,
    pub is_offered: bool,
    /// The window the compositor's own grab moves or resizes (blur.rs, the
    /// move rule).
    pub grabbed: Option<&'a Window>,
    /// While a row of desktops moves, what the pointer takes along (carried.rs): over it, and on none.
    pub carried: Option<crate::carried::Carried>,
    /// The window with the keyboard's focus (its popups' included): its
    /// materials take part before others' (schedule.rs, `admit`).
    pub focused: Option<Window>,
    /// The popups that have gone and are still seen (leaving.rs).
    pub gone: &'a [crate::leaving::Gone],
    /// The windows, the same.
    pub gone_windows: &'a [crate::leaving::GoneWindow],
    /// The windows on their way in (entering.rs).
    pub entering: &'a crate::entering::Entering,
    /// The front window is fullscreen, or a dialog over one (mode.rs).
    pub front_full: bool,
    /// How much of the menu bar is down over a full screen window, and its height, in points
    /// (full_screen_bar.rs).
    pub bar_down: Option<(f64, f64)>,
    /// A game has game mode (game.rs): no corners over a full screen window.
    pub is_game_mode: bool,
    /// The lock's cover, while any of it is seen (lock.rs).
    pub cover: Option<crate::lock::CoverDraw<'a>>,
    /// The surface of the program that draws the locked screen, over the cover
    /// (lock_program.rs).
    pub lock: Option<&'a LayerSurface>,
    /// Personal setup's surfaces on this screen (personal_setup.rs).
    pub setup: crate::personal_setup::Drawn,
    /// The question for an administrator, over all of the desktop (administrator.rs).
    pub question: Option<crate::administrator::Drawn<'a>>,
    /// How the desktop is seen behind it, on the lock's move (lock_move.rs).
    pub moved: Option<crate::lock_move::Moved>,
    /// The black over it all while the screen is about to go dark (unused.rs).
    pub dim: Option<crate::unused::Dim>,
    /// The early start's picture, while it stands in the place of everything (early.rs).
    pub early: Option<&'a crate::early::Early>,
    /// Looking at what this frame is made of (cost.rs): none, mostly.
    pub cost: Option<&'a std::cell::RefCell<crate::cost::Cost>>,
}

/// Says what `elems` are, when the frame's cost is looked at (cost.rs).
fn tag<R>(s: &SceneInput<'_>, elems: &[OutElem<R>], kind: &str)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    tag_for(s.cost, elems, kind);
}

fn tag_for<R>(cost: Option<&std::cell::RefCell<crate::cost::Cost>>, elems: &[OutElem<R>], kind: &str)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    if let Some(cost) = cost.filter(|c| crate::cost::counts(c)) {
        cost.borrow_mut().labels.extend(elems.iter().map(|e| (e.id().clone(), kind.to_string())));
    }
}

impl SceneInput<'_> {
    /// The windows of the pass, back to front.
    fn windows(&self) -> impl DoubleEndedIterator<Item = &Window> {
        let sliding = (self.is_sliding && self.away.is_none()).then_some(crate::desktops::SHOWN);
        let under = sliding.into_iter().flat_map(|d| self.space.of(Some(d)));
        under.chain(self.space.of(self.away)).filter(|w| self.of_screen.is_none_or(|s| crate::screens::in_pass(w, s)) && self.carried.as_ref().is_none_or(|c| c.has(w)))
    }

    /// What the materials' fills are colored by, in a pass at `scale`.
    fn colors(&self, scale: f64) -> crate::fill::Colors<'_> {
        let px = self.space.output_geometry(self.output).unwrap_or_default().size.to_physical_precise_round(scale);
        crate::fill::Colors { tint: self.tint, ground: self.wallpaper.ground(px, scale), is_offered: self.is_offered }
    }
}

/// What a window is drawn with beside its own (`window_framed`).
pub struct Around<'a> {
    /// `SceneInput`'s.
    pub material: bool,
    pub colors: crate::fill::Colors<'a>,
    pub is_grabbed: bool,
    pub is_focused: bool,
    pub gone: &'a [crate::leaving::Gone],
    pub cost: Option<&'a std::cell::RefCell<crate::cost::Cost>>,
}

/// A `SceneInput` from `Comp`'s fields, so that its backend (which holds
/// the renderer) can be borrowed mutably beside it.
#[macro_export]
macro_rules! scene_input {
    ($c:expr, $screen:expr, $pointer:expr) => {{
        let screen = $screen;
        $c.painter_frame(screen);
        $c.screens[screen].redrawn.clear();
        let is_calm = $c.lock_program.is_calm(&$c.screens[screen].output, $c.lock.stage());
        let is_bare = $c.lock_program.shown(&$c.screens[screen].output, $c.lock.stage()).is_none();
        $c.lock.prepare($c.screens[screen].output.current_scale().fractional_scale(), is_bare, is_calm);
        $c.unused.prepare($c.reduced_motion);
        let is_asked = $c.asking.surface(&$c.lock_program, &$c.screens[screen].output).is_some();
        $c.lock.question_is_made(is_asked);
        $crate::render::SceneInput {
            space: &$c.space,
            away: None,
            cards: $c.cards(screen),
            of_screen: $c.pass_of(screen),
            is_sliding: $c.way_back.is_sliding(),
            over_bar: $c.way_back_over_the_bar(screen),
            is_over_pass: false,
            output: &$c.screens[screen].output,
            scale: $c.draw_scale(screen),
            max_side: $c.max_texture.min($crate::scale::SHRINK_MAX_SIDE as i32),
            pointer: $pointer,
            drag: $c.drag.as_ref().and_then(|d| Some((d.icon.as_ref()?, d.offset))),
            // Over no client's surface (a frame, a backdrop, nothing): the
            // default pointer, not the last client's cursor.
            cursor: &$c.cursor_status,
            arrow: &$c.screens[screen].cursor_arrow,
            ours: &$c.cursor_draw,
            mark: $c.cursor_mark.shown.map(|_| &$c.cursor_mark.buf),
            pieces: &$c.painter.ready,
            frames: &$c.frame_draws,
            wallpaper: &$c.wallpaper,
            corners: &$c.screens[screen].desktop_corners,
            corners_top: $c.corners_top(screen),
            edge: Some(&$c.edge).filter(|e| e.is_drawn() && screen == $c.main_screen()),
            hiding: &$c.hiding,
            paused: &$c.paused,
            pictures: &$c.window_pictures,
            ways: &$c.ways,
            grip_tints: &$c.screens[screen].grip_tints,
            // Off for a failure, the materials stay in the scene, drawn as nothing, so that a
            // blur can be tried again on one (schedule.rs, `Health`).
            material: $c.material_global.drawn || $c.material_global.off_for_failure,
            tint: $c.tint,
            is_offered: $c.material_global.drawn,
            grabbed: $c.grab_window.as_ref(),
            carried: $c.carried_over(screen),
            focused: $c.seat.get_keyboard().and_then(|k| k.current_focus()).and_then(|f| $c.window_of(&f)),
            gone: &$c.leaving.gone,
            gone_windows: &$c.leaving.windows,
            entering: &$c.entering,
            front_full: $c.mode_front_fullscreen(screen),
            bar_down: $c.bar_down(screen).filter(|_| $c.mode_front_fullscreen(screen)),
            is_game_mode: $c.game.on().is_some(),
            cover: $c.lock.cover($c.screens[screen].output.current_scale().fractional_scale()),
            lock: $c.lock_program.shown(&$c.screens[screen].output, $c.lock.stage()),
            question: $c.asking.drawn(&$c.lock_program, &$c.screens[screen].output),
            setup: $c.personal_setup_drawn(screen),
            moved: $c.lock.moved(),
            dim: $c.unused.dim().cloned(),
            early: $c.early.as_ref(),
            cost: $c.cost.as_ref().filter(|_| $c.cost_screen == screen),
        }
    }};
}

/// The scene, front to back: the pointer, then the output's windows and
/// layers as Smithay's space orders them (popups with their parents).
/// The largest cursor surface drawn, in logical pixels a side; larger (or
/// dead) ones show the default arrow instead.
pub const CURSOR_MAX: i32 = 256;

/// The most surfaces a cursor (or a drag's icon) may be made of; one of
/// more is not drawn (the default arrow instead), and its tree is never
/// walked past this many (A2 of the outside review).
pub const CURSOR_NODES: usize = 32;

/// How far from the cursor's surface its hotspot and its subsurfaces may be,
/// in points: anything farther is refused before any sum (a client chooses
/// them all, up to the limits of an i32).
const CURSOR_REACH: i64 = 4 * CURSOR_MAX as i64;

/// Whether a cursor surface is drawn: alive, at most `CURSOR_NODES`
/// surfaces, its hotspot and every subsurface within `CURSOR_REACH`, and
/// the whole tree within `CURSOR_MAX` a side. Summed in i64, sizes through `sane_rect`, so that
/// nothing a client sends overflows (Smithay's bounding box sums in i32).
pub fn cursor_surface_ok(surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface) -> bool {
    use smithay::utils::IsAlive;
    if !surface.alive() {
        return false;
    }
    let hotspot = with_states(surface, |st| {
        st.data_map.get::<CursorImageSurfaceData>().map(|d| d.lock().unwrap().hotspot).unwrap_or_default()
    });
    if !near(hotspot.x as i64) || !near(hotspot.y as i64) {
        return false;
    }
    tree_box(surface, (0, 0)).is_some_and(|(w, h)| w <= CURSOR_MAX as i64 && h <= CURSOR_MAX as i64)
}

fn near(v: i64) -> bool {
    (-CURSOR_REACH..=CURSOR_REACH).contains(&v)
}

/// The size of the box of a cursor's or a drag icon's tree, drawn `from` the
/// pointer: none for more than `CURSOR_NODES` surfaces, or one of them
/// farther than `CURSOR_REACH`. Summed in i64, sizes through `sane_rect`, so
/// that nothing a client sends overflows (Smithay's bounding box sums in i32).
fn tree_box(surface: &WlSurface, from: (i64, i64)) -> Option<(i64, i64)> {
    use smithay::wayland::compositor::{TraversalAction, with_surface_tree_downward};
    let mut ok = near(from.0) && near(from.1);
    let mut nodes = 0usize;
    let (mut x0, mut y0, mut x1, mut y1) = (from.0, from.1, from.0, from.1);
    with_surface_tree_downward(
        surface,
        from,
        |_, states, &(x, y)| {
            nodes += 1;
            if nodes > CURSOR_NODES {
                ok = false;
                return TraversalAction::Break;
            }
            let view = states.data_map.get::<RendererSurfaceStateUserData>().and_then(|d| d.lock().unwrap().view());
            let Some(v) = view else { return TraversalAction::SkipChildren };
            let (x, y) = (x + v.offset.x as i64, y + v.offset.y as i64);
            if !near(x) || !near(y) {
                ok = false;
                return TraversalAction::Break;
            }
            let size = crate::shape::sane_rect(Rectangle::new((0, 0).into(), v.dst)).size;
            (x0, y0) = (x0.min(x), y0.min(y));
            (x1, y1) = (x1.max(x + size.w as i64), y1.max(y + size.h as i64));
            TraversalAction::DoChildren((x, y))
        },
        |_, _, _| {},
        |_, _, _| true,
    );
    ok.then_some((x1 - x0, y1 - y0))
}

/// The drag's picture, when it is drawn: with the pointer on the output, and
/// within the cursor's two bounds (`tree_box`). How large it is needs no
/// bound of its own: it is there only while the person holds the button.
/// With it, the pointer and its top left from there, in our points, and its
/// app's factor (app_scale.rs).
fn drag_shown<'a>(s: &SceneInput<'a>) -> Option<(&'a WlSurface, Point<f64, Logical>, f64)> {
    let pointer = s.pointer?;
    let (icon, offset) = s.drag?;
    let k = crate::app_scale::of(icon);
    if !smithay::utils::IsAlive::alive(icon) || tree_box(icon, (offset.x as i64, offset.y as i64)).is_none() {
        return None;
    }
    Some((icon, pointer + offset.to_f64().upscale(k), k))
}

/// `f` for a cursor's or a drag icon's surface and its subsurfaces, the
/// first `CURSOR_NODES` of them only (a cursor of more is not drawn).
pub fn each_in_cursor_tree(surface: &WlSurface, mut f: impl FnMut(&WlSurface, &SurfaceData)) {
    use smithay::wayland::compositor::{TraversalAction, with_surface_tree_downward};
    let mut nodes = 0usize;
    with_surface_tree_downward(
        surface,
        (),
        |_, _, _| {
            nodes += 1;
            if nodes > CURSOR_NODES { TraversalAction::Break } else { TraversalAction::DoChildren(()) }
        },
        |s, d, _| f(s, d),
        |_, _, _| true,
    );
}

pub fn scene<R>(r: &mut R, s: &SceneInput<'_>, cards: Vec<OutElem<R>>) -> Vec<OutElem<R>>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut out = cursor(r, s, s.scale);
    tag(s, &out, "pointer");
    let content = content(r, s, s.scale, cards);
    s.entering.after(out.len());
    out.extend(content);
    out
}

/// A buffer drawn at a lower scale than the one composed at is enlarged:
/// by repeating its pixels when every surface of the pass is enlarged by a
/// whole number (each pixel becomes an exact block, so it stays
/// sharp-edged and nothing is gained by smoothing), else smoothed (a pixel
/// cannot become a block of 1.5: a buffer at 2 on a screen at 3, any
/// buffer at a fractional scale, a viewport's enlargement). The renderer
/// takes one filter for a whole frame at our pin (its frames read it from
/// the renderer, which they do not expose), so it is chosen from the
/// surfaces of the pass (`whole_enlargements`), smoothed if any needs it
/// (T352, C2 a of the outside reading). Shrinking is always smoothed,
/// linear (scale.rs; the proposal, section 6). False if the renderer
/// refused it.
fn filters<R: Renderer>(r: &mut R, sharp: bool) -> bool {
    let up = if sharp { TextureFilter::Nearest } else { TextureFilter::Linear };
    SHARP.set(sharp);
    match r.upscale_filter(up).and_then(|_| r.downscale_filter(TextureFilter::Linear)) {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!("the renderer's filter: {e:?}");
            false
        }
    }
}

/// The output's pass's filter set. True when the output is to be drawn
/// whole: on a screen's frame (`screen`), the filter is not the one its
/// buffers were last drawn with, or that one is not known (the first
/// frame, a filter the renderer refused). The caller then draws with no
/// damage history (`Filters`). A pass that is not the screen's (a picture,
/// the check's timing) sets the filter and leaves the record alone.
fn outer_filter<R: RoundDraw>(r: &mut R, s: &SceneInput<'_>, cache: &mut ShrinkCache, scale: f64, cursor: bool, screen: bool) -> bool {
    let sh = sharp(s, scale, cursor, R::ONE_FILTER);
    let ok = filters(r, sh);
    if !screen {
        return false;
    }
    let whole = cache.filters.outer != Some(sh);
    cache.filters.outer = ok.then_some(sh);
    whole
}

/// The shrink way's picture's filter set, drawn whole when it is not the
/// one the picture was last drawn with (or that is not known).
fn inner_filter<R: RoundDraw>(r: &mut R, s: &SceneInput<'_>, cache: &mut ShrinkCache) {
    picture_filter(r, s, s.scale, &mut cache.picture, &mut cache.filters.inner);
}

/// The same of any picture of ours, last drawn with `was`.
fn picture_filter<R: RoundDraw>(r: &mut R, s: &SceneInput<'_>, scale: f64, picture: &mut Picture, was: &mut Option<bool>) {
    // The client's cursor is drawn in the output's pass, never here.
    let sh = sharp(s, scale, false, R::ONE_FILTER);
    let ok = filters(r, sh);
    if *was != Some(sh) {
        picture.age = 0;
    }
    *was = ok.then_some(sh);
}

/// Whether a pass drawn at `scale` is enlarged sharp: a whole scale, and
/// every surface of the pass enlarged by a whole number
/// (`whole_enlargements`; `cursor`: the pass draws the pointer).
fn sharp(s: &SceneInput<'_>, scale: f64, cursor: bool, one_filter: bool) -> bool {
    scale.fract() == 0.0 && whole_enlargements(s, scale, cursor, one_filter)
}

/// The client's cursor surface, when the pointer shows it (as `cursor`
/// draws it): on the output, ours not drawn instead, and its tree within
/// bounds.
fn client_cursor<'a>(s: &SceneInput<'a>) -> Option<&'a WlSurface> {
    if s.pointer.is_none() || s.ours.piece.is_some() || s.ours.cell.is_some() {
        return None;
    }
    match s.cursor {
        CursorImageStatus::Surface(c) if cursor_surface_ok(c) => Some(c),
        _ => None,
    }
}

/// Whether every client surface of a pass at this scale is enlarged, if at
/// all, by a whole number: what it samples of its buffer (a viewport's
/// source, else all of it), in buffer pixels, against the pixels it covers
/// (its size in points times the scale). Without a viewport that is the
/// scale over its buffer scale, whole or at most 1; with one (a video, a
/// fractional client), at most 1: a viewport's enlargement is smoothed.
/// The surfaces counted: every window's and layer's, with their
/// subsurfaces and popups (Smithay's `with_surfaces`), even one covered by
/// another (the safe side: a frame smoothed for nothing, never a surface
/// enlarged by a fraction left sharp); the client's cursor only when the
/// pass draws it and the pointer shows it (`client_cursor`).
/// With a renderer that shrinks with this filter too (`one_filter`), an app
/// drawn smaller (app_scale.rs) that knows whole scales only is not shrunk
/// sharp: every fourth of its pixels would be dropped.
fn whole_enlargements(s: &SceneInput<'_>, scale: f64, cursor: bool, one_filter: bool) -> bool {
    let mut whole = true;
    let mut look = |s: &WlSurface, d: &SurfaceData| {
        if !whole {
            return;
        }
        let Some(st) = d.data_map.get::<RendererSurfaceStateUserData>() else { return };
        let Ok(st) = st.lock() else { return };
        let (Some(size), Some(view)) = (st.buffer_size(), st.view()) else { return };
        let bs = st.buffer_scale().max(1) as f64;
        let factor = crate::app_scale::of(s);
        let scale = scale * factor;
        let all = view.src.loc == Point::from((0.0, 0.0)) && view.src.size == size.to_f64();
        let (sw, sh) = (view.src.size.w * bs, view.src.size.h * bs);
        let (dw, dh) = (view.dst.w as f64 * scale, view.dst.h as f64 * scale);
        if !(sw > 0.0 && sh > 0.0) {
            // Nothing sampled: nothing drawn (and no division by zero).
            return;
        }
        let (kx, ky) = (dw / sw, dh / sh);
        whole = if all && view.dst == size {
            let k = scale / bs;
            k <= 1.0 || k.fract() == 0.0
        } else {
            kx <= 1.0 && ky <= 1.0
        };
        // Less than a pixel over is rounding: drawn one for one.
        if one_filter && factor < 1.0 && (sw - dw >= 1.0 || sh - dh >= 1.0) {
            whole = false;
        }
    };
    for w in s.windows() {
        w.with_surfaces(&mut look);
    }
    for l in layer_map_for_output(s.output).layers() {
        l.with_surfaces(&mut look);
    }
    if cursor && let Some(c) = client_cursor(s) {
        each_in_cursor_tree(c, &mut look);
    }
    if let Some((icon, ..)) = drag_shown(s) {
        each_in_cursor_tree(icon, &mut look);
    }
    whole
}

/// A picture of ours that is drawn into and then shown, kept between frames
/// with its own damage tracker: a pass in which nothing changed draws nothing
/// into it and leaves the element that shows it unchanged (its id and its
/// commit), so that the output's pass is empty, as in the exact way. On
/// OpenGL ES it is a texture; on pixman, pixels of our own (`PixmanPixels`)
/// that an image is made over for each pass (no allocation a frame).
///
/// Smithay at our pin has no pixman picture that is both a target and a
/// texture: its renderer binds an `Image` but takes a texture only by
/// consuming one (`PixmanTexture::from`), and cannot bind a texture. So the
/// pixman way keeps the pixels and makes two images over them in turn,
/// which needs `unsafe` (`compose_pixman`).
pub struct Picture {
    gles: Option<GlesTexture>,
    pixels: Option<PixmanPixels>,
    size: Size<i32, BufferCoords>,
    scale: f64,
    tracker: Option<OutputDamageTracker>,
    age: usize,
    id: Id,
    bag: DamageBag<i32, BufferCoords>,
}

/// What is kept of a screen between its frames.
#[derive(Default)]
pub struct ShrinkCache {
    /// The shrink way's picture (scale.rs).
    picture: Picture,
    /// The desktops' pictures while the row moves (row.rs), and the black behind them.
    cards: Vec<crate::row::Card>,
    black: Option<Id>,
    /// The enlarging filter of the last passes, and what redraws the whole
    /// output when it changes (`Filters`).
    filters: Filters,
    /// The materials' kept pictures (blur.rs), beside the shrink way's so
    /// that every compose is given them.
    pub blur_gles: crate::blur::Cache<GlesTexture>,
    pub blur_pixman: crate::blur::Cache<PixmanTexture>,
    /// What the last pass composed showed through a material's blur alone (`seen_through`).
    pub seen_through: HashSet<Id>,
    /// The wallpaper's gradient (wallpaper.rs), the same way.
    pub wall_gles: crate::wallpaper::Kept<GlesTexture>,
    pub wall_pixman: crate::wallpaper::Kept<PixmanTexture>,
    /// The lock's move (lock_move.rs), while it goes on.
    moving: Moving,
    /// The pictures of the windows entering (entering.rs), the same way.
    entering_gles: crate::entering::Pictures<GlesTexture>,
    entering_pixman: crate::entering::Pictures<PixmanTexture>,
}

/// What is kept for a move of the lock, and is let go with it (`ShrinkCache::lets_go`). The desktop's
/// picture is the shrink way's (`ShrinkCache::picture`), also on a screen that is not drawn that way.
#[derive(Default)]
struct Moving {
    soft: crate::blur::Soft,
    /// The black around the desktop.
    ground: Option<Id>,
    /// No picture could be had: for the rest of this move the desktop fades as it is.
    is_left_out: bool,
}

/// The filter each pass was last drawn with (sharp or not; None: not
/// known). The filter is the renderer's for a whole frame (`filters`), but
/// damage redraws only what changed: a part not damaged since the last
/// change of filter would keep the other filter's pixels. So a change draws
/// the whole picture again, through its damage tracker's history and not
/// through an element (an element can be hidden behind an opaque window,
/// or unchanged on two changes running: the outside readings of T352): the
/// shrink way's picture by its tracker's age (`inner_filter`), the output
/// by `Composed::whole`, which the backend draws with no history (a buffer
/// age of 0; on a screen, its buffers made again: Smithay's DRM output at
/// our pin offers no reset of their ages alone, and a change of filter is
/// rare).
#[derive(Default)]
struct Filters {
    outer: Option<bool>,
    inner: Option<bool>,
}

impl Default for Picture {
    fn default() -> Self {
        Picture {
            gles: None,
            pixels: None,
            size: Size::default(),
            scale: 0.0,
            tracker: None,
            age: 0,
            id: Id::new(),
            bag: DamageBag::default(),
        }
    }
}

/// The pixman picture's pixels: an allocation the cache owns through a
/// raw pointer, not a `Box` or `Vec` that a later borrow of the cache would
/// cover; zeroed when made, freed in `Drop`. No Rust reference to the
/// pixels is ever formed: only pixman reads and writes them, through the
/// images `compose_pixman` makes over `ptr`.
struct PixmanPixels {
    ptr: std::ptr::NonNull<u32>,
    layout: std::alloc::Layout,
}

impl PixmanPixels {
    /// `len` pixels, or why not: an allocation that fails is an error (the
    /// way becomes exact), never an abort.
    fn new(len: usize) -> Result<Self, String> {
        let layout = std::alloc::Layout::array::<u32>(len.max(1)).map_err(|e| format!("its picture's size: {e}"))?;
        // SAFETY: the layout's size is not zero (at least one pixel).
        let raw = unsafe { std::alloc::alloc_zeroed(layout) };
        let ptr = std::ptr::NonNull::new(raw.cast::<u32>()).ok_or_else(|| format!("its picture's {} bytes could not be allocated", layout.size()))?;
        Ok(PixmanPixels { ptr, layout })
    }
}

impl Drop for PixmanPixels {
    fn drop(&mut self) {
        // SAFETY: allocated in `new` with this layout, freed only here.
        unsafe { std::alloc::dealloc(self.ptr.as_ptr().cast::<u8>(), self.layout) };
    }
}

impl ShrinkCache {
    /// The filters the passes were last drawn with (`FrameLog::sharp`).
    pub fn sharp_seen(&self) -> [Option<bool>; 2] {
        [self.filters.outer, self.filters.inner]
    }

    /// The next pass draws the whole picture (a change of scale, the
    /// check's timing).
    pub fn reset(&mut self) {
        self.picture.age = 0;
        for c in &mut self.cards {
            c.picture.age = 0;
        }
    }

    fn clear(&mut self) {
        self.picture = Picture::default();
        self.filters.inner = None;
    }

    /// The desktop's picture, and those of its blur.
    pub fn move_pictures(&self) -> usize {
        usize::from(self.picture.gles.is_some()) + self.moving.soft.pictures()
    }

    /// The lock's move is over (`Comp::lock_move_lets_go`). `is_drawn_from`: the screen is drawn from
    /// the desktop's picture without one too, and it is not locked.
    pub fn lets_go(&mut self, is_drawn_from: bool) {
        self.moving = Moving::default();
        if !is_drawn_from && self.picture.tracker.is_some() {
            self.clear();
        }
    }
}

impl Picture {
    /// Ready for a picture of `size` composed at `scale`: true when its
    /// target is to be made again (and the picture is a new element).
    fn prepare(&mut self, size: Size<i32, BufferCoords>, scale: f64) -> bool {
        if self.tracker.is_some() && self.size == size && self.scale == scale {
            return false;
        }
        self.gles = None;
        self.pixels = None;
        self.size = size;
        self.scale = scale;
        self.tracker = Some(OutputDamageTracker::new((size.w, size.h), scale, Transform::Normal));
        self.id = Id::new();
        self.bag = DamageBag::default();
        self.age = 0;
        true
    }

    /// After a pass into the picture: what it drew is the picture's damage
    /// (none: the element is unchanged).
    fn drawn(&mut self, damage: Option<Vec<Rectangle<i32, Physical>>>) {
        self.age = 1;
        if let Some(d) = damage.filter(|d| !d.is_empty()) {
            self.bag.add(d.into_iter().map(|r| Rectangle::<i32, BufferCoords>::new((r.loc.x, r.loc.y).into(), (r.size.w, r.size.h).into())));
        }
    }

    /// The element that shows the part `shown` of the picture on exactly the
    /// pixels `at`; `strength` 1: opaque.
    fn element<T: Texture>(&self, context: ContextId<T>, tex: T, shown: Rectangle<f64, BufferCoords>, at: Rectangle<i32, Physical>, strength: f32) -> FullElement<T> {
        FullElement::seen(self.id.clone(), context, tex, shown, at, self.bag.snapshot(), strength)
    }

    /// `elems` drawn into the picture, of `size` at `scale`: its texture, and
    /// what was seen of them. `step`: whose time it is on the card.
    fn draw_gles(
        &mut self,
        r: &mut GlesRenderer,
        elems: &[OutElem<GlesRenderer>],
        size: Size<i32, BufferCoords>,
        scale: f64,
        step: crate::card_times::Step,
    ) -> Result<(GlesTexture, RenderElementStates), String> {
        if self.prepare(size, scale) || self.gles.is_none() {
            self.gles = Some(Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, size).map_err(|e| format!("{e:?}"))?);
            self.age = 0;
        }
        let mut tex = self.gles.clone().ok_or("no picture")?;
        let times = crate::card_times::of(r);
        if let Some(t) = &times {
            t.begin_on(r, step);
        }
        let drawn = (|| {
            let mut target = r.bind(&mut tex).map_err(|e| format!("{e:?}"))?;
            let tracker = self.tracker.as_mut().ok_or("no tracker")?;
            let res = tracker.render_output(r, &mut target, self.age, elems, BG).map_err(|e| format!("{e:?}"))?;
            Ok::<_, String>((res.damage.cloned(), res.states))
        })();
        // Closed whether or not that worked.
        if let Some(t) = &times {
            if let Ok((damage, _)) = &drawn {
                t.pixels(step, damage.iter().flatten().map(|d| d.size.w.max(0) as u64 * d.size.h.max(0) as u64).sum(), 0);
            }
            t.end_on(r, step);
        }
        let (damage, states) = drawn?;
        self.drawn(damage);
        Ok((tex, states))
    }

    /// The same on pixman.
    ///
    /// # Safety
    ///
    /// The caller drops the texture before it uses the picture again (another
    /// `draw_pixman`, a move) or drops it.
    unsafe fn draw_pixman(
        &mut self,
        r: &mut PixmanRenderer,
        elems: &[OutElem<PixmanRenderer>],
        size: Size<i32, BufferCoords>,
        scale: f64,
    ) -> Result<(PixmanTexture, RenderElementStates), String> {
        if !(size.w > 0 && size.h > 0 && size.w as i64 * size.h as i64 <= crate::scale::SHRINK_MAX_PIXELS) {
            return Err(format!("a picture of {}x{} pixels", size.w, size.h));
        }
        let (w, h) = (size.w as usize, size.h as usize);
        if self.prepare(size, scale) || self.pixels.is_none() {
            // The old pixels freed before the new are asked for.
            self.pixels = None;
            self.pixels = Some(PixmanPixels::new(w * h)?);
            self.age = 0;
        }
        let bits = self.pixels.as_ref().ok_or("no picture")?.ptr.as_ptr();
        let format = pixman::FormatCode::try_from(Fourcc::Abgr8888).map_err(|_| "pixman: no format".to_string())?;
        // SAFETY:
        // - `bits` is `w * h` pixels of 4 bytes (both sides more than 0 and
        //   the product at most 64 << 20, looked at above), rows of `w * 4`
        //   bytes, 4-aligned: an allocation of `PixmanPixels`, which the
        //   picture owns through a raw pointer and frees only when it is
        //   dropped (a new size or scale, the picture dropped). No Rust
        //   reference to the pixels is formed, here or anywhere: the borrows
        //   of `self` below (`drawn`, `element`) cover the pointer, not the
        //   pixels.
        // - The target image is dropped at the end of its block, before
        //   the texture's image is made: the two are never alive together.
        // - The texture outlives this function. This function's contract
        //   (`# Safety`) has the caller drop it before the picture is used
        //   again or dropped, so the pixels are neither freed nor drawn
        //   into while it lives.
        let image = || unsafe { pixman::Image::from_raw_mut(format, w, h, bits, w * 4, false) }.map_err(|_| "pixman: no image".to_string());
        let (damage, states) = {
            let mut img = image()?;
            let mut target = r.bind(&mut img).map_err(|e| format!("{e:?}"))?;
            let tracker = self.tracker.as_mut().ok_or("no tracker")?;
            let res = tracker.render_output(r, &mut target, self.age, elems, BG).map_err(|e| format!("{e:?}"))?;
            (res.damage.cloned(), res.states)
        };
        self.drawn(damage);
        Ok((PixmanTexture::from(image()?), states))
    }
}

/// An opaque picture of ours over the whole of a pass: the shrink way's on
/// the screen (B1 of the outside review), or the wallpaper (wallpaper.rs).
/// The part of the picture to show, drawn onto exactly the pass's pixels
/// (`screen`), whatever the output's size in points rounds to (Smithay's
/// space rounds it up; an element sized in whole points would land a
/// pixel or more past the screen, or short of it). The picture's pixel x
/// is at x × screen / shown on the screen: for the shrink way its scale
/// over the whole number, exactly; for the wallpaper x itself. Its damage
/// is the picture's, so mapped, a pixel wider each way (the filter reads
/// the pixels beside an edge).
pub struct FullElement<T: Texture> {
    inner: TextureRenderElement<T>,
    /// Where it is in the pass: at its origin, but for a desktop that moves (row.rs).
    at: Point<i32, Physical>,
    screen: Size<i32, Physical>,
    shown: Rectangle<f64, BufferCoords>,
    damage: DamageSnapshot<i32, BufferCoords>,
    /// 1: nothing is seen through it.
    alpha: f32,
}

impl<T: Texture> FullElement<T> {
    pub fn new(id: Id, context: ContextId<T>, tex: T, shown: Rectangle<f64, BufferCoords>, screen: Size<i32, Physical>, damage: DamageSnapshot<i32, BufferCoords>) -> Self {
        Self::seen(id, context, tex, shown, Rectangle::from_size(screen), damage, 1.0)
    }

    /// The same at another place, or with what is behind it seen through it.
    pub(crate) fn seen(id: Id, context: ContextId<T>, tex: T, shown: Rectangle<f64, BufferCoords>, at: Rectangle<i32, Physical>, damage: DamageSnapshot<i32, BufferCoords>, alpha: f32) -> Self {
        let inner = TextureRenderElement::from_texture_with_damage(
            id,
            context,
            (0.0, 0.0),
            tex,
            1,
            Transform::Normal,
            Some(alpha),
            None,
            None,
            None,
            damage.clone(),
            Kind::Unspecified,
        );
        FullElement { inner, at: at.loc, screen: at.size, shown, damage, alpha }
    }
}

impl<T: Texture> Element for FullElement<T> {
    fn id(&self) -> &Id {
        self.inner.id()
    }

    fn current_commit(&self) -> CommitCounter {
        self.damage.current_commit()
    }

    fn src(&self) -> Rectangle<f64, BufferCoords> {
        self.shown
    }

    fn geometry(&self, _scale: Scale<f64>) -> Rectangle<i32, Physical> {
        Rectangle::new(self.at, self.screen)
    }

    fn damage_since(&self, _scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        let whole = Rectangle::from_size(self.screen);
        let Some(d) = self.damage.damage_since(commit) else { return DamageSet::from_slice(&[whole]) };
        let (rx, ry) = (self.screen.w as f64 / self.shown.size.w, self.screen.h as f64 / self.shown.size.h);
        d.iter()
            .filter_map(|r| {
                let (x, y) = (r.loc.x as f64 - self.shown.loc.x, r.loc.y as f64 - self.shown.loc.y);
                let x0 = (x * rx).floor() as i32 - 1;
                let y0 = (y * ry).floor() as i32 - 1;
                let x1 = ((x + r.size.w as f64) * rx).ceil() as i32 + 1;
                let y1 = ((y + r.size.h as f64) * ry).ceil() as i32 + 1;
                Rectangle::<i32, Physical>::new((x0, y0).into(), (x1 - x0, y1 - y0).into()).intersection(whole)
            })
            .collect()
    }

    fn opaque_regions(&self, _scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        if self.alpha < 1.0 { OpaqueRegions::default() } else { OpaqueRegions::from_slice(&[Rectangle::from_size(self.screen)]) }
    }

    fn alpha(&self) -> f32 {
        self.alpha
    }

    fn kind(&self) -> Kind {
        Kind::Unspecified
    }
}

impl<R, T> RenderElement<R> for FullElement<T>
where
    R: Renderer<TextureId = T>,
    T: Texture,
{
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), R::Error> {
        RenderElement::<R>::draw(&self.inner, frame, src, dst, damage, opaque_regions, cache)
    }
}

/// An element drawn on the pixels a window's one rule gives it (frames.rs,
/// `snap`), which may be a pixel more or less than Smithay's own rounding
/// of its size: it is drawn into them (a piece read one for one is cut to
/// them by its source, decorations.rs). Its damage is its own when the
/// sizes agree, else the whole of it when it has any; it claims no opaque
/// region then. `id`: its own, where others draw from the same buffer.
pub struct Snapped<E> {
    inner: E,
    geo: Rectangle<i32, Physical>,
    id: Option<Id>,
}

impl<E: Element> Element for Snapped<E> {
    fn id(&self) -> &Id {
        self.id.as_ref().unwrap_or_else(|| self.inner.id())
    }

    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }

    fn src(&self) -> Rectangle<f64, BufferCoords> {
        self.inner.src()
    }

    fn transform(&self) -> Transform {
        self.inner.transform()
    }

    fn geometry(&self, _scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.geo
    }

    fn location(&self, _scale: Scale<f64>) -> Point<i32, Physical> {
        self.geo.loc
    }

    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        let d = self.inner.damage_since(scale, commit);
        if self.inner.geometry(scale).size == self.geo.size || d.is_empty() {
            d
        } else {
            DamageSet::from_slice(&[Rectangle::from_size(self.geo.size)])
        }
    }

    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        if self.inner.geometry(scale).size == self.geo.size { self.inner.opaque_regions(scale) } else { OpaqueRegions::default() }
    }

    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }

    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl<R: Renderer, E: RenderElement<R>> RenderElement<R> for Snapped<E> {
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), R::Error> {
        self.inner.draw(frame, src, dst, damage, opaque_regions, cache)
    }
}

/// The rounded rectangle a window's surfaces are cut to (frames.rs,
/// `Round`), in the output's pixels of the pass: its rectangle, its
/// nominal radius (the design's continuous corner), which corners are
/// round (top-left, top-right, bottom-right, bottom-left), and how dark the
/// layer over a window that is not answering is (0: none), which in the
/// corners is applied by the program to what it draws, so that the corner
/// is cut once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundClip {
    pub rect: Rectangle<i32, Physical>,
    pub radius: f64,
    pub corners: [bool; 4],
    pub dim: f32,
}

impl RoundClip {
    /// The squares at the round corners where the curve is (1.25 times the
    /// radius, and the anti-aliased pixel beyond it), within half the
    /// rectangle's sides so that no two overlap; everything else of the
    /// rectangle is drawn as it is.
    pub fn squares(&self) -> Vec<Rectangle<i32, Physical>> {
        let Rectangle { loc, size } = self.rect;
        let m = size.w.min(size.h) as f64 / 2.0;
        let reach = (1.25 * self.radius.min(m)).min(m);
        let side = ((reach.ceil() as i32) + 1).min(size.w / 2).min(size.h / 2);
        if side <= 0 || self.radius <= 0.0 {
            return Vec::new();
        }
        // (Saturating: `place` saturates at the far ends of the coordinates.)
        let (x0, y0) = (loc.x, loc.y);
        let (x1, y1) = (loc.x.saturating_add(size.w - side), loc.y.saturating_add(size.h - side));
        [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            .into_iter()
            .zip(self.corners)
            .filter(|(_, on)| *on)
            .map(|((x, y), _)| Rectangle::new((x, y).into(), (side, side).into()))
            .collect()
    }
}

/// An element cut to a window's rounded rectangle (T377): the inside of
/// the squares at its round corners is drawn by the renderer's
/// `RoundDraw`, the rest as the element draws it. It claims no opaque
/// region in those squares, and is never given to a plane (its own
/// storage would be shown uncut).
pub struct Rounded<E> {
    inner: E,
    clip: RoundClip,
    /// The cut of the last frame, when it was another: its squares and
    /// this one's are damaged (nothing else shows the change).
    was: Option<RoundClip>,
    /// Where, in the squares, a surface of the same window in front of
    /// this one is opaque (output pixels): not drawn there, so that only
    /// the surface seen is cut.
    hidden: Vec<Rectangle<i32, Physical>>,
    /// Drawn outside the squares only (the dark layer: in the squares the
    /// program darkens what it draws).
    outside_only: bool,
    /// Where the element is in the frame's pass: a pass that draws it
    /// elsewhere (the backdrop of a material, blur.rs) moves the cut with it.
    at: Point<i32, Physical>,
}

/// The dark layer over what is cut by `clip`, as strong as its `dim`: `black` over `geo`, but for the
/// squares at the corners, where what is cut is drawn as dark itself.
pub fn dark_layer<R>(r: &mut R, black: &MemoryRenderBuffer, size: Size<i32, Logical>, geo: Rectangle<i32, Physical>, clip: RoundClip, was: Option<RoundClip>) -> Option<OutElem<R>>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let src = Rectangle::from_size((1.0, 1.0).into());
    match MemoryRenderBufferRenderElement::from_buffer(r, geo.loc.to_f64(), black, Some(clip.dim), Some(src), Some(size), Kind::Unspecified) {
        Ok(inner) => Some(OutElems::RoundedLayer(Rounded { inner: Snapped { inner, geo, id: None }, clip, was, hidden: Vec::new(), outside_only: true, at: geo.loc })),
        Err(e) => {
            tracing::warn!("a dark layer: {e:?}");
            None
        }
    }
}

/// The most rectangles of a window's own opaque surfaces kept to hide what
/// is under them in its corners (`window_framed`).
const HIDDEN_MAX: usize = 32;

/// Rectangles moved by `-at`, saturating.
fn relative(rects: impl IntoIterator<Item = Rectangle<i32, Physical>>, at: Point<i32, Physical>) -> Vec<Rectangle<i32, Physical>> {
    rects
        .into_iter()
        .map(|r| Rectangle::new((r.loc.x.saturating_sub(at.x), r.loc.y.saturating_sub(at.y)).into(), r.size))
        .collect()
}

impl<E> Rounded<E> {
    /// One that is whole of its own, with nothing in front of it that belongs to it.
    pub fn new(inner: E, clip: RoundClip) -> Rounded<E> {
        Rounded { inner, clip, was: None, hidden: Vec::new(), outside_only: false, at: clip.rect.loc }
    }

    pub fn corner_squares(&self) -> Vec<Rectangle<i32, Physical>> {
        self.clip.squares()
    }
}

impl<E: Element> Element for Rounded<E> {
    fn id(&self) -> &Id {
        self.inner.id()
    }

    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }

    fn src(&self) -> Rectangle<f64, BufferCoords> {
        self.inner.src()
    }

    fn transform(&self) -> Transform {
        self.inner.transform()
    }

    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.inner.geometry(scale)
    }

    fn location(&self, scale: Scale<f64>) -> Point<i32, Physical> {
        self.inner.location(scale)
    }

    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        let d = self.inner.damage_since(scale, commit);
        let Some(was) = self.was.filter(|w| *w != self.clip) else { return d };
        let geo = self.inner.geometry(scale);
        let mut all: Vec<Rectangle<i32, Physical>> = d.into_iter().collect();
        let own = Rectangle::from_size(geo.size);
        all.extend(relative(was.squares().into_iter().chain(self.clip.squares()), geo.loc).into_iter().filter_map(|s| s.intersection(own)));
        DamageSet::from_slice(&all)
    }

    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        let squares = relative(self.clip.squares(), self.inner.geometry(scale).loc);
        Rectangle::subtract_rects_many(self.inner.opaque_regions(scale), squares).into_iter().collect()
    }

    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }

    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl<R: RoundDraw, E: RenderElement<R>> RenderElement<R> for Rounded<E> {
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), R::Error> {
        // Drawn where the frame's pass has it: the cut as it is; elsewhere,
        // moved with it.
        let (dx, dy) = (dst.loc.x.saturating_sub(self.at.x), dst.loc.y.saturating_sub(self.at.y));
        let mv = |r: Rectangle<i32, Physical>| Rectangle::new((r.loc.x.saturating_add(dx), r.loc.y.saturating_add(dy)).into(), r.size);
        let clip = RoundClip { rect: mv(self.clip.rect), ..self.clip };
        let hidden: Vec<Rectangle<i32, Physical>> = self.hidden.iter().map(|h| mv(*h)).collect();
        if self.outside_only {
            let squares = relative(clip.squares(), dst.loc);
            let outside = Rectangle::subtract_rects_many(damage.iter().copied(), squares);
            if outside.is_empty() {
                return Ok(());
            }
            return self.inner.draw(frame, src, dst, &outside, opaque_regions, cache);
        }
        R::draw_round(&self.inner, frame, src, dst, damage, opaque_regions, &clip, &hidden, cache)
    }

    fn underlying_storage(&self, _renderer: &mut R) -> Option<smithay::backend::renderer::element::UnderlyingStorage<'_>> {
        None
    }
}

/// How a renderer draws a client's element: cut to a rounded rectangle, and
/// out to its outermost pixels when it is enlarged.
pub trait RoundDraw: Renderer + Sized {
    /// Whether it shrinks with the filter set for enlarging: Smithay's pixman
    /// renderer at our pin never reads the other one.
    const ONE_FILTER: bool;
    /// `e` drawn as it is, each of its outermost pixels wholly the
    /// picture's own (T904).
    fn draw_to_ends<E: RenderElement<Self>>(
        e: &E,
        frame: &mut Self::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), Self::Error> {
        e.draw(frame, src, dst, damage, opaque_regions, cache)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_round<E: RenderElement<Self>>(
        e: &E,
        frame: &mut Self::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        clip: &RoundClip,
        hidden: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), Self::Error>;
}

/// Rectangles in the output's pixels.
type Rects = Vec<Rectangle<i32, Physical>>;

/// An element's damage split by the squares at the round corners (all
/// relative to the element): what is drawn cut, and what is drawn as it is.
/// Not where a surface in front of it is opaque (`hidden`): that one is
/// seen, and cut, alone.
fn split_damage(damage: &[Rectangle<i32, Physical>], squares: &[Rectangle<i32, Physical>], hidden: Rects) -> (Rects, Rects) {
    let inside: Rects = damage.iter().flat_map(|d| squares.iter().filter_map(move |s| d.intersection(*s))).filter(|r| !r.is_empty()).collect();
    let inside = if hidden.is_empty() { inside } else { Rectangle::subtract_rects_many(inside, hidden) };
    let outside = Rectangle::subtract_rects_many(damage.iter().copied(), squares.iter().copied());
    (inside, outside)
}

/// What of an element of `size` drawn from `from` pixels of its buffer is
/// further in than its ends: where a pixel, smoothed, is read half a buffer's
/// pixel or more inside the picture on every side. All of it when it is not
/// enlarged.
fn inside_ends(from: Size<i32, BufferCoords>, size: Size<i32, Physical>) -> Rectangle<i32, Physical> {
    // How many of the output's pixels are read nearer than that to one end.
    let end = |from: i32, to: i32| if from <= 0 || to <= from { 0 } else { (f64::from(to) / f64::from(from) / 2.0) as i32 + 1 };
    let (x, y) = (end(from.w, size.w), end(from.h, size.h));
    let left = |to: i32, n: i32| to.saturating_sub(n.saturating_mul(2)).max(0);
    Rectangle::new((x, y).into(), (left(size.w, x), left(size.h, y)).into())
}

/// How many corners' coverages are kept (`corner_mask`): one a radius in
/// pixels, and a few more while a window smaller than its corners need is
/// resized.
const CORNER_MASKS_MAX: usize = 8;

/// What a corner's coverage depends on: the radius, half the shorter side
/// where the curve reaches it (0 where it does not), and the square's side.
type CornerKey = (u64, u64, i32);

/// Whether the pass now drawn enlarges by repeating pixels.
pub(crate) fn is_sharp() -> bool {
    SHARP.get()
}

thread_local! {
    /// Whether the pass enlarges by repeating pixels (`filters`): a frame
    /// does not say which filter its renderer has.
    static SHARP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };

    /// The coverages last computed, the oldest first.
    static CORNER_MASKS: std::cell::RefCell<Vec<(CornerKey, std::rc::Rc<[u8]>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The coverage (0 to 255) of a rounded rectangle's top-left corner square,
/// `side` pixels, by rows: the curve everything else is cut with
/// (corners.rs, `coverage`). The other corners are its mirror images. Kept,
/// since the curve costs more than all the rest of the cut.
fn corner_mask(clip: &RoundClip, side: i32) -> std::rc::Rc<[u8]> {
    let m = clip.rect.size.w.min(clip.rect.size.h) as f64 / 2.0;
    let key: CornerKey = (clip.radius.to_bits(), if 1.25 * clip.radius > m { m.to_bits() } else { 0 }, side);
    CORNER_MASKS.with_borrow_mut(|kept| {
        if let Some((_, mask)) = kept.iter().find(|(k, _)| *k == key) {
            return mask.clone();
        }
        let whole = RoundClip { rect: Rectangle::from_size(clip.rect.size), corners: [true; 4], ..*clip };
        let mask: std::rc::Rc<[u8]> = (0..side)
            .flat_map(|y| (0..side).map(move |x| (x, y)))
            .map(|(x, y)| (crate::corners::coverage(&whole, x as f64 + 0.5, y as f64 + 0.5) * 255.0).round() as u8)
            .collect();
        if kept.len() >= CORNER_MASKS_MAX {
            kept.remove(0);
        }
        kept.push((key, mask.clone()));
        mask
    })
}

/// Cut pixels at a corner (premultiplied RGBA8 rows of `area`, inside the
/// corner's square `side` pixels a side, from the square's own corner) as
/// the program does: the dark layer over them, then the coverage. `right`,
/// `bottom`: which corner it is.
fn cut_corner(px: &mut [u8], area: Rectangle<i32, Physical>, side: i32, mask: &[u8], dim: f32, right: bool, bottom: bool) {
    let (n, w) = (side.max(0) as usize, area.size.w.max(0) as usize);
    let (x0, y0) = (area.loc.x.max(0) as usize, area.loc.y.max(0) as usize);
    if n == 0 || w == 0 || x0 + w > n {
        return;
    }
    let dim = (dim.clamp(0.0, 1.0) * 255.0).round() as u32;
    let mul = |v: u32, by: u32| (v * by + 127) / 255;
    for (y, row) in px.chunks_exact_mut(w * 4).enumerate().map(|(y, row)| (y0 + y, row)).take_while(|(y, _)| *y < n) {
        let my = if bottom { n - 1 - y } else { y };
        let Some(line) = mask.get(my * n..(my + 1) * n) else { return };
        for (x, p) in row.as_chunks_mut::<4>().0.iter_mut().enumerate().map(|(x, p)| (x0 + x, p)) {
            let on = line[if right { n - 1 - x } else { x }] as u32;
            // Most of the square is wholly inside the curve.
            if on == 255 && dim == 0 {
                continue;
            }
            for (c, v) in p.iter_mut().enumerate() {
                let dimmed = mul(*v as u32, 255 - dim) + if c == 3 { dim } else { 0 };
                *v = mul(dimmed.min(255), on) as u8;
            }
        }
    }
}

/// `e`, which the pass draws at `dst`, as it is in `area` (output pixels of
/// the pass, inside the corner's `square`), cut: drawn into a picture of the
/// area's size at the output's own pixels, by the same renderer, and
/// multiplied by the coverage.
fn corner_picture<E, R, T>(
    e: &E,
    r: &mut R,
    src: Rectangle<f64, BufferCoords>,
    dst: Rectangle<i32, Physical>,
    (square, area): (Rectangle<i32, Physical>, Rectangle<i32, Physical>),
    clip: &RoundClip,
    cache: Option<&smithay::utils::user_data::UserDataMap>,
) -> Result<R::TextureId, String>
where
    R: Renderer + Offscreen<T> + Bind<T> + ExportMem + ImportMem,
    E: RenderElement<R>,
{
    let size = area.size;
    let buffer: Size<i32, BufferCoords> = (size.w, size.h).into();
    let mut img: T = r.create_buffer(Fourcc::Abgr8888, buffer).map_err(|e| format!("buffer: {e:?}"))?;
    let mut px = {
        let mut target = r.bind(&mut img).map_err(|e| format!("bind: {e:?}"))?;
        let mut frame = r.render(&mut target, size, Transform::Normal).map_err(|e| format!("render: {e:?}"))?;
        frame.clear(smithay::backend::renderer::Color32F::TRANSPARENT, &[Rectangle::from_size(size)]).map_err(|e| format!("clear: {e:?}"))?;
        let to = Rectangle::new((dst.loc.x.saturating_sub(area.loc.x), dst.loc.y.saturating_sub(area.loc.y)).into(), dst.size);
        let part: Vec<Rectangle<i32, Physical>> = relative([area], dst.loc).iter().filter_map(|s| s.intersection(Rectangle::from_size(dst.size))).collect();
        e.draw(&mut frame, src, to, &part, &[], cache).map_err(|e| format!("draw: {e:?}"))?;
        let _ = frame.finish().map_err(|e| format!("finish: {e:?}"))?;
        read_back(r, &target, size)?
    };
    let (right, bottom) = (square.loc.x != clip.rect.loc.x, square.loc.y != clip.rect.loc.y);
    let from = Rectangle::new((area.loc.x.saturating_sub(square.loc.x), area.loc.y.saturating_sub(square.loc.y)).into(), size);
    cut_corner(&mut px, from, square.size.w, &corner_mask(clip, square.size.w), clip.dim, right, bottom);
    r.import_memory(&px, Fourcc::Abgr8888, buffer, false).map_err(|e| format!("import: {e:?}"))
}

/// The damage inside the round corners (`inside`, relative to the element
/// at `dst`), a square at a time: from its picture cut by the same curve
/// (`picture`: `corner_picture` with the frame's renderer), put in place
/// pixel for pixel (T563). Any buffer and any scale, and nothing is
/// resampled that the element's own draw does not. The picture is no larger
/// than what is damaged there, so that a client's many small surfaces over
/// a corner cost what they cover; it is not kept. A corner that cannot be
/// made is drawn uncut (`uncut`), said once in the log.
fn draw_corners<F: Frame>(
    frame: &mut F,
    squares: Vec<Rectangle<i32, Physical>>,
    dst: Rectangle<i32, Physical>,
    inside: &[Rectangle<i32, Physical>],
    mut picture: impl FnMut(&mut F, (Rectangle<i32, Physical>, Rectangle<i32, Physical>)) -> Result<F::TextureId, String>,
    mut uncut: impl FnMut(&mut F, &[Rectangle<i32, Physical>]) -> Result<(), F::Error>,
) -> Result<(), F::Error> {
    static SAID: std::sync::Once = std::sync::Once::new();
    for square in squares {
        // The square's place from the element's, and the damage in it.
        let at: Point<i32, Physical> = (square.loc.x.saturating_sub(dst.loc.x), square.loc.y.saturating_sub(dst.loc.y)).into();
        let own = Rectangle::new(at, square.size);
        let part: Vec<Rectangle<i32, Physical>> = inside.iter().filter_map(|d| d.intersection(own)).filter(|d| !d.is_empty()).collect();
        // All of the damage there, from the element's place, and on the output.
        let Some(all) = part.iter().copied().reduce(|a, b| a.merge(b)) else { continue };
        let area = Rectangle::new((all.loc.x.saturating_add(dst.loc.x), all.loc.y.saturating_add(dst.loc.y)).into(), all.size);
        match picture(frame, (square, area)) {
            Ok(tex) => {
                let whole = Rectangle::from_size((all.size.w as f64, all.size.h as f64).into());
                frame.render_texture_from_to(&tex, whole, area, &relative(part, all.loc), &[], Transform::Normal, 1.0)?;
            }
            Err(why) => {
                SAID.call_once(|| tracing::warn!("a window's corner could not be cut ({why}): drawn square"));
                uncut(frame, &part)?;
            }
        }
    }
    Ok(())
}

/// pixman has no program to cut with, and Smithay's frame takes no mask but
/// an opacity: each corner is cut on its own small picture (`draw_corners`).
impl RoundDraw for PixmanRenderer {
    const ONE_FILTER: bool = true;
    /// Smithay's pixman reads clear outside a buffer, so the outermost pixels
    /// of an enlarged one, read partly there, came out too dark. They are
    /// drawn apart, from the nearest of the buffer's.
    fn draw_to_ends<E: RenderElement<Self>>(
        e: &E,
        frame: &mut Self::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), Self::Error> {
        let inside = inside_ends(e.transform().transform_size(src.to_i32_up::<i32>().size), dst.size);
        if SHARP.get() || inside.size == dst.size {
            return e.draw(frame, src, dst, damage, opaque_regions, cache);
        }
        let (inside, ends) = split_damage(damage, &[inside], Vec::new());
        if !inside.is_empty() {
            e.draw(frame, src, dst, &inside, opaque_regions, cache)?;
        }
        if ends.is_empty() {
            return Ok(());
        }
        frame.renderer().as_mut().upscale_filter(TextureFilter::Nearest)?;
        let drawn = e.draw(frame, src, dst, &ends, opaque_regions, cache);
        frame.renderer().as_mut().upscale_filter(TextureFilter::Linear)?;
        drawn
    }

    fn draw_round<E: RenderElement<Self>>(
        e: &E,
        frame: &mut Self::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        clip: &RoundClip,
        hidden: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), Self::Error> {
        let squares = clip.squares();
        let (inside, outside) = split_damage(damage, &relative(squares.iter().copied(), dst.loc), relative(hidden.iter().copied(), dst.loc));
        if !outside.is_empty() {
            e.draw(frame, src, dst, &outside, opaque_regions, cache)?;
        }
        draw_corners(
            frame,
            squares,
            dst,
            &inside,
            |f, at| corner_picture::<E, Self, pixman::Image<'static, 'static>>(e, f.renderer().as_mut(), src, dst, at, clip, cache),
            |f, part| e.draw(f, src, dst, part, &[], cache),
        )
    }
}

/// The program that cuts a texture to a rounded rectangle, in the
/// renderer's EGL context (`round_program`).
#[derive(Clone)]
struct RoundProgram(smithay::backend::renderer::gles::GlesTexProgram);

/// Smithay's texture shader (gles/shaders/implicit/texture.frag at our
/// pin), its colour multiplied by the coverage of the rounded rectangle at
/// the fragment: the design's continuous corner (kit/design/tokens.md,
/// "Continuous corners"; the renderer's `sd_continuous` in our fork's
/// clip.wgsl, the same formula, and the same anti-aliasing: the signed
/// distance plus half a pixel, clamped). `to_px` takes the fragment's
/// window coordinates to the output's pixels of the pass (the inverse of
/// the frame's projection and viewport), so that any output transform and
/// any buffer (shared memory, dmabuf, a viewport's crop or scale, a buffer
/// transform) is cut the same.
const ROUND_FRAG: &str = r#"#version 100

//_DEFINES_

#if defined(EXTERNAL)
#extension GL_OES_EGL_image_external : require
#endif

precision highp float;
#if defined(EXTERNAL)
uniform samplerExternalOES tex;
#else
uniform sampler2D tex;
#endif

uniform float alpha;
varying vec2 v_coords;

#if defined(DEBUG_FLAGS)
uniform float tint;
#endif

uniform mat3 to_px;
uniform vec4 rect;
uniform float radius;
uniform vec4 corners;
uniform float dim;

float sd_continuous(vec2 p, vec2 hs, float r) {
    float m = min(hs.x, hs.y);
    bool pill = r >= m;
    float e = pill ? m : min(1.25 * r, m);
    float n = pill ? 2.14354693 : 2.82842712;
    vec2 q = hs - abs(p);
    vec2 v = vec2(e) - q;
    if (v.x <= 0.0 || v.y <= 0.0 || e <= 0.0) {
        return max(-q.x, -q.y);
    }
    vec2 a = v / e;
    float f = pow(pow(a.x, n) + pow(a.y, n), 1.0 / n);
    vec2 g = pow(a / f, vec2(n - 1.0));
    return e * (f - 1.0) / max(length(g), 1e-6);
}

void main() {
    vec4 color = texture2D(tex, v_coords);

#if defined(NO_ALPHA)
    color = vec4(color.rgb, 1.0) * alpha;
#else
    color = color * alpha;
#endif

    // The dark layer of a window that is not answering, over what is drawn
    // here (premultiplied "over"): in the corners it is drawn by this
    // program, so that the corner is cut once.
    color = vec4(color.rgb * (1.0 - dim), color.a * (1.0 - dim) + dim);

    vec2 px = (to_px * vec3(gl_FragCoord.xy, 1.0)).xy;
    vec2 hs = rect.zw * 0.5;
    vec2 c = px - rect.xy - hs;
    float on = c.x < 0.0 ? (c.y < 0.0 ? corners.x : corners.w) : (c.y < 0.0 ? corners.y : corners.z);
    if (on > 0.5) {
        float d = sd_continuous(c, hs, min(radius, min(hs.x, hs.y)));
        color = color * clamp(0.5 - d, 0.0, 1.0);
    }

#if defined(DEBUG_FLAGS)
    if (tint == 1.0)
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
#endif

    gl_FragColor = color;
}
"#;

/// Compile the rounding program into the renderer's context, once. If it
/// cannot be, windows' corners are cut without it (`draw_corners`).
pub fn round_program(r: &mut GlesRenderer) {
    use smithay::backend::renderer::gles::{UniformName, UniformType};
    if r.egl_context().user_data().get::<RoundProgram>().is_some() {
        return;
    }
    let names = [
        UniformName::new("to_px", UniformType::Matrix3x3),
        UniformName::new("rect", UniformType::_4f),
        UniformName::new("radius", UniformType::_1f),
        UniformName::new("corners", UniformType::_4f),
        UniformName::new("dim", UniformType::_1f),
    ];
    match r.compile_custom_texture_shader(ROUND_FRAG, &names) {
        Ok(p) => {
            r.egl_context().user_data().insert_if_missing(|| RoundProgram(p));
        }
        Err(e) => tracing::warn!("the rounding shader could not be compiled ({e}): windows' corners are cut on the processor"),
    }
}

/// The map from a fragment's window coordinates to the output's pixels of
/// the pass: the inverse of the frame's projection (pixels to clip space)
/// after the viewport's (clip space to window coordinates); column-major.
pub(crate) fn fragment_to_pixels(frame: &mut smithay::backend::renderer::gles::GlesFrame<'_, '_>) -> Option<[f32; 9]> {
    let vp = frame
        .with_context(|gl| {
            let mut v = [0i32; 4];
            // SAFETY: four integers written by GL into `v`, the context current.
            unsafe { gl.GetIntegerv(smithay::backend::renderer::gles::ffi::VIEWPORT, v.as_mut_ptr()) };
            v
        })
        .ok()?;
    let p = frame.projection();
    // Pixels to clip space: [a c tx; b d ty; 0 0 1] (columns).
    let (a, b, c, d, tx, ty) = (p[0] as f64, p[1] as f64, p[3] as f64, p[4] as f64, p[6] as f64, p[7] as f64);
    let det = a * d - b * c;
    if det.abs() < 1e-12 || vp[2] <= 0 || vp[3] <= 0 {
        return None;
    }
    let (ia, ib, ic, id) = (d / det, -b / det, -c / det, a / det);
    let (itx, ity) = (-(ia * tx + ic * ty), -(ib * tx + id * ty));
    // Window coordinates to clip space: 2 / size, then -1 and the origin.
    let (sx, sy) = (2.0 / vp[2] as f64, 2.0 / vp[3] as f64);
    let (ox, oy) = (-1.0 - vp[0] as f64 * sx, -1.0 - vp[1] as f64 * sy);
    let m = [
        ia * sx,
        ib * sx,
        0.0,
        ic * sy,
        id * sy,
        0.0,
        ia * ox + ic * oy + itx,
        ib * ox + id * oy + ity,
        1.0,
    ];
    Some(m.map(|v| v as f32))
}

/// OpenGL ES: the damage inside the round corners' squares is drawn with
/// the rounding program in place of the default texture program, the rest
/// as usual; both in the same pass, on the same target (no pass of its
/// own, no copy). An element that is not a texture (none is given) would
/// be drawn uncut. Without the program (it did not compile), as pixman does
/// (`draw_corners`): the same picture, slower, since what is drawn at a
/// corner is read back.
impl RoundDraw for GlesRenderer {
    const ONE_FILTER: bool = false;

    fn draw_round<E: RenderElement<Self>>(
        e: &E,
        frame: &mut Self::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        clip: &RoundClip,
        hidden: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), Self::Error> {
        use smithay::backend::renderer::gles::{Uniform, UniformValue};
        let squares = relative(clip.squares(), dst.loc);
        let (inside, outside) = split_damage(damage, &squares, relative(hidden.iter().copied(), dst.loc));
        if !outside.is_empty() {
            e.draw(frame, src, dst, &outside, opaque_regions, cache)?;
        }
        if inside.is_empty() {
            return Ok(());
        }
        let program = frame.egl_context().user_data().get::<RoundProgram>().cloned();
        let to_px = if program.is_some() { fragment_to_pixels(frame) } else { None };
        let (Some(program), Some(to_px)) = (program, to_px) else {
            return draw_corners(
                frame,
                clip.squares(),
                dst,
                &inside,
                |f, at| corner_picture::<E, Self, GlesTexture>(e, f.renderer().as_mut(), src, dst, at, clip, cache),
                |f, part| e.draw(f, src, dst, part, &[], cache),
            );
        };
        let r = clip.rect;
        let on = |i: usize| if clip.corners[i] { 1.0f32 } else { 0.0 };
        let uniforms = vec![
            Uniform::new("to_px", UniformValue::Matrix3x3 { matrices: vec![to_px], transpose: false }),
            Uniform::new("rect", [r.loc.x as f32, r.loc.y as f32, r.size.w as f32, r.size.h as f32]),
            Uniform::new("radius", clip.radius as f32),
            Uniform::new("corners", [on(0), on(1), on(2), on(3)]),
            Uniform::new("dim", clip.dim),
        ];
        // Nothing in the squares is opaque any more: blending stays on.
        let opaque: Vec<Rectangle<i32, Physical>> = Rectangle::subtract_rects_many(opaque_regions.iter().copied(), squares.iter().copied());
        frame.override_default_tex_program(program.0, uniforms);
        let res = e.draw(frame, src, dst, &inside, &opaque, cache);
        frame.clear_tex_program_override();
        res
    }
}

/// A frame's elements, as the output's way composes them: with the inner
/// pass's states in the shrink way (which surfaces were shown, for frame
/// callbacks and presentation feedback), and why the shrink way's picture
/// could not be made, if it could not (the way then becomes exact: scale.rs).
pub struct Composed<R: Renderer> {
    pub elems: Vec<OutElem<R>>,
    pub inner: Option<RenderElementStates>,
    pub failed: Option<String>,
    /// The output is to be drawn whole, with no damage history (a change
    /// of filter: `Filters`).
    pub whole: bool,
}

/// The output's pass's states with the inner pass's (the shrink way). And what the output's
/// own pass, of `elems`, showed through a material's blur alone is noted in `cache`.
pub fn merged<R>(
    mut outer: RenderElementStates,
    inner: Option<RenderElementStates>,
    elems: &[OutElem<R>],
    s: &SceneInput<'_>,
    cache: &mut ShrinkCache,
) -> RenderElementStates
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    if let Some(px) = pass_px(s) {
        cache.seen_through.extend(seen_through(elems, &outer, px, s.output.current_scale().fractional_scale()));
    }
    if let Some(inner) = inner {
        outer.states.extend(inner.states);
    }
    outer
}

/// How strong the black is behind a question for an administrator.
const BEHIND_QUESTION: f32 = 0.3;

/// The question for an administrator over a pass, front to back (administrator.rs): the pointer, which nothing
/// comes over, what the program that draws the locked screen has there, and black over all of the desktop. It is a
/// step of its own over a finished picture, so that one that is not for the screen can leave it out.
fn asked<R>(r: &mut R, s: &SceneInput<'_>) -> Vec<OutElem<R>>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let (Some(q), Some(px)) = (&s.question, pass_px(s)) else { return Vec::new() };
    let scale = s.output.current_scale().fractional_scale();
    let mut out = pointer(r, s, scale);
    if let Some(l) = q.surface {
        out.extend(whole_surface(r, l, scale, 1.0));
    }
    let color = smithay::backend::renderer::Color32F::from([0.0, 0.0, 0.0, 1.0]) * BEHIND_QUESTION;
    let dim = SolidColorRenderElement::new(q.dim.clone(), Rectangle::from_size(px), CommitCounter::default(), color, Kind::Unspecified);
    out.push(OutElems::Solid(dim));
    out
}

/// A surface of the program that draws the locked screen, from the screen's corner on.
fn whole_surface<R>(r: &mut R, l: &LayerSurface, scale: f64, strength: f32) -> Vec<OutElem<R>>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let app = App::of(l.wl_surface());
    let drawn = l.render_elements::<AppSurface<R>>(r, Point::default(), Scale::from(scale), strength);
    drawn.into_iter().map(|e| OutElems::Surface(Counted::new(app, e))).collect()
}

/// The lock's cover over a pass, front to back (lock.rs): what the program that
/// draws the locked screen has there (lock_program.rs), and the padlock and the
/// password's field on a plain color, in the output's own pixels. With the
/// program's over a cover that is not whole, its padlock and field would be seen
/// through that: they are left out.
fn cover<R>(r: &mut R, s: &SceneInput<'_>) -> Vec<OutElem<R>>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut out = Vec::new();
    // Over everything, the pointer too (unused.rs; never with a cover up).
    if let (Some(d), Some(px)) = (&s.dim, pass_px(s)) {
        let color = smithay::backend::renderer::Color32F::from([0.0, 0.0, 0.0, 1.0]) * d.strength;
        out.push(OutElems::Solid(SolidColorRenderElement::new(d.id.clone(), Rectangle::from_size(px), d.commit, color, Kind::Unspecified)));
    }
    let (Some(c), Some(px)) = (&s.cover, pass_px(s)) else { return out };
    let scale = s.output.current_scale().fractional_scale();
    if let Some(l) = s.lock {
        out.extend(whole_surface(r, l, scale, c.strength));
    }
    for (buf, at) in c.pictures(px).filter(|_| s.lock.is_none() || c.is_whole()) {
        let points = at.size.to_f64().to_logical(scale).to_i32_ceil();
        let src = Rectangle::from_size((at.size.w as f64, at.size.h as f64).into());
        match MemoryRenderBufferRenderElement::from_buffer(r, at.loc.to_f64(), buf, Some(c.strength), Some(src), Some(points), Kind::Unspecified) {
            Ok(e) => out.push(OutElems::Snapped(Snapped { inner: e, geo: at, id: None })),
            Err(e) => tracing::warn!("a picture on the lock's cover: {e:?}"),
        }
    }
    let (strength, id) = c.color(s.lock.is_some_and(|l| crate::lock_program::is_opaque(s.output, l)));
    if strength > 0.0 {
        let color = smithay::backend::renderer::Color32F::from(crate::lock::COLOR) * strength;
        out.push(OutElems::Solid(SolidColorRenderElement::new(id.clone(), Rectangle::from_size(px), c.commit, color, Kind::Unspecified)));
    }
    out
}

/// **A pass while the whole cover is up: the cover, and nothing else** but the
/// pointer where a program draws the locked screen. No window, layer, app's cursor
/// or wallpaper is even looked at, so that none can be seen through it, or fail
/// it. None: it is not up.
fn covered<R>(r: &mut R, s: &SceneInput<'_>) -> Option<Composed<R>>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    s.cover.as_ref().filter(|c| c.is_whole())?;
    let mut elems = cursor(r, s, s.output.current_scale().fractional_scale());
    elems.extend(cover(r, s));
    Some(Composed { elems, inner: None, failed: None, whole: false })
}

/// What is over the desktop, front to back, and the desktop's own scene: on a move of the lock the pointer
/// is over that, as it is on the locked screen, and does not go with the desktop.
fn over_desktop<'a, R>(r: &mut R, s: &'a SceneInput<'a>) -> (Vec<OutElem<R>>, std::borrow::Cow<'a, SceneInput<'a>>)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let question = asked(r, s);
    if s.cover.is_none() && s.moved.is_none() {
        let mut over = cover(r, s);
        over.extend(question);
        return (over, std::borrow::Cow::Borrowed(s));
    }
    let mut over = cursor(r, s, s.output.current_scale().fractional_scale());
    over.extend(cover(r, s));
    over.extend(question);
    (over, std::borrow::Cow::Owned(SceneInput { pointer: None, ..s.clone() }))
}

/// The early start's picture on black, and nothing else (early.rs); for the first commit of a
/// screen (udev.rs) and for a pass while it stands. `px`: the pass's size.
pub fn early<R>(r: &mut R, early: &crate::early::Early, px: Size<i32, Physical>, scale: f64) -> Result<Vec<OutElem<R>>, String>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let at = early.place(px).ok_or("it is larger than the screen")?;
    // Its own pixels, one for one, whatever the output's scale is.
    let src = Rectangle::from_size((at.size.w as f64, at.size.h as f64).into());
    let points = at.size.to_f64().to_logical(scale).to_i32_ceil();
    let inner = MemoryRenderBufferRenderElement::from_buffer(r, at.loc.to_f64(), &early.buf, None, Some(src), Some(points), Kind::Unspecified).map_err(|e| format!("{e:?}"))?;
    let black = SolidColorRenderElement::new(early.black.clone(), Rectangle::from_size(px), CommitCounter::default(), [0.0, 0.0, 0.0, 1.0], Kind::Unspecified);
    Ok(vec![OutElems::Snapped(Snapped { inner, geo: at, id: None }), OutElems::Solid(black)])
}

/// A pass while the early start's picture stands. None: it does not, or cannot be drawn there.
fn held<R>(r: &mut R, s: &SceneInput<'_>) -> Option<Composed<R>>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let elems = early(r, s.early?, pass_px(s)?, s.output.current_scale().fractional_scale()).ok()?;
    Some(Composed { elems, inner: None, failed: None, whole: false })
}

/// What the output shows: the desktop (`desktop_gles`), what is up of the
/// lock's cover over it, or the cover alone.
pub fn compose_gles(r: &mut GlesRenderer, s: &SceneInput<'_>, cache: &mut ShrinkCache, screen: bool) -> Composed<GlesRenderer> {
    cache.seen_through.clear();
    if let Some(c) = held(r, s).or_else(|| covered(r, s)) {
        // (Nothing of a window is held on under it.)
        cache.entering_gles.clear();
        return c;
    }
    let (over, s) = over_desktop(r, s);
    let mut c = desktop_gles(r, &s, cache, screen);
    c.elems.splice(0..0, over);
    c
}

/// `compose_gles` for pixman.
///
/// # Safety
///
/// As `desktop_pixman`: the caller drops what is returned before it uses
/// `cache` again or drops it.
pub unsafe fn compose_pixman(r: &mut PixmanRenderer, s: &SceneInput<'_>, cache: &mut ShrinkCache, screen: bool) -> Composed<PixmanRenderer> {
    cache.seen_through.clear();
    if let Some(c) = held(r, s).or_else(|| covered(r, s)) {
        // (As above.)
        cache.entering_pixman.clear();
        return c;
    }
    let (over, s) = over_desktop(r, s);
    // SAFETY: the caller's, passed on.
    let mut c = unsafe { desktop_pixman(r, &s, cache, screen) };
    c.elems.splice(0..0, over);
    c
}

/// The scene for a renderer, composed as the output's way says: at the
/// output's scale; or in the shrink way composed at the next whole scale
/// into the picture (`ShrinkCache`), which is drawn shrunk to the screen
/// (linear filter), the pointer over it at the screen's resolution.
/// `screen`: the pass is the screen's own frame, which honours
/// `Composed::whole` (else a picture or the check's timing, drawn whole
/// anyway).
fn desktop_gles(r: &mut GlesRenderer, s: &SceneInput<'_>, cache: &mut ShrinkCache, screen: bool) -> Composed<GlesRenderer> {
    let moved = s.moved.filter(|_| !cache.moving.is_left_out);
    let sizes = shrink_sizes(s);
    // The lock's move needs the desktop as one picture, whichever way it is drawn.
    let for_move = pass_px(s).filter(|_| moved.is_some() && matches!(sizes, Ok(None)));
    let (outer, plan) = match (sizes, for_move) {
        (Ok(Some(v)), _) => v,
        (Ok(None), Some(px)) => (s.scale, crate::scale::ShrinkPlan::same((px.w, px.h))),
        (Ok(None), None) => {
            cache.clear();
            let cards = cards_gles(r, s, cache, s.scale, pass_px(s));
            let mut elems = scene(r, s, cards.elems);
            if let Some(px) = pass_px(s) {
                let from = elems.len();
                elems.extend(cache.wall_gles.elements(r, s.wallpaper, px).into_iter().flatten().map(OutElems::Full));
                tag(s, &elems[from..], "wallpaper");
                let t = Instant::now();
                crate::blur::prepass_gles(r, &mut elems, s.scale, px, &mut cache.blur_gles);
                crate::cost::step(s.cost, "blur passes (in compose)", t);
            }
            let whole = outer_filter(r, s, cache, s.scale, true, screen);
            let entering = pass_px(s).and_then(|px| crate::entering::gather_gles(r, &mut elems, s, s.scale, px, &mut cache.entering_gles));
            return Composed { elems, inner: both(cards.states, entering), failed: None, whole };
        }
        (Err(e), _) => return fallback_gles(r, s, cache, e, screen),
    };
    let inner_size: Size<i32, BufferCoords> = plan.picture.into();
    let made = (|| -> Result<(GlesTexture, RenderElementStates), String> {
        if for_move.is_some() && moved.is_some_and(|m| m.is_refused) {
            return Err("refused by the check".to_string());
        }
        let px = (inner_size.w, inner_size.h).into();
        let cards = cards_gles(r, s, cache, s.scale, Some(px));
        let mut inner = content(r, s, s.scale, cards.elems);
        let from = inner.len();
        inner.extend(cache.wall_gles.elements(r, s.wallpaper, px).into_iter().flatten().map(OutElems::Full));
        tag(s, &inner[from..], "wallpaper");
        let t = Instant::now();
        crate::blur::prepass_gles(r, &mut inner, s.scale, px, &mut cache.blur_gles);
        crate::cost::step(s.cost, "blur passes (in compose)", t);
        inner_filter(r, s, cache);
        let entering = crate::entering::gather_gles(r, &mut inner, s, s.scale, px, &mut cache.entering_gles);
        let (tex, mut states) = cache.picture.draw_gles(r, &inner, inner_size, s.scale, crate::card_times::Step::Picture)?;
        cache.seen_through.extend(seen_through(&inner, &states, px, s.scale));
        crate::cost::pass(s.cost, r, "shrink picture", &inner, px, s.scale, &states);
        states.states.extend(both(cards.states, entering).into_iter().flat_map(|c| c.states));
        Ok((tex, states))
    })();
    match made {
        Ok((tex, states)) => {
            if let Some(m) = moved {
                // (Enlarged smoothly, and all of it new in each frame of the move, and in the first
                // after it: no filter of another frame is left anywhere.)
                filters(r, false);
                match moving_gles(r, cache, &tex, m, &plan, s.scale) {
                    Ok(elems) => return Composed { elems, inner: Some(states), failed: None, whole: false },
                    Err(e) => cache.moving.fails(&e),
                }
            }
            let whole = outer_filter(r, s, cache, outer, true, screen);
            let mut elems = cursor(r, s, outer);
            tag(s, &elems, "pointer");
            crate::damage::share(&mut elems, outer);
            let picture = OutElems::Full(cache.picture.element(r.context_id(), tex, Rectangle::from_size(plan.shown.into()), Rectangle::from_size(plan.screen.into()), 1.0));
            tag(s, std::slice::from_ref(&picture), "shrunk picture");
            elems.push(picture);
            Composed { elems, inner: Some(states), failed: None, whole }
        }
        // (That way is not at fault.)
        Err(e) if for_move.is_some() => {
            cache.moving.fails(&e);
            desktop_gles(r, s, cache, screen)
        }
        Err(e) => fallback_gles(r, s, cache, e, screen),
    }
}

impl Moving {
    /// Once a move: it is not tried again in each of its frames.
    fn fails(&mut self, why: &str) {
        tracing::warn!("the lock's move: no picture of the desktop ({why}); it fades");
        *self = Moving { is_left_out: true, ..Moving::default() };
    }
}

/// The desktop on the lock's move, front to back: its picture (`tex`, `plan`'s, composed at `scale`) as
/// large as the look says, about the middle of the screen, and blurred, over black.
fn moving_gles(r: &mut GlesRenderer, cache: &mut ShrinkCache, tex: &GlesTexture, moved: crate::lock_move::Moved, plan: &crate::scale::ShrinkPlan, scale: f64) -> Result<Vec<OutElem<GlesRenderer>>, String> {
    if moved.is_refused {
        return Err("refused by the check".to_string());
    }
    let (look, screen) = (moved.look, Size::<i32, Physical>::from(plan.screen));
    let by = (f64::from(screen.w) / plan.shown.0, f64::from(screen.h) / plan.shown.1);
    // Where a picture lies that begins `before` pixels of the desktop's before that, with texels of `one`.
    let place = |size: Size<i32, BufferCoords>, before: i32, one: f64| {
        let axis = |long: i32, by: f64, texels: i32| {
            let middle = f64::from(long) / 2.0;
            (middle - (middle + f64::from(before) * by) * look.size, f64::from(texels) * one * by * look.size)
        };
        let ((x, w), (y, h)) = (axis(screen.w, by.0, size.w), axis(screen.h, by.1, size.h));
        crate::lock_move::placed(size, Rectangle::new((x, y).into(), (w, h).into()), screen)
    };
    let mut out = Vec::new();
    let sigma = look.blur * scale;
    let soft = (sigma > 0.0).then(|| cache.moving.soft.make(r, tex, cache.picture.bag.current_commit(), sigma, crate::lock_move::BLUR * scale)).transpose()?;
    let share = soft.as_ref().map_or(0.0, |s| s.share);
    if share < 1.0
        && let Some((shown, at)) = place(tex.size(), 0, 1.0)
    {
        out.push(OutElems::Full(cache.picture.element(r.context_id(), tex.clone(), shown, at, 1.0 - share as f32)));
    }
    if let Some(s) = soft
        && let Some((shown, at)) = place(s.tex.size(), s.reach, 2.0)
    {
        out.push(OutElems::Full(FullElement::seen(s.id, r.context_id(), s.tex, shown, at, s.damage, 1.0)));
    }
    let ground = cache.moving.ground.get_or_insert_with(Id::new).clone();
    out.push(OutElems::Solid(SolidColorRenderElement::new(ground, Rectangle::from_size(screen), CommitCounter::default(), [0.0, 0.0, 0.0, 1.0], Kind::Unspecified)));
    Ok(out)
}

/// What was seen in the pictures of a pass: the desktops' (row.rs) and those of the windows entering
/// (entering.rs).
fn both(cards: Option<RenderElementStates>, entering: Option<RenderElementStates>) -> Option<RenderElementStates> {
    match (cards, entering) {
        (Some(mut all), Some(more)) => {
            all.states.extend(more.states);
            Some(all)
        }
        (cards, entering) => cards.or(entering),
    }
}

/// The pass's size in pixels at the output's own scale (the materials' bound).
fn pass_px(s: &SceneInput<'_>) -> Option<Size<i32, Physical>> {
    output_px(s.output)
}

fn output_px(output: &Output) -> Option<Size<i32, Physical>> {
    output.current_mode().map(|m| output.current_transform().transform_size(m.size)).filter(|z| z.w > 0 && z.h > 0)
}

/// The pixels of a pass that composes `output` at `scale`: the shrink way's picture, or the output's
/// own. What the wallpaper is made at before there is a pass (chosen.rs).
pub fn pass_size(output: &Output, scale: f64, max_side: i32) -> Option<Size<i32, Physical>> {
    match shrink_plan_of(output, scale, max_side) {
        Ok(Some((_, plan))) => Some(plan.picture.into()),
        _ => output_px(output),
    }
}

/// `fallback` with the materials' pictures (OpenGL ES).
fn fallback_gles(r: &mut GlesRenderer, s: &SceneInput<'_>, cache: &mut ShrinkCache, why: String, screen: bool) -> Composed<GlesRenderer> {
    let outer = s.output.current_scale().fractional_scale();
    let cards = cards_gles(r, s, cache, outer, pass_px(s));
    let mut c = fallback(r, s, cache, why, screen, cards);
    if let Some(px) = pass_px(s) {
        c.elems.extend(cache.wall_gles.elements(r, s.wallpaper, px).into_iter().flatten().map(OutElems::Full));
        crate::blur::prepass_gles(r, &mut c.elems, outer, px, &mut cache.blur_gles);
        // The prepass sets its own filters: the pass's again.
        outer_filter(r, s, cache, outer, true, false);
        let entering = crate::entering::gather_gles(r, &mut c.elems, s, outer, px, &mut cache.entering_gles);
        c.inner = both(c.inner, entering);
    }
    c
}

/// `fallback` with the materials' pictures (pixman).
///
/// # Safety
///
/// As `desktop_pixman`.
unsafe fn fallback_pixman(r: &mut PixmanRenderer, s: &SceneInput<'_>, cache: &mut ShrinkCache, why: String, screen: bool) -> Composed<PixmanRenderer> {
    let outer = s.output.current_scale().fractional_scale();
    // SAFETY: the caller's, passed on.
    let cards = unsafe { cards_pixman(r, s, cache, outer, pass_px(s)) };
    let mut c = fallback(r, s, cache, why, screen, cards);
    if let Some(px) = pass_px(s) {
        c.elems.extend(cache.wall_pixman.elements(r, s.wallpaper, px).into_iter().flatten().map(OutElems::Full));
        crate::leaving::prepass_pixman(r, &mut c.elems);
        crate::blur::prepass_pixman(r, &mut c.elems, outer, px, &mut cache.blur_pixman);
        outer_filter(r, s, cache, outer, true, false);
        let entering = crate::entering::gather_pixman(r, &mut c.elems, s, outer, px, &mut cache.entering_pixman);
        c.inner = both(c.inner, entering);
        outer_filter(r, s, cache, outer, true, false);
    }
    c
}

/// `desktop_gles` for pixman.
///
/// # Safety
///
/// In the shrink way, and while the row moves, the returned elements hold
/// textures over `cache`'s pixels, which these do not keep alive. The caller drops the
/// returned `Composed`, and every element and texture taken from it,
/// before it uses `cache` again (another compose, `reset`, a move) or
/// drops it.
unsafe fn desktop_pixman(r: &mut PixmanRenderer, s: &SceneInput<'_>, cache: &mut ShrinkCache, screen: bool) -> Composed<PixmanRenderer> {
    let (outer, plan) = match shrink_sizes(s) {
        Ok(Some(v)) => v,
        Ok(None) => {
            cache.clear();
            // SAFETY: the caller's, passed on.
            let cards = unsafe { cards_pixman(r, s, cache, s.scale, pass_px(s)) };
            let mut elems = scene(r, s, cards.elems);
            if let Some(px) = pass_px(s) {
                let from = elems.len();
                elems.extend(cache.wall_pixman.elements(r, s.wallpaper, px).into_iter().flatten().map(OutElems::Full));
                tag(s, &elems[from..], "wallpaper");
                crate::leaving::prepass_pixman(r, &mut elems);
                let t = Instant::now();
                crate::blur::prepass_pixman(r, &mut elems, s.scale, px, &mut cache.blur_pixman);
                crate::cost::step(s.cost, "blur passes (in compose)", t);
            }
            let whole = outer_filter(r, s, cache, s.scale, true, screen);
            let entering = pass_px(s).and_then(|px| crate::entering::gather_pixman(r, &mut elems, s, s.scale, px, &mut cache.entering_pixman));
            // (It may have set its own.)
            outer_filter(r, s, cache, s.scale, true, screen);
            return Composed { elems, inner: both(cards.states, entering), failed: None, whole };
        }
        // SAFETY: the caller's, passed on.
        Err(e) => return unsafe { fallback_pixman(r, s, cache, e, screen) },
    };
    let inner_size: Size<i32, BufferCoords> = plan.picture.into();
    let made = (|| -> Result<(PixmanTexture, RenderElementStates), String> {
        let px = (inner_size.w, inner_size.h).into();
        // SAFETY: the caller's, passed on.
        let cards = unsafe { cards_pixman(r, s, cache, s.scale, Some(px)) };
        let mut inner = content(r, s, s.scale, cards.elems);
        let from = inner.len();
        inner.extend(cache.wall_pixman.elements(r, s.wallpaper, px).into_iter().flatten().map(OutElems::Full));
        tag(s, &inner[from..], "wallpaper");
        crate::leaving::prepass_pixman(r, &mut inner);
        let t = Instant::now();
        crate::blur::prepass_pixman(r, &mut inner, s.scale, px, &mut cache.blur_pixman);
        crate::cost::step(s.cost, "blur passes (in compose)", t);
        inner_filter(r, s, cache);
        let entering = crate::entering::gather_pixman(r, &mut inner, s, s.scale, px, &mut cache.entering_pixman);
        inner_filter(r, s, cache);
        // SAFETY: the same.
        let (tex, mut states) = unsafe { cache.picture.draw_pixman(r, &inner, inner_size, s.scale) }?;
        cache.seen_through.extend(seen_through(&inner, &states, px, s.scale));
        crate::cost::pass(s.cost, r, "shrink picture", &inner, px, s.scale, &states);
        states.states.extend(both(cards.states, entering).into_iter().flat_map(|c| c.states));
        Ok((tex, states))
    })();
    match made {
        Ok((tex, states)) => {
            let whole = outer_filter(r, s, cache, outer, true, screen);
            let mut elems = cursor(r, s, outer);
            tag(s, &elems, "pointer");
            crate::damage::share(&mut elems, outer);
            let picture = OutElems::Full(cache.picture.element(r.context_id(), tex, Rectangle::from_size(plan.shown.into()), Rectangle::from_size(plan.screen.into()), 1.0));
            tag(s, std::slice::from_ref(&picture), "shrunk picture");
            elems.push(picture);
            Composed { elems, inner: Some(states), failed: None, whole }
        }
        // SAFETY: the same.
        Err(e) => unsafe { fallback_pixman(r, s, cache, e, screen) },
    }
}

/// The shrink way's picture could not be made: this frame composed at the
/// output's own scale, and the reason given back (the way becomes exact).
fn fallback<R>(r: &mut R, s: &SceneInput<'_>, cache: &mut ShrinkCache, why: String, screen: bool, cards: Cards<R>) -> Composed<R>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    cache.clear();
    let outer = s.output.current_scale().fractional_scale();
    let whole = outer_filter(r, s, cache, outer, true, screen);
    let mut elems = cursor(r, s, outer);
    tag(s, &elems, "pointer");
    let content = content(r, s, outer, cards.elems);
    s.entering.after(elems.len());
    elems.extend(content);
    Composed { elems, inner: cards.states, failed: Some(why), whole }
}

/// None: not the shrink way. Else the output's own scale and the
/// picture's plan, from the one calculation that also admits the way
/// (`scale::shrink_plan`: the bounds on the picture are its own, whatever
/// `max_side` says). An error: the shrink way, but its picture cannot be
/// made (no output size, over the limits).
fn shrink_sizes(s: &SceneInput<'_>) -> Result<Option<(f64, crate::scale::ShrinkPlan)>, String> {
    shrink_plan_of(s.output, s.scale, s.max_side)
}

fn shrink_plan_of(output: &Output, scale: f64, max_side: i32) -> Result<Option<(f64, crate::scale::ShrinkPlan)>, String> {
    let outer = output.current_scale().fractional_scale();
    if scale == outer {
        return Ok(None);
    }
    let px = crate::scale::mode_px(output).ok_or("the output has no size")?;
    let exact = output.user_data().get::<crate::scale::WayCell>().and_then(|w| w.exact());
    let plan = match exact {
        Some(size) => crate::scale::sized_plan(px, size, max_side as i64),
        None => crate::scale::shrink_plan(px, outer, max_side as i64),
    }
        .ok_or_else(|| format!("its picture is over the limit ({max_side} pixels a side, {} pixels)", crate::scale::SHRINK_MAX_PIXELS))?;
    if plan.at as f64 != scale {
        return Err(format!("composed at {scale}, not at its plan's {}", plan.at));
    }
    Ok(Some((outer, plan)))
}

/// The pointer among the desktop, at a scale. It is over a question for an administrator (`asked`) while one stands.
fn cursor<R>(r: &mut R, s: &SceneInput<'_>, scale: f64) -> Vec<OutElem<R>>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    if s.question.is_some() { Vec::new() } else { pointer(r, s, scale) }
}

/// The pointer, at a scale.
fn pointer<R>(r: &mut R, s: &SceneInput<'_>, scale: f64) -> Vec<OutElem<R>>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    // The pointer's place is in the plane; what is drawn is from the screen's corner.
    let corner = s.space.output_geometry(s.output).map(|g| g.loc.to_f64()).unwrap_or_default();
    let pointer = s.pointer.map(|p| p - corner);
    let mut out = Vec::new();
    // The debug mark, in front of everything: below and right of the hot
    // spot, in the colour of where the picture comes from.
    if let (Some(pos), Some(buf)) = (pointer, s.mark) {
        let gap = crate::cursor::MARK_GAP as f64;
        let at = (pos + Point::from((gap, gap))).to_physical(scale).to_i32_round();
        out.push(OutElems::Solid(SolidColorRenderElement::from_buffer(buf, at, scale, 1.0, Kind::Cursor)));
    }
    if let Some(pos) = pointer
        && (s.ours.piece.is_some() || s.ours.cell.is_some())
    {
        // Ours, front to back: a spinner cursor's turning cell, then the
        // piece; each at the pointer less its hot spot, in whole pixels.
        let at = pos.to_physical(scale).to_i32_round();
        for (buf, corner, (w, h), (pw, ph)) in s.ours.cell.iter().chain(s.ours.piece.iter()) {
            let src = Rectangle::from_size((*pw as f64, *ph as f64).into());
            match MemoryRenderBufferRenderElement::from_buffer(r, (at + *corner).to_f64(), buf, None, Some(src), Some((*w, *h).into()), Kind::Cursor) {
                Ok(e) => out.push(OutElems::Memory(e)),
                Err(e) => tracing::warn!("cursor: {e:?}"),
            }
        }
    } else if let Some(pos) = pointer {
        match s.cursor {
            CursorImageStatus::Hidden => {}
            CursorImageStatus::Surface(surface) if !cursor_surface_ok(surface) => {
                let loc = pos.to_physical(scale);
                if let Ok(e) = MemoryRenderBufferRenderElement::from_buffer(r, loc, s.arrow, None, None, None, Kind::Cursor) {
                    out.push(OutElems::Memory(e));
                }
            }
            CursorImageStatus::Named(_) => {
                let loc = pos.to_physical(scale);
                match MemoryRenderBufferRenderElement::from_buffer(r, loc, s.arrow, None, None, None, Kind::Cursor) {
                    Ok(e) => out.push(OutElems::Memory(e)),
                    Err(e) => tracing::warn!("cursor: {e:?}"),
                }
            }
            CursorImageStatus::Surface(surface) => {
                let hotspot = with_states(surface, |st| {
                    st.data_map.get::<CursorImageSurfaceData>().map(|d| d.lock().unwrap().hotspot).unwrap_or_default()
                });
                let loc = (pos - hotspot.to_f64()).to_physical(scale).to_i32_round();
                let app = App::of(surface);
                out.extend(
                    render_elements_from_surface_tree(r, surface, loc, scale, 1.0, Kind::Cursor)
                        .into_iter()
                        .map(|e| OutElems::Surface(Counted::new(app, e))),
                );
            }
        }
    }
    out
}

/// Everything but the pointer and the wallpaper, front to back, at a scale
/// (the wallpaper is over a pass's pixels, so each compose puts it last).
///
/// It is made of two halves, each part a function of its own: what belongs to
/// the desktop (its round corners, its windows, the layers below them, and the
/// wallpaper), and what stays where it is whatever desktop is in sight (what is
/// dragged, the shell's pieces, the bar, what is beside the desktop's edge, the
/// dock).
fn content<R>(r: &mut R, s: &SceneInput<'_>, scale: f64, cards: Vec<OutElem<R>>) -> Vec<OutElem<R>>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut out = Vec::new();
    // (The desktops that move were walked before: nothing of theirs is an element of this pass.)
    s.entering.begin();
    // **While personal setup covers the desktop, its surfaces over black, the dot for a microphone in use and
    // what is dragged are all there is:** no window, piece or wallpaper (which lies under the black) is looked at.
    if s.setup.is_cover {
        over_everything(r, &mut out, &SceneInput { pieces: &[], ..s.clone() }, scale);
        let map = layer_map_for_output(s.output);
        layers(r, &mut out, s, &map, &s.setup.surfaces.iter().collect::<Vec<_>>(), scale);
        if let (Some(id), Some(px)) = (&s.setup.black, pass_size(s.output, scale, s.max_side)) {
            let black = SolidColorRenderElement::new(id.clone(), Rectangle::from_size(px), CommitCounter::default(), [0.0, 0.0, 0.0, 1.0], Kind::Unspecified);
            out.push(OutElems::Solid(black));
        }
        return out;
    }
    over_everything(r, &mut out, s, scale);
    // As Smithay's space draws it (space_render_elements), with frames:
    // the layers above windows, the windows from the top, the layers below.
    let Some(out_geo) = s.space.output_geometry(s.output) else { return out };
    let map = layer_map_for_output(s.output);
    // (Personal setup as it fades out over the desktop: over all of it.)
    layers(r, &mut out, s, &map, &s.setup.surfaces.iter().collect::<Vec<_>>(), scale);
    let (lower, upper): (Vec<&LayerSurface>, Vec<&LayerSurface>) = map
        .layers()
        .rev()
        .filter(|l| !crate::personal_setup::is_of_setup(l.wl_surface()) && !s.setup.surfaces.contains(*l))
        .partition(|l| matches!(l.layer(), Layer::Background | Layer::Bottom));
    // A full screen window that slides is over the bar and the dock, which it uncovers (way_back.rs): the
    // rest is as with none.
    let is_covering = s.front_full || !s.over_bar.is_empty();
    let as_with_none;
    let s = if s.over_bar.is_empty() {
        s
    } else {
        as_with_none = SceneInput { front_full: false, bar_down: None, ..s.clone() };
        &as_with_none
    };
    // The overlay above everything; the top layer above the windows, unless
    // the front window is fullscreen (mode.rs): then below it. What lies
    // beside the desktop's edge has its own place, whichever it asks for.
    // (The shell's dot for a microphone in use stands for the bar's sign, and
    // is drawn only where a full-screen window covers the bar: the same frame
    // as has the one has not the other.)
    let (overlay, top): (Vec<&LayerSurface>, Vec<&LayerSurface>) = upper
        .into_iter()
        .filter(|l| s.edge.is_none_or(|e| !e.is_it(l.wl_surface())))
        .filter(|l| is_covering && s.bar_down.is_none_or(|(down, height)| down < height) || l.namespace().rsplit('.').next() != Some(RECORDING_DOT))
        .partition(|l| l.layer() == Layer::Overlay);
    // Under the question about the paused apps, which is over all others, the color that says so. On
    // every screen.
    let mut overlay = overlay.as_slice();
    if let (Some(question), Some(px)) = (s.paused.question(), pass_size(s.output, scale, s.max_side)) {
        if let Some((l, rest)) = overlay.split_first().filter(|(l, _)| l.wl_surface() == question) {
            layers(r, &mut out, s, &map, &[*l], scale);
            overlay = rest;
        }
        let scrim = SolidColorRenderElement::new(s.paused.scrim.clone(), Rectangle::from_size(px), CommitCounter::default(), crate::paused::SCRIM, Kind::Unspecified);
        out.push(OutElems::Solid(scrim));
    }
    layers(r, &mut out, s, &map, overlay, scale);
    if !s.over_bar.is_empty() {
        windows(r, &mut out, &SceneInput { is_over_pass: true, ..s.clone() }, out_geo, scale);
    }
    if !cards.is_empty() {
        let (bar, rest): (Vec<&LayerSurface>, Vec<&LayerSurface>) = top.iter().copied().partition(|l| crate::corners::reserves_top(&l.cached_state()));
        layers(r, &mut out, s, &map, &bar, scale);
        // (On its way back.)
        if let Some(e) = s.edge {
            beside_the_edge(r, &mut out, s, e, &map, scale);
        }
        layers(r, &mut out, s, &map, &rest, scale);
        if let Some(c) = &s.carried {
            let its = SceneInput { carried: Some(crate::carried::Carried { is_it: true, ..c.clone() }), ..s.clone() };
            windows(r, &mut out, &its, out_geo, scale);
        }
        out.extend(cards);
        return out;
    }
    if !s.front_full {
        // The desktop's corners (corners.rs) under the top layer's surfaces
        // that reserve the top edge (the bar), above its others and the
        // windows; none under a full-screen window.
        let (bar, rest): (Vec<&LayerSurface>, Vec<&LayerSurface>) = top.iter().copied().partition(|l| crate::corners::reserves_top(&l.cached_state()));
        layers(r, &mut out, s, &map, &bar, scale);
        menus_beside_the_edge(r, &mut out, s, &map, scale);
        round_corners(r, &mut out, s, scale);
        if let Some(e) = s.edge {
            beside_the_edge(r, &mut out, s, e, &map, scale);
        }
        layers(r, &mut out, s, &map, &rest, scale);
        // (With a dock that is off the screen.)
        let at = out.len();
        along(r, &mut out, s, at, scale);
    }
    // Over a full screen window the bar, as far as it has come down, and the corners under it;
    // none of the corners while a game has game mode, so that its pictures may go to the screen as
    // they are.
    let (hung, rest): (Vec<&LayerSurface>, Vec<&LayerSurface>) =
        top.iter().copied().partition(|l| s.bar_down.is_some() && crate::corners::reserves_top(&l.cached_state()));
    if s.front_full {
        layers(r, &mut out, s, &map, &hung, scale);
        if !s.is_game_mode {
            round_corners(r, &mut out, s, scale);
        }
    }
    windows(r, &mut out, s, out_geo, scale);
    if s.front_full {
        layers(r, &mut out, s, &map, &rest, scale);
    }
    layers(r, &mut out, s, &map, &lower, scale);
    out
}

/// What a pass shows of a row that moves (row.rs), front to back: its desktops'
/// pictures, drawn now, each with its corners, over black. And what was seen
/// in them. At rest nothing.
struct Cards<R: Renderer> {
    elems: Vec<OutElem<R>>,
    states: Option<RenderElementStates>,
}

/// A desktop's own half of the scene, at its place at rest: its windows, and
/// the layers below them.
fn desktop_half<R>(r: &mut R, s: &SceneInput<'_>, scale: f64) -> Vec<OutElem<R>>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut out = Vec::new();
    let Some(out_geo) = s.space.output_geometry(s.output) else { return out };
    windows(r, &mut out, s, out_geo, scale);
    let map = layer_map_for_output(s.output);
    let lower: Vec<&LayerSurface> = map.layers().rev().filter(|l| matches!(l.layer(), Layer::Background | Layer::Bottom)).collect();
    layers(r, &mut out, s, &map, &lower, scale);
    out
}

impl<R> Cards<R>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    /// One more, at its place: its corners, over the part of its picture that
    /// is under the bar.
    #[allow(clippy::too_many_arguments)]
    fn push(&mut self, r: &mut R, s: &SceneInput<'_>, card: &crate::row::CardAt, area: Rectangle<i32, Physical>, scale: f64, picture: &Picture, drawn: (R::TextureId, RenderElementStates)) {
        let (tex, seen) = drawn;
        let at = Rectangle::new((area.loc.x + (card.x * scale).round() as i32, area.loc.y).into(), area.size);
        corner_pictures(r, &mut self.elems, s, s.corners.pieces(at, scale), scale, card.strength);
        let shown = Rectangle::<f64, BufferCoords>::new((area.loc.x as f64, area.loc.y as f64).into(), (area.size.w as f64, area.size.h as f64).into());
        self.elems.push(OutElems::Full(picture.element(r.context_id(), tex, shown, at, card.strength)));
        // (A layer below the windows is in both: it is seen if either shows it.)
        let all = self.states.get_or_insert_with(RenderElementStates::default);
        for (id, state) in seen.states {
            let had = all.states.entry(id).or_insert(state);
            if state.visible_area > had.visible_area {
                *had = state;
            }
        }
    }

    /// All of them, over black.
    fn over_black(mut self, black: &mut Option<Id>, px: Size<i32, Physical>) -> Self {
        let id = black.get_or_insert_with(Id::new).clone();
        self.elems.push(OutElems::Solid(SolidColorRenderElement::new(id, Rectangle::from_size(px), CommitCounter::default(), [0.0, 0.0, 0.0, 1.0], Kind::Unspecified)));
        self
    }
}

/// The desktops of a row that moves, for a pass of `px` pixels at `scale`. One
/// whose picture cannot be made: the pass is drawn as at rest.
fn cards_gles(r: &mut GlesRenderer, s: &SceneInput<'_>, cache: &mut ShrinkCache, scale: f64, px: Option<Size<i32, Physical>>) -> Cards<GlesRenderer> {
    let mut out = Cards { elems: Vec::new(), states: None };
    cache.cards.retain(|c| s.cards.iter().any(|at| at.desktop == c.desktop));
    let (false, Some(px), Some(area)) = (s.cards.is_empty(), px, under_the_bar(s, scale)) else { return out };
    for at in &s.cards {
        let own = SceneInput { away: at.away, ..s.clone() };
        let card = crate::row::card(&mut cache.cards, at.desktop, &cache.blur_gles, &cache.blur_pixman);
        let mut elems = desktop_half(r, &own, scale);
        elems.extend(cache.wall_gles.elements(r, s.wallpaper, px).into_iter().flatten().map(OutElems::Full));
        crate::blur::prepass_gles(r, &mut elems, scale, px, &mut card.blur_gles);
        picture_filter(r, &own, scale, &mut card.picture, &mut card.sharp);
        match card.picture.draw_gles(r, &elems, (px.w, px.h).into(), scale, crate::card_times::Step::Card) {
            Ok(drawn) => {
                cache.seen_through.extend(seen_through(&elems, &drawn.1, px, scale));
                crate::cost::pass(s.cost, r, "desktop's picture", &elems, px, scale, &drawn.1);
                out.push(r, s, at, area, scale, &card.picture, drawn);
            }
            Err(e) => {
                tracing::warn!("desktop {}: its picture could not be drawn ({e}): the row stands still", at.desktop.number());
                return Cards { elems: Vec::new(), states: None };
            }
        }
    }
    out.over_black(&mut cache.black, px)
}

/// `cards_gles` for pixman.
///
/// # Safety
///
/// The elements hold textures over the pixels of `cache.cards`: the caller drops
/// them before those are drawn again or dropped (`desktop_pixman`).
unsafe fn cards_pixman(r: &mut PixmanRenderer, s: &SceneInput<'_>, cache: &mut ShrinkCache, scale: f64, px: Option<Size<i32, Physical>>) -> Cards<PixmanRenderer> {
    let mut out = Cards { elems: Vec::new(), states: None };
    cache.cards.retain(|c| s.cards.iter().any(|at| at.desktop == c.desktop));
    let (false, Some(px), Some(area)) = (s.cards.is_empty(), px, under_the_bar(s, scale)) else { return out };
    for at in &s.cards {
        let own = SceneInput { away: at.away, ..s.clone() };
        // (One more in the list moves the others, but not their pixels.)
        let card = crate::row::card(&mut cache.cards, at.desktop, &cache.blur_gles, &cache.blur_pixman);
        let mut elems = desktop_half(r, &own, scale);
        elems.extend(cache.wall_pixman.elements(r, s.wallpaper, px).into_iter().flatten().map(OutElems::Full));
        crate::blur::prepass_pixman(r, &mut elems, scale, px, &mut card.blur_pixman);
        picture_filter(r, &own, scale, &mut card.picture, &mut card.sharp);
        // SAFETY: each picture is drawn once here, and its texture goes into what is returned, whose
        // caller drops it before the next time.
        match unsafe { card.picture.draw_pixman(r, &elems, (px.w, px.h).into(), scale) } {
            Ok(drawn) => {
                cache.seen_through.extend(seen_through(&elems, &drawn.1, px, scale));
                crate::cost::pass(s.cost, r, "desktop's picture", &elems, px, scale, &drawn.1);
                out.push(r, s, at, area, scale, &card.picture, drawn);
            }
            Err(e) => {
                tracing::warn!("desktop {}: its picture could not be drawn ({e}): the row stands still", at.desktop.number());
                return Cards { elems: Vec::new(), states: None };
            }
        }
    }
    out.over_black(&mut cache.black, px)
}

/// What is dragged and the shell's pieces: over every layer and window.
fn over_everything<R>(r: &mut R, out: &mut Vec<OutElem<R>>, s: &SceneInput<'_>, scale: f64)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    // What is dragged, over everything else (the pointer is drawn before it).
    // It takes no input: nothing looks for it under the pointer.
    if let Some((icon, at, k)) = drag_shown(s)
        && let Some(out_geo) = s.space.output_geometry(s.output)
    {
        let loc = (at - out_geo.loc.to_f64()).to_physical(scale).to_i32_round();
        let app = App::of(icon);
        out.extend(
            render_elements_from_surface_tree(r, icon, loc, scale * k, 1.0, Kind::Unspecified)
                .into_iter()
                .map(|e| OutElems::Surface(Counted::new(app, AppSurface::new(e, k)))),
        );
        tag(s, out, "drag picture");
    }
    let before = out.len();
    for (buf, (pw, ph), at) in s.pieces {
        let loc = at.loc.to_f64().to_physical(scale);
        // The piece's own size as the source, stretched to its place.
        let src = Rectangle::from_size((*pw as f64, *ph as f64).into());
        match MemoryRenderBufferRenderElement::from_buffer(r, loc, buf, None, Some(src), Some(at.size), Kind::Unspecified) {
            Ok(e) => out.push(OutElems::Memory(e)),
            Err(e) => tracing::warn!("piece: {e:?}"),
        }
    }
    tag(s, &out[before..], "shell piece");
}

/// The windows on their way to the dock are at `at` in the pass, and so are those from it, once they are
/// pictures (entering.rs).
fn along<R>(r: &mut R, out: &mut Vec<OutElem<R>>, s: &SceneInput<'_>, at: usize, scale: f64)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    if s.entering.is_front(at) {
        let mut its = Vec::new();
        crate::leaving::draw_along(r, &mut its, s.gone_windows, s.of_screen, scale);
        out.splice(at..at, its);
    }
}

/// The name of the shell's surface that is its dot for a microphone in use: the
/// last part of its namespace, which the app's id stands before (README.md, "The
/// recording dot").
pub(crate) const RECORDING_DOT: &str = "recording-dot";

/// Layer surfaces of the output, front to back, each with its material.
fn layers<R>(r: &mut R, out: &mut Vec<OutElem<R>>, s: &SceneInput<'_>, map: &LayerMap, which: &[&LayerSurface], scale: f64)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    for l in which {
        if let Some(geo) = map.layer_geometry(l)
            && let Some(down) = s.hiding.of(l.wl_surface())
        {
            let up = s.bar_down.filter(|_| crate::corners::reserves_top(&l.cached_state())).map_or(0.0, |(shown, height)| height - shown);
            let loc = (geo.loc.to_f64() + Point::from((0.0, down - up))).to_physical_precise_round(scale);
            let app = App::of(l.wl_surface());
            let before = out.len();
            out.extend(l.render_elements::<AppSurface<R>>(r, loc, Scale::from(scale), 1.0).into_iter().map(|e| OutElems::Surface(Counted::new(app, e))));
            // Behind its popups.
            let (pictures, over_way) = s.pictures.elements(r, s.ways, l.wl_surface(), geo.size, loc, scale);
            let is_dock = s.pictures.is_dock(l.wl_surface());
            if is_dock || !pictures.is_empty() {
                let own = before + crate::pictures::own_from(&out[before..], l.wl_surface());
                out.splice(own..own, pictures);
                if is_dock {
                    along(r, out, s, own, scale);
                    // (In front of the window that arrives.)
                    out.splice(own..own, over_way);
                }
            }
            tag(s, &out[before..], &format!("layer {}", l.namespace()));
            // A layer's material behind it, its fill first (its popups' are not drawn yet).
            let parts = crate::blur::parts_px(l.wl_surface(), loc, scale);
            out.extend(crate::fill::FillElement::new(l.wl_surface(), crate::material::fill_of(l.wl_surface()), parts.clone(), None, &s.colors(scale)).map(OutElems::Fill));
            if s.material
                && let Some(m) = crate::blur::MaterialElement::new(l.wl_surface(), parts, None)
            {
                out.push(OutElems::Material(m));
            }
        }
    }
}

/// The menus of the surface beside the desktop's end edge, seen whole (edge.rs).
fn menus_beside_the_edge<R>(r: &mut R, out: &mut Vec<OutElem<R>>, s: &SceneInput<'_>, map: &LayerMap, scale: f64)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    if let Some((l, geo)) = s.edge.and_then(|e| e.shown()).and_then(|l| Some((l, map.layer_geometry(l)?))) {
        let (before, app) = (out.len(), App::of(l.wl_surface()));
        let corner: Point<i32, Physical> = geo.loc.to_physical_precise_round(scale);
        for (popup, offset) in PopupManager::popups_for_surface(l.wl_surface()) {
            let from: Point<i32, Physical> = (offset - popup.geometry().loc).to_f64().to_physical(scale).to_i32_round();
            out.extend(
                render_elements_from_surface_tree::<_, AppSurface<R>>(r, popup.wl_surface(), corner + from, scale, 1.0, Kind::Unspecified)
                    .into_iter()
                    .map(|e| OutElems::Surface(Counted::new(app, e))),
            );
        }
        tag(s, &out[before..], &format!("layer {}", l.namespace()));
    }
}

/// The desktop's round corners.
fn round_corners<R>(r: &mut R, out: &mut Vec<OutElem<R>>, s: &SceneInput<'_>, scale: f64)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    corner_pictures(r, out, s, desktop_corners(s, scale), scale, 1.0);
}

/// The pictures of a desktop's round corners.
fn corner_pictures<R>(r: &mut R, out: &mut Vec<OutElem<R>>, s: &SceneInput<'_>, pieces: Vec<crate::corners::Piece>, scale: f64, strength: f32)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let before = out.len();
    for p in pieces {
        let size = Size::<i32, Logical>::from(((p.at.size.w as f64 / scale).round() as i32, (p.at.size.h as f64 / scale).round() as i32));
        // The whole picture as the source (its own pixels), drawn one for one on its square.
        let src = Rectangle::from_size((p.at.size.w as f64, p.at.size.h as f64).into());
        match MemoryRenderBufferRenderElement::from_buffer(r, p.at.loc.to_f64(), &p.buf, Some(strength), Some(src), Some(size), Kind::Unspecified) {
            Ok(e) => out.push(OutElems::Snapped(Snapped { inner: e, geo: p.at, id: None })),
            Err(e) => tracing::warn!("desktop corner: {e:?}"),
        }
    }
    tag(s, &out[before..], "desktop corner");
}

/// The windows of the pass, front to back, each with its frame and its popups.
fn windows<R>(r: &mut R, out: &mut Vec<OutElem<R>>, s: &SceneInput<'_>, out_geo: Rectangle<i32, Logical>, scale: f64)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    for w in s.windows().rev().filter(|w| s.over_bar.contains(w) == s.is_over_pass) {
        // What has gone from over it (leaving.rs).
        if !s.gone_windows.is_empty() {
            let id = crate::state::win_id(w);
            crate::leaving::draw_windows(r, out, s.gone_windows, s.of_screen, scale, |over| over == Some(id));
        }
        // Its grips' tint over it, when shown: placed from the output's
        // origin in the pass's pixels (grips_show.rs).
        let before = out.len();
        for (geo, buf) in s.grip_tints.get(&crate::state::win_id(w)).filter(|t| t.at(scale)).map_or(&[][..], |t| &t.pieces[..]) {
            let size = Size::<i32, Logical>::from(((geo.size.w as f64 / scale).round() as i32, (geo.size.h as f64 / scale).round() as i32));
            let src = Rectangle::from_size((geo.size.w as f64, geo.size.h as f64).into());
            match MemoryRenderBufferRenderElement::from_buffer(r, geo.loc.to_f64(), buf, None, Some(src), Some(size), Kind::Unspecified) {
                Ok(e) => out.push(OutElems::Snapped(Snapped { inner: e, geo: *geo, id: None })),
                Err(e) => tracing::warn!("grips' tint: {e:?}"),
            }
        }
        tag(s, &out[before..], "grip tint");
        let Some(loc) = s.space.drawn_location(w) else { continue };
        // The client chooses its geometry and its surfaces' places: sums
        // with them are made on values brought into range (shape.rs).
        // A fullscreen window's smaller buffer is drawn centered (mode.rs).
        let (geo, wbox) = (crate::shape::geometry(w), crate::shape::bbox(w));
        let frame = s.frames.get(&crate::state::win_id(w));
        let origin = loc - geo.loc + frame.map(|f| f.offset).unwrap_or_default();
        let bbox = Rectangle::new(origin + wbox.loc, wbox.size);
        // (A popup may reach a screen that nothing else of its window does.)
        let popups = crate::app_scale::rect_holding(crate::shape::sane_rect(w.bbox_with_popups()), crate::shape::sane_rect(w.geometry()).loc, crate::app_scale::of_window(w));
        let bbox = bbox.merge(Rectangle::new(origin + popups.loc, popups.size));
        let reach = frame
            .map(|f| f.bar.iter().fold(f.shadow.as_ref().map_or(bbox, |s| bbox.merge(s.bounds(scale))), |b, (_, _, at)| b.merge(*at)))
            .map(|b| frame.and_then(|f| f.ground.as_ref()).map_or(b, |g| b.merge(g.bar)))
            .map(|b| frame.and_then(|f| f.backdrop.as_ref()).map_or(b, |(r, _)| b.merge(*r)))
            .unwrap_or(bbox);
        let leaves = w.toplevel().is_some_and(|t| s.gone.iter().any(|g| g.root == *t.wl_surface()));
        if !out_geo.overlaps(reach) && !leaves {
            continue;
        }
        let own = out.len();
        // Its surfaces at its app's factor (app_scale.rs).
        let corner = crate::shape::sane_rect(w.geometry()).loc;
        let at = Placed::new(loc + frame.map(|f| f.offset).unwrap_or_default(), corner, out_geo.loc, scale, crate::app_scale::of_window(w), s.space.rest(w, scale));
        // A window with a material and no frame of ours is drawn the framed
        // way, with nothing of a frame, so that its material has its place;
        // so is one that a popup is leaving from.
        let bare = crate::frames::Frame::default();
        let frame = match frame.filter(|f| f.draws()) {
            None if leaves || has_material(w, s.material) => Some(&bare),
            f => f,
        };
        match frame {
            None => {
                let app = w.toplevel().map(|tl| App::of(tl.wl_surface())).unwrap_or_default();
                let before = out.len();
                out.extend(
                    w.render_elements::<WaylandSurfaceRenderElement<R>>(r, at.surfaces, Scale::from(at.scale), 1.0)
                        .into_iter()
                        .map(|e| OutElems::Surface(Counted::new(app, AppSurface::new(e, at.k)))),
                );
                tag(s, &out[before..], "window");
            }
            Some(f) => {
                let around = Around { material: s.material, colors: s.colors(scale), is_grabbed: s.grabbed == Some(w), is_focused: s.focused.as_ref() == Some(w), gone: s.gone, cost: s.cost };
                window_framed(r, out, w, f, &at, scale, &around);
            }
        }
        s.entering.has(crate::state::win_id(w), own, out.len());
    }
    if !s.gone_windows.is_empty() && !s.is_over_pass {
        let shown: Vec<u64> = s.windows().map(crate::state::win_id).collect();
        crate::leaving::draw_windows(r, out, s.gone_windows, s.of_screen, scale, |over| over.is_none_or(|id| !shown.contains(&id)));
    }
}

/// The surface beside the desktop's end edge, over black: at one place, and as
/// far as the edge has uncovered it (edge.rs). A material of its own is not
/// drawn: behind it is black.
fn beside_the_edge<R>(r: &mut R, out: &mut Vec<OutElem<R>>, s: &SceneInput<'_>, edge: &crate::edge::Edge, map: &LayerMap, scale: f64)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let Some(all) = under_the_bar(s, scale) else { return };
    let black = edge.black(all, scale);
    if let Some((l, geo)) = map.layers().find(|l| edge.is_it(l.wl_surface())).and_then(|l| Some((l, map.layer_geometry(l)?))) {
        let (before, app) = (out.len(), App::of(l.wl_surface()));
        let corner: Point<i32, Physical> = geo.loc.to_physical_precise_round(scale);
        out.extend(
            render_elements_from_surface_tree::<_, AppSurface<R>>(r, l.wl_surface(), corner, scale, 1.0, Kind::Unspecified)
                .into_iter()
                .map(|e| OutElems::Beside(Counted::new(app, Beside::new(e, black.seen(), scale)))),
        );
        tag(s, &out[before..], &format!("layer {}", l.namespace()));
    }
    out.push(OutElems::Black(black));
}

/// The desktop's corners for a pass composed at `scale`: their area in the
/// pass's pixels, up to the desktop's end edge (edge.rs).
fn desktop_corners(s: &SceneInput<'_>, scale: f64) -> Vec<crate::corners::Piece> {
    if s.corners.radius == 0 {
        return Vec::new();
    }
    let Some(mut area) = under_the_bar(s, scale) else { return Vec::new() };
    area.size.w -= s.edge.map_or(0, |e| e.px(scale, area.size.w));
    s.corners.pieces(area, scale)
}

/// The pixels of a pass composed at `scale` from the points reserved at the top
/// edge to the screen's own sides and bottom (the shrink way's picture shows the
/// screen in part of it, `shown`).
fn under_the_bar(s: &SceneInput<'_>, scale: f64) -> Option<Rectangle<i32, Physical>> {
    let outer = s.output.current_scale().fractional_scale();
    let px = if scale == outer {
        s.output.current_mode().map(|m| s.output.current_transform().transform_size(m.size)).map(|z| (z.w, z.h))
    } else {
        shrink_sizes(s).ok().flatten().map(|(_, p)| (p.shown.0.round() as i32, p.shown.1.round() as i32))
    };
    let (w, h) = px.filter(|(w, h)| *w > 0 && *h > 0)?;
    // Over a full screen window: the bar's lower edge as the bar is drawn, rounded as it is, or
    // the screen's own top.
    let top = if s.front_full {
        s.bar_down.map_or(0, |(down, height)| (height * scale).round() as i32 + (-(height - down) * scale).round() as i32)
    } else {
        (s.corners_top.max(0) as f64 * scale).round() as i32
    }
    .clamp(0, h);
    Some(Rectangle::new((0, top).into(), (w, h - top).into()))
}

/// A popup's surface from its window's surface, in points: `offset` is its
/// place from the window's geometry (Smithay's `popups_for_surface`). In its
/// app's points (app_scale.rs).
pub fn popup_from(w: &Window, popup: &PopupKind, offset: Point<i32, Logical>) -> Point<i32, Logical> {
    crate::shape::sane_rect(w.geometry()).loc + crate::shape::sane_rect(Rectangle::new(offset, Default::default())).loc - crate::shape::sane_rect(popup.geometry()).loc
}

/// Where that is in pixels, from `base`, the window's surface: by the
/// window's one rule (frames.rs, `edge`), so that the popup meets the
/// window's parts where they meet in points (6 of the outside reading of
/// T352).
pub fn popup_px(base: Point<i32, Physical>, from: Point<i32, Logical>, scale: f64) -> Point<i32, Physical> {
    let e = |v: i32| crate::frames::edge(v as i64, scale);
    (base.x.saturating_add(e(from.x)), base.y.saturating_add(e(from.y))).into()
}

/// A framed window, front to back: its popups (one that has gone and is
/// still seen over the one it opened from, or under them all; leaving.rs),
/// the light line on its edge, its bar's buttons and title, a stuck window's
/// spinner, its bar's ground, a stuck window's dark layer, its surfaces cut
/// to its body (or whole), its shadow.
#[allow(clippy::too_many_arguments)]
pub fn window_framed<R>(
    r: &mut R,
    out: &mut Vec<OutElem<R>>,
    w: &Window,
    f: &crate::frames::Frame,
    at: &Placed,
    scale: f64,
    s: &Around<'_>,
) where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let Some(tl) = w.toplevel() else { return };
    let surface = tl.wl_surface();
    let (material, colors) = (s.material, &s.colors);
    let (grabbed, focused) = (s.is_grabbed, s.is_focused);
    // (Its popups' too: a popup is of its parent's client.)
    let app = App::of(surface);
    // The window's surfaces' origin on the output, in points, and in
    // pixels, and the scale they are drawn at (app_scale.rs).
    let (render_loc, drawn) = (at.surfaces, at.scale);
    let popups: Vec<(PopupKind, Point<i32, Logical>)> = PopupManager::popups_for_surface(surface).collect();
    for (popup, offset) in &popups {
        crate::leaving::draw(r, out, s.gone, surface, render_loc, drawn, |from| from == popup.wl_surface());
        let place = popup_px(render_loc, popup_from(w, popup, *offset), drawn);
        let before = out.len();
        out.extend(
            render_elements_from_surface_tree(r, popup.wl_surface(), place, drawn, 1.0, Kind::Unspecified)
                .into_iter()
                .map(|e| OutElems::Surface(Counted::new(app, AppSurface::new(e, at.k)))),
        );
        tag_for(s.cost, &out[before..], "popup");
        // A popup's material behind it: what is behind it may be its
        // window, another window or the desktop (blur.rs). Its fill first.
        let parts = crate::blur::parts_px(popup.wl_surface(), place, drawn);
        out.extend(crate::fill::FillElement::new(popup.wl_surface(), crate::material::fill_of(popup.wl_surface()), parts.clone(), None, colors).map(OutElems::Fill));
        if material && let Some(mut m) = crate::blur::MaterialElement::new(popup.wl_surface(), parts, None) {
            m.grabbed = grabbed;
            if focused {
                m.rank = m.rank.min(1);
            }
            out.push(OutElems::Material(m));
        }
    }
    crate::leaving::draw(r, out, s.gone, surface, render_loc, drawn, |from| popups.iter().all(|(p, _)| p.wl_surface() != from));
    // Every part of the window on the pixels the one rule gives it, from
    // its surfaces' origin (frames.rs, `snap`; T352), or an app's drawn
    // smaller from its geometry's corner (app_scale.rs).
    let (anchor, anchor_px) = (at.anchor, at.anchor_px);
    let placed = |at: Rectangle<i32, Logical>| crate::frames::place(anchor_px, anchor, at, scale);
    // The window's own material, behind its shadow (which is then not in
    // its backdrop), cut by its rounded outline; none when fullscreen (no
    // outline, and nothing of the desktop behind it to show).
    let outline = f.outline.map(|(rect, radius, bottom_only)| {
        let r = (radius as f64 * scale) as f32;
        crate::blur::PxPart::new(placed(rect), if bottom_only { [0.0, 0.0, r, r] } else { [r; 4] })
    });
    // Its parts, cut straight to what the mode lets be seen, as its surfaces are; the outline
    // stays whole, as theirs does.
    let parts = || -> Vec<crate::blur::PxPart> {
        let parts = crate::blur::parts_px(surface, render_loc, drawn);
        match f.clip.map(placed) {
            Some(c) => parts.iter().filter_map(|p| p.cut(c)).collect(),
            None => parts,
        }
    };
    let behind = || -> Option<crate::blur::MaterialElement<R::TextureId>> {
        if !material || f.backdrop.is_some() {
            return None;
        }
        let mut m = crate::blur::MaterialElement::new(surface, parts(), outline)?;
        m.grabbed = grabbed;
        if focused {
            m.rank = m.rank.min(1);
        }
        Some(m)
    };
    let memory = |r: &mut R, out: &mut Vec<OutElem<R>>, slices: &[crate::frames::Slice], strength: Option<f32>| {
        for (buf, src, at) in slices {
            let geo = placed(*at);
            if geo.is_empty() {
                continue;
            }
            match MemoryRenderBufferRenderElement::from_buffer(r, geo.loc.to_f64(), buf, strength, Some(*src), Some(at.size), Kind::Unspecified) {
                Ok(e) => out.push(OutElems::Snapped(Snapped { inner: e, geo, id: None })),
                Err(e) => tracing::warn!("frame: {e:?}"),
            }
        }
    };
    // The window's fill (whatever the blur does, and fullscreen too: the
    // client painted nothing there; fill.rs), its material, then its shadow
    // behind it, which its backdrop leaves out (blur.rs, `skip`).
    // By the pixel, not in points: a line at the window's edge stays sharp
    // and on it at a fractional scale (T622).
    let around = |r: &mut R, out: &mut Vec<OutElem<R>>, picture: &Option<crate::frames::NineSlice>, kind: &str| -> usize {
        let before = out.len();
        for (buf, id, src, geo) in picture.iter().flat_map(|p| p.place(placed(p.around))) {
            let size = geo.size.to_f64().to_logical(scale).to_i32_ceil();
            match MemoryRenderBufferRenderElement::from_buffer(r, geo.loc.to_f64(), &buf, None, Some(src), Some(size), Kind::Unspecified) {
                Ok(e) => out.push(OutElems::Snapped(Snapped { inner: e, geo, id: Some(id) })),
                Err(e) => tracing::warn!("{kind}: {e:?}"),
            }
        }
        tag_for(s.cost, &out[before..], kind);
        out.len() - before
    };
    // What is behind the bar's buttons, in front of the app's surfaces (no
    // app paints over it): our own windows' fill and blur, of the bar, cut
    // by the whole frame's outline. Its material's place in the list, whose
    // backdrop leaves out all that is the window's.
    let ground = |out: &mut Vec<OutElem<R>>| -> Option<usize> {
        let g = f.ground.as_ref()?;
        let outline = g.outline.map(|(rect, radius)| crate::blur::PxPart::new(placed(rect), [(radius as f64 * scale) as f32; 4]));
        let parts = vec![crate::blur::PxPart::new(placed(g.bar), [0.0; 4])];
        let tone = crate::fill::bar_tone(g.is_dark, colors.is_offered);
        out.extend(crate::fill::FillElement::new(surface, Some(tone), parts.clone(), outline, colors).map(|fill| OutElems::Fill(fill.of_bar())));
        let mut m = crate::blur::MaterialElement::new(surface, parts, outline).filter(|_| material)?.of_bar();
        m.grabbed = grabbed;
        out.push(OutElems::Material(m));
        Some(out.len() - 1)
    };
    let shadow_behind = |r: &mut R, out: &mut Vec<OutElem<R>>, m: Option<crate::blur::MaterialElement<R::TextureId>>, ground: Option<usize>| {
        out.extend(crate::fill::FillElement::new(surface, crate::material::fill_of(surface), parts(), outline, colors).map(OutElems::Fill));
        let at = m.map(|m| {
            out.push(OutElems::Material(m));
            out.len() - 1
        });
        let n = around(r, out, &f.shadow, "shadow");
        if let Some(OutElems::Material(m)) = at.and_then(|i| out.get_mut(i)) {
            m.skip = n;
        }
        if let Some(i) = ground {
            let n = out.len() - 1 - i;
            if let OutElems::Material(m) = &mut out[i] {
                m.skip = n;
            }
        }
    };
    around(r, out, &f.rim, "rim");
    let before = out.len();
    memory(r, out, &f.bar, None);
    if let Some((s, strength)) = &f.spinner {
        memory(r, out, std::slice::from_ref(s), Some(*strength));
    }
    tag_for(s.cost, &out[before..], "title bar");
    let ground = ground(out);
    let tree = |r: &mut R| -> Vec<AppSurface<R>> {
        render_elements_from_surface_tree(r, surface, render_loc, drawn, 1.0, Kind::Unspecified).into_iter().map(|e| AppSurface::new(e, at.k)).collect()
    };
    // Cut to its rounded rectangle (T377, T563): every
    // surface of its tree (subsurfaces too, not its popups) cut to the
    // rectangle, and to what the mode lets be seen; the dark layer the same.
    if let Some(round) = &f.round {
        let dim = if f.dim_round.is_some() { crate::frames::STUCK_DIM } else { 0.0 };
        let clip_of = |rect: Rectangle<i32, Logical>, radius: u32, bottom_only: bool| RoundClip {
            rect: placed(rect),
            radius: radius as f64 * scale,
            corners: if bottom_only { [false, false, true, true] } else { [true; 4] },
            dim,
        };
        let clip = clip_of(round.rect, round.radius, round.bottom_only);
        let was = round.was.map(|(rect, radius, bottom_only)| clip_of(rect, radius, bottom_only));
        let before = out.len();
        let cut = match f.clip {
            Some(c) => round.rect.intersection(c).map(placed).unwrap_or_default(),
            None => clip.rect,
        };
        if let Some((at, buf)) = &f.dim_round {
            out.extend(dark_layer(r, buf, at.size, placed(*at), clip, was));
        }
        if !cut.is_empty() {
            // Front to back: each surface is hidden, in the squares, where
            // one in front of it is opaque. A client chooses how many
            // surfaces it has: the list keeps no rectangle that one in it
            // already holds, and at most `HIDDEN_MAX` (past that, a surface
            // is cut where it is seen, as if nothing were in front of it:
            // its edge a little too opaque, never a wrong picture), so the
            // work stays linear in the number of surfaces. One wholly behind
            // an opaque rectangle of one in front (`whole`, as short) shows
            // nothing, in the squares or out of them, and is left out: the
            // library passes over it only out of the squares.
            let squares = clip.squares();
            let mut opaque: Vec<Rectangle<i32, Physical>> = Vec::new();
            let mut whole: Vec<Rectangle<i32, Physical>> = Vec::new();
            for e in tree(r).into_iter().filter_map(|e| CropRenderElement::from_element(e, scale, cut)) {
                let geo = e.geometry(Scale::from(scale));
                if whole.iter().any(|w| w.contains_rect(geo)) {
                    continue;
                }
                let hidden = opaque.clone();
                let at = geo.loc;
                for o in e.opaque_regions(Scale::from(scale)) {
                    let o = Rectangle::new((o.loc.x.saturating_add(at.x), o.loc.y.saturating_add(at.y)).into(), o.size);
                    if whole.len() < HIDDEN_MAX {
                        whole.push(o);
                    }
                    for part in squares.iter().filter_map(|s| s.intersection(o)) {
                        if opaque.len() < HIDDEN_MAX && !opaque.iter().any(|h| h.contains_rect(part)) {
                            opaque.push(part);
                        }
                    }
                }
                out.push(OutElems::Rounded(Counted::new(app, Rounded { inner: e, clip, was, hidden, outside_only: false, at })));
            }
        }
        tag_for(s.cost, &out[before..], "window");
        shadow_behind(r, out, behind(), ground);
        if let Some((at, buf)) = &f.backdrop {
            let geo = placed(*at);
            out.push(OutElems::SnappedSolid(Snapped { inner: SolidColorRenderElement::from_buffer(buf, geo.loc, scale, 1.0, Kind::Unspecified), geo, id: None }));
        }
        return;
    }
    if let Some((at, buf)) = &f.dim {
        let geo = placed(*at);
        out.push(OutElems::SnappedSolid(Snapped { inner: SolidColorRenderElement::from_buffer(buf, geo.loc, scale, 1.0, Kind::Unspecified), geo, id: None }));
    }
    // Cut to what the mode lets be seen.
    let before = out.len();
    match f.clip.map(placed) {
        Some(rect) => out.extend(tree(r).into_iter().filter_map(|e| CropRenderElement::from_element(e, scale, rect)).map(|e| OutElems::Crop(Counted::new(app, e)))),
        None => out.extend(tree(r).into_iter().map(|e| OutElems::Surface(Counted::new(app, e)))),
    }
    tag_for(s.cost, &out[before..], "window");
    shadow_behind(r, out, behind(), ground);
    if let Some((at, buf)) = &f.backdrop {
        let geo = placed(*at);
        out.push(OutElems::SnappedSolid(Snapped { inner: SolidColorRenderElement::from_buffer(buf, geo.loc, scale, 1.0, Kind::Unspecified), geo, id: None }));
    }
}

/// Whether a window or one of its popups has a material that draws something: its blur, when
/// blurs are drawn (`blurred`), or its fill.
fn has_material(w: &Window, blurred: bool) -> bool {
    let Some(tl) = w.toplevel() else { return false };
    let surface = tl.wl_surface();
    let draws = |s: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface| {
        (blurred || crate::material::fill_of(s).is_some()) && crate::material::rects_of(s).is_some()
    };
    draws(surface) || PopupManager::popups_for_surface(surface).any(|(p, _)| draws(p.wl_surface()))
}

/// One element of a frame as the damage tracker draws it (T588): while its
/// own draw runs, it says that it is the one being drawn, so that a frame
/// whose draw fails on it can be drawn again without it. Everything else is
/// the element's own.
pub struct Watched<'a, E> {
    e: &'a E,
    i: usize,
    at: &'a Cell<Option<usize>>,
}

impl<E: Element> Element for Watched<'_, E> {
    fn id(&self) -> &Id {
        self.e.id()
    }
    fn current_commit(&self) -> CommitCounter {
        self.e.current_commit()
    }
    fn location(&self, scale: Scale<f64>) -> Point<i32, Physical> {
        self.e.location(scale)
    }
    fn src(&self) -> Rectangle<f64, BufferCoords> {
        self.e.src()
    }
    fn transform(&self) -> Transform {
        self.e.transform()
    }
    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.e.geometry(scale)
    }
    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.e.damage_since(scale, commit)
    }
    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        self.e.opaque_regions(scale)
    }
    fn alpha(&self) -> f32 {
        self.e.alpha()
    }
    fn kind(&self) -> Kind {
        self.e.kind()
    }
    fn is_framebuffer_effect(&self) -> bool {
        self.e.is_framebuffer_effect()
    }
}

impl<R: Renderer, E: RenderElement<R>> RenderElement<R> for Watched<'_, E> {
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), R::Error> {
        self.at.set(Some(self.i));
        let r = self.e.draw(frame, src, dst, damage, opaque_regions, cache);
        if r.is_ok() {
            self.at.set(None);
        }
        r
    }
    fn underlying_storage(&self, renderer: &mut R) -> Option<smithay::backend::renderer::element::UnderlyingStorage<'_>> {
        self.e.underlying_storage(renderer)
    }
    fn capture_framebuffer(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        cache: &smithay::utils::user_data::UserDataMap,
    ) -> Result<(), R::Error> {
        self.at.set(Some(self.i));
        let r = self.e.capture_framebuffer(frame, src, dst, cache);
        if r.is_ok() {
            self.at.set(None);
        }
        r
    }
}

/// Draws a frame of `elems` with `draw` (the damage tracker's or the
/// screen's pass, which gets them watched). When the pass fails on one
/// element's draw, that element leaves `elems` and the frame is drawn again
/// at once, once, without it (T588): on the CPU painter a client's shm
/// buffer is read at each draw, and a read that faults (its pool's file cut
/// under it) fails the draw and ends that client; the one client's surface
/// then misses one frame instead of everyone. The pass that failed has
/// already dropped the damage tracker's state, so the second draws the
/// whole output. A failure outside any element's draw (binding the target,
/// finishing the frame), or a second failure, is the caller's as before.
/// Returns the pass's result and, when it was drawn again, why the first
/// failed.
pub fn draw_sparing<E: Element, T>(
    elems: &mut Vec<E>,
    mut draw: impl FnMut(&[Watched<'_, E>]) -> Result<T, String>,
) -> (Result<T, String>, Option<String>) {
    let at = Cell::new(None);
    let first = draw(&elems.iter().enumerate().map(|(i, e)| Watched { e, i, at: &at }).collect::<Vec<_>>());
    let (Err(why), Some(i)) = (&first, at.get()) else { return (first, None) };
    let why = format!("{why}; the element {:?}", elems[i].id());
    elems.remove(i);
    at.set(None);
    let again = draw(&elems.iter().enumerate().map(|(i, e)| Watched { e, i, at: &at }).collect::<Vec<_>>());
    (again, Some(why))
}

/// What the control socket reports as the frame log.
#[derive(Default, Clone, serde::Serialize)]
pub struct FrameLog {
    /// Frames drawn (on the screen: queued for a page flip) since start.
    pub drawn: u64,
    /// Repaints that found nothing to draw.
    pub empty: u64,
    /// Page flips completed (screen only).
    pub flips: u64,
    /// The pixels damaged in the frames drawn since start (headless: the
    /// sum of each frame's damage rectangles), for the checks (T377).
    pub damaged_px: u64,
    pub ready_ms: Option<f64>,
    pub first_frame_ms: Option<f64>,
    pub first_flip_ms: Option<f64>,
    pub first_window_ms: Option<f64>,
    pub first_window_frame_ms: Option<f64>,
    /// The last frames: [ms since start, µs to draw].
    pub recent: VecDeque<[f64; 2]>,
    /// Copies into the stuck windows' shared spinner cell (frames.rs): at
    /// most one a frame.
    pub spinner_copies: u64,
    /// Pictures of windows' shadows and rims made for it (frames.rs, `SlicedPictures`).
    pub sliced_made: u64,
    /// Wake-ups for covered surfaces' overdue frame callbacks
    /// (`arm_overdue`).
    pub overdue_wakes: u64,
    /// The windows that the last pass went through (screens.rs, `windows_shown`).
    pub windows: usize,
    /// The enlarging filter of the last frame drawn, sharp (true) or
    /// smoothed: the output's pass's, and the shrink way's picture's
    /// (null when not drawn or not known). For the checks (T352).
    pub sharp: [Option<bool>; 2],
    /// Frames whose draw failed on one element and that were drawn again at
    /// once without it (`draw_sparing`, T588).
    pub spared: u64,
    /// Pictures shown whose pass had waited for what the clients draw in answer to the refresh
    /// before, and those of them that came a refresh too late (pace.rs, T1390).
    pub waited: u64,
    pub late: u64,
    /// Wake-ups for a pass that waited.
    pub pace_wakes: u64,
    /// The longest pass remembered, and how long after a refresh a pass draws by it (null: at
    /// once), in µs, as of the last picture shown.
    pub worst_us: f64,
    pub wait_us: Option<f64>,
    /// The last passes that drew, the card's work included: [ms since start, µs].
    pub whole: VecDeque<[f64; 2]>,
}

impl FrameLog {
    pub fn drawn(&mut self, at_ms: f64, took: Duration, has_window: bool) {
        self.drawn += 1;
        self.first_frame_ms.get_or_insert(at_ms);
        if has_window {
            self.first_window_frame_ms.get_or_insert(at_ms);
        }
        if self.recent.len() == 64 {
            self.recent.pop_front();
        }
        self.recent.push_back([at_ms, took.as_micros() as f64]);
    }
}

impl Comp {
    /// Where the pointer is drawn, if it is on the output. Nowhere while the
    /// screen is locked and the cover has nothing to point at.
    pub fn scene_pointer(&self, screen: ScreenId) -> Option<Point<f64, Logical>> {
        if self.lock.is_shut() && !self.lock_program_has_pointer(screen) && !self.between_has_pointer() {
            return None;
        }
        let pointer = self.seat.get_pointer().unwrap().current_location();
        self.output_rect(screen).to_f64().contains(pointer).then_some(pointer)
    }

    pub fn frame_duration(&self, screen: ScreenId) -> Duration {
        let mhz = self.screens[screen].output.current_mode().map(|m| m.refresh).filter(|r| *r > 0).unwrap_or(60_000);
        Duration::from_secs_f64(1000.0 / mhz as f64)
    }

    /// Ask for a frame. Nothing is drawn until something asks.
    ///
    /// It asks every screen for one: for what is not one screen's. A caller that knows the screens
    /// says which (`schedule_redraw_on`), for a pass that finds nothing to draw on one screen still
    /// takes time from the others', all of them on this thread.
    pub fn schedule_redraw(&mut self) {
        let mut queued = false;
        for screen in self.screens.ids() {
            queued |= self.queue_render(screen);
        }
        // An idle callback runs only once the loop wakes: wake it, or the
        // frame waits for an unrelated event.
        if queued {
            self.loop_signal.wakeup();
        }
    }

    /// The same for the screens that want it, a bit each (`ScreenId::bit`).
    pub fn schedule_redraw_on(&mut self, screens: u8) {
        let mut queued = false;
        for screen in self.screens.ids().filter(|s| screens & s.bit() != 0) {
            queued |= self.queue_render(screen);
        }
        if queued {
            self.loop_signal.wakeup();
        }
    }

    /// Whether a pass was queued now.
    fn queue_render(&mut self, screen: ScreenId) -> bool {
        self.screens[screen].dirty = true;
        if self.is_behind() {
            self.unseen_asked();
            return false;
        }
        if self.screens[screen].render_queued {
            return false;
        }
        self.screens[screen].render_queued = true;
        self.queue_due(screen);
        true
    }

    /// `screen`'s pass is drawn once the loop has heard of everything else that is due.
    fn queue_due(&mut self, screen: ScreenId) {
        self.screens[screen].is_due = true;
        if !std::mem::replace(&mut self.due_queued, true) {
            self.handle.insert_idle(|state| state.draw_due());
        }
    }

    /// A screen's time to draw has come. With one screen it draws at once. With more, all that
    /// came due together are drawn one after another by `draw_due`: one thread draws for all.
    pub fn pass_due(&mut self, screen: ScreenId) {
        if self.screens.is_one() {
            self.render(screen);
        } else {
            self.queue_due(screen);
        }
    }

    /// The passes that are due, the one whose refresh is nearest first
    /// (docs/proposals/several-screens.md, section 5).
    fn draw_due(&mut self) {
        self.due_queued = false;
        let now = Instant::now();
        let mut due = Vec::new();
        for screen in self.screens.ids() {
            if std::mem::take(&mut self.screens[screen].is_due) {
                let frame = self.frame_duration(screen);
                // A screen with no clock of its own shows a pass a frame after it may begin.
                let next = self.screens[screen].pace.next(now, frame).unwrap_or_else(|| self.backend.may_begin(screen).map_or(now, |at| at.max(now)) + frame);
                due.push((next, screen));
            }
        }
        due.sort_by_key(|(next, _)| *next);
        for (_, screen) in due {
            if !self.screens.has(screen) {
                continue;
            }
            self.screens[screen].render_queued = false;
            if self.screens[screen].dirty {
                self.render(screen);
            }
        }
    }

    /// Render again after `delay` (if still wanted). False if the timer
    /// could not be made. No frame asked for meanwhile is drawn sooner: for a refresh, or for
    /// the wait after a frame that failed.
    pub fn render_after(&mut self, screen: ScreenId, delay: Duration) -> bool {
        if self.screens[screen].render_queued {
            return true;
        }
        let ok = self
            .handle
            .insert_source(Timer::from_duration(delay), move |_, _, state| {
                if !state.screens.has(screen) {
                    return TimeoutAction::Drop;
                }
                state.screens[screen].render_queued = false;
                if state.screens[screen].dirty {
                    state.pass_due(screen);
                }
                TimeoutAction::Drop
            })
            .is_ok();
        self.screens[screen].render_queued = ok;
        ok
    }

    /// Render again after `delay`, unless a commit with damage asks before (`render`): a timer
    /// of its own, so that such a commit still queues a pass.
    fn render_after_empty(&mut self, screen: ScreenId, delay: Duration) {
        if self.screens[screen].empty_timer {
            return;
        }
        self.screens[screen].empty_timer = self
            .handle
            .insert_source(Timer::from_duration(delay), move |_, _, state| {
                if !state.screens.has(screen) {
                    return TimeoutAction::Drop;
                }
                state.screens[screen].empty_timer = false;
                if state.screens[screen].dirty {
                    state.pass_due(screen);
                }
                TimeoutAction::Drop
            })
            .is_ok();
    }

    pub fn render(&mut self, screen: ScreenId) {
        if self.screens[screen].is_dark {
            return;
        }
        // (Asked for in front.)
        if self.is_behind() {
            return self.unseen_asked();
        }
        self.wallpaper_look();
        self.wallpaper_step();
        if self.lock.is_quiet() || self.unused.is_off() {
            return self.answer_asleep(screen);
        }
        // Passes that draw nothing (commits without damage) at most one a
        // refresh interval. A pass that drew nothing has put nothing on the
        // screen, though: the first commit with damage after it is drawn at
        // once (T2515: a press draws nothing, and the app's answer comes
        // a moment later). Not after one that drew nothing for damage.
        let frame = self.frame_duration(screen);
        let s = &self.screens[screen];
        if let Some(t) = s.last_empty_pass
            && let Some(wait) = frame.checked_sub(t.elapsed()).filter(|w| !w.is_zero())
            && !(s.is_damaged && !s.was_empty_for_damage)
        {
            self.screens[screen].dirty = true;
            self.render_after_empty(screen, wait);
            return;
        }
        self.take_finished_for_pass();
        // A move or a resize holds the materials of the screens its window is on.
        let is_grab_here = self.grab_window.as_ref().is_some_and(|w| self.screens.is_one() || self.window_screens(w) & screen.bit() != 0);
        self.backend.set_material_held(is_grab_here);
        match &self.backend {
            crate::backend::Backend::Headless(_) => self.render_headless(screen),
            crate::backend::Backend::Udev(_) => self.render_udev(screen),
        }
        // The materials want another frame (blur.rs: a blur owed, a picture
        // behind one that changed, a grab's end): the next refresh.
        if self.backend.material_refresh(screen) {
            self.screens[screen].dirty = true;
            self.render_after(screen, frame);
        }
        // The blur's programs could not be made, or it failed: the clients are told; and told
        // again a whole frame after a blur tried again is drawn (schedule.rs, `Health`), a
        // frame being drawn at each try's time.
        let failed = self.backend.material_failed();
        // (Another frame then: the bars of the frames follow what clients are told; fill.rs, `bar_tone`.)
        if self.material_global.drawn && failed {
            self.material_global.set_drawn(false);
            self.material_global.off_for_failure = true;
            self.schedule_redraw();
        } else if self.material_global.off_for_failure && !failed {
            self.material_global.off_for_failure = false;
            self.material_global.set_drawn(true);
            self.schedule_redraw();
        }
        // On a timer of its own: `render_after`'s would hold back every frame asked for until then.
        // (None while it is locked, which draws no material: the desktop's return draws, and comes
        // here again.)
        if !self.screens[screen].material_timer
            && !self.desktop_is_covered()
            && let Some(wait) = self.backend.material_wakes_in(screen)
        {
            self.screens[screen].material_timer = self
                .handle
                .insert_source(Timer::from_duration(wait.max(frame)), move |_, _, state| {
                    if !state.screens.has(screen) {
                        return TimeoutAction::Drop;
                    }
                    state.screens[screen].material_timer = false;
                    state.schedule_redraw_on(screen.bit());
                    TimeoutAction::Drop
                })
                .is_ok();
        }
    }

    /// Nothing is drawn as the machine goes to sleep, or on dark screens: who asked for a frame
    /// hears, at the pace of a window nobody sees, that it may draw.
    fn answer_asleep(&mut self, screen: ScreenId) {
        if self.screens[screen].asleep_timer {
            return;
        }
        self.screens[screen].asleep_timer = self
            .handle
            .insert_source(Timer::from_duration(FRAME_THROTTLE), move |_, _, state| {
                if state.screens.has(screen) {
                    state.screens[screen].asleep_timer = false;
                    if state.lock.is_quiet() || state.unused.is_off() {
                        state.answer_frames(screen);
                    }
                }
                TimeoutAction::Drop
            })
            .is_ok();
    }

    /// A frame was drawn again at once without the one element whose draw
    /// failed (`draw_sparing`): counted, and said in the log at first and
    /// then at each power of two, since a client can cause it at will.
    pub fn frame_spared(&mut self, screen: ScreenId, why: &str) {
        self.screens[screen].frames.spared += 1;
        let n = self.screens[screen].frames.spared;
        if n <= 3 || n.is_power_of_two() {
            tracing::warn!("a frame's draw failed on one element ({why}): drawn again at once without it ({n} since start)");
        }
    }

    /// A frame could not be drawn: draw again later (sooner at first). No
    /// client waits on it: the frame callbacks went out at its start.
    pub fn frame_failed(&mut self, screen: ScreenId, why: &str) {
        self.screens[screen].render_failures = self.screens[screen].render_failures.saturating_add(1);
        if self.screens[screen].render_failures <= 3 || self.screens[screen].render_failures.is_power_of_two() {
            tracing::error!("frame not drawn ({} in a row): {why}", self.screens[screen].render_failures);
        }
        self.screens[screen].pace.drew_nothing();
        self.screens[screen].dirty = true;
        let delay = (self.frame_duration(screen) * (1u32 << self.screens[screen].render_failures.min(6))).min(Duration::from_secs(1));
        if !self.render_after(screen, delay) {
            tracing::error!("cannot schedule a retry: the next event draws");
        }
        self.after_pass(screen, false);
    }

    pub fn has_window(&self) -> bool {
        self.windows_in_sight().next().is_some()
    }

    /// Which output each surface is shown on, from this frame's states:
    /// before the presentation feedback is taken, so that a surface shown
    /// for the first time gets its feedback for this frame.
    pub fn update_primary_outputs(&mut self, screen: ScreenId, states: &RenderElementStates) {
        let output = self.screens[screen].output.clone();
        let through = self.backend.seen_through(screen);
        let update = |surface: &WlSurface, data: &SurfaceData| {
            data.data_map.insert_if_missing(SeenThrough::default);
            if let Some(s) = data.data_map.get::<SeenThrough>() {
                let is_through = through.contains(&Id::from(surface));
                s.0.set((s.0.get() & !screen.bit()) | if is_through { screen.bit() } else { 0 });
            }
            update_surface_primary_scanout_output(
                surface,
                &output,
                data,
                None,
                states,
                smithay::backend::renderer::element::default_primary_scanout_output_compare,
            );
        };
        for w in self.windows_shown(screen) {
            // One that has left another screen, which has drawn no frame since: what that one showed of it
            // counts no more. (Else it is still that screen's here, and no screen's once that one has drawn.)
            let on = self.window_screens(w);
            for left in self.screens.ids().filter(|s| *s != screen && on & s.bit() == 0 && crate::screens::in_pass(w, *s)) {
                w.with_surfaces(self.forgets(left));
            }
            w.with_surfaces(update);
        }
        for l in layer_map_for_output(&output).layers() {
            l.with_surfaces(update);
        }
        if let CursorImageStatus::Surface(s) = &self.cursor_status {
            with_surfaces_surface_tree(s, update);
        }
        if let Some(i) = self.drag_icon() {
            with_surfaces_surface_tree(i, update);
        }
        self.leaving_shown(screen);
    }

    /// A pass is asked for: whether it draws now. Else it is asked for again when it is to
    /// (pace.rs). A pass that draws tells the clients that they may, once in a refresh.
    pub fn pass_draws(&mut self, screen: ScreenId) -> bool {
        // Before all else: what asks for another frame meanwhile (a glide's step, the painter's
        // new set, taken up as the pieces shown change) is not undone (T867).
        self.screens[screen].dirty = false;
        let frame = self.frame_duration(screen);
        let turn = self.screens[screen].pace.turn(Instant::now(), frame);
        // (Found once a pass: the callbacks of a pass that draws now find them for its frames.)
        self.screens[screen].is_marked = turn.wait_until.is_none() && (turn.tell || turn.answer);
        if turn.tell {
            self.before_frame(screen);
        } else if turn.answer {
            self.send_frame_callbacks(screen);
        }
        let Some(at) = turn.wait_until else {
            self.screens[screen].was_damaged = std::mem::take(&mut self.screens[screen].is_damaged);
            return true;
        };
        if !self.screens[screen].pace_timer {
            // Its own timer: one for a later time (`render_after`) does not stand in its way.
            self.screens[screen].pace_timer = self
                .handle
                .insert_source(Timer::from_deadline(at), move |_, _, state| {
                    if !state.screens.has(screen) {
                        return TimeoutAction::Drop;
                    }
                    state.screens[screen].pace_timer = false;
                    state.screens[screen].frames.pace_wakes += 1;
                    if state.screens[screen].dirty {
                        state.pass_due(screen);
                    }
                    TimeoutAction::Drop
                })
                .is_ok();
        }
        // (Without a timer it draws at once.)
        if self.screens[screen].pace_timer {
            self.screens[screen].dirty = true;
        }
        !self.screens[screen].pace_timer
    }

    /// Before a screen goes: no surface is told of frames by it any longer. No pass of it will
    /// say that it shows one no more, and a surface still counted as its would hear of the others'
    /// frames only at the slow pace.
    pub fn forget_shown(&mut self, screen: ScreenId) {
        let forget = self.forgets(screen);
        for w in self.windows().chain(self.unmapped.iter()) {
            w.with_surfaces(&forget);
        }
        for l in layer_map_for_output(&self.screens[screen].output).layers() {
            l.with_surfaces(&forget);
        }
        if let CursorImageStatus::Surface(s) = &self.cursor_status {
            with_surfaces_surface_tree(s, &forget);
        }
        if let Some(i) = self.drag_icon() {
            with_surfaces_surface_tree(i, &forget);
        }
    }

    /// The same of a window that goes out of sight, for every screen (desktops.rs).
    pub fn forget_window(&self, w: &Window) {
        for screen in self.screens.ids() {
            w.with_surfaces(self.forgets(screen));
        }
        if let Some(d) = w.user_data().get::<std::cell::RefCell<crate::state::WinData>>() {
            d.borrow_mut().passes = Default::default();
        }
    }

    /// `screen` does not show a surface any more.
    fn forgets(&self, screen: ScreenId) -> impl Fn(&WlSurface, &SurfaceData) + use<> {
        let output = self.screens[screen].output.clone();
        let none = RenderElementStates::default();
        move |surface, states| {
            if let Some(s) = states.data_map.get::<SeenThrough>() {
                s.0.set(s.0.get() & !screen.bit());
            }
            update_surface_primary_scanout_output(surface, &output, states, None, &none, smithay::backend::renderer::element::default_primary_scanout_output_compare);
        }
    }

    /// With no screen, or another session in front: every frame a surface asked for is answered, so that
    /// none waits for ever.
    pub fn answer_frames(&mut self, screen: ScreenId) {
        let time = self.start.elapsed().as_millis() as u32;
        let answer = |_: &WlSurface, states: &SurfaceData| {
            for cb in states.cached_state.get::<SurfaceAttributes>().current().frame_callbacks.drain(..) {
                cb.done(time);
            }
        };
        for w in self.windows() {
            w.with_surfaces(answer);
        }
        for l in layer_map_for_output(&self.screens[screen].output).layers().chain(self.lock_program.on(&self.screens[screen].output)) {
            l.with_surfaces(answer);
        }
        if let CursorImageStatus::Surface(s) = &self.cursor_status {
            with_surfaces_surface_tree(s, answer);
        }
        if let Some(i) = self.drag_icon() {
            with_surfaces_surface_tree(i, answer);
        }
    }

    /// How long the pass that began at `began` took, the card's work included: known as the card
    /// signals its fence, or now without one.
    pub fn pass_took(&mut self, screen: ScreenId, began: Instant, fence: Option<std::os::fd::OwnedFd>) {
        let is_told = fence.is_some_and(|fd| {
            let done = Generic::new(fd, Interest::READ, Mode::OneShot);
            let added = self.handle.insert_source(done, move |_, _, state| {
                if state.screens.has(screen) {
                    state.pass_done(screen, began);
                }
                Ok(PostAction::Remove)
            });
            added.is_ok()
        });
        if !is_told {
            self.pass_done(screen, began);
        }
    }

    fn pass_done(&mut self, screen: ScreenId, began: Instant) {
        let took = began.elapsed();
        self.screens[screen].pace.took(took);
        self.backend.card_whole(took.as_secs_f64() * 1000.0);
        if self.screens[screen].frames.whole.len() == 64 {
            self.screens[screen].frames.whole.pop_front();
        }
        let at = self.ms_since_start();
        self.screens[screen].frames.whole.push_back([at, took.as_micros() as f64]);
    }

    /// A picture came to the screen at `at`, by the screen's own clock or not: where passes wait
    /// the clients are told that they may draw, and the next pass is asked for.
    pub fn refreshed(&mut self, screen: ScreenId, at: Instant, is_by_clock: bool) {
        let frame = self.frame_duration(screen);
        if self.screens[screen].pace.shown(at, is_by_clock, frame) && self.screens[screen].pace.late.is_power_of_two() {
            tracing::info!(
                "a picture came a refresh late for having waited for the clients: passes draw at once for a while ({} of {} since start)",
                self.screens[screen].pace.late,
                self.screens[screen].pace.waited
            );
        }
        (self.screens[screen].frames.waited, self.screens[screen].frames.late) = (self.screens[screen].pace.waited, self.screens[screen].pace.late);
        let (worst, wait) = self.screens[screen].pace.report(Instant::now(), frame);
        (self.screens[screen].frames.worst_us, self.screens[screen].frames.wait_us) = (worst.as_micros() as f64, wait.map(|w| w.as_micros() as f64));
        let is_dirty = self.screens[screen].dirty;
        if self.screens[screen].pace.tells(Instant::now(), frame, is_dirty) {
            self.before_frame(screen);
        }
        if self.screens[screen].dirty {
            self.pass_due(screen);
        }
    }

    /// Before anything of a pass is composed, and at the refresh where the pass waits (pace.rs):
    /// now the clients may draw their next frame, while we draw this one. So no client waits for
    /// our drawing, and none is told by its callback how long that took (a blur behind another's
    /// window). A client that commits without damage cannot make us spin by it: passes that draw
    /// nothing are at most one a refresh (`render`).
    pub fn before_frame(&mut self, screen: ScreenId) {
        self.screens[screen].pass_began = self.clock.now();
        // (Its step before the callbacks: the app draws it in that frame.)
        self.glide_frame(screen);
        self.edge_frame(screen);
        self.way_back_frame(screen);
        self.hiding_frame(screen);
        self.bar_frame(screen);
        self.row_frame(screen);
        self.send_frame_callbacks(screen);
    }

    /// After a frame, drawn or with nothing to draw.
    pub fn after_frame(&mut self, screen: ScreenId, drawn: bool) {
        if !drawn {
            self.screens[screen].pace.drew_nothing();
            self.lock.unchanged(screen);
            // (The screen has it already: a window that another covers brings nothing new.)
            self.ready_queued(screen);
            self.ready_on_screen(screen);
            self.unused_shown();
        } else {
            self.hold_speed();
        }
        self.glide_next(screen, drawn);
        self.screens[screen].render_failures = 0;
        self.keep_awake_look();
        self.frames_shown(screen);
        self.screens[screen].last_empty_pass = (!drawn).then(Instant::now);
        if !drawn {
            self.screens[screen].was_empty_for_damage = self.screens[screen].was_damaged;
        }
        // The desktop's edge on its way (edge.rs), a dock that hides (hiding.rs), a row of
        // desktops (row.rs), a wallpaper's fade (chosen.rs), what leaves and what enters (leaving.rs, entering.rs), the cover that
        // comes or goes (lock.rs): the next frame, at the next refresh (on the screen, once this
        // one's page flip is done).
        // (A fade of the wallpaper too: chosen.rs.)
        if self.edge.moves() && screen == self.main_screen() || self.hiding_is_moving(screen) || self.bar_is_moving(screen) || self.screens[screen].row.goes() || self.wallpaper_fades() {
            self.schedule_redraw_on(screen.bit());
        }
        if self.lock.moves() || self.unused.moves() {
            self.schedule_redraw();
        } else if self.leaves_on(screen) || self.enters_on(screen) {
            self.schedule_redraw_on(screen.bit());
        }
        self.after_pass(screen, drawn);
        self.windows_passed(screen);
    }

    /// A picture was drawn: the core's whole speed while pictures follow each other (speed.rs). A call
    /// that fails changes nothing and is not said: the start's said whether the kernel takes any.
    fn hold_speed(&mut self) {
        if !self.speed.drew(Instant::now()) {
            return;
        }
        let _ = session::ask_for_speed(session::SPEED_FULL);
        let back = self.handle.insert_source(Timer::from_duration(crate::speed::HOLD), |_, _, state| match state.speed.due(Instant::now()) {
            Some(left) => TimeoutAction::ToDuration(left),
            None => {
                let _ = session::ask_for_speed(session::SPEED_MIN);
                TimeoutAction::Drop
            }
        });
        if let Err(e) = back {
            // Given back at once, so that nothing is held with no timer to give it back.
            tracing::warn!("the wake-up that gives a core's speed back could not be set ({e})");
            let _ = session::ask_for_speed(session::SPEED_MIN);
            self.speed.is_full = false;
        }
    }

    /// A surface that this pass uncovered was not among those shown when the
    /// pass began: its callbacks go out a refresh after that, if no other
    /// pass sends them before. (Not where the frame just queued sends them as it is shown:
    /// pace.rs.)
    pub(crate) fn after_pass(&mut self, screen: ScreenId, drawn: bool) {
        let output = self.screens[screen].output.clone();
        let mut owed = false;
        let mut look = |surface: &WlSurface, states: &SurfaceData| {
            owed |= frame_output(surface, states, screen, &output).is_some_and(|o| o == output)
                && !states.cached_state.get::<SurfaceAttributes>().current().frame_callbacks.is_empty();
        };
        for w in self.windows_shown(screen) {
            w.with_surfaces(&mut look);
        }
        for l in layer_map_for_output(&output).layers() {
            l.with_surfaces(&mut look);
        }
        // (The locked screen's are owed theirs at every pass, as `send_frame_callbacks` has it.)
        for l in self.lock_program.on(&output).filter(|_| !self.lock_program.is_hidden(self.lock.stage())) {
            l.with_surfaces(|_, states| owed |= !states.cached_state.get::<SurfaceAttributes>().current().frame_callbacks.is_empty());
        }
        if owed && !(drawn && self.screens[screen].pace.flip_tells()) {
            let ago: Duration = Duration::from(self.clock.now()).saturating_sub(self.screens[screen].pass_began.into());
            self.arm_overdue(screen, (self.start.elapsed() + self.frame_duration(screen)).saturating_sub(ago));
        }
        self.scanout_advise(screen);
        self.space.refresh();
        self.popups.cleanup();
        layer_map_for_output(&output).cleanup();
        let _ = self.dh.flush_clients();
    }

    /// Frame callbacks: every surface the last frame showed on the output,
    /// on the screen or through a material's blur, gets its own at each pass
    /// (Smithay's, without its throttle), and so does one that never had any.
    /// A surface shown nowhere (covered) gets its pending ones once a second
    /// (`FRAME_THROTTLE`) after its last, here, even when nothing is drawn: a
    /// client waiting on one would otherwise wait for ever on an idle screen.
    /// (A dock that hides gets them sooner for a moment: hiding.rs.)
    /// The wake-up is at the earliest such deadline.
    pub fn send_frame_callbacks(&mut self, screen: ScreenId) {
        self.mark_windows(screen);
        let time = self.start.elapsed();
        let output = self.screens[screen].output.clone();
        let told = |surface: &WlSurface, states: &SurfaceData| frame_output(surface, states, screen, &output);
        for w in self.windows_shown(screen) {
            w.send_frame(&output, time, None, told);
        }
        for l in layer_map_for_output(&output).layers() {
            l.send_frame(&output, time, None, told);
        }
        // At every pass, also where the cover is seen instead: it is drawing what is to be seen.
        let is_lock_hidden = self.lock_program.is_hidden(self.lock.stage());
        for l in self.lock_program.on(&output).filter(|_| !is_lock_hidden) {
            l.send_frame(&output, time, None, |_, _| Some(output.clone()));
        }
        if let CursorImageStatus::Surface(s) = &self.cursor_status {
            // A cursor surface we draw ours in place of (recognized: it is
            // never drawn itself, so it has no output) is sent its
            // callbacks as if it were shown: the same as one drawn as sent,
            // so that a client driving its cursor from them is not slowed,
            // nor told by their timing that its picture was recognized
            // (T106, outside reading 6).
            let stood_in = self.scene_pointer(screen).is_some() && (self.cursor_draw.piece.is_some() || self.cursor_draw.cell.is_some());
            let o = output.clone();
            smithay::desktop::utils::send_frames_surface_tree(s, &output, time, Some(FRAME_THROTTLE), move |surface, states| {
                if stood_in { Some(o.clone()) } else { surface_primary_scanout_output(surface, states) }
            });
        }
        if let Some(i) = self.drag_icon() {
            smithay::desktop::utils::send_frames_surface_tree(i, &output, time, Some(FRAME_THROTTLE), surface_primary_scanout_output);
        }
        // The covered ones.
        let mut next: Option<Duration> = None;
        let mut covered = |surface: &WlSurface, states: &SurfaceData| {
            if frame_output(surface, states, screen, &output).is_some_and(|o| o == output) {
                // Smithay sent them (or there were none): counted from now.
                last_frame(states).set(Some(LastFrame(time)));
            } else {
                next = earlier(next, answer_unseen(states, time, self.hiding.callbacks_apart(surface, self.frame_duration(screen))));
            }
        };
        for w in self.windows_shown(screen) {
            w.with_surfaces(&mut covered);
        }
        for l in layer_map_for_output(&output).layers() {
            l.with_surfaces(&mut covered);
        }
        let _ = self.dh.flush_clients();
        if let Some(at) = next {
            self.arm_overdue(screen, at);
        }
        if is_lock_hidden {
            self.answer_lock_hidden(screen);
        }
    }

    /// The same for the program that draws the locked screen, where nothing it draws now is to be
    /// seen (lock_program.rs): once a second, asked with each commit of its and by the wake-up. No
    /// pass is asked for.
    pub fn answer_lock_hidden(&mut self, screen: ScreenId) {
        if self.is_behind() {
            return self.unseen_asked();
        }
        let time = self.start.elapsed();
        let mut next = None;
        for l in self.lock_program.on(&self.screens[screen].output) {
            l.with_surfaces(|_, states| next = earlier(next, answer_unseen(states, time, FRAME_THROTTLE)));
        }
        let _ = self.dh.flush_clients();
        if let Some(at) = next {
            self.arm_overdue(screen, at);
        }
    }

    /// The lock's program draws the picture that comes to the front next (between.rs): behind another
    /// session there is no pass that would answer it.
    pub fn answer_lock_ready(&mut self) {
        let time = self.start.elapsed();
        for (output, l) in self.lock_program.surfaces() {
            l.send_frame(output, time, None, |_, _| Some(output.clone()));
        }
        let _ = self.dh.flush_clients();
    }

    /// The windows of the desktops out of sight are in no screen's pass: the callbacks they wait for go
    /// out here, once a second as a covered window's do. `only`: one that has just asked for some.
    /// Asked with each commit there, as a window goes there, and by the wake-up this sets.
    pub fn answer_away(&mut self, only: Option<&Window>) {
        if self.is_behind() {
            return self.unseen_asked();
        }
        let time = self.start.elapsed();
        let mut next = None;
        for w in self.windows().filter(|w| only.is_none_or(|o| o == *w) && self.space.away(w).is_some()) {
            w.with_surfaces(|_, states| next = earlier(next, answer_unseen(states, time, FRAME_THROTTLE)));
        }
        let _ = self.dh.flush_clients();
        let Some(at) = next else { return };
        if let Some((token, when)) = self.away_timer {
            if when <= at {
                return;
            }
            self.handle.remove(token);
            self.away_timer = None;
        }
        match self.handle.insert_source(Timer::from_duration(at.saturating_sub(time)), |_, _, state| {
            state.away_timer = None;
            state.answer_away(None);
            TimeoutAction::Drop
        }) {
            Ok(token) => self.away_timer = Some((token, at)),
            Err(e) => tracing::warn!("frame callbacks: the wake-up for windows out of sight could not be set ({e}); tried again at their next commit"),
        }
    }

    /// Wake at `at` (time since start) to send overdue callbacks, unless a
    /// wake-up is already set at or before it. A failed registration is
    /// logged; the next frame pass tries again.
    ///
    /// The loop warns of an event whose source is gone (T683). It has none in
    /// hand of a wake-up removed here: that one is later than `at`, and `at`
    /// is later than the beginning of the pass, or than now.
    fn arm_overdue(&mut self, screen: ScreenId, at: Duration) {
        if let Some((token, when)) = self.screens[screen].overdue_timer {
            if when <= at {
                return;
            }
            self.handle.remove(token);
            self.screens[screen].overdue_timer = None;
        }
        let wait = at.saturating_sub(self.start.elapsed()).max(Duration::from_millis(1));
        match self.handle.insert_source(Timer::from_duration(wait), move |_, _, state| {
            if !state.screens.has(screen) {
                return TimeoutAction::Drop;
            }
            state.screens[screen].overdue_timer = None;
            state.screens[screen].frames.overdue_wakes += 1;
            state.send_frame_callbacks(screen);
            TimeoutAction::Drop
        }) {
            Ok(token) => self.screens[screen].overdue_timer = Some((token, at)),
            Err(e) => tracing::warn!("frame callbacks: the wake-up for covered surfaces could not be set ({e}); tried again at the next frame"),
        }
    }

    /// The presentation-time feedback of everything shown in this frame.
    pub fn take_feedback(&self, screen: ScreenId, states: &RenderElementStates) -> OutputPresentationFeedback {
        let mut fb = OutputPresentationFeedback::new(&self.screens[screen].output);
        // No app is told its picture was shown as it is: it would learn from that when something
        // came over its window.
        let flags = |surface: &_, _: &_| surface_presentation_feedback_flags_from_states(surface, None, states) - wp_presentation_feedback::Kind::ZeroCopy;
        let told = |surface: &WlSurface, states: &SurfaceData| frame_output(surface, states, screen, &self.screens[screen].output);
        for w in self.windows_shown(screen) {
            w.take_presentation_feedback(&mut fb, told, flags);
        }
        for l in layer_map_for_output(&self.screens[screen].output).layers() {
            l.take_presentation_feedback(&mut fb, told, flags);
        }
        let output = &self.screens[screen].output;
        for l in self.lock_program.shown(output, self.lock.stage()).into_iter().chain(self.asking.surface(&self.lock_program, output)) {
            l.take_presentation_feedback(&mut fb, |_, _| Some(self.screens[screen].output.clone()), flags);
        }
        if let Some(i) = self.drag_icon() {
            take_presentation_feedback_surface_tree(i, &mut fb, surface_primary_scanout_output, flags);
        }
        fb
    }
}

/// Draw a scene in full into a new buffer and read it back as RGBA8, rows
/// from the top. Used for the control socket's picture.
pub fn snapshot<R, T>(r: &mut R, size: Size<i32, Physical>, scale: f64, elems: &[OutElem<R>]) -> Result<Vec<u8>, String>
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw + Offscreen<T> + Bind<T> + ExportMem,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut buf: T = r.create_buffer(Fourcc::Abgr8888, (size.w, size.h).into()).map_err(|e| format!("buffer: {e:?}"))?;
    let mut fb = r.bind(&mut buf).map_err(|e| format!("bind: {e:?}"))?;
    let mut dt = OutputDamageTracker::new(size, scale, Transform::Normal);
    dt.render_output(r, &mut fb, 0, elems, BG).map_err(|e| format!("render: {e:?}"))?;
    read_back(r, &fb, size)
}

/// Read a bound framebuffer as RGBA8, rows from the top.
pub fn read_back<R: ExportMem>(r: &mut R, fb: &R::Framebuffer<'_>, size: Size<i32, Physical>) -> Result<Vec<u8>, String> {
    let region = Rectangle::<i32, BufferCoords>::from_size((size.w, size.h).into());
    let m = r.copy_framebuffer(fb, region, Fourcc::Abgr8888).map_err(|e| format!("copy: {e:?}"))?;
    let bytes = r.map_texture(&m).map_err(|e| format!("map: {e:?}"))?.to_vec();
    // Offscreen targets are drawn top-down by both renderers, whatever
    // the mapping says (checked by the headless test's picture).
    Ok(bytes)
}

/// PNG from RGBA8 rows.
pub fn encode_png(w: u32, h: u32, data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        let mut wr = enc.write_header().map_err(|e| e.to_string())?;
        wr.write_image_data(data).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Further in than an element's ends, no pixel is read nearer than half
    /// a buffer's pixel to one, and the ends are no wider than they need
    /// be; nothing is apart when it is not enlarged (T904).
    #[test]
    fn the_ends_of_an_enlarged_element() {
        for (from, to) in [(301, 376), (301, 452), (301, 527), (100, 200), (100, 290), (100, 300), (7, 100), (1, 40), (1000, 1001)] {
            let r = inside_ends((from, from).into(), (to, to).into());
            assert_eq!((r.loc.x, r.size.w), (r.loc.y, r.size.h));
            let read = |x: i32| (f64::from(x) + 0.5) * f64::from(from) / f64::from(to);
            if !r.is_empty() {
                assert!(read(r.loc.x) > 0.5 && read(r.loc.x + r.size.w - 1) < f64::from(from) - 0.5, "{from} to {to}: {r:?}");
            }
            assert!(read(r.loc.x - 1) < 1.0, "{from} to {to}: the nearest pixel is not the outermost: {r:?}");
        }
        let whole = |w: i32, h: i32| Rectangle::from_size((w, h).into());
        assert_eq!(inside_ends((300, 200).into(), (300, 200).into()), whole(300, 200), "one for one");
        assert_eq!(inside_ends((300, 200).into(), (150, 199).into()), whole(150, 199), "shrunk");
        assert_eq!(inside_ends((300, 100).into(), (300, 150).into()), Rectangle::new((0, 1).into(), (300, 148).into()), "enlarged one way");
        assert_eq!(inside_ends((0, 0).into(), (9, 9).into()), whole(9, 9), "nothing to read");
        assert!(inside_ends((1, 1).into(), (i32::MAX, i32::MAX).into()).size.w <= 1);
    }

    /// A clip at the far ends of the coordinates (`place` saturates there):
    /// its squares are computed without overflow, and stay inside it.
    #[test]
    fn round_squares_at_the_extremes() {
        for (x, y) in [(i32::MAX - 10, i32::MAX - 10), (i32::MIN, i32::MIN), (i32::MAX, 0), (0, i32::MIN + 1)] {
            for (w, h) in [(i32::MAX, i32::MAX), (100, 100), (1, 1), (0, 0)] {
                let clip = RoundClip { rect: Rectangle::new((x, y).into(), (w, h).into()), radius: 1.0e9, corners: [true; 4], dim: 0.0 };
                for s in clip.squares() {
                    assert!(s.size.w > 0 && s.size.h > 0 && s.size.w <= w / 2 && s.size.h <= h / 2);
                }
            }
        }
    }

    /// A white window of `w`x`h` pixels at (`x`, `y`) cut with `radius`.
    fn white(r: &mut PixmanRenderer, (x, y, w, h): (i32, i32, i32, i32), radius: f64, dim: f32) -> (RoundClip, OutElem<PixmanRenderer>) {
        let buf = MemoryRenderBuffer::from_slice(&vec![255u8; (w * h * 4) as usize], Fourcc::Argb8888, (w, h), 1, Transform::Normal, None);
        let geo = Rectangle::new((x, y).into(), (w, h).into());
        let inner = MemoryRenderBufferRenderElement::from_buffer(r, geo.loc.to_f64(), &buf, None, None, None, Kind::Unspecified).unwrap();
        let clip = RoundClip { rect: geo, radius, corners: [true; 4], dim };
        (clip, OutElems::RoundedLayer(Rounded { inner: Snapped { inner, geo, id: None }, clip, was: None, hidden: Vec::new(), outside_only: false, at: geo.loc }))
    }

    /// The largest difference (of 255) between the picture and the curve's
    /// (corners.rs, `coverage`) for a window of the color `c` over the
    /// background.
    fn off_the_curve(px: &[u8], (w, h): (i32, i32), clip: &RoundClip, c: f64) -> f64 {
        let bg = [BG[0], BG[1], BG[2]].map(|v| v as f64 * 255.0);
        let mut worst = 0.0f64;
        for y in 0..h {
            for x in 0..w {
                let on = crate::corners::coverage(clip, x as f64 + 0.5, y as f64 + 0.5);
                for (k, b) in bg.iter().enumerate() {
                    let v = px[((y * w + x) * 4) as usize + k] as f64;
                    worst = worst.max((v - (b + (c - b) * on)).abs());
                }
            }
        }
        worst
    }

    /// pixman's corners are the design's curve at the output's own pixels
    /// (T563): at the radii of scales 1 to 2, odd sizes, a window partly off
    /// the output, one too small for its radius, and one that is darkened.
    #[test]
    fn pixman_cuts_the_curve() {
        let mut r = PixmanRenderer::new().unwrap();
        let out = (220, 160);
        for (at, radius) in [
            ((20, 15, 150, 100), 18.0),
            ((20, 15, 151, 101), 22.5),
            ((21, 14, 150, 101), 27.0),
            ((20, 15, 150, 120), 31.5),
            ((20, 15, 170, 121), 36.0),
            ((-30, -20, 150, 100), 27.0),
            ((130, 90, 150, 100), 27.0),
            ((20, 15, 61, 40), 27.0),
            ((20, 15, 9, 7), 18.0),
        ] {
            for dim in [0.0, 0.35] {
                let (clip, e) = white(&mut r, at, radius, dim);
                // (Outside the squares the dark layer is another element's.)
                let squares = clip.squares();
                let px = snapshot::<_, pixman::Image<'static, 'static>>(&mut r, out.into(), 1.0, &[e]).unwrap();
                if dim == 0.0 {
                    let worst = off_the_curve(&px, out, &clip, 255.0);
                    assert!(worst <= 2.0, "{at:?} radius {radius}: {worst} of 255 off the curve");
                } else if let Some(s) = squares.first().filter(|s| s.loc.x >= 0 && s.loc.y >= 0) {
                    // The square's inner corner is wholly the window's.
                    let (x, y) = (s.loc.x + s.size.w - 1, s.loc.y + s.size.h - 1);
                    let on = crate::corners::coverage(&clip, x as f64 + 0.5, y as f64 + 0.5);
                    let v = px[((y * out.0 + x) * 4) as usize] as f64;
                    assert!(on < 1.0 || (v - 255.0 * 0.65).abs() <= 2.0, "{at:?} radius {radius}: darkened to {v}");
                }
            }
        }
    }

    /// A frame that redraws part of a corner gives the same picture as one
    /// that draws it whole: nothing is blended twice, nothing left out.
    #[test]
    fn pixman_redraws_part_of_a_corner() {
        let mut r = PixmanRenderer::new().unwrap();
        let out: Size<i32, Physical> = (120, 90).into();
        let (clip, e) = white(&mut r, (10, 10, 100, 70), 22.5, 0.0);
        let mut img = Offscreen::<pixman::Image<'static, 'static>>::create_buffer(&mut r, Fourcc::Abgr8888, (out.w, out.h).into()).unwrap();
        let mut target = r.bind(&mut img).unwrap();
        let whole = Rectangle::from_size(out);
        for area in [whole, Rectangle::new((12, 12).into(), (9, 5).into()), Rectangle::new((0, 60).into(), (60, 30).into())] {
            let mut frame = r.render(&mut target, out, Transform::Normal).unwrap();
            frame.clear(BG.into(), &[area]).unwrap();
            let geo = e.geometry(Scale::from(1.0));
            let damage: Vec<_> = area.intersection(geo).map(|a| relative([a], geo.loc)).unwrap_or_default();
            e.draw(&mut frame, e.src(), geo, &damage, &[], None).unwrap();
            let _ = frame.finish().unwrap();
        }
        let px = read_back(&mut r, &target, out).unwrap();
        let worst = off_the_curve(&px, (out.w, out.h), &clip, 255.0);
        assert!(worst <= 2.0, "{worst} of 255 off the curve");
    }
}
