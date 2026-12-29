//! Whether an app under our title bar is light or dark, where it does not say so (T1534).
//!
//! A window with the bar of ours that never sends the shape protocol's `set_appearance` is one of
//! another maker. The person's setting is no answer: apps of older toolkits stay light in dark, and some
//! that follow it take it only as they start. So the app's own picture says it: its first rows, right
//! under the bar, are read.
//!
//! - **What is read:** the first `ROWS` points of the content, with every surface that is there, drawn
//!   into `ACROSS` pixels a row. No more rows: further down is text, and content that has a tone of its
//!   own (a calculator's dark display in a light window).
//! - **What it says** (`judged`): a pixel is dark when none of its colors is bright, so a strip in a
//!   strong color is not a dark app. The bar turns dark from three quarters of dark pixels on, and light
//!   from one quarter down; between the two it stays as it is (the first time, the greater part decides).
//! - **When:** in the pass that first shows the window, and after that only once the rows have stood
//!   still for `REST` since something was drawn into them. While a page scrolls there or a video plays
//!   they never do, and the bar keeps its tone; a change of an app's theme is one picture and then rest.
//!   Two changes are `APART` at least. Nothing is read of a window that does not change.
//! - **The card is never waited for.** The pixels are copied by the card, and a fence tells when it has
//!   them: we look at the fence and go on (`Later`). What has not come after `LOOKS` looks is let go, and
//!   asked for again `APART` later. The processor's renderer has them at once.
//! - **Until it is known** the bar has the tone of the person's setting, `appearance.json` in the
//!   desktop's settings, read as the portal service reads it (desktop/portal/README.md). A window opens
//!   by a fade, so that nobody sees the first frames' tone.
//! - **An app that says what it is** is never read, nor one that draws its own header.
//!
//! Only the tone leaves this file: no pixel is written to the log or told on the control socket.

use std::{
    cell::Cell,
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind, ExportMem, ImportAll, Offscreen, Renderer, Texture, TextureFilter,
            damage::OutputDamageTracker,
            element::{Kind, surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree}},
            gles::{GlesMapping, GlesRenderer, GlesTexture, ffi},
            utils::{CommitCounter, RendererSurfaceStateUserData},
        },
    },
    desktop::Window,
    reexports::{
        calloop::{
            channel::{Event, channel},
            timer::{TimeoutAction, Timer},
        },
        pixman,
        wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{Buffer, IsAlive, Logical, Physical, Point, Rectangle, Scale, Size, Transform},
    wayland::compositor::{TraversalAction, with_surface_tree_downward},
};

use crate::{painter::Appearance, shortcut_key, state::Comp};

const NAME: &str = "appearance.json";
/// The rows read, in the app's points, and the pixels each is drawn into.
const ROWS: i32 = 4;
const ACROSS: i32 = 64;
/// A pixel is dark when each of its colors is under this, of 255.
const DARK: u8 = 112;
/// How long the rows have stood still before they are read again.
const REST: Duration = Duration::from_millis(150);
/// The shortest time between two changes, and before a read that did not come is asked for again.
const APART: Duration = Duration::from_secs(1);
/// How often the card is asked whether it has the pixels, and how many times.
const LOOK: Duration = Duration::from_millis(8);
const LOOKS: u32 = 12;

/// What is known of a window's first rows.
#[derive(Clone, Copy, Default)]
struct Top {
    /// None: not known.
    is_dark: Option<bool>,
    /// They have been asked for since the window was shown.
    is_begun: bool,
    /// When something was last drawn into them, if that is since they were last asked for.
    drawn: Option<Instant>,
    /// They are not asked for before.
    not_before: Option<Instant>,
    /// For the control socket: how often they were asked for, how long our loop was at it the last
    /// time, and how long until the answer was here.
    reads: u64,
    asking: Duration,
    took: Duration,
}

#[derive(Default)]
struct TopCell(Cell<Top>);

fn with_top<T>(w: &Window, f: impl FnOnce(&mut Top) -> T) -> T {
    let cell = &w.user_data().get_or_insert(TopCell::default).0;
    let mut top = cell.get();
    let out = f(&mut top);
    cell.set(top);
    out
}

