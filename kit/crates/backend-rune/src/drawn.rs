//! A shell surface's drawn areas told to our compositor (T573; `drawnAreas`,
//! docs/shell-surfaces.md): the client side of `rouge_shell_piece_v1`
//! (desktop/compositor/protocols/rouge-shell-piece-v1.xml; the compositor's side is
//! desktop/compositor/src/drawn.rs). The only file that names the protocol.
//!
//! The set on the compositor holds what is drawn at every moment, growth and shrink alike:
//!
//! - a set that draws more goes before the tree change that draws it: [`ask`] runs in
//!   `shell::after_batch`, on the drawing thread, before that tree's frame is drawn and committed,
//!   and sends the union of the set on the wire and the new one;
//! - the new set alone goes only once the first frame of the new tree has been presented, and a
//!   frame is then asked, so that a commit carries it.
//!
//! The worst is a frame drawn larger than needed, never a part of the surface cut. The pure part,
//! [`Planner`], holds that rule, and its unit test plays it through overlapping changes.
//!
//! The objects are made on the overlay's own Wayland connection, as the window's shape is
//! (shape.rs), through the renderer's `with_wayland_layer_surface`, which holds the surface alive
//! while its closure runs. A new layer surface (the renderer makes one when the overlay moves to
//! another output, or changes its layer on layer-shell v1) starts whole on the compositor: it is
//! found by reading the surface's address again at each change of the set, at each presented frame
//! this file asks for, and when the overlay becomes available, and the current set is sent to it.
//! Between a new surface and that send, it is drawn whole, which costs only the saving.

use std::sync::Mutex;

/// A set as the compositor takes it: whole points, x, y, width and height. None: the whole
/// surface.
pub(crate) type Set = Option<Vec<[i32; 4]>>;

/// The compositor's limit: more rectangles is the whole surface.
const RECTS_MAX: usize = 4;

/// What was sent and what is wanted, and whether the smaller set waits for a presented frame.
#[derive(Default, Debug)]
pub(crate) struct Planner {
    /// The set on the wire (what the compositor draws from the next commit on).
    wire: Set,
    /// The set the app declares for its latest tree.
    target: Set,
    /// The wire holds more than the target: the target goes after the next presented frame.
    shrink: bool,
}

impl Planner {
    /// The app declares `target` for the tree about to be drawn: the set to send now, if any.
    pub(crate) fn ask(&mut self, target: Set) -> Option<Set> {
        self.target = target;
        if covers(&self.wire, &self.target) {
            self.shrink = self.wire != self.target;
            return None;
        }
        let next = union(&self.wire, &self.target);
        self.shrink = next != self.target;
        self.wire = next.clone();
        debug_assert!(covers(&self.wire, &self.target), "the set sent holds the set declared");
        Some(next)
    }

    /// A frame of the latest tree has been presented: the smaller set, if one waits.
    pub(crate) fn presented(&mut self) -> Option<Set> {
        if !std::mem::take(&mut self.shrink) {
            return None;
        }
        self.wire = self.target.clone();
        Some(self.wire.clone())
    }

    /// A new layer surface, whole on the compositor: the target, if it is not the whole surface.
    /// What is drawn on the new surface is the latest tree, which the target holds.
    pub(crate) fn new_surface(&mut self) -> Option<Set> {
        self.shrink = false;
        self.wire = self.target.clone();
        self.wire.is_some().then(|| self.wire.clone())
    }

    /// Whether the smaller set waits for a presented frame.
    pub(crate) fn waits(&self) -> bool {
        self.shrink
    }
}

/// `rect` minus `cut`: at most four rectangles (x, y, width, height; i64 so that no sum
/// overflows).
fn minus(rect: [i64; 4], cut: [i64; 4]) -> Vec<[i64; 4]> {
    let [x, y, w, h] = rect;
    let (x0, y0, x1, y1) = (x.max(cut[0]), y.max(cut[1]), (x + w).min(cut[0] + cut[2]), (y + h).min(cut[1] + cut[3]));
    if x0 >= x1 || y0 >= y1 {
        return vec![rect];
    }
    [[x, y, w, y0 - y], [x, y1, w, y + h - y1], [x, y0, x0 - x, y1 - y0], [x1, y0, x + w - x1, y1 - y0]]
        .into_iter()
        .filter(|r| r[2] > 0 && r[3] > 0)
        .collect()
}

