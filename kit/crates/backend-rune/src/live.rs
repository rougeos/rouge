//! Values the drawing thread publishes and moves on its own: named shared values (scroll
//! offsets, drags) with the live properties bound to them, scroll offsets and measured
//! rectangles. Written from Rune's callbacks on the drawing thread; read by requests from any
//! thread.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

use kit_core::NodeId;
use kit_core::bindings::interpolate;
use kit_core::props::{Bind, BindTarget};
use rune::Live;

#[derive(Clone)]
pub enum Slot {
    /// A scalar property (opacity, scale, rotation, blur).
    Scalar(Live<f32>),
    /// The node's offset, shared by its x and y bindings.
    Offset(Live<[f32; 2]>),
}

#[derive(Default)]
pub struct Shared {
    /// The scroll areas with end strips, each with the name it publishes under: a menu's values go
    /// with it (host.rs `forget_deleted`).
    pub strips: HashMap<NodeId, String>,
    /// How strongly each of those lists' two masks erases, above and below (view.rs `mask_ends`).
    pub erasers: HashMap<NodeId, [Live<f32>; 2]>,
    pub values: HashMap<String, f32>,
    pub targets: HashMap<(NodeId, BindTarget), (Bind, Slot)>,
    pub offsets: HashMap<NodeId, Live<[f32; 2]>>,
    pub rects: HashMap<NodeId, Live<[f32; 4]>>,
    pub scrolls: HashMap<NodeId, [f32; 2]>,
    /// Whether each template list is scrolled to its end, as last laid out (absent: not yet).
    pub at_end: HashMap<NodeId, bool>,
    /// Where an element with room at its end stands: how far it is scrolled each way, and as far
    /// as it scrolls down (`end_room`).
    pub end_places: HashMap<NodeId, [f32; 3]>,
    /// The range each virtual list last told its app (`range`), kept across builds of its element
    /// so that a list at rest is not told again at every build (rows.rs, `report_range`; T471).
    pub ranges: HashMap<NodeId, (usize, usize, Option<usize>)>,
    /// The size each followed node last told its app (view_size.rs).
    pub sizes: HashMap<NodeId, [f32; 2]>,
    /// Each text input's selection as last drawn, in UTF-16 code units (caret.rs).
    pub carets: HashMap<NodeId, (usize, usize)>,
    /// Where each text input's caret was last drawn, `[x, y, w, h]` in window points (caret.rs).
    pub caret_rects: HashMap<NodeId, [f32; 4]>,
    /// Each window's size at its last view, in points, by its root.
    pub windows: HashMap<NodeId, [f32; 2]>,
}

static SHARED: OnceLock<Mutex<Shared>> = OnceLock::new();

pub fn shared() -> MutexGuard<'static, Shared> {
    SHARED.get_or_init(Default::default).lock().unwrap()
}

/// The value a scalar binding shows for source value `v`, in Rune's units.
pub fn scalar(b: &Bind, v: f32) -> f32 {
    let out = interpolate(b, v);
    if b.target == BindTarget::Rotate { out.to_radians() } else { out }
}

impl Shared {
    /// A source moved: every bound property follows, in this frame, with no view run.
    pub fn set_value(&mut self, name: &str, v: f32, snap: bool) {
        self.values.insert(name.to_string(), v);
        for (b, slot) in self.targets.values() {
            if b.src != name {
                continue;
            }
            match slot {
                Slot::Scalar(l) => {
                    let out = scalar(b, v);
                    if snap { l.snap(out); } else { l.set(out); }
                }
                Slot::Offset(l) => {
                    let out = interpolate(b, v);
                    let cur = l.get();
                    let next = if b.target == BindTarget::X { [out, cur[1]] } else { [cur[0], out] };
                    if snap { l.snap(next); } else { l.set(next); }
                }
            }
        }
    }

    pub fn erasers(&mut self, id: NodeId) -> [Live<f32>; 2] {
        self.erasers.entry(id).or_insert_with(|| [Live::new(0.0), Live::new(0.0)]).clone()
    }

    pub fn offset(&mut self, id: NodeId) -> Live<[f32; 2]> {
        self.offsets.entry(id).or_insert_with(|| Live::new([0.0, 0.0])).clone()
    }
}