/// The commit of a surface that `drawn_into` last looked at.
#[derive(Default)]
struct Seen(Cell<Option<CommitCounter>>);

/// The rows' pixels, asked for.
pub enum Rows {
    Here(Vec<u8>),
    Later(Later),
}

/// Pixels that the card is copying, and the fence that tells when it has.
pub struct Later {
    map: GlesMapping,
    done: ffi::types::GLsync,
}

struct Read {
    window: Window,
    later: Later,
    since: Instant,
    looks: u32,
}

#[derive(Default)]
pub struct Tops {
    /// The person's setting is dark.
    prefers_dark: bool,
    /// The card has not answered these yet.
    reads: Vec<Read>,
    /// Something was drawn into the rows of these.
    waits: Vec<Window>,
    is_looking: bool,
    is_resting: bool,
    /// The check's: the card never answers.
    pub held: bool,
}

/// Whether `rows` (RGBA) are dark, by what was known of them before. None: there is nothing to tell by.
fn judged(rows: &[u8], was: Option<bool>) -> Option<bool> {
    let (mut dark, mut all) = (0usize, 0usize);
    // (What is seen through says nothing of the app.)
    for p in rows.as_chunks::<4>().0.iter().filter(|p| p[3] >= 128) {
        all += 1;
        dark += usize::from(p[..3].iter().all(|v| *v < DARK));
    }
    if all == 0 {
        return was;
    }
    Some(match was {
        None => dark * 2 > all,
        Some(true) => dark * 4 > all,
        Some(false) => dark * 4 >= all * 3,
    })
}

/// The first rows of the content of the window of `surface`, whose geometry is `geo`, drawn small and
/// copied out.
fn copied<R, T>(r: &mut R, surface: &WlSurface, geo: Rectangle<i32, Logical>) -> Result<R::TextureMapping, String>
where
    R: Renderer + ImportAll + ExportMem + Offscreen<T> + Bind<T>,
    R::TextureId: Clone + Texture + 'static,
{
    let size: Size<i32, Physical> = (ACROSS, ROWS).into();
    let scale = Scale::from((f64::from(ACROSS) / f64::from(geo.size.w.max(1)), 1.0));
    let at: Point<i32, Physical> = Point::from((-geo.loc.x, -geo.loc.y)).to_f64().to_physical(scale).to_i32_round();
    let parts: Vec<WaylandSurfaceRenderElement<R>> = render_elements_from_surface_tree(r, surface, at, scale, 1.0, Kind::Unspecified);
    let mut buf: T = r.create_buffer(Fourcc::Abgr8888, (ACROSS, ROWS).into()).map_err(|e| format!("{e:?}"))?;
    // (Each pass sets its own again.)
    r.upscale_filter(TextureFilter::Linear).and_then(|_| r.downscale_filter(TextureFilter::Linear)).map_err(|e| format!("{e:?}"))?;
    let mut target = r.bind(&mut buf).map_err(|e| format!("{e:?}"))?;
    OutputDamageTracker::new(size, scale, Transform::Normal).render_output(r, &mut target, 0, &parts, [0.0; 4]).map_err(|e| format!("{e:?}"))?;
    r.copy_framebuffer(&target, Rectangle::from_size((ACROSS, ROWS).into()), Fourcc::Abgr8888).map_err(|e| format!("{e:?}"))
}

pub fn from_card(r: &mut GlesRenderer, surface: &WlSurface, geo: Rectangle<i32, Logical>) -> Result<Rows, String> {
    // SAFETY: one integer written by GL into `v`, the context current. (OpenGL ES 2 does not know the
    // name, and leaves it: it has no buffer to copy into either.)
    let major = r.with_context(|gl| unsafe {
        let mut v = 0;
        gl.GetIntegerv(ffi::MAJOR_VERSION, &mut v);
        v
    });
    if major.map_err(|e| e.to_string())? < 3 {
        return Err("no OpenGL ES 3".into());
    }
    let map = copied::<_, GlesTexture>(r, surface, geo)?;
    // SAFETY: the context is current; the fence is deleted by `let_go`.
    let done = r.with_context(|gl| unsafe { gl.FenceSync(ffi::SYNC_GPU_COMMANDS_COMPLETE, 0) }).map_err(|e| e.to_string())?;
    if done.is_null() {
        return Err("no fence".into());
    }
    Ok(Rows::Later(Later { map, done }))
}