/// Whether `a` holds all of `b`. The whole surface holds everything, and only it holds itself.
fn covers(a: &Set, b: &Set) -> bool {
    let (Some(a), Some(b)) = (a, b) else { return a.is_none() };
    let wide = |r: &[i32; 4]| r.map(i64::from);
    b.iter().all(|r| {
        let mut left = vec![wide(r)];
        for c in a {
            left = left.into_iter().flat_map(|l| minus(l, wide(c))).collect();
        }
        left.is_empty()
    })
}

/// Both sets in one: the rectangles of each, but one held by another; the whole surface past
/// `RECTS_MAX`.
fn union(a: &Set, b: &Set) -> Set {
    let (Some(a), Some(b)) = (a, b) else { return None };
    let all: Vec<[i32; 4]> = a.iter().chain(b).copied().collect();
    let mut kept: Vec<[i32; 4]> = Vec::new();
    for (i, r) in all.iter().enumerate() {
        let held = all.iter().enumerate().any(|(j, o)| {
            j != i && covers(&Some(vec![*o]), &Some(vec![*r])) && (o != r || j < i)
        });
        if !held {
            kept.push(*r);
        }
    }
    (kept.len() <= RECTS_MAX).then_some(kept)
}

/// The rule's state for this process's one shell surface (shell.rs: one a process for now).
static PLANNER: Mutex<Planner> = Mutex::new(Planner { wire: None, target: None, shrink: false });
/// The address of the layer surface the wire's set was sent to (0: none yet).
static SURFACE: Mutex<usize> = Mutex::new(0);

/// The app declares `target` for the tree about to be drawn (shell.rs, `after_batch`): the
/// growth is sent now, before that tree's frame; the shrink after its first presented frame.
pub(crate) fn ask(target: Set) {
    let (again, send) = {
        let mut p = PLANNER.lock().unwrap();
        // A new surface draws the previous tree until this one's frame: it is told the previous
        // set first, which the new one's growth is then measured against.
        let again = renewed(&mut p).flatten();
        (again, p.ask(target))
    };
    for set in again.iter().chain(&send) {
        tell(set);
    }
    after_next_frame();
}

/// The overlay is available (shell.rs, `on_availability`): perhaps on a new layer surface.
pub(crate) fn available() {
    let send = {
        let mut p = PLANNER.lock().unwrap();
        renewed(&mut p).flatten()
    };
    if let Some(set) = send {
        tell(&set);
    }
}

/// When the surface is not the one the set was sent to: the planner told so, and what to send.
fn renewed(p: &mut Planner) -> Option<Option<Set>> {
    let now = wire::surface()?;
    let mut last = SURFACE.lock().unwrap();
    if *last == now {
        return None;
    }
    // The first surface too: every new one starts whole.
    *last = now;
    Some(p.new_surface())
}

/// Sends a set; the surface's address is recorded as the one it went to.
fn tell(set: &Set) {
    if let Some(at) = wire::send(set) {
        *SURFACE.lock().unwrap() = at;
    }
}

/// While the smaller set waits: after the next presented frame, it is sent, and a frame is asked
/// so that a commit carries it.
fn after_next_frame() {
    if !PLANNER.lock().unwrap().waits() {
        return;
    }
    let Some(o) = crate::shell::overlay() else { return };
    o.after_presented(|_h, p, _tx| {
        if !p.is_presented() {
            // Hidden, closed or lost before presenting: the larger set stays (only a cost) until
            // the next change, or a new surface, which is told the set itself.
            return;
        }
        let send = {
            let mut planner = PLANNER.lock().unwrap();
            match renewed(&mut planner) {
                Some(new) => new,
                None => planner.presented(),
            }
        };
        if let Some(set) = send {
            tell(&set);
            // A frame, so that a commit carries the set (an empty callback forces a present).
            if let Some(o) = crate::shell::overlay() {
                o.after_presented(|_h, _p, _tx| {});
            }
        }
    });
}

#[cfg(target_os = "linux")]
mod wire {
    use std::cell::RefCell;
    use std::ptr::NonNull;