pub fn from_processor(r: &mut smithay::backend::renderer::pixman::PixmanRenderer, surface: &WlSurface, geo: Rectangle<i32, Logical>) -> Result<Rows, String> {
    let map = copied::<_, pixman::Image<'static, 'static>>(r, surface, geo)?;
    r.map_texture(&map).map(|px| Rows::Here(px.to_vec())).map_err(|e| format!("{e:?}"))
}

/// The pixels, if the card has them by now. Never waits.
pub fn answered(r: &mut GlesRenderer, later: &Later) -> Option<Result<Vec<u8>, String>> {
    // SAFETY: the context is current, and the fence is there until `let_go`. No time to wait is given.
    match r.with_context(|gl| unsafe { gl.ClientWaitSync(later.done, ffi::SYNC_FLUSH_COMMANDS_BIT, 0) }) {
        Ok(ffi::ALREADY_SIGNALED | ffi::CONDITION_SATISFIED) => Some(r.map_texture(&later.map).map(<[u8]>::to_vec).map_err(|e| e.to_string())),
        Ok(ffi::TIMEOUT_EXPIRED) => None,
        Ok(_) => Some(Err("the fence failed".into())),
        Err(e) => Some(Err(e.to_string())),
    }
}

pub fn let_go(r: &mut GlesRenderer, later: Later) {
    // SAFETY: the context is current, and the fence is ours and used no more.
    let _ = r.with_context(|gl| unsafe { gl.DeleteSync(later.done) });
}

/// Whether `drawn`, given in the pixels of a buffer of `size` points (at `scale` and turned by `turn`),
/// is seen between the heights `from` and `to`, where `src` of the buffer is shown over `dst`.
fn is_between(
    drawn: Rectangle<i32, Buffer>,
    (size, scale, turn): (Size<i32, Logical>, i32, Transform),
    (src, dst): (Rectangle<f64, Logical>, Rectangle<i32, Logical>),
    (from, to): (i32, i32),
) -> bool {
    let area = size.to_f64().to_buffer(f64::from(scale), turn);
    let Some(seen) = drawn.to_f64().to_logical(f64::from(scale), turn, &area).intersection(src) else { return false };
    if seen.is_empty() || src.size.h <= 0.0 {
        return false;
    }
    let shown = |y: f64| f64::from(dst.loc.y) + (y - src.loc.y) * f64::from(dst.size.h) / src.size.h;
    shown(seen.loc.y) < f64::from(to) && shown(seen.loc.y + seen.size.h) > f64::from(from)
}

/// Whether something was drawn between the heights `rows` of the tree of `root` since this was last
/// asked.
fn drawn_into(root: &WlSurface, rows: (i32, i32)) -> bool {
    let is_drawn = Cell::new(false);
    let place = |states: &smithay::wayland::compositor::SurfaceData, at: &Point<i32, Logical>| {
        let view = states.data_map.get::<RendererSurfaceStateUserData>()?.lock().unwrap().view()?;
        // (Each place is the client's: far away stays far away.)
        Some(Rectangle::new((at.x.saturating_add(view.offset.x), at.y.saturating_add(view.offset.y)).into(), view.dst))
    };
    with_surface_tree_downward(
        root,
        Point::default(),
        |_, states, at| place(states, at).map_or(TraversalAction::SkipChildren, |r| TraversalAction::DoChildren(r.loc)),
        |_, states, at| {
            let Some(dst) = place(states, at) else { return };
            let state = states.data_map.get::<RendererSurfaceStateUserData>().unwrap().lock().unwrap();
            let (Some(size), Some(view)) = (state.buffer_size(), state.view()) else { return };
            states.data_map.insert_if_missing(Seen::default);
            let before = states.data_map.get::<Seen>().unwrap().0.replace(Some(state.current_commit()));
            if before == Some(state.current_commit()) {
                return;
            }
            let buffer = (size, state.buffer_scale(), state.buffer_transform());
            is_drawn.set(is_drawn.get() || state.damage_since(before).iter().any(|d| is_between(*d, buffer, (view.src, dst), rows)));
        },
        |_, _, _| true,
    );
    is_drawn.get()
}