    use wayland_client::backend::{Backend, ObjectId};
    use wayland_client::globals::{GlobalListContents, registry_queue_init};
    use wayland_client::protocol::{wl_registry, wl_surface::WlSurface};
    use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};

    #[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
    mod proto {
        use wayland_client;
        use wayland_client::protocol::*;
        pub mod __interfaces {
            use wayland_client::backend as wayland_backend;
            use wayland_client::protocol::__interfaces::*;
            wayland_scanner::generate_interfaces!("../../../desktop/compositor/protocols/rouge-shell-piece-v1.xml");
        }
        use self::__interfaces::*;
        wayland_scanner::generate_client_code!("../../../desktop/compositor/protocols/rouge-shell-piece-v1.xml");
    }
    use proto::rouge_shell_piece_v1::RougeShellPieceV1;

    /// The XML as an input of this file, so a change to it rebuilds the crate.
    const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/rouge-shell-piece-v1.xml");

    /// Our object on the overlay's connection.
    struct Piece {
        conn: Connection,
        _queue: EventQueue<Objects>,
        piece: RougeShellPieceV1,
        display: usize,
    }

    struct Objects;
    delegate_noop!(Objects: ignore RougeShellPieceV1);

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Objects {
        fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
    }

    thread_local! {
        /// Made once a display and thread (as shape.rs keeps its own); None when the compositor
        /// does not offer the protocol (another compositor), and then nothing is tried again.
        static PIECE: RefCell<Option<Option<Piece>>> = const { RefCell::new(None) };
    }

    fn open(display: usize) -> Option<Piece> {
        let ptr = NonNull::new(display as *mut std::ffi::c_void)?;
        // SAFETY: the renderer's `wl_display` for its event loop, which outlives every overlay;
        // we never close it (a connection made from a foreign display does not).
        let backend = unsafe { Backend::from_foreign_display(ptr.as_ptr().cast()) };
        let conn = Connection::from_backend(backend);
        let (globals, queue) = registry_queue_init::<Objects>(&conn).ok()?;
        let piece: RougeShellPieceV1 = globals.bind(&queue.handle(), 1..=1, ()).ok()?;
        Some(Piece { conn, _queue: queue, piece, display })
    }

    fn name() -> Option<&'static str> {
        crate::shell::overlay_name()
    }

    /// The address of the overlay's live layer surface, if it has one.
    pub(super) fn surface() -> Option<usize> {
        rune::with_wayland_layer_surface(name()?, |_, s| s.as_ptr() as usize)
    }

    /// Sends `set` on the overlay's live layer surface; the surface's address, when it went.
    pub(super) fn send(set: &super::Set) -> Option<usize> {
        let name = name()?;
        // The connection is made outside the call below (its registry waits for the compositor),
        // on the display the renderer gives, which lives as long as the event loop.
        let display = rune::with_wayland_layer_surface(name, |d, _| d.as_ptr() as usize)?;
        PIECE.with_borrow_mut(|made| {
            if made.as_ref().is_none_or(|p| p.as_ref().is_some_and(|p| p.display != display)) {
                *made = Some(open(display));
                if made.as_ref().is_some_and(Option::is_none) {
                    eprintln!("kit: the compositor does not take a shell piece's drawn areas; the surface is drawn whole");
                }
            }
            let piece = made.as_ref()?.as_ref()?;
            send_on(piece, name, set)
        })
    }

    fn send_on(piece: &Piece, name: &str, set: &super::Set) -> Option<usize> {
        let bytes: Vec<u8> = set.as_ref().map_or_else(Vec::new, |rects| rects.iter().flatten().flat_map(|v| v.to_ne_bytes()).collect());
        // Only builds the request, sends it and flushes: the renderer holds the surface's teardown
        // while this closure runs, and its lock is not reentrant, so nothing here may create,
        // show or drop an overlay, or wait for another thread.
        rune::with_wayland_layer_surface(name, |_, s| {
            // SAFETY: the overlay's live `wl_surface`, alive for this call (the renderer's
            // teardown of it waits for the closure to return); not kept past it.
            let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), s.as_ptr().cast()) }.ok()?;
            let surface = WlSurface::from_id(&piece.conn, id).ok()?;
            piece.piece.set_drawn(&surface, bytes);
            piece.conn.flush().ok()?;
            Some(s.as_ptr() as usize)
        })
        .flatten()
    }
}

#[cfg(not(target_os = "linux"))]
mod wire {
    pub(super) fn surface() -> Option<usize> {
        None
    }

    pub(super) fn send(_: &super::Set) -> Option<usize> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRID: i32 = 10;

    fn mask(set: &Set) -> Vec<bool> {
        let mut m = vec![set.is_none(); (GRID * GRID) as usize];
        for r in set.iter().flatten() {
            for y in r[1].max(0)..(r[1] + r[3]).min(GRID) {
                for x in r[0].max(0)..(r[0] + r[2]).min(GRID) {
                    m[(y * GRID + x) as usize] = true;
                }
            }
        }
        m
    }

    fn holds(a: &Set, b: &Set) -> bool {
        mask(a).iter().zip(mask(b)).all(|(a, b)| *a || !b)
    }

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, n: u64) -> u64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (self.0 >> 33) % n
        }
    }

    fn some_set(g: &mut Lcg) -> Set {
        if g.next(6) == 0 {
            return None;
        }
        let n = 1 + g.next(2) as usize;
        Some(
            (0..n)
                .map(|_| {
                    let (x, y) = (g.next(8) as i32, g.next(8) as i32);
                    [x, y, 1 + g.next(3) as i32, 1 + g.next(3) as i32]
                })
                .collect(),
        )
    }

    /// The set the compositor applies at each commit holds what that commit draws: the latest
    /// tree's declared set, through growth, shrink, changes that overlap (one change before the
    /// last one's frame is presented) and new surfaces.
    #[test]
    fn the_set_applied_holds_what_each_commit_draws() {
        let mut g = Lcg(573);
        for _ in 0..2000 {
            let mut p = Planner::default();
            // What the compositor applies at the next commit (the last set sent), and the tree's
            // declared set that commit draws.
            let mut sent: Set = None;
            let mut declared: Set = None;
            // A presented frame the planner waits for has been drawn since the ask.
            let mut drawn_since_ask = false;
            for _ in 0..30 {
                match g.next(5) {
                    0 | 1 => {
                        declared = some_set(&mut g);
                        if let Some(s) = p.ask(declared.clone()) {
                            sent = s;
                        }
                        drawn_since_ask = false;
                    }
                    2 => {
                        // A commit: it draws the latest tree, with the set sent.
                        assert!(holds(&sent, &declared), "{sent:?} does not hold {declared:?}");
                        drawn_since_ask = true;
                    }
                    3 if drawn_since_ask => {
                        // That frame presented.
                        if let Some(s) = p.presented() {
                            sent = s;
                        }
                    }
                    _ => {
                        // A new layer surface: whole until told.
                        sent = None;
                        if let Some(s) = p.new_surface() {
                            sent = s;
                        }
                    }
                }
                assert!(holds(&sent, &declared), "between commits: {sent:?} does not hold {declared:?}");
            }
            // Once the last change's frame is presented, the set is exactly the declared one.
            if p.waits() {
                if let Some(s) = p.presented() {
                    sent = s;
                }
            }
            assert_eq!(sent, declared);
        }
    }

    #[test]
    fn growth_goes_first_and_shrink_after() {
        let bar = [0, 0, 100, 28];
        let pill = [40, 28, 20, 10];
        let mut p = Planner::default();
        // A new surface is whole, which holds the bar: the bar alone after the frame.
        assert_eq!(p.ask(Some(vec![bar])), None);
        assert!(p.waits());
        assert_eq!(p.presented(), Some(Some(vec![bar])));
        assert!(!p.waits());
        // Larger: at once, nothing after.
        assert_eq!(p.ask(Some(vec![bar, pill])), Some(Some(vec![bar, pill])));
        assert!(!p.waits());
        // Smaller: nothing now, the bar alone after the frame.
        assert_eq!(p.ask(Some(vec![bar])), None);
        assert!(p.waits());
        assert_eq!(p.presented(), Some(Some(vec![bar])));
        assert_eq!(p.presented(), None);
        // To the whole surface at once; back to the bar after a frame.
        assert_eq!(p.ask(None), Some(None));
        assert_eq!(p.ask(Some(vec![bar])), None);
        assert_eq!(p.presented(), Some(Some(vec![bar])));
    }

    #[test]
    fn a_union_past_four_is_the_whole_surface_and_held_rectangles_go() {
        let a = Some(vec![[0, 0, 10, 10], [20, 0, 10, 10]]);
        let b = Some(vec![[40, 0, 10, 10], [60, 0, 10, 10], [80, 0, 10, 10]]);
        assert_eq!(union(&a, &b), None);
        let inner = Some(vec![[2, 2, 3, 3], [0, 0, 10, 10]]);
        assert_eq!(union(&inner, &Some(vec![[0, 0, 10, 10]])), Some(vec![[0, 0, 10, 10]]));
        assert!(covers(&Some(vec![[0, 0, 5, 10], [5, 0, 5, 10]]), &Some(vec![[2, 2, 6, 6]])));
        assert!(!covers(&Some(vec![[0, 0, 5, 10]]), &Some(vec![[2, 2, 6, 6]])));
        assert!(!covers(&Some(vec![[0, 0, 5, 10]]), &None));
        assert!(covers(&None, &Some(vec![[0, 0, 1, 1]])));
    }
}