/// Whether the person's setting is dark. None: the file cannot be taken, and what was understood
/// before stays.
fn prefers_dark(file: &Path) -> Option<bool> {
    let said = shortcut_key::object(file).ok()?.and_then(|file| file.get("colorScheme").cloned());
    Some(said.as_ref().and_then(serde_json::Value::as_str) == Some("dark"))
}

/// Takes the setting from a thread that reads it, as shortcut_key.rs does.
pub fn start(state: &mut Comp, folder: Option<OsString>, wait: Duration) -> io::Result<()> {
    let folder = match folder {
        Some(folder) => PathBuf::from(folder),
        None => PathBuf::from(std::env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?).join("config/desktop"),
    };
    let (tell, told) = channel();
    state
        .handle
        .insert_source(told, |event, _, state| {
            if let Event::Msg(is_dark) = event
                && is_dark != state.tops.prefers_dark
            {
                state.tops.prefers_dark = is_dark;
                state.schedule_redraw();
            }
        })
        .map_err(|e| io::Error::other(e.to_string()))?;
    thread::Builder::new().name("appearance".into()).spawn(move || shortcut_key::follow(&folder, NAME, wait, &tell, prefers_dark))?;
    Ok(())
}

/// Whether the window's rows are what tells its tone: it has our bar, and its app said nothing.
fn is_read(w: &Window) -> bool {
    w.toplevel().is_some_and(crate::decorations::decorated) && crate::shape::said_dark(w).is_none()
}

impl Comp {
    /// The appearance a window is drawn in, for every piece the compositor draws for it: what its app
    /// says; under our bar, else, what its rows say, and the person's setting until they are known;
    /// light for any other.
    pub fn appearance(&self, w: &Window) -> Appearance {
        let is_dark = crate::shape::said_dark(w).unwrap_or_else(|| is_read(w) && with_top(w, |t| t.is_dark).unwrap_or(self.tops.prefers_dark));
        if is_dark { Appearance::Dark } else { Appearance::Light }
    }

    /// A window is about to be drawn: its rows are asked for, once.
    pub fn top_shown(&mut self, w: &Window) {
        if is_read(w) && !with_top(w, |t| std::mem::replace(&mut t.is_begun, true)) {
            self.top_ask(w);
        }
    }

    /// The window has committed.
    pub fn top_commit(&mut self, w: &Window) {
        if !is_read(w) || !with_top(w, |t| t.is_begun) {
            return;
        }
        let Some(tl) = w.toplevel() else { return };
        let from = crate::shape::sane_rect(w.geometry()).loc.y;
        if drawn_into(tl.wl_surface(), (from, from + ROWS)) {
            self.top_waits(w, None);
        }
    }

    /// The window is not shown any more: all is to be found out again.
    pub fn top_forget(&mut self, w: &Window) {
        with_top(w, |t| *t = Top::default());
        self.tops.waits.retain(|o| o != w);
        while let Some(i) = self.tops.reads.iter().position(|r| r.window == *w) {
            let read = self.tops.reads.swap_remove(i);
            self.backend.top_let_go(read.later);
        }
    }

    /// Its rows are to be read once they rest, and not before `not_before`.
    fn top_waits(&mut self, w: &Window, not_before: Option<Instant>) {
        with_top(w, |t| {
            t.drawn = Some(Instant::now());
            t.not_before = not_before.or(t.not_before);
        });
        if !self.tops.waits.contains(w) {
            self.tops.waits.push(w.clone());
        }
        if !self.tops.is_resting {
            self.tops.is_resting = self.handle.insert_source(Timer::from_duration(REST), |_, _, state| state.top_rests()).is_ok();
        }
    }

    /// Asks for the rows of those that rest.
    fn top_rests(&mut self) -> TimeoutAction {
        let now = Instant::now();
        let due = |w: &Window| with_top(w, |t| t.drawn.map(|d| (d + REST).max(t.not_before.unwrap_or(d))));
        // (One with nothing drawn since it was asked for has no time.)
        let (rested, waits): (Vec<Window>, Vec<Window>) = std::mem::take(&mut self.tops.waits).into_iter().filter(|w| w.alive() && due(w).is_some()).partition(|w| due(w).is_some_and(|d| d <= now));
        self.tops.waits = waits;
        for w in rested.iter().filter(|w| is_read(w)) {
            self.top_ask(w);
        }
        // (No later than `REST` from now: something drawn meanwhile is then looked at in time.)
        match self.tops.waits.iter().filter_map(due).min() {
            Some(next) => TimeoutAction::ToDuration(next.saturating_duration_since(now).clamp(Duration::from_millis(1), REST)),
            None => {
                self.tops.is_resting = false;
                TimeoutAction::Drop
            }
        }
    }

    fn top_ask(&mut self, w: &Window) {
        let Some(tl) = w.toplevel() else { return };
        // One that is still asked for is asked for again: the later picture counts.
        let is_asked = self.tops.reads.iter().any(|r| r.window == *w);
        if is_asked {
            self.top_waits(w, None);
            return;
        }
        let since = Instant::now();
        with_top(w, |t| (t.drawn, t.reads) = (None, t.reads + 1));
        let rows = self.backend.top_rows(tl.wl_surface(), crate::shape::sane_rect(w.geometry()));
        with_top(w, |t| t.asking = since.elapsed());
        match rows {
            Ok(Rows::Here(px)) => self.top_answer(w, &px, since),
            Ok(Rows::Later(later)) => {
                self.tops.reads.push(Read { window: w.clone(), later, since, looks: 0 });
                if !self.tops.is_looking {
                    self.tops.is_looking = self.handle.insert_source(Timer::from_duration(LOOK), |_, _, state| state.top_looks()).is_ok();
                }
            }
            Err(why) => tracing::debug!("a window's first rows are not read: {why}"),
        }
    }

    /// Looks whether the card has what was asked of it.
    fn top_looks(&mut self) -> TimeoutAction {
        for mut read in std::mem::take(&mut self.tops.reads) {
            read.looks += 1;
            let answer = if self.tops.held { None } else { self.backend.top_answered(&read.later) };
            let is_over = answer.is_some() || read.looks >= LOOKS || !read.window.alive();
            match answer {
                Some(Ok(px)) if read.window.alive() => self.top_answer(&read.window, &px, read.since),
                Some(Err(why)) => tracing::debug!("a window's first rows are not read: {why}"),
                None if is_over && read.window.alive() => self.top_waits(&read.window, Some(Instant::now() + APART)),
                _ => {}
            }
            if is_over {
                self.backend.top_let_go(read.later);
            } else {
                self.tops.reads.push(read);
            }
        }
        self.tops.is_looking = !self.tops.reads.is_empty();
        if self.tops.is_looking { TimeoutAction::ToDuration(LOOK) } else { TimeoutAction::Drop }
    }

    fn top_answer(&mut self, w: &Window, rows: &[u8], since: Instant) {
        let before = self.appearance(w);
        with_top(w, |t| {
            let is_dark = judged(rows, t.is_dark);
            if t.is_dark.is_some() && t.is_dark != is_dark {
                t.not_before = Some(Instant::now() + APART);
            }
            (t.is_dark, t.took) = (is_dark, since.elapsed());
        });
        if self.appearance(w) != before {
            self.schedule_redraw();
        }
    }

    /// For the `windows` report; null for a window that is not read.
    pub fn top_report(&self, w: &Window) -> serde_json::Value {
        let t = with_top(w, |t| *t);
        if !is_read(w) && t.reads == 0 {
            return serde_json::Value::Null;
        }
        serde_json::json!({
            "tone": match t.is_dark { None => "unknown", Some(false) => "light", Some(true) => "dark" },
            "reads": t.reads, "asking_us": t.asking.as_micros() as u64, "took_us": t.took.as_micros() as u64,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(of: &[([u8; 4], usize)]) -> Vec<u8> {
        of.iter().flat_map(|(p, n)| std::iter::repeat_n(*p, *n)).flatten().collect()
    }

    const LIGHT: [u8; 4] = [239, 240, 241, 255];
    const NIGHT: [u8; 4] = [42, 46, 50, 255];

    #[test]
    fn dark_is_where_nothing_is_bright() {
        for (color, is_dark) in [(LIGHT, false), (NIGHT, true), ([0, 0, 0, 255], true), ([111, 111, 111, 255], true), ([112, 0, 0, 255], false), ([26, 115, 232, 255], false), ([224, 32, 32, 255], false)] {
            for was in [None, Some(false), Some(true)] {
                assert_eq!(judged(&rows(&[(color, 256)]), was), Some(is_dark), "{color:?} after {was:?}");
            }
        }
    }

    #[test]
    fn between_the_two_it_stays() {
        for (dark, first, after_light, after_dark) in [(0, false, false, false), (64, false, false, false), (65, false, false, true), (128, false, false, true), (129, true, false, true), (191, true, false, true), (192, true, true, true)] {
            let px = rows(&[(NIGHT, dark), (LIGHT, 256 - dark)]);
            assert_eq!([None, Some(false), Some(true)].map(|was| judged(&px, was)), [first, after_light, after_dark].map(Some), "{dark} of 256");
        }
        // Nothing is there, or little: only what is there counts.
        let clear = [0, 0, 0, 0];
        for was in [None, Some(false), Some(true)] {
            assert_eq!(judged(&rows(&[(clear, 256)]), was), was);
        }
        assert_eq!(judged(&rows(&[(clear, 200), (LIGHT, 56)]), Some(true)), Some(false));
    }

    #[test]
    fn what_is_drawn_into_the_rows() {
        let whole = |w: i32, h: i32| (Rectangle::from_size((f64::from(w), f64::from(h)).into()), Rectangle::from_size((w, h).into()));
        let px = |x, y, w, h| Rectangle::<i32, Buffer>::new((x, y).into(), (w, h).into());
        let one = ((100, 80).into(), 1, Transform::Normal);
        for (drawn, is_in) in [(px(0, 0, 100, 80), true), (px(50, 3, 1, 1), true), (px(0, 4, 100, 76), false), (px(0, 0, 0, 0), false)] {
            assert_eq!(is_between(drawn, one, whole(100, 80), (0, 4)), is_in, "{drawn:?}");
        }
        // Two pixels a point.
        let two = ((100, 80).into(), 2, Transform::Normal);
        assert!(is_between(px(0, 7, 200, 1), two, whole(100, 80), (0, 4)) && !is_between(px(0, 8, 200, 100), two, whole(100, 80), (0, 4)));
        // Turned over: its last rows are seen first.
        let over = ((100, 80).into(), 1, Transform::_180);
        assert!(is_between(px(0, 79, 100, 1), over, whole(100, 80), (0, 4)) && !is_between(px(0, 0, 100, 10), over, whole(100, 80), (0, 4)));
        // Shown twice as high as it is, from its tenth row on, below a shadow of 20.
        let part = (Rectangle::new((0.0, 10.0).into(), (100.0, 40.0).into()), Rectangle::new((0, 20).into(), (100, 80).into()));
        for (drawn, is_in) in [(px(0, 0, 100, 10), false), (px(0, 11, 100, 1), true), (px(0, 12, 100, 1), false)] {
            assert_eq!(is_between(drawn, one, part, (20, 24)), is_in, "{drawn:?}");
        }
    }

    #[test]
    fn the_setting_is_light_unless_it_says_dark() {
        let dir = crate::record::tests::Folder::new("appearance");
        let file = dir.0.join(NAME);
        assert_eq!(prefers_dark(&file), Some(false));
        for (text, said) in [(r#"{"colorScheme":"dark"}"#, Some(true)), (r#"{"colorScheme":"light"}"#, Some(false)), (r#"{"colorScheme":1}"#, Some(false)), ("{}", Some(false)), ("{", None)] {
            std::fs::write(&file, text).unwrap();
            assert_eq!(prefers_dark(&file), said, "{text}");
        }
    }
}
